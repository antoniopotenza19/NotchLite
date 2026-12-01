//! Original NotchLite loopback capture. Explicit app or render-output source; never microphone.
use super::*;
use ::windows::core::{implement, Interface, IUnknown, PROPVARIANT, HRESULT};
use ::windows::Win32::Media::Audio::*;
use ::windows::Win32::System::Com::{CoTaskMemAlloc, CLSCTX_ALL};
use ::windows::Win32::System::SystemInformation::OSVERSIONINFOW;
use std::sync::atomic::AtomicUsize;

// Windows can finish activation after cancellation. Keep parameters alive in the
// OS-owned completion object, and bound such late operations across monitors.
static ACTIVATIONS: AtomicUsize = AtomicUsize::new(0);
const MAX_ACTIVATIONS: usize = 2;
const MAX_PACKET_FRAMES: usize = SAMPLE_RATE as usize;
const ACTIVATION_TIMEOUT: Duration = Duration::from_secs(10);
// Capacity reserve, not a sleep or batching delay. Continue draining on events
// or the existing 20ms timeout. Zero asks Windows for its minimum buffer.
const OUTPUT_BUFFER_DURATION: i64 = 200 * 10_000; // 200ms in 100ns units

#[link(name = "ntdll")]
extern "system" { fn RtlGetVersion(version: *mut OSVERSIONINFOW) -> i32; }

fn supported_build(major: u32, build: u32) -> bool { major >= 10 && build >= 20348 }
fn supported_output_build(major:u32,build:u32)->bool {major>=10&&build>=15063}
fn check_windows(output:bool) -> Result<(), String> {
    let mut version = OSVERSIONINFOW { dwOSVersionInfoSize: std::mem::size_of::<OSVERSIONINFOW>() as u32, ..Default::default() };
    if unsafe { RtlGetVersion(&mut version) } < 0 || !(if output {supported_output_build(version.dwMajorVersion,version.dwBuildNumber)}else{supported_build(version.dwMajorVersion,version.dwBuildNumber)}) {
        return Err(if output {"Output loopback with events requires Windows build 15063 or later"}else{"Process-loopback capture requires Windows build 20348 or later"}.into());
    }
    Ok(())
}

struct Ticket;
impl Ticket {
    fn acquire() -> Result<Self, String> {
        ACTIVATIONS.fetch_update(Ordering::AcqRel, Ordering::Acquire,
            |count| (count < MAX_ACTIVATIONS).then_some(count + 1))
            .map(|_| Self).map_err(|_| "An earlier Windows audio activation is still finishing; try later".into())
    }
}
impl Drop for Ticket { fn drop(&mut self) { ACTIVATIONS.fetch_sub(1, Ordering::AcqRel); } }

struct ActivationSignal {
    complete: AtomicBool,
    shared: Arc<Shared>,
    params: PROPVARIANT,
    _ticket: Ticket,
}
// The VT_BLOB contains only immutable POD allocated with CoTaskMemAlloc. It is
// never read or mutated in the callback; the last Arc frees it exactly once.
unsafe impl Send for ActivationSignal {}
unsafe impl Sync for ActivationSignal {}

#[implement(IActivateAudioInterfaceCompletionHandler)]
struct Completion { signal: Arc<ActivationSignal> }
impl IActivateAudioInterfaceCompletionHandler_Impl for Completion_Impl {
    fn ActivateCompleted(&self, _: Option<&IActivateAudioInterfaceAsyncOperation>) -> ::windows::core::Result<()> {
        // windows-implement 0.58 exposes IAgileObject for this thread-safe object.
        // All COM interface retrieval/initialization stays on the owner MTA.
        self.signal.complete.store(true, Ordering::Release);
        self.signal.shared.wake.signal();
        Ok(())
    }
}

fn activation_params(pid: u32) -> Result<PROPVARIANT, String> {
    let value = AUDIOCLIENT_ACTIVATION_PARAMS {
        ActivationType: AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK,
        Anonymous: AUDIOCLIENT_ACTIVATION_PARAMS_0 { ProcessLoopbackParams: AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS {
            TargetProcessId: pid, ProcessLoopbackMode: PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE,
        } },
    };
    let size = std::mem::size_of_val(&value);
    let allocation = unsafe { CoTaskMemAlloc(size) };
    if allocation.is_null() { return Err("Cannot allocate audio activation parameters".into()); }
    unsafe {
        std::ptr::copy_nonoverlapping((&value as *const AUDIOCLIENT_ACTIVATION_PARAMS).cast::<u8>(), allocation.cast::<u8>(), size);
        // PROPVARIANT owns this VT_BLOB; its Drop calls PropVariantClear, matching
        // the CoTaskMem allocator. No borrowed stack pointer escapes activation.
        let mut raw: windows_core::imp::PROPVARIANT = std::mem::zeroed();
        raw.Anonymous.Anonymous.vt = 65; // VT_BLOB
        raw.Anonymous.Anonymous.Anonymous.blob = windows_core::imp::BLOB { cbSize: size as u32, pBlobData: allocation.cast() };
        Ok(PROPVARIANT::from_raw(raw))
    }
}

struct Activation { operation: IActivateAudioInterfaceAsyncOperation, signal: Arc<ActivationSignal>, began: Instant }
struct Stream { client: IAudioClient, capture: IAudioCaptureClient, first_packet: bool, began:Instant, input:SignalWatch }
impl Drop for Stream { fn drop(&mut self) { unsafe { let _ = self.client.Stop(); } } }
struct Packet<'a> { capture: &'a IAudioCaptureClient, frames: u32 }
impl Drop for Packet<'_> { fn drop(&mut self) { unsafe { let _ = self.capture.ReleaseBuffer(self.frames); } } }

#[derive(Default)]
struct SignalWatch { health:InputHealth, last_packet:Option<Duration>, last_signal:Option<Duration> }
impl SignalWatch {
    fn packet(&mut self,elapsed:Duration,samples:&[i16],silent:bool) {
        if samples.is_empty(){return;}
        self.health.packets=self.health.packets.saturating_add(1);
        self.health.samples=self.health.samples.saturating_add(samples.len() as u64);
        self.health.peak=samples.iter().map(|sample|sample.unsigned_abs()).max().unwrap_or(0);
        self.health.peak_max=self.health.peak_max.max(self.health.peak);
        if silent{self.health.silent_packets=self.health.silent_packets.saturating_add(1);}
        self.last_packet=Some(elapsed);
        if self.health.peak>2 {self.last_signal=Some(elapsed);}
    }
    fn snapshot(&self,elapsed:Duration)->InputHealth {
        let mut health=self.health;let limit=Duration::from_secs(12);
        health.signal=if self.last_packet.map_or(elapsed>=limit,|last|elapsed.saturating_sub(last)>=limit) {InputSignal::NoPackets}
            else if self.last_signal.is_some_and(|last|elapsed.saturating_sub(last)<limit) {InputSignal::Receiving}
            else if elapsed>=limit {InputSignal::Silent} else {InputSignal::Waiting};
        health
    }
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum SourceChoice<'a> { Process, Output(&'a str) }
fn source_choice(target:&AudioTarget)->Result<SourceChoice<'_>,String>{
    if let Some(id)=target.output.as_deref(){
        if id.is_empty()||target.pid!=0||target.process_started!=0||target.teams_root.is_some(){
            return Err("Output capture needs one explicit device, without process metadata".into());
        }
        Ok(SourceChoice::Output(id))
    }else{
        if target.pid==0{return Err("Process capture needs a live process identity".into());}
        Ok(SourceChoice::Process)
    }
}

/// The selected source is held for this stream's whole lifetime. Neither
/// process invalidation nor output removal can retarget it to another source.
enum SourceGuard {
    Process { owner:windows::Process, tree:Option<windows::Process> },
    Output(IMMDevice),
}
impl SourceGuard {
    fn check(&self)->Result<(),String>{
        match self {
            Self::Process{owner,tree}=>{
                if !owner.alive(){return Err("The selected call process has ended".into());}
                if tree.as_ref().is_some_and(|process|!process.alive()){return Err("The selected Teams ancestor has ended".into());}
            },
            Self::Output(endpoint)=>{
                if unsafe{endpoint.GetState()}.map_err(|error|format!("Selected output unavailable: {error}"))?!=DEVICE_STATE_ACTIVE{
                    return Err("The selected output is no longer active; choose it again explicitly".into());
                }
            },
        }Ok(())
    }
}

/// Both routes request the same bounded PCM format. The output endpoint has
/// already been checked as eRender, before any IAudioClient is activated.
fn start_stream(client:IAudioClient,shared:&Arc<Shared>,generation:u64,buffer_duration:i64)->Result<Option<Stream>,String>{
    if shared.wanted_generation.load(Ordering::Acquire)!=generation{return Ok(None);}
    let format = WAVEFORMATEX { wFormatTag: 1, nChannels: 1, nSamplesPerSec: SAMPLE_RATE,
        nAvgBytesPerSec: SAMPLE_RATE * 2, nBlockAlign: 2, wBitsPerSample: 16, cbSize: 0 };
    unsafe {
        client.Initialize(AUDCLNT_SHAREMODE_SHARED,
            AUDCLNT_STREAMFLAGS_LOOPBACK | AUDCLNT_STREAMFLAGS_EVENTCALLBACK | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY,
            buffer_duration, 0, &format, None).map_err(|error|format!("Cannot initialize loopback PCM: {error}"))?;
        client.SetEventHandle(shared.wake.handle()).map_err(|error|format!("Cannot register audio-ready event: {error}"))?;
    }
    let capture:IAudioCaptureClient=unsafe{client.GetService()}.map_err(|error|format!("Cannot obtain audio buffers: {error}"))?;
    let stream=Stream{client,capture,first_packet:true,began:Instant::now(),input:SignalWatch::default()};
    if shared.wanted_generation.load(Ordering::Acquire)!=generation{return Ok(None);}
    unsafe{stream.client.Start()}.map_err(|error|format!("Cannot start loopback: {error}"))?;
    if shared.wanted_generation.load(Ordering::Acquire)!=generation||!shared.state().listening(generation){
        return Ok(None); // Stream Drop stops it before any packet is read.
    }
    Ok(Some(stream))
}

pub(super) struct Capture {
    pub(super) target: AudioTarget,
    pub(super) generation: u64,
    // Drop the stream (Stop) before releasing the held source identity.
    stream: Option<Stream>,
    activation: Option<Activation>,
    source: SourceGuard,
}
impl Capture {
    /// Called only by the owner MTA after explicit source confirmation.
    pub(super) fn begin(shared:&Arc<Shared>,target:AudioTarget,generation:u64)->Result<Self,String>{
        let choice=source_choice(&target)?;
        check_windows(matches!(choice,SourceChoice::Output(_)))?;
        if shared.wanted_generation.load(Ordering::Acquire)!=generation{return Err("Audio capture was revoked before activation".into());}
        if let SourceChoice::Output(id)=choice {
            // This helper validates exact ID, eRender and active state. A bad
            // ID is an error, never a request for the default output or mic.
            let endpoint=windows::open_render_device(id)?;
            if shared.wanted_generation.load(Ordering::Acquire)!=generation{return Err("Output capture was revoked before activation".into());}
            let client:IAudioClient=unsafe{endpoint.Activate(CLSCTX_ALL,None)}
                .map_err(|error|format!("Cannot activate the selected output: {error}"))?;
            let stream=start_stream(client,shared,generation,OUTPUT_BUFFER_DURATION)?;
            return Ok(Self{target,generation,source:SourceGuard::Output(endpoint),activation:None,stream});
        }
        let process=windows::Process::open(target.pid).ok_or("The selected call process is no longer available")?;
        if process.started!=target.process_started{return Err("The selected call process has changed".into());}
        let tree_process=if let Some((pid,started))=target.teams_root{
            let root=windows::Process::open(pid).ok_or("The selected Teams ancestor is no longer available")?;
            if root.started!=started{return Err("The selected Teams ancestor has changed".into());}
            Some(root)
        }else{None};
        let capture_pid=target.teams_root.map_or(target.pid,|root|root.0);
        let ticket=Ticket::acquire()?;
        let signal=Arc::new(ActivationSignal{complete:AtomicBool::new(false),shared:Arc::clone(shared),params:activation_params(capture_pid)?,_ticket:ticket});
        let callback:IActivateAudioInterfaceCompletionHandler=Completion{signal:Arc::clone(&signal)}.into();
        let operation=unsafe{ActivateAudioInterfaceAsync(VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK,&IAudioClient::IID,Some(&signal.params),&callback)}
            .map_err(|error|format!("Cannot activate process loopback: {error}"))?;
        Ok(Self{target,generation,source:SourceGuard::Process{owner:process,tree:tree_process},activation:Some(Activation{operation,signal,began:Instant::now()}),stream:None})
    }
    pub(super) fn poll(&mut self,shared:&Arc<Shared>)->Result<(),String>{
        if shared.wanted_generation.load(Ordering::Acquire)!=self.generation{return Ok(());}
        self.source.check()?;
        if let Some(pending)=&self.activation{
            if !pending.signal.complete.load(Ordering::Acquire){
                if pending.began.elapsed()>ACTIVATION_TIMEOUT{return Err("Windows audio activation timed out".into());}
                return Ok(());
            }
            let mut result=HRESULT(0);let mut object:Option<IUnknown>=None;
            unsafe{pending.operation.GetActivateResult(&mut result,&mut object)}.map_err(|error|format!("Cannot complete audio activation: {error}"))?;
            result.ok().map_err(|error|format!("Process-loopback activation failed: {error}"))?;
            let client=object.ok_or("Windows returned no audio interface")?.cast::<IAudioClient>().map_err(|_|"Windows returned an incompatible audio interface")?;
            self.stream=start_stream(client,shared,self.generation,0)?;
            self.activation=None;
        }
        let Some(stream) = &mut self.stream else { return Ok(()); };
        for _ in 0..32 {
            if shared.wanted_generation.load(Ordering::Acquire) != self.generation { break; }
            let available = unsafe { stream.capture.GetNextPacketSize() }.map_err(|e| format!("Audio stream unavailable: {e}"))?;
            if available == 0 { break; }
            let (mut data, mut frames, mut flags) = (std::ptr::null_mut(), 0, 0);
            unsafe { stream.capture.GetBuffer(&mut data, &mut frames, &mut flags, None, None) }
                .map_err(|e| format!("Cannot read loopback buffer: {e}"))?;
            let _packet = Packet { capture: &stream.capture, frames };
            if frames == 0 { break; }
            if frames as usize > MAX_PACKET_FRAMES { return Err("Audio packet exceeded the bounded capture format".into()); }
            if flags & AUDCLNT_BUFFERFLAGS_DATA_DISCONTINUITY.0 as u32 != 0 && !stream.first_packet {
                return Err("Interruzione del flusso audio: l'ascolto è stato fermato per non usare una domanda incompleta. Premi Trascrivi (o Trascrivi + AI) per riprendere.".into());
            }
            stream.first_packet = false;
            let silent = flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0;
            let samples = unsafe { decode_pcm(data, frames as usize, silent) }?;
            stream.input.packet(stream.began.elapsed(),&samples,silent);
            shared.state().accept_pcm(self.generation, &samples)?;
        }
        let mut state=shared.state();
        if state.generation==self.generation && state.snapshot.capture.as_ref().is_some_and(|capture|capture.state==CapturePhase::Listening) {
            state.snapshot.input_health=stream.input.snapshot(stream.began.elapsed());
        }
        Ok(())
    }
}

/// For non-silent PCM, `data` must cover `frames * 2` readable bytes until return.
unsafe fn decode_pcm(data: *mut u8, frames: usize, silent: bool) -> Result<Vec<i16>, String> {
    if frames > MAX_PACKET_FRAMES { return Err("Audio packet too large".into()); }
    if silent { return Ok(vec![0; frames]); }
    if frames == 0 { return Ok(Vec::new()); }
    if data.is_null() { return Err("Windows returned an empty audio packet".into()); }
    // Native PCM may be unaligned; decode explicit little-endian bytes instead
    // of manufacturing an aligned &[i16]. Buffer validity is scoped by Packet.
    let bytes = unsafe { std::slice::from_raw_parts(data, frames * 2) };
    Ok(bytes.chunks_exact(2).map(|v| i16::from_le_bytes([v[0], v[1]])).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn build_gate_excludes_common_windows10_without_activating_any_audio() {
        assert!(!supported_build(10,19045)); assert!(!supported_build(6,26300));
        assert!(supported_build(10,20348)); assert!(supported_build(10,26300));
    }
    #[test]
    fn output_gate_and_source_selection_do_not_fall_back_to_process_capture(){
        assert!(!supported_output_build(10,15062));assert!(supported_output_build(10,15063));
        assert!(supported_output_build(10,19045));assert!(!supported_build(10,19045));
        assert!(!supported_output_build(6,26300));
        let output=AudioTarget{key:1,label:"Chosen headphones".into(),pid:0,process_started:0,session_id:"output-id".into(),
            broad_capture:true,teams_root:None,source_peak:None,output:Some("exact-render-device".into())};
        assert_eq!(source_choice(&output).unwrap(),SourceChoice::Output("exact-render-device"));
        for invalid in [AudioTarget{pid:42,..output.clone()},AudioTarget{process_started:20,..output.clone()},
            AudioTarget{teams_root:Some((42,20)),..output.clone()},AudioTarget{output:Some(String::new()),..output.clone()},
            AudioTarget{output:None,..output.clone()}]{assert!(source_choice(&invalid).is_err());}
        let process=AudioTarget{pid:42,process_started:20,output:None,..output};
        assert_eq!(source_choice(&process).unwrap(),SourceChoice::Process);
    }
    #[test]
    fn bounded_pcm_decodes_silence_and_unaligned_little_endian() {
        assert_eq!(unsafe { decode_pcm(std::ptr::null_mut(),3,true) }.unwrap(),[0,0,0]);
        assert!(unsafe { decode_pcm(std::ptr::null_mut(),1,false) }.is_err());
        assert!(unsafe { decode_pcm(std::ptr::null_mut(),MAX_PACKET_FRAMES+1,true) }.is_err());
        let mut bytes=[99,1,0,255,255,0,128];
        assert_eq!(unsafe {decode_pcm(bytes.as_mut_ptr().add(1),3,false)}.unwrap(),[1,-1,i16::MIN]);
    }
    #[test]
    fn input_watch_distinguishes_no_packets_silence_and_recovery_without_recording() {
        let mut watch=SignalWatch::default();
        assert_eq!(watch.snapshot(Duration::from_secs(1)).signal,InputSignal::Waiting);
        assert_eq!(watch.snapshot(Duration::from_secs(12)).signal,InputSignal::NoPackets);
        watch.packet(Duration::from_secs(12),&[0,0,0],true);
        let silent=watch.snapshot(Duration::from_secs(12));
        assert_eq!(silent.signal,InputSignal::Silent);assert_eq!(silent.samples,3);assert!(silent.warning().is_some());
        watch.packet(Duration::from_secs(13),&[0,i16::MIN,4],false);
        let receiving=watch.snapshot(Duration::from_secs(13));
        assert_eq!(receiving.peak_max,32768);assert_eq!(receiving.silent_packets,1);
        assert_eq!(receiving.signal,InputSignal::Receiving);assert_eq!(receiving.peak,32768);assert_eq!(receiving.packets,2);assert!(receiving.warning().is_none());
        assert_eq!(watch.snapshot(Duration::from_secs(25)).signal,InputSignal::NoPackets);
        watch.packet(Duration::from_secs(25),&[0,0],false);
        let ended=watch.snapshot(Duration::from_secs(25));
        assert_eq!(ended.signal,InputSignal::Silent);assert_eq!(ended.peak,0);assert_eq!(ended.peak_max,32768);assert_eq!(ended.silent_packets,1);
        assert_eq!(watch.snapshot(Duration::from_secs(1)).signal,InputSignal::Receiving,"Saturating elapsed arithmetic cannot wrap");
    }
}
