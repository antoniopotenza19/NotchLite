// Original NotchLite module. SPDX-License-Identifier: Apache-2.0
use super::{protocol::State, *};
use std::io::{self, Read, Write};
use std::os::windows::{io::AsRawHandle, process::CommandExt};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdout, Command as Process, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::time::{Duration, Instant};
use tungstenite::{client::client_with_config, handshake::HandshakeError, protocol::WebSocketConfig, Error, Message};
use windows::Win32::{Foundation::HANDLE, System::Pipes::PeekNamedPipe};

const MAX_WIRE: usize = 512 * 1024;
const WRITE_DEADLINE: u64 = 5_000;
const MAX_TEXT_SAMPLE: usize = 131_072;
const MAX_WRITE_BUFFER: usize = 262_144;

fn encode_outgoing(value:&serde_json::Value,text_sample:bool)->Result<String,String>{
    if text_sample{
        let params=&value["params"];
        let bounded_id=|value:&serde_json::Value,max:usize|value.as_str().is_some_and(|id|!id.is_empty()&&id.len()<=max);
        // A dedicated allowance for intercepted, tool-free text samples only.
        // Exact envelopes reject extra tools, approvals, environments or RPC fields.
        if !value.as_object().is_some_and(|map|map.len()==3)||value["method"]!="thread/sample"||!bounded_id(&value["id"],64)
            ||!params.as_object().is_some_and(|map|map.len()==6)
            ||!bounded_id(&params["threadId"],128)||!bounded_id(&params["expectedTurnId"],128)
            ||!params["prompt"].as_str().is_some_and(|prompt|!prompt.is_empty()&&prompt.len()<=114_688)
            ||params["disableMcp"]!=true||params["interruptOnCancel"]!=true||params["effort"]!="low"{
            return Err("Campione Codex non conforme al percorso testuale sicuro".into());
        }
    }
    let encoded=serde_json::to_string(value).map_err(|_|"Richiesta Codex non valida")?;
    let limit=if text_sample{MAX_TEXT_SAMPLE}else{32768};
    if encoded.len()>limit{return Err("Richiesta troppo grande per il pannello".into());}
    Ok(encoded)
}

fn canonical_local(path: &Path) -> Result<PathBuf, String> {
    if !path.is_absolute() { return Err("Il percorso del socket Codex deve essere assoluto".into()); }
    let raw=path.to_string_lossy();
    if raw.starts_with(r"\\?\UNC\") || raw.starts_with(r"\\")&&!raw.starts_with(r"\\?\") {
        return Err("Sono supportati soltanto socket locali sul PC".into());
    }
    let parent=path.parent().ok_or("Percorso socket non valido")?;
    let parent=std::fs::canonicalize(parent).map_err(|_| "Daemon condiviso non disponibile. Le chat di Codex Desktop su server incorporato non sono collegabili al pannello.".to_string())?;
    let normalized=parent.to_string_lossy();
    if normalized.starts_with(r"\\?\UNC\") {return Err("Sono supportati soltanto socket locali sul PC".into());}
    let normalized=normalized.strip_prefix(r"\\?\").unwrap_or(&normalized);
    if normalized.starts_with(r"\\") { return Err("Sono supportati soltanto socket locali sul PC".into()); }
    Ok(PathBuf::from(normalized).join(path.file_name().ok_or("Nome socket non valido")?))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn escaped_sample()->serde_json::Value{
        let data=serde_json::json!({"trascrizione":"\0".repeat(16384),"contesto":"\0".repeat(2048)});
        serde_json::json!({"id":"notchlite-call-100","method":"thread/sample","params":{
            "threadId":"x".repeat(128),"expectedTurnId":"x".repeat(128),"prompt":format!("{}\n{data}","Static instructions. ".repeat(40)),
            "disableMcp":true,"interruptOnCancel":true,"effort":"low"}})
    }
    #[test]
    fn dedicated_sample_budget_preserves_escaped_16k_transcript_and_2k_context(){
        let request=escaped_sample();let encoded=encode_outgoing(&request,true).unwrap();
        assert!(encoded.len()>32768);assert!(encoded.len()<=MAX_TEXT_SAMPLE);
        assert!(encode_outgoing(&request,false).is_err());
        let decoded:serde_json::Value=serde_json::from_str(&encoded).unwrap();assert_eq!(decoded,request);
        let data:serde_json::Value=serde_json::from_str(decoded["params"]["prompt"].as_str().unwrap().lines().last().unwrap()).unwrap();
        assert_eq!(data["trascrizione"].as_str().unwrap().len(),16384);assert_eq!(data["contesto"].as_str().unwrap().len(),2048);
    }
    #[test]
    fn larger_budget_rejects_other_methods_extra_fields_and_oversized_samples(){
        let request=escaped_sample();
        for method in ["turn/start","thread/start","thread/sample/cancel"]{let mut invalid=request.clone();invalid["method"]=method.into();assert!(encode_outgoing(&invalid,true).is_err());}
        let mut invalid=request.clone();invalid["params"]["tools"]=serde_json::json!([]);assert!(encode_outgoing(&invalid,true).is_err());
        for key in ["disableMcp","interruptOnCancel"]{let mut invalid=request.clone();invalid["params"][key]=false.into();assert!(encode_outgoing(&invalid,true).is_err());}
        let mut invalid=request.clone();invalid["params"]["effort"]="high".into();assert!(encode_outgoing(&invalid,true).is_err());
        let mut invalid=request.clone();invalid["params"]["prompt"]="\0".repeat(30000).into();assert!(encode_outgoing(&invalid,true).is_err());
        let mut invalid=request;invalid["params"]["prompt"]="x".repeat(114689).into();assert!(encode_outgoing(&invalid,true).is_err());
        assert!(encode_outgoing(&serde_json::json!({"text":"x".repeat(32768)}),false).is_err());
    }
    struct BlockOnce { blocked:bool, bytes:Vec<u8> }
    impl Read for BlockOnce {fn read(&mut self,_:&mut[u8])->io::Result<usize>{Err(io::ErrorKind::WouldBlock.into())}}
    impl Write for BlockOnce {
        fn write(&mut self,input:&[u8])->io::Result<usize>{
            if !self.blocked{self.blocked=true;return Err(io::ErrorKind::WouldBlock.into());}
            self.bytes.extend_from_slice(input);Ok(input.len())
        }
        fn flush(&mut self)->io::Result<()>{Ok(())}
    }
    #[test]
    fn would_block_keeps_one_rpc_frame_for_flush_without_resend(){
        // Our worker removes a JSON-RPC from its outbox on WouldBlock. Verify
        // tungstenite retained it so a later flush sends it exactly once.
        use tungstenite::protocol::{Role,WebSocket};
        let io=BlockOnce{blocked:false,bytes:Vec::new()};
        let config=WebSocketConfig::default().write_buffer_size(0);
        let mut client=WebSocket::from_raw_socket(io,Role::Client,Some(config));
        let result=client.write(Message::Text("{\"id\":42,\"result\":{}}".into()));
        assert!(matches!(result,Err(ref e) if would_block(e)));
        client.flush().unwrap();let bytes=client.get_ref().bytes.clone();
        let mut server=WebSocket::from_raw_socket(io::Cursor::new(bytes),Role::Server,None);
        assert_eq!(server.read().unwrap().into_text().unwrap(),"{\"id\":42,\"result\":{}}");
        assert!(server.read().is_err());
    }
    #[test]
    fn largest_escaped_sample_fits_the_finite_write_buffer_and_flushes_once(){
        use tungstenite::protocol::{Role,WebSocket};
        let encoded=encode_outgoing(&escaped_sample(),true).unwrap();
        let io=BlockOnce{blocked:false,bytes:Vec::new()};
        let config=WebSocketConfig::default().write_buffer_size(0).max_write_buffer_size(MAX_WRITE_BUFFER);
        let mut client=WebSocket::from_raw_socket(io,Role::Client,Some(config));
        assert!(matches!(client.write(Message::Text(encoded.clone().into())),Err(ref error) if would_block(error)));
        client.flush().unwrap();let bytes=client.get_ref().bytes.clone();
        let mut server=WebSocket::from_raw_socket(io::Cursor::new(bytes),Role::Server,None);
        assert_eq!(server.read().unwrap().into_text().unwrap(),encoded);assert!(server.read().is_err());
    }
    #[test]
    fn remote_and_relative_socket_paths_are_rejected_before_metadata(){
        assert!(canonical_local(Path::new("relative.sock")).is_err());
        assert!(canonical_local(Path::new(r"\\untrusted.invalid\share\socket")).is_err());
        assert!(canonical_local(Path::new(r"\\?\UNC\untrusted.invalid\share\socket")).is_err());
    }
}
pub(super) fn discover_socket(override_path: Option<PathBuf>) -> Result<PathBuf, String> {
    let candidate=if let Some(path)=override_path {path} else {
        let home=std::env::var_os("CODEX_HOME").map(PathBuf::from).or_else(|| std::env::var_os("USERPROFILE").map(|p|PathBuf::from(p).join(".codex"))).ok_or("Cartella Codex non disponibile")?;
        home.join("app-server-control").join("app-server-control.sock")
    };
    let socket=canonical_local(&candidate)?;
    if socket.to_string_lossy().len()>=108 {return Err("Percorso del socket Codex troppo lungo per AF_UNIX su Windows".into());}
    if std::fs::symlink_metadata(&socket).is_err(){return Err("Daemon Codex condiviso non disponibile: nessun socket locale. Il pannello non avvia un secondo server.".into());}
    Ok(socket)
}
pub(super) fn discover_cli() -> Result<PathBuf,String> {
    // Prefer a complete official package when present: the Desktop bundle's
    // single executable supports proxy, but cannot install/start the daemon.
    let codex_home = std::env::var_os("CODEX_HOME").map(PathBuf::from).or_else(||
        std::env::var_os("USERPROFILE").map(|p| PathBuf::from(p).join(".codex")));
    if let Some(home) = codex_home.filter(|p| p.is_absolute()) {
        for relative in ["packages/app-server-daemon/current/bin/codex.exe", "packages/standalone/current/bin/codex.exe"] {
            let candidate = home.join(relative);
            if candidate.is_file() { return Ok(candidate); }
        }
    }
    for directory in std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()) {
        if !directory.is_absolute(){continue;}
        let exe=directory.join("codex.exe");
        if exe.is_file(){return Ok(exe);}
    }
    if let Some(local)=std::env::var_os("LOCALAPPDATA") {
        let alias=PathBuf::from(local).join("Microsoft").join("WindowsApps").join("codex.exe");
        if alias.is_absolute()&&alias.is_file(){return Ok(alias);}
    }
    Err("Codex CLI non trovato nel PATH. È necessario il CLI ufficiale con app-server proxy.".into())
}

struct Progress { queued:AtomicUsize, changed:AtomicU64, began:Instant }
impl Progress { fn now(&self)->u64{self.began.elapsed().as_millis().min(u64::MAX as u128) as u64} }
struct ProxyIo { stdout:ChildStdout, writer:mpsc::SyncSender<Vec<u8>>, progress:Arc<Progress> }
impl Read for ProxyIo {
    fn read(&mut self, output:&mut[u8])->io::Result<usize>{
        if output.is_empty(){return Ok(0);}
        let mut available=0u32;
        // Peek avoids blocking the worker while it must service commands and stop deadlines.
        unsafe{PeekNamedPipe(HANDLE(self.stdout.as_raw_handle()),None,0,None,Some(&mut available),None)}
            .map_err(|_|io::Error::new(io::ErrorKind::UnexpectedEof,"Proxy Codex chiuso"))?;
        if available==0{return Err(io::ErrorKind::WouldBlock.into());}
        let size=output.len().min(available as usize);self.stdout.read(&mut output[..size])
    }
}
impl Write for ProxyIo {
    fn write(&mut self, input:&[u8])->io::Result<usize>{
        if input.is_empty(){return Ok(0);}
        let count=input.len().min(4096);
        if self.progress.queued.fetch_add(1,Ordering::AcqRel)==0{self.progress.changed.store(self.progress.now(),Ordering::Release);}
        match self.writer.try_send(input[..count].to_vec()){
            Ok(())=>Ok(count),
            Err(mpsc::TrySendError::Full(_))=>{self.progress.queued.fetch_sub(1,Ordering::AcqRel);Err(io::ErrorKind::WouldBlock.into())}
            Err(mpsc::TrySendError::Disconnected(_))=>{self.progress.queued.fetch_sub(1,Ordering::AcqRel);Err(io::ErrorKind::BrokenPipe.into())}
        }
    }
    fn flush(&mut self)->io::Result<()>{Ok(())}
}
fn would_block(error:&Error)->bool{matches!(error,Error::Io(e) if e.kind()==io::ErrorKind::WouldBlock)}
fn publish(shared:&Arc<Mutex<Snapshot>>,state:&State){*shared.lock().unwrap_or_else(std::sync::PoisonError::into_inner)=state.snapshot.clone();}
fn kill(shared:&Arc<Mutex<Option<Child>>>){if let Some(child)=shared.lock().unwrap_or_else(std::sync::PoisonError::into_inner).as_mut(){let _=child.kill();}}

/// The same owned, bounded official proxy is used by the dashboard and call samples.
/// It never starts/stops the shared daemon or performs account authentication itself.
pub(crate) struct RpcTransport {
    websocket: Option<tungstenite::WebSocket<ProxyIo>>,
    child: Arc<Mutex<Option<Child>>>, stop: Arc<AtomicBool>,
    writer: Option<thread::JoinHandle<()>>, progress: Arc<Progress>, received: Instant,
}
impl RpcTransport {
    pub(crate) fn connect(executable:PathBuf,socket:PathBuf,cancel:&AtomicBool)->Result<Self,String>{
        Self::connect_with_child(executable,socket,cancel,Arc::new(Mutex::new(None)))
    }
    fn connect_with_child(executable:PathBuf,socket:PathBuf,cancel:&AtomicBool,child:Arc<Mutex<Option<Child>>>)->Result<Self,String>{
        let mut process=Process::new(executable).args(["app-server","proxy","--sock"]).arg(socket)
            .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).creation_flags(0x0800_0000)
            .spawn().map_err(|_|"Impossibile avviare il proxy ufficiale Codex".to_string())?;
        let stdout=process.stdout.take().ok_or("Pipe Codex non disponibile")?;
        let mut stdin=process.stdin.take().ok_or("Pipe Codex non disponibile")?;
        *child.lock().unwrap_or_else(std::sync::PoisonError::into_inner)=Some(process);
        let progress=Arc::new(Progress{queued:AtomicUsize::new(0),changed:AtomicU64::new(0),began:Instant::now()});
        let stop=Arc::new(AtomicBool::new(false));
        let mut transport=Self{websocket:None,child,stop:Arc::clone(&stop),writer:None,progress:Arc::clone(&progress),received:Instant::now()};
        let (writer,receiver)=mpsc::sync_channel::<Vec<u8>>(4);
        transport.writer=Some({let progress=Arc::clone(&progress);thread::Builder::new().name("codex-proxy-write".into()).spawn(move||{
            while let Ok(bytes)=receiver.recv(){if stop.load(Ordering::Acquire){break;}let result=stdin.write_all(&bytes);progress.queued.fetch_sub(1,Ordering::AcqRel);progress.changed.store(progress.now(),Ordering::Release);if result.is_err(){break;}}
        }).map_err(|_|"Impossibile avviare la pipe Codex".to_string())?});
        let io=ProxyIo{stdout,writer,progress};
        let config=WebSocketConfig::default().read_buffer_size(4096).write_buffer_size(0).max_write_buffer_size(MAX_WRITE_BUFFER).max_message_size(Some(MAX_WIRE)).max_frame_size(Some(MAX_WIRE));
        let mut handshake=client_with_config("ws://localhost/",io,Some(config));let began=Instant::now();
        let websocket=loop{
            if cancel.load(Ordering::Acquire){return Err("Collegamento Codex interrotto".into());}
            if began.elapsed()>Duration::from_secs(5){return Err("Il server Codex non risponde al collegamento locale".into());}
            match handshake{
                Ok((socket,_))=>break socket,
                Err(HandshakeError::Interrupted(mid))=>{thread::sleep(Duration::from_millis(20));handshake=mid.handshake();}
                Err(HandshakeError::Failure(_))=>return Err("Socket Codex non compatibile con il protocollo WebSocket ufficiale".into()),
            }
        };
        transport.websocket=Some(websocket);Ok(transport)
    }
    fn check_write(&self)->Result<(),String>{
        if self.progress.queued.load(Ordering::Acquire)>0 && self.progress.now().saturating_sub(self.progress.changed.load(Ordering::Acquire))>WRITE_DEADLINE{return Err("Scrittura al server Codex scaduta".into());}Ok(())
    }
    /// True means accepted exactly once, including a frame retained after WouldBlock.
    pub(crate) fn send(&mut self,value:&serde_json::Value)->Result<bool,String>{
        self.send_bounded(value,false)
    }
    pub(crate) fn send_text_sample(&mut self,value:&serde_json::Value)->Result<bool,String>{
        self.send_bounded(value,true)
    }
    fn send_bounded(&mut self,value:&serde_json::Value,text_sample:bool)->Result<bool,String>{
        self.check_write()?;
        let encoded=encode_outgoing(value,text_sample)?;
        match self.websocket.as_mut().ok_or("Proxy Codex chiuso")?.write(Message::Text(encoded.into())){
            Ok(())=>Ok(true),Err(Error::WriteBufferFull(_))=>Ok(false),Err(e)if would_block(&e)=>Ok(true),
            Err(_)=>Err("Collegamento Codex interrotto durante l'invio".into()),
        }
    }
    pub(crate) fn flush(&mut self)->Result<(),String>{
        self.check_write()?;if let Err(e)=self.websocket.as_mut().ok_or("Proxy Codex chiuso")?.flush(){if !would_block(&e){return Err("Collegamento Codex chiuso".into());}}Ok(())
    }
    pub(crate) fn read(&mut self)->Result<Option<serde_json::Value>,String>{
        self.check_write()?;
        for _ in 0..8{match self.websocket.as_mut().ok_or("Proxy Codex chiuso")?.read(){
            Ok(Message::Text(text))=>{self.received=Instant::now();return serde_json::from_str(text.as_ref()).map(Some).map_err(|_|"Risposta Codex non valida".into());}
            Ok(Message::Close(_))=>return Err("Server Codex disconnesso".into()),
            Ok(Message::Ping(_))|Ok(Message::Pong(_))=>self.received=Instant::now(),
            Ok(_)=>{},Err(e)if would_block(&e)=>return Ok(None),
            Err(Error::Capacity(_))=>return Err("Evento Codex oltre il limite del pannello (512 KiB)".into()),
            Err(_)=>return Err("Collegamento Codex non disponibile".into()),
        }}Ok(None)
    }
    pub(crate) fn idle_elapsed(&self)->Duration{self.received.elapsed()}
}
impl Drop for RpcTransport {
    fn drop(&mut self){
        self.stop.store(true,Ordering::Release);kill(&self.child);
        self.websocket=None; // disconnect the writer queue before joining it.
        if let Some(writer)=self.writer.take(){let _=writer.join();}
        if let Some(mut process)=self.child.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take(){let _=process.wait();}
    }
}

pub(super) fn run(executable:PathBuf,socket:PathBuf,commands:mpsc::Receiver<Command>,shared:Arc<Mutex<Snapshot>>,stop:Arc<AtomicBool>,child:Arc<Mutex<Option<Child>>>) {
    let result=run_inner(executable,socket,commands,&shared,&stop,&child);
    stop.store(true,Ordering::Release);kill(&child);
    if let Some(mut process)=child.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take(){let _=process.wait();}
    if let Err(reason)=result {
        let mut snapshot=shared.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        snapshot.connection=Connection::Unavailable(reason);snapshot.threads.clear();snapshot.quota=None;snapshot.revision=snapshot.revision.wrapping_add(1);
    }
}
fn run_inner(executable:PathBuf,socket:PathBuf,commands:mpsc::Receiver<Command>,shared:&Arc<Mutex<Snapshot>>,stop:&Arc<AtomicBool>,child:&Arc<Mutex<Option<Child>>>)->Result<(),String>{
    let mut transport=RpcTransport::connect_with_child(executable,socket,stop,Arc::clone(child))?;
    let initial=shared.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
    let mut state=State::new(initial);state.begin();
    let mut metadata=Instant::now();let mut quota=Instant::now();let mut revision=u64::MAX;
    while !stop.load(Ordering::Acquire){
        if transport.idle_elapsed()>Duration::from_secs(45){return Err("Server Codex non raggiungibile: ricollega il pannello".into());}
        for _ in 0..16{match commands.try_recv(){Ok(command)=>state.command(command),Err(_)=>break,}}
        if metadata.elapsed()>=Duration::from_secs(5){let read_quota=quota.elapsed()>=Duration::from_secs(15);state.refresh(read_quota);metadata=Instant::now();if read_quota{quota=Instant::now();}}
        for _ in 0..16{
            let Some(value)=state.outbox.pop_front()else{break;};
            if !transport.send(&value)?{state.outbox.push_front(value);break;}
        }
        transport.flush()?;
        for _ in 0..32{if let Some(value)=transport.read()?{state.message(value);}else{break;}}
        if revision!=state.snapshot.revision{revision=state.snapshot.revision;publish(shared,&state);}
        thread::sleep(Duration::from_millis(20));
    }
    Ok(())
}
