//! Original Core Audio catalog and owner MTA for explicitly confirmed loopback.
use super::*;
use std::collections::HashMap;
use std::sync::mpsc::{self, SyncSender};
use ::windows::core::{implement, Interface, PCWSTR, PWSTR, GUID, HRESULT};
use ::windows::Win32::Foundation::{CloseHandle, BOOL, FILETIME, HANDLE, WAIT_TIMEOUT};
use ::windows::Win32::Media::Audio::*;
use ::windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation;
use ::windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL, COINIT_MULTITHREADED, STGM_READ};
use ::windows::Win32::UI::Shell::PropertiesSystem::PROPERTYKEY;
use ::windows::Win32::System::Threading::*;
use ::windows::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot,Process32FirstW,Process32NextW,PROCESSENTRY32W,TH32CS_SNAPPROCESS};

const MAX_DEVICES: u32 = 16;
const MAX_ID_UNITS: usize = 1024;
const MAX_EVENTS: usize = 32;

pub(super) struct Wake(HANDLE);
// Kernel events support cross-thread SetEvent; there is one CloseHandle owner.
unsafe impl Send for Wake {}
unsafe impl Sync for Wake {}
impl Wake {
    pub(super) fn new() -> Result<Self, String> { unsafe { CreateEventW(None, false, false, None).map(Self).map_err(|e| e.to_string()) } }
    pub(super) fn signal(&self) { unsafe { let _ = SetEvent(self.0); } }
    pub(super) fn handle(&self) -> HANDLE { self.0 }
    fn wait(&self, ms: u32) { unsafe { let _ = WaitForSingleObject(self.0, ms); } }
}
impl Drop for Wake { fn drop(&mut self) { unsafe { let _ = CloseHandle(self.0); } } }

enum DuckEvent { Begin(String), End(String) }
struct Signals { shared: Arc<Shared>, dirty: AtomicBool, overflow: AtomicBool, events: SyncSender<DuckEvent> }
impl Signals {
    fn changed(&self) { self.dirty.store(true, Ordering::Release); self.shared.wake.signal(); }
    fn duck(&self, id: &PCWSTR, active: bool) {
        match unsafe { copy_wide(*id) } {
            Some(id) => {
                let event = if active { DuckEvent::Begin(id) } else { DuckEvent::End(id) };
                if self.events.try_send(event).is_err() { self.overflow.store(true, Ordering::Release); }
            }
            None => self.overflow.store(true, Ordering::Release),
        }
        self.changed();
    }
}

#[implement(IAudioVolumeDuckNotification)]
struct DuckCallback { signals: Arc<Signals> }
impl IAudioVolumeDuckNotification_Impl for DuckCallback_Impl {
    fn OnVolumeDuckNotification(&self, id: &PCWSTR, _: u32) -> ::windows::core::Result<()> { self.signals.duck(id, true); Ok(()) }
    fn OnVolumeUnduckNotification(&self, id: &PCWSTR) -> ::windows::core::Result<()> { self.signals.duck(id, false); Ok(()) }
}
#[implement(IAudioSessionNotification)]
struct CreatedCallback { signals: Arc<Signals> }
impl IAudioSessionNotification_Impl for CreatedCallback_Impl {
    fn OnSessionCreated(&self, _: Option<&IAudioSessionControl>) -> ::windows::core::Result<()> { self.signals.changed(); Ok(()) }
}
#[implement(IAudioSessionEvents)]
struct SessionCallback { signals: Arc<Signals> }
impl IAudioSessionEvents_Impl for SessionCallback_Impl {
    fn OnDisplayNameChanged(&self, _: &PCWSTR, _: *const GUID) -> ::windows::core::Result<()> { Ok(()) }
    fn OnIconPathChanged(&self, _: &PCWSTR, _: *const GUID) -> ::windows::core::Result<()> { Ok(()) }
    fn OnSimpleVolumeChanged(&self, _: f32, _: BOOL, _: *const GUID) -> ::windows::core::Result<()> { Ok(()) }
    fn OnChannelVolumeChanged(&self, _: u32, _: *const f32, _: u32, _: *const GUID) -> ::windows::core::Result<()> { Ok(()) }
    fn OnGroupingParamChanged(&self, _: *const GUID, _: *const GUID) -> ::windows::core::Result<()> { Ok(()) }
    fn OnStateChanged(&self, _: AudioSessionState) -> ::windows::core::Result<()> { self.signals.changed(); Ok(()) }
    fn OnSessionDisconnected(&self, _: AudioSessionDisconnectReason) -> ::windows::core::Result<()> { self.signals.changed(); Ok(()) }
}

// OS-returned strings are bounded before copying. Callback strings are borrowed;
// GetId and GetSessionInstanceIdentifier instead return CoTaskMem-owned strings.
unsafe fn copy_wide(value: PCWSTR) -> Option<String> {
    if value.is_null() { return None; }
    for n in 0..MAX_ID_UNITS {
        if *value.as_ptr().add(n) == 0 {
            return String::from_utf16(std::slice::from_raw_parts(value.as_ptr(), n)).ok();
        }
    }
    None
}
unsafe fn owned_wide(value: PWSTR) -> Option<String> {
    let result = copy_wide(PCWSTR(value.as_ptr()));
    CoTaskMemFree(Some(value.as_ptr().cast()));
    result
}

fn valid_output_id(id:&str)->bool {
    !id.is_empty()&&!id.contains('\0')&&id.encode_utf16().count()<MAX_ID_UNITS
}
fn render_endpoint_active(flow:EDataFlow,state:DEVICE_STATE)->bool {flow==eRender&&state==DEVICE_STATE_ACTIVE}
fn output_identity_matches(expected:&str,actual:Option<&str>,live:bool)->bool {
    valid_output_id(expected)&&actual==Some(expected)&&live
}
/// Metadata only. Never opens an IAudioClient or a microphone endpoint.
pub(super) fn render_device_live(device:&IMMDevice)->bool {
    let flow=device.cast::<IMMEndpoint>().ok().and_then(|endpoint|unsafe{endpoint.GetDataFlow()}.ok());
    let state=unsafe{device.GetState()}.ok();
    matches!((flow,state),(Some(flow),Some(state)) if render_endpoint_active(flow,state))
}
/// Must be called on the owner's initialized COM apartment. The exact ID is
/// pinned: changing Windows' default output never redirects this selection.
pub(super) fn open_render_device(id:&str)->Result<IMMDevice,String>{
    if !valid_output_id(id){return Err("Invalid selected output device identity".into());}
    let enumerator:IMMDeviceEnumerator=unsafe{CoCreateInstance(&MMDeviceEnumerator,None,CLSCTX_ALL)}.map_err(|error|error.to_string())?;
    let wide:Vec<_>=id.encode_utf16().chain(Some(0)).collect();
    let device=unsafe{enumerator.GetDevice(PCWSTR(wide.as_ptr()))}.map_err(|error|format!("Selected output is unavailable: {error}"))?;
    let actual=unsafe{device.GetId().ok().and_then(|value|owned_wide(value))};
    if !output_identity_matches(id,actual.as_deref(),render_device_live(&device)){return Err("The selected device is not an active render output".into());}
    Ok(device)
}
fn friendly_output_name(device:&IMMDevice)->String{
    // Device_FriendlyName, from the Windows property-key contract. Only the
    // generic property-store feature is needed, not Function Discovery.
    let key=PROPERTYKEY{fmtid:GUID::from_u128(0xa45c254e_df1c_4efd_8020_67d146a850e0),pid:14};
    let name=unsafe{device.OpenPropertyStore(STGM_READ)}.ok()
        .and_then(|store|unsafe{store.GetValue(&key)}.ok()).map(|value|value.to_string()).unwrap_or_default();
    let name:String=name.chars().filter(|ch|!ch.is_control()).take(160).collect();
    if name.trim().is_empty(){"Dispositivo di uscita".into()}else{name.trim().into()}
}
fn default_render_id(enumerator:&IMMDeviceEnumerator,role:ERole)->Option<String>{
    let device=unsafe{enumerator.GetDefaultAudioEndpoint(eRender,role)}.ok()?;
    unsafe{device.GetId().ok().and_then(|value|owned_wide(value))}
}
fn output_target(id:&str,name:&str,media:Option<&str>,communications:Option<&str>,peak:Option<u16>)->AudioTarget{
    let marker=match(media==Some(id),communications==Some(id)){
        (true,true)=>" · predefinita e comunicazioni",(true,false)=>" · predefinita",
        (false,true)=>" · comunicazioni",_=>"",
    };
    AudioTarget{key:0,label:format!("Uscita audio · {name}{marker}"),pid:0,process_started:0,
        session_id:format!("output:{id}"),broad_capture:true,teams_root:None,source_peak:peak,output:Some(id.into())}
}

pub(super) struct Process { handle: HANDLE, pub(super) started: u64, label: String, path:Option<String>, broad: bool, teams_hint:bool }
impl Process {
    pub(super) fn open(pid: u32) -> Option<Self> {
        let mut process=Self::open_raw(pid)?;
        // A WebView2 process may belong to Outlook, Widgets or another app.
        // Follow only live, creation-time-checked WebView2 parents to Teams.
        if is_webview(&process.label) {
            if let Some(parents)=process_parents() {
                process.teams_hint=has_teams_ancestor(pid,process.started,&parents,|ancestor|{
                    let parent=Self::open_raw(ancestor)?;
                    Some((parent.started,is_teams(&parent.label),is_webview(&parent.label)))
                });
            }
        }
        Some(process)
    }
    fn open_raw(pid:u32)->Option<Self> {
        if pid == 0 { return None; }
        let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE, false, pid).ok()? };
        let mut result = Self { handle, started: 0, label: format!("Process {pid}"), path:None, broad: true, teams_hint:false };
        let (mut created, mut exited, mut kernel, mut user) = (FILETIME::default(), FILETIME::default(), FILETIME::default(), FILETIME::default());
        unsafe { GetProcessTimes(handle, &mut created, &mut exited, &mut kernel, &mut user).ok()?; }
        result.started = u64::from(created.dwHighDateTime) << 32 | u64::from(created.dwLowDateTime);
        let mut name = [0u16; 1024]; let mut len = name.len() as u32;
        if unsafe { QueryFullProcessImageNameW(handle, PROCESS_NAME_FORMAT(0), PWSTR(name.as_mut_ptr()), &mut len) }.is_ok() {
            let path = String::from_utf16_lossy(&name[..len as usize]);
            result.path=Some(path.clone());
            result.label = path.rsplit(['\\', '/']).next().unwrap_or("Application").to_string();
            let lower = result.label.to_ascii_lowercase();
            result.teams_hint=is_teams(&lower);
            result.broad = ["chrome", "msedge", "firefox", "opera", "brave", "webview", "browser", "electron"]
                .iter().any(|part| lower.contains(part));
        }
        if result.alive() { Some(result) } else { None }
    }
    pub(super) fn alive(&self) -> bool { unsafe { WaitForSingleObject(self.handle, 0) == WAIT_TIMEOUT } }
}
impl Drop for Process { fn drop(&mut self) { unsafe { let _ = CloseHandle(self.handle); } } }

fn is_teams(label:&str)->bool {matches!(label.to_ascii_lowercase().as_str(),"ms-teams.exe"|"teams.exe"|"msteams.exe")}
fn is_webview(label:&str)->bool {label.eq_ignore_ascii_case("msedgewebview2.exe")}
fn process_parents()->Option<HashMap<u32,u32>> {
    let snapshot=unsafe{CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS,0).ok()?};
    struct Snapshot(HANDLE);
    impl Drop for Snapshot {fn drop(&mut self){unsafe{let _=CloseHandle(self.0);}}}
    let snapshot=Snapshot(snapshot);
    let mut row=PROCESSENTRY32W{dwSize:std::mem::size_of::<PROCESSENTRY32W>() as u32,..Default::default()};
    unsafe{Process32FirstW(snapshot.0,&mut row).ok()?;}
    let mut result=HashMap::new();
    for _ in 0..4096 {
        result.insert(row.th32ProcessID,row.th32ParentProcessID);
        if unsafe{Process32NextW(snapshot.0,&mut row)}.is_err(){break;}
    }
    Some(result)
}
fn has_teams_ancestor(mut pid:u32,mut started:u64,parents:&HashMap<u32,u32>,mut identity:impl FnMut(u32)->Option<(u64,bool,bool)>)->bool {
    let mut seen=HashSet::from([pid]);
    for _ in 0..8 {
        let Some(&parent)=parents.get(&pid) else{return false;};
        if parent==0 || !seen.insert(parent){return false;}
        let Some((parent_started,teams,webview))=identity(parent) else{return false;};
        if parent_started>started{return false;}
        if teams{return true;}
        if !webview{return false;}
        pid=parent;started=parent_started;
    }
    false
}

/// Parent IDs are only hints until every traversed live process has an older
/// creation time and an allowed image. Return only the prefix through the last
/// Teams ancestor, never the unrelated launcher above the application.
fn teams_chain(mut pid:u32,mut started:u64,owner_path:&str,parents:&HashMap<u32,u32>,
    mut identity:impl FnMut(u32)->Option<(u64,String)>)->Option<Vec<(u32,u64)>> {
    let owner_label=owner_path.rsplit(['\\','/']).next()?;
    if !is_teams(owner_label)&&!is_webview(owner_label){return None;}
    let mut teams_path=is_teams(owner_label).then(||owner_path.to_string());
    let mut seen=HashSet::from([pid]);let mut chain=Vec::new();let mut root_len=None;
    for _ in 0..8 {
        let Some(&parent)=parents.get(&pid) else{break;};
        if parent==0 {break;}
        if !seen.insert(parent){return None;}
        // A terminated/reused launcher above an already verified Teams root
        // is not part of the scope. Without any verified Teams ancestor,
        // root_len remains None and this chain is rejected.
        let Some((parent_started,path))=identity(parent) else{break;};
        if parent_started>started{break;}
        let label=path.rsplit(['\\','/']).next()?;
        if is_teams(label) {
            if teams_path.as_ref().is_some_and(|expected|!expected.eq_ignore_ascii_case(&path)){return None;}
            teams_path=Some(path);
            chain.push((parent,parent_started));root_len=Some(chain.len());
        }else if is_webview(label){chain.push((parent,parent_started));}
        else {break;}
        pid=parent;started=parent_started;
    }
    // Reaching eight allowed ancestors without a known boundary is ambiguous.
    if chain.len()==8{return None;}
    chain.truncate(root_len?);Some(chain)
}
struct TeamsLineage { held:Vec<(u32,Process)> }
impl TeamsLineage {
    fn open(pid:u32,owner:&Process)->Option<Self>{
        if !is_teams(&owner.label)&&!is_webview(&owner.label){return None;}
        let parents=process_parents()?;let mut held=Vec::new();
        let chain=teams_chain(pid,owner.started,owner.path.as_deref()?,&parents,|parent|{
            let process=Process::open_raw(parent)?;
            let value=(process.started,process.path.clone()?);
            held.push((parent,process));Some(value)
        })?;
        // The extra launcher handle, if inspected, is not part of this scope.
        held.truncate(chain.len());
        Some(Self{held})
    }
    fn live_root(&self)->Option<(u32,u64)>{
        live_lineage_root(self.held.iter().map(|(pid,process)|(*pid,process.started,process.alive())))
    }
}
fn live_lineage_root(chain:impl IntoIterator<Item=(u32,u64,bool)>)->Option<(u32,u64)>{
    let mut root=None;
    for (pid,started,alive) in chain {
        if pid==0||!alive{return None;}
        root=Some((pid,started));
    }
    root
}
fn meter_peak(value:f32)->Option<u16>{
    value.is_finite().then(||(value.clamp(0.0,1.0)*32768.0).round() as u16)
}

fn single_owner(session:&IAudioSessionControl2)->Option<u32> {
    let mut pid=0;
    // The generated Result<u32> erases the successful NO_SINGLE_PROCESS
    // HRESULT. A spanning/ambiguous session must not select a single owner.
    let status=unsafe{(Interface::vtable(session).GetProcessId)(Interface::as_raw(session),&mut pid)};
    (status==HRESULT(0) && pid!=0).then_some(pid)
}
fn owner_matches(cached:u32,held_alive:bool,current:Option<u32>)->bool {held_alive && cached!=0 && current==Some(cached)}

struct Session { control: IAudioSessionControl, extended:IAudioSessionControl2, callback: IAudioSessionEvents, process: Option<Process>, pid: u32, lineage:Option<TeamsLineage>, meter:Option<IAudioMeterInformation> }
impl Session {
    fn new(control: IAudioSessionControl, signals: Arc<Signals>) -> Option<Self> {
        let ext = control.cast::<IAudioSessionControl2>().ok()?;
        if unsafe { ext.IsSystemSoundsSession() } != HRESULT(1) { return None; } // S_FALSE means not system sounds.
        let pid=single_owner(&ext)?;
        let process = Process::open(pid);
        let lineage=process.as_ref().and_then(|owner|TeamsLineage::open(pid,owner));
        let meter=control.cast::<IAudioMeterInformation>().ok();
        let callback: IAudioSessionEvents = SessionCallback { signals }.into();
        unsafe { control.RegisterAudioSessionNotification(&callback).ok()?; }
        Some(Self { control, extended:ext, callback, process, pid, lineage, meter })
    }
    fn matches_owner(&self,current:Option<u32>)->bool {owner_matches(self.pid,self.process.as_ref().is_some_and(|process|process.alive()),current)}
    fn target(&self, id: &str) -> Option<AudioTarget> {
        let process = self.process.as_ref()?;
        // GetProcessId updates session stream-switch state. Never keep using
        // a cached render owner after Windows reports a replacement/ambiguity.
        if !self.matches_owner(single_owner(&self.extended)) || unsafe { self.control.GetState() }.ok()? != AudioSessionStateActive { return None; }
        let label=if process.teams_hint {format!("Microsoft Teams · processo {} ({})",self.pid,process.label)}else{process.label.clone()};
        Some(AudioTarget { key: 0, label, pid: self.pid,
            process_started: process.started, session_id: id.to_string(), broad_capture: process.broad, teams_root:None,
            source_peak:None,output:None })
    }
    fn source_peak(&self)->Option<u16>{
        self.meter.as_ref().and_then(|meter|unsafe{meter.GetPeakValue()}.ok()).and_then(meter_peak)
    }
    fn tree_target(&self,id:&str)->Option<AudioTarget>{
        let mut target=self.target(id)?;
        let root=self.lineage.as_ref()?.live_root()?;
        target.teams_root=Some(root);target.broad_capture=true;
        target.label=format!("Microsoft Teams · intera app (PID {})",root.0);
        Some(target)
    }
}
impl Drop for Session { fn drop(&mut self) { unsafe { let _ = self.control.UnregisterAudioSessionNotification(&self.callback); } } }

struct Device {
    endpoint:IMMDevice, meter:Option<IAudioMeterInformation>,
    manager:Option<IAudioSessionManager2>, duck:Option<IAudioVolumeDuckNotification>,
    created:Option<IAudioSessionNotification>, sessions:HashMap<String,Session>,
}
impl Device {
    fn new(device:&IMMDevice,signals:&Arc<Signals>)->Self{
        let meter=unsafe{device.Activate::<IAudioMeterInformation>(CLSCTX_ALL,None)}.ok();
        let mut result=Self{endpoint:device.clone(),meter,manager:None,duck:None,created:None,sessions:HashMap::new()};
        result.connect_sessions(signals);result
    }
    fn connect_sessions(&mut self,signals:&Arc<Signals>){
        if self.manager.is_some(){return;}
        let Ok(manager)=(unsafe{self.endpoint.Activate::<IAudioSessionManager2>(CLSCTX_ALL,None)}) else{return;};
        let callback:IAudioSessionNotification=CreatedCallback{signals:Arc::clone(signals)}.into();
        if unsafe{manager.RegisterSessionNotification(&callback)}.is_err(){return;}
        self.created=Some(callback);
        let callback:IAudioVolumeDuckNotification=DuckCallback{signals:Arc::clone(signals)}.into();
        if unsafe{manager.RegisterDuckNotification(PCWSTR::null(),&callback)}.is_ok(){self.duck=Some(callback);}
        self.manager=Some(manager);
    }
    fn reset_sessions(&mut self){
        self.sessions.clear();
        if let Some(manager)=self.manager.take(){unsafe{
            if let Some(created)=self.created.take(){let _=manager.UnregisterSessionNotification(&created);}
            if let Some(duck)=self.duck.take(){let _=manager.UnregisterDuckNotification(&duck);}
        }}
    }
    fn output_target(&self,id:&str,media:Option<&str>,communications:Option<&str>)->Option<AudioTarget>{
        if !valid_output_id(id)||!render_device_live(&self.endpoint){return None;}
        let peak=self.meter.as_ref().and_then(|meter|unsafe{meter.GetPeakValue()}.ok()).and_then(meter_peak);
        Some(output_target(id,&friendly_output_name(&self.endpoint),media,communications,peak))
    }
    fn refresh(&mut self, signals: &Arc<Signals>, remaining: &mut usize, registered: &mut usize, teams:&mut HashSet<String>) -> ::windows::core::Result<Vec<AudioTarget>> {
        // A transient metadata/registration failure must not permanently hide
        // app sources. Retry only on the existing bounded refresh cadence.
        self.connect_sessions(signals);
        let Some(manager)=&self.manager else{return Ok(Vec::new())};
        let list = unsafe { manager.GetSessionEnumerator()? };
        // GetCount after registration is required to enable new-session events.
        let count = unsafe { list.GetCount()? }.clamp(0, MAX_TARGETS as i32);
        let mut alive = HashSet::new(); let mut result = Vec::new();let mut extras=Vec::new();
        for i in 0..count {
            if *remaining == 0 { break; }
            let control = match unsafe { list.GetSession(i) } { Ok(c) => c, Err(_) => continue };
            let ext = match control.cast::<IAudioSessionControl2>() { Ok(c) => c, Err(_) => continue };
            let id = match unsafe { ext.GetSessionInstanceIdentifier().ok().and_then(|s| owned_wide(s)) } { Some(s) => s, None => continue };
            let owner=single_owner(&ext);
            if self.sessions.get(&id).is_some_and(|session|!session.matches_owner(owner)) {
                // Retire before replacement registration to preserve the real
                // callback budget. A new owner is a new target identity/key;
                // an existing capture is stopped by selected_live, not rebound.
                self.sessions.remove(&id);*registered-=1;
            }
            if !self.sessions.contains_key(&id) && *registered < MAX_TARGETS {
                if let Some(session) = Session::new(control, Arc::clone(signals)) {
                    self.sessions.insert(id.clone(), session); *registered += 1;
                }
            }
            if let Some(session) = self.sessions.get(&id) {
                *remaining -= 1; alive.insert(id.clone());
                if let Some(mut target) = session.target(&id) {
                    // Read one metadata level per refresh, never from the
                    // 20 ms selected_live identity path or an audio callback.
                    let peak=session.source_peak();target.source_peak=peak;
                    if session.process.as_ref().is_some_and(|process|process.teams_hint){teams.insert(id.clone());}
                    result.push(target);
                    if let Some(mut tree)=session.tree_target(&id){tree.source_peak=peak;extras.push(tree);}
                }
            }
        }
        let before = self.sessions.len();
        self.sessions.retain(|id, _| alive.contains(id));
        *registered -= before - self.sessions.len();
        // Extra scopes consume no registrations and never displace an exact
        // target in this device. State::catalog applies the final target budget.
        result.extend(extras);Ok(result)
    }
}
impl Drop for Device {fn drop(&mut self){self.reset_sessions();}}
struct Com;
impl Drop for Com { fn drop(&mut self) { unsafe { CoUninitialize(); } } }

#[derive(Default)]
struct CatalogRefresh { deferred: bool }
impl CatalogRefresh {
    /// Full enumeration may perform slow COM/process queries. Never schedule
    /// it on the capture owner's critical path, including pending activation
    /// and teardown. Keep notification state until a safe refresh after Stop.
    fn due(&mut self,busy:bool,dirty:&AtomicBool,elapsed:Duration)->bool {
        if busy { self.deferred=true; return false; }
        if !self.deferred && !dirty.load(Ordering::Acquire) && elapsed<Duration::from_secs(2) { return false; }
        self.deferred=false;
        let _=dirty.swap(false,Ordering::AcqRel);
        true
    }
}

pub(super) fn run(shared: Arc<Shared>, ready: SyncSender<Result<(), String>>) {
    let result = (|| {
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).ok().map_err(|e| e.to_string())?; }
        let _com = Com;
        let enumerator: IMMDeviceEnumerator = unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }.map_err(|e| e.to_string())?;
        let (tx, rx) = mpsc::sync_channel(MAX_EVENTS);
        let signals = Arc::new(Signals { shared: Arc::clone(&shared), dirty: AtomicBool::new(true), overflow: AtomicBool::new(false), events: tx });
        let mut devices: HashMap<String, Device> = HashMap::new(); let mut communication_ids = HashMap::new();
        let mut capture: Option<capture::Capture> = None;
        let _ = ready.try_send(Ok(()));
        let mut last = Instant::now() - Duration::from_secs(5);
        let mut catalog_refresh=CatalogRefresh::default();
        while !shared.stop.load(Ordering::Acquire) {
            // Bound work as well as storage: callbacks may keep refilling this
            // queue, so a continuously busy producer must not starve stop/refresh.
            for _ in 0..MAX_EVENTS {
                let Ok(event) = rx.try_recv() else { break; };
                match event {
                    DuckEvent::Begin(id) if communication_ids.len() < MAX_TARGETS => { communication_ids.insert(id, Instant::now()); }
                    DuckEvent::End(id) => {
                        communication_ids.remove(&id);
                        if capture.as_ref().is_some_and(|c| c.target.session_id == id) {
                            shared.request_stop(Some("The selected communications session ended".into()));
                        }
                    }
                    _ => {}
                }
            }
            if signals.overflow.swap(false, Ordering::AcqRel) {
                communication_ids.clear();
                shared.request_stop(Some("Audio metadata events overflowed; capture stopped".into()));
            }
            // Drain/check the exact selected source before any catalog work.
            // SourceGuard/selected_live still validate it while enumeration is
            // deferred. PCM health stays live; catalog source meters are not
            // sampled during capture and must not be presented as live levels.
            service_capture(&shared, &devices, &mut capture);
            let busy=capture.is_some() || shared.wanted_generation.load(Ordering::Acquire)!=0
                || shared.state().snapshot.capture.is_some();
            if catalog_refresh.due(busy,&signals.dirty,last.elapsed()) {
                last = Instant::now();
                match refresh(&enumerator, &mut devices, &signals) {
                    Ok((mut targets,teams)) => {
                        retain_communications(&mut communication_ids, &targets, Instant::now());
                        // Windows does not replay the duck event when the
                        // monitor starts during a call. Active exact Teams
                        // render owners are a possible-call hint only; capture
                        // still requires explicit consent for this session.
                        let ids=proposal_ids(&mut targets,&communication_ids,&teams);
                        let mut state=shared.state();state.catalog(targets, &ids)?;
                        state.snapshot.teams_render_sessions=teams.len();
                    }
                    Err(error) => {
                        devices.clear(); communication_ids.clear();
                        let mut state = shared.state(); state.catalog(Vec::new(), &HashSet::new())?;
                        state.snapshot.teams_render_sessions=0;
                        state.snapshot.last_error = Some(format!("Audio metadata unavailable: {error}"));
                    }
                }
            }
            let busy = capture.is_some() || shared.state().snapshot.capture.is_some();
            shared.wake.wait(if busy { 20 } else { 1000 });
        }
        shared.request_stop(None);
        if let Some(current) = capture.take() {
            let generation = current.generation; drop(current); shared.state().finish_capture(generation);
        }
        // Unregister and release on this MTA, never within an audio callback.
        devices.clear();
        Ok::<(), String>(())
    })();
    if let Err(error) = result { let _ = ready.try_send(Err(error.clone())); shared.state().snapshot.last_error = Some(error); }
    shared.wanted_generation.store(0, Ordering::Release);
    let mut state = shared.state(); state.snapshot.candidates.clear(); state.snapshot.suggested = None; state.snapshot.capture = None;
    state.snapshot.input_health=InputHealth::default();
    state.snapshot.teams_render_sessions=0;
    state.pending = None; state.pcm.clear(); state.partial.clear();
}

fn selected_live(devices: &HashMap<String, Device>, target: &AudioTarget) -> bool {
    if let Some(id)=&target.output {
        return valid_output_id(id)&&target.pid==0&&target.process_started==0&&target.teams_root.is_none()
            &&devices.get(id).is_some_and(|device|render_device_live(&device.endpoint));
    }
    devices.values().any(|device| device.sessions.get(&target.session_id)
        .and_then(|session|if target.teams_root.is_some(){session.tree_target(&target.session_id)}else{session.target(&target.session_id)})
        .is_some_and(|current| same_identity(&current, target)))
}

fn service_capture(shared: &Arc<Shared>, devices: &HashMap<String, Device>, active: &mut Option<capture::Capture>) {
    let wanted = shared.wanted_generation.load(Ordering::Acquire);
    if active.as_ref().is_some_and(|capture| capture.generation != wanted) {
        if let Some(capture) = active.take() {
            let generation = capture.generation; drop(capture); shared.state().finish_capture(generation);
        }
    }
    if wanted == 0 {
        let generation = shared.state().snapshot.capture.as_ref().map(|s| s.generation);
        if let Some(generation) = generation { shared.state().finish_capture(generation); }
        return;
    }
    if active.is_none() {
        let pending = shared.state().pending.take();
        if let Some(target) = pending {
            let result = if selected_live(devices, &target) {
                capture::Capture::begin(shared, target, wanted)
            } else { Err("The selected audio session ended or changed before capture".into()) };
            match result {
                Ok(capture) => *active = Some(capture),
                Err(error) => { shared.request_stop(Some(error)); shared.state().finish_capture(wanted); return; }
            }
        }
    }
    if let Some(capture) = active.as_mut() {
        let result = if selected_live(devices, &capture.target) { capture.poll(shared) }
            else { Err("The selected audio session ended or changed; capture stopped".into()) };
        if let Err(error) = result { shared.request_stop(Some(error)); }
    }
    if shared.wanted_generation.load(Ordering::Acquire) != wanted {
        if let Some(capture) = active.take() {
            let generation = capture.generation; drop(capture); shared.state().finish_capture(generation);
        }
    }
}

fn refresh(enumerator: &IMMDeviceEnumerator, devices: &mut HashMap<String, Device>, signals: &Arc<Signals>) -> Result<(Vec<AudioTarget>,HashSet<String>), String> {
    // eRender endpoint metadata only: no capture endpoint or audio client opened.
    let list = unsafe { enumerator.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE) }.map_err(|e| e.to_string())?;
    let count = unsafe { list.GetCount() }.map_err(|e| e.to_string())?.min(MAX_DEVICES);
    let mut live = HashSet::new(); let mut endpoints = Vec::new();
    for i in 0..count {
        let endpoint = unsafe { list.Item(i) }.map_err(|e| e.to_string())?;
        let id = unsafe { endpoint.GetId().ok().and_then(|s| owned_wide(s)) }.ok_or("Invalid audio device identity")?;
        live.insert(id.clone()); endpoints.push((id, endpoint));
    }
    // Retire removed endpoints before registering replacements: the registration
    // budget is a real bound, not only a bound on the published snapshot.
    devices.retain(|id, _| live.contains(id));
    let mut targets = Vec::new(); let mut teams=HashSet::new();let mut remaining = MAX_TARGETS;
    let media=default_render_id(enumerator,eMultimedia);let communications=default_render_id(enumerator,eCommunications);
    let mut registered = devices.values().map(|d| d.sessions.len()).sum();
    for (id, endpoint) in endpoints {
        if signals.shared.stop.load(Ordering::Acquire) { break; }
        if !devices.contains_key(&id){devices.insert(id.clone(),Device::new(&endpoint,signals));}
        if let Some(device)=devices.get_mut(&id){
            if let Some(target)=device.output_target(&id,media.as_deref(),communications.as_deref()){targets.push(target);}
            match device.refresh(signals,&mut remaining,&mut registered,&mut teams){
                Ok(native)=>targets.extend(native),
                Err(_)=>{registered=registered.saturating_sub(device.sessions.len());device.reset_sessions();}
            }
        }
    }
    if count != 0 && devices.is_empty() && !signals.shared.stop.load(Ordering::Acquire) {
        return Err("Core Audio output metadata is unavailable".into());
    }
    Ok((targets,teams))
}

fn retain_communications(ids: &mut HashMap<String, Instant>, targets: &[AudioTarget], now: Instant) {
    // Duck notification can precede the stream becoming Active. Retain a bounded
    // grace period for exact-ID correlation, never infer a call from another PID.
    ids.retain(|id, seen| {
        if targets.iter().any(|t| t.session_id == *id) { *seen = now; true }
        else { now.saturating_duration_since(*seen) < Duration::from_secs(10) }
    });
}

fn proposal_ids(targets:&mut [AudioTarget],communications:&HashMap<String,Instant>,teams:&HashSet<String>)->HashSet<String> {
    // A correlated communication event is stronger than the Teams fallback.
    targets.sort_by_key(|target|(target.output.is_some(),target.teams_root.is_some(),!communications.contains_key(&target.session_id),!teams.contains(&target.session_id)));
    let mut ids:HashSet<_>=communications.keys().cloned().collect();
    ids.extend(teams.iter().cloned());
    ids
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catalog_retains_notifications_during_capture_and_refreshes_once_after_stop() {
        let mut schedule=CatalogRefresh::default();
        let dirty=AtomicBool::new(true);
        assert!(schedule.due(false,&dirty,Duration::from_secs(5)));
        assert!(!dirty.load(Ordering::Acquire));
        // The owner supplies busy for pending activation, live capture and
        // stopping work; no phase may consume a catalog notification.
        assert!(!schedule.due(true,&dirty,Duration::from_millis(1)));
        dirty.store(true,Ordering::Release);
        assert!(!schedule.due(true,&dirty,Duration::from_millis(3)));
        assert!(dirty.load(Ordering::Acquire));
        assert!(!schedule.due(true,&dirty,Duration::from_millis(4)));
        assert!(dirty.load(Ordering::Acquire));
        // A short capture ending before the regular two-second interval still
        // refreshes immediately; then idle loops do not spin or clear events.
        assert!(schedule.due(false,&dirty,Duration::from_millis(100)));
        assert!(!dirty.load(Ordering::Acquire));
        assert!(!schedule.due(false,&dirty,Duration::from_millis(1)));
        dirty.store(true,Ordering::Release);
        assert!(schedule.due(false,&dirty,Duration::from_millis(2)));
        assert!(!schedule.due(false,&dirty,Duration::from_millis(1)));
        assert!(schedule.due(false,&dirty,Duration::from_secs(2)));
        assert!(!schedule.due(true,&dirty,Duration::from_secs(3)),"A periodic refresh also waits while capture owns the thread");
        assert!(schedule.due(false,&dirty,Duration::from_millis(3_100)));
        assert!(!schedule.due(false,&dirty,Duration::from_millis(1)));
    }
    #[test]
    fn early_duck_is_not_lost_but_unknown_ids_expire() {
        let start = Instant::now(); let mut ids = HashMap::from([("instance".into(), start)]);
        retain_communications(&mut ids, &[], start + Duration::from_secs(1)); assert_eq!(ids.len(), 1);
        let target = AudioTarget { key: 1, label: "Fake".into(), pid: 1, process_started: 1, session_id: "instance".into(), broad_capture: false,teams_root:None,source_peak:None,output:None };
        retain_communications(&mut ids, &[target], start + Duration::from_secs(9)); assert_eq!(ids.len(), 1);
        retain_communications(&mut ids, &[], start + Duration::from_secs(20)); assert!(ids.is_empty());
    }
    #[test]
    fn teams_webview_requires_a_live_time_checked_chain_not_any_webview() {
        assert!(is_teams("MS-TEAMS.EXE"));assert!(!is_teams("ms-teamsupdate.exe"));
        assert!(!is_teams("teams-helper.exe"));assert!(!is_teams("msedgewebview2.exe"));
        assert!(!is_teams("Microsoft Teams · lookalike.exe"));
        let parents=HashMap::from([(4,3),(3,2),(2,1)]);
        let identities=HashMap::from([(3,(30,false,true)),(2,(20,true,false)),(1,(10,true,false))]);
        assert!(has_teams_ancestor(4,40,&parents,|pid|identities.get(&pid).copied()));
        assert!(!has_teams_ancestor(4,20,&parents,|pid|identities.get(&pid).copied()),"A reused/newer parent PID is not the creator");
        assert!(!has_teams_ancestor(4,40,&parents,|pid|if pid==3{None}else{identities.get(&pid).copied()}));
        assert!(!has_teams_ancestor(4,40,&parents,|pid|Some((pid as u64,false,false))),"Another WebView2 host is not Teams");
        let cycle=HashMap::from([(4,3),(3,4)]);
        assert!(!has_teams_ancestor(4,40,&cycle,|_|Some((10,false,true))));
        let deep:HashMap<_,_>=(1..=10).map(|pid|(pid,pid+1)).collect();
        assert!(!has_teams_ancestor(1,100,&deep,|pid|Some((100,pid==10,true))),"Ancestry traversal is bounded");
    }
    #[test]
    fn active_teams_can_offer_consent_without_a_new_duck_event_but_cannot_capture() {
        let mut teams=AudioTarget { key:0,label:"Microsoft Teams · msedgewebview2.exe".into(),pid:5,process_started:50,session_id:"teams-active".into(),broad_capture:true,teams_root:None,source_peak:None,output:None };
        let unrelated=AudioTarget {label:"msedgewebview2.exe".into(),session_id:"outlook".into(),..teams.clone()};
        let communications=HashMap::new();let mut targets=vec![unrelated,teams.clone()];
        assert!(proposal_ids(&mut targets,&communications,&HashSet::new()).is_empty(),"Display labels never grant a Teams hint");
        let ids=proposal_ids(&mut targets,&communications,&HashSet::from(["teams-active".into()]));assert_eq!(ids,HashSet::from(["teams-active".into()]));
        let mut state=State::default();state.catalog(targets,&ids).unwrap();
        assert!(state.snapshot.suggested.is_some());assert!(state.snapshot.capture.is_none());assert!(state.pending.is_none());
        let key=state.snapshot.suggested.unwrap();state.decline(key);
        teams.key=key;state.catalog(vec![teams.clone()],&ids).unwrap();assert!(state.snapshot.suggested.is_none());
        state.catalog(vec![],&HashSet::new()).unwrap();state.catalog(vec![teams],&ids).unwrap();assert!(state.snapshot.suggested.is_some());
    }
    #[test]
    fn exact_communications_event_precedes_teams_audio_hint() {
        let mut targets=vec![AudioTarget{key:0,label:"Microsoft Teams · ms-teams.exe".into(),pid:5,process_started:50,session_id:"teams".into(),broad_capture:false,teams_root:None,source_peak:None,output:None},
            AudioTarget{key:0,label:"Discord.exe".into(),pid:6,process_started:60,session_id:"communication".into(),broad_capture:false,teams_root:None,source_peak:None,output:None}];
        let ids=proposal_ids(&mut targets,&HashMap::from([("communication".into(),Instant::now())]),&HashSet::from(["teams".into()]));
        let mut state=State::default();state.catalog(targets,&ids).unwrap();
        assert_eq!(state.snapshot.candidates[0].session_id,"communication");
        assert_eq!(state.snapshot.suggested,Some(state.snapshot.candidates[0].key));
    }
    #[test]
    fn stream_owner_change_retires_old_identity_and_requires_new_consent() {
        let old=AudioTarget{key:0,label:"Teams audio".into(),pid:5,process_started:50,session_id:"same-instance".into(),broad_capture:true,teams_root:None,source_peak:None,output:None};
        let ids=HashSet::from([old.session_id.clone()]);let mut state=State::default();
        state.catalog(vec![old.clone()],&ids).unwrap();let old_key=state.snapshot.candidates[0].key;
        let generation=state.begin_capture(old_key).unwrap();assert!(state.listening(generation));
        state.accept_pcm(generation,&vec![17;CHUNK_SAMPLES]).unwrap();
        assert!(owner_matches(5,true,Some(5)));assert!(!owner_matches(5,true,Some(9)));
        assert!(!owner_matches(5,false,Some(5)));assert!(!owner_matches(5,true,None));
        let replacement=AudioTarget{pid:9,process_started:90,..old};
        state.catalog(vec![replacement],&ids).unwrap();let new_key=state.snapshot.candidates[0].key;
        assert_ne!(old_key,new_key,"An unchanged session-instance string does not preserve consent for a different PID");
        assert_eq!(state.snapshot.capture.as_ref().unwrap().key,old_key,"Cataloguing does not rebind the capture");
        assert!(state.begin_capture(new_key).is_err());
        // selected_live rejects the old target on this mismatch; service_capture
        // then revokes/drains it before offering the new target for confirmation.
        state.request_stop(Some("Selected audio owner changed".into()));state.finish_capture(generation);
        assert!(state.snapshot.capture.is_none());assert!(state.pcm.is_empty());assert!(state.pending.is_none());
        let next=state.begin_capture(new_key).unwrap();assert_ne!(next,generation);
        assert_eq!(state.snapshot.capture.as_ref().unwrap().key,new_key);
    }
    #[test]
    fn teams_tree_uses_only_verified_same_image_ancestors_and_not_the_launcher(){
        let path="C:/Program Files/Teams/ms-teams.exe";
        let parents=HashMap::from([(40,30),(30,20),(20,10),(10,5)]);
        let entries=HashMap::from([(30,(300,"C:/WebView/msedgewebview2.exe".into())),
            (20,(200,path.into())),(10,(100,path.to_ascii_uppercase())),(5,(50,"C:/Windows/explorer.exe".into()))]);
        let chain=teams_chain(40,400,path,&parents,|pid|entries.get(&pid).cloned()).unwrap();
        assert_eq!(chain,vec![(30,300),(20,200),(10,100)]);
        assert_eq!(teams_chain(40,400,"C:/WebView/msedgewebview2.exe",&parents,|pid|entries.get(&pid).cloned()).unwrap(),chain);
        let mut other=entries.clone();other.insert(10,(100,"D:/Other/Teams/ms-teams.exe".into()));
        assert!(teams_chain(40,400,path,&parents,|pid|other.get(&pid).cloned()).is_none());
        other=entries.clone();other.insert(30,(300,"C:/Other/not-teams.exe".into()));
        assert!(teams_chain(40,400,path,&parents,|pid|other.get(&pid).cloned()).is_none());
        assert!(teams_chain(40,400,"C:/Other/outlook.exe",&parents,|pid|entries.get(&pid).cloned()).is_none());
        let root_only=HashMap::from([(10,5)]);
        assert!(teams_chain(10,100,path,&root_only,|pid|entries.get(&pid).cloned()).is_none(),"Do not offer an identical second scope for the exact root owner");
    }
    #[test]
    fn teams_tree_handles_missing_or_reused_parents_without_extending_the_scope(){
        let path="C:/Teams/ms-teams.exe";
        let parents=HashMap::from([(40,30),(30,20),(20,10)]);
        let entries=HashMap::from([(30,(300,"C:/WebView/msedgewebview2.exe".into())),(20,(200,path.into()))]);
        assert!(teams_chain(40,400,path,&parents,|pid|if pid==30{None}else{entries.get(&pid).cloned()}).is_none());
        assert!(teams_chain(40,250,path,&parents,|pid|entries.get(&pid).cloned()).is_none(),"A reused PID inside the needed lineage cannot establish ancestry");
        assert_eq!(teams_chain(40,400,path,&parents,|pid|entries.get(&pid).cloned()).unwrap(),vec![(30,300),(20,200)],"An inaccessible launcher above the verified Teams scope is excluded");
        let mut reused=entries.clone();reused.insert(10,(900,path.into()));
        assert_eq!(teams_chain(40,400,path,&parents,|pid|reused.get(&pid).cloned()).unwrap(),vec![(30,300),(20,200)],"A reused launcher above the scope is not followed");
        let cycle=HashMap::from([(40,30),(30,40)]);
        assert!(teams_chain(40,400,path,&cycle,|_|Some((100,path.into()))).is_none());
        let deep:HashMap<_,_>=(1..=10).map(|id|(id,id+1)).collect();
        assert!(teams_chain(1,100,path,&deep,|_|Some((10,path.into()))).is_none());
    }
    #[test]
    fn teams_lineage_requires_every_held_process_to_remain_alive(){
        assert_eq!(live_lineage_root([(30,300,true),(20,200,true)]),Some((20,200)));
        assert_eq!(live_lineage_root([(30,300,false),(20,200,true)]),None);
        assert_eq!(live_lineage_root([(30,300,true),(20,200,false)]),None);
        assert_eq!(live_lineage_root([(0,200,true)]),None);
        assert_eq!(live_lineage_root([]),None);
    }
    #[test]
    fn session_meter_is_bounded_and_invalid_measurements_stay_unavailable(){
        assert_eq!(meter_peak(0.0),Some(0));assert_eq!(meter_peak(0.5),Some(16384));
        assert_eq!(meter_peak(1.0),Some(32768));assert_eq!(meter_peak(5.0),Some(32768));
        assert_eq!(meter_peak(-1.0),Some(0));
        for value in [f32::NAN,f32::INFINITY,f32::NEG_INFINITY]{assert_eq!(meter_peak(value),None);}
    }
    #[test]
    fn whole_teams_tree_is_a_separate_manual_choice_even_after_exact_is_ignored(){
        let exact=AudioTarget{key:0,label:"Teams processo".into(),pid:40,process_started:400,
            session_id:"teams".into(),broad_capture:false,teams_root:None,source_peak:Some(100),output:None};
        let tree=AudioTarget{label:"Teams intera app".into(),teams_root:Some((20,200)),broad_capture:true,..exact.clone()};
        let mut targets=vec![tree.clone(),exact.clone()];
        let ids=proposal_ids(&mut targets,&HashMap::new(),&HashSet::from(["teams".into()]));
        assert!(targets[0].teams_root.is_none());
        let mut state=State::default();state.catalog(targets,&ids).unwrap();
        assert_eq!(state.snapshot.candidates.len(),2);
        let exact_key=state.snapshot.candidates[0].key;let tree_key=state.snapshot.candidates[1].key;
        assert_ne!(exact_key,tree_key);assert_eq!(state.snapshot.suggested,Some(exact_key));
        state.decline(exact_key);state.catalog(vec![tree,exact],&ids).unwrap();
        assert!(state.snapshot.suggested.is_none(),"Ignoring the exact suggestion must not automatically propose the broader tree");
    }

    #[test]
    fn output_identity_rejects_missing_changed_or_inactive_devices_without_default_fallback(){
        let id="{0.0.0.00000000}.{selected-headphones}";
        assert!(output_identity_matches(id,Some(id),true));
        assert!(!output_identity_matches(id,Some("different-current-default"),true));
        assert!(!output_identity_matches(id,None,true));
        assert!(!output_identity_matches(id,Some(id),false));
        assert!(!valid_output_id(""));assert!(!valid_output_id("speaker\0microphone"));
        assert!(!valid_output_id(&"x".repeat(MAX_ID_UNITS)));
        assert!(!valid_output_id(&"😀".repeat(MAX_ID_UNITS/2)),"Bound UTF-16 units, not UTF-8 bytes or scalar count");
    }
    #[test]
    fn only_active_render_endpoints_can_become_output_sources(){
        assert!(render_endpoint_active(eRender,DEVICE_STATE_ACTIVE));
        assert!(!render_endpoint_active(eCapture,DEVICE_STATE_ACTIVE));
        for state in [DEVICE_STATE_DISABLED,DEVICE_STATE_NOTPRESENT,DEVICE_STATE_UNPLUGGED]{assert!(!render_endpoint_active(eRender,state));}
    }
    #[test]
    fn default_marker_changes_do_not_redirect_the_explicit_output_identity(){
        let chosen="headphones-A";
        let first=output_target(chosen,"Cuffie",Some(chosen),Some(chosen),Some(200));
        let later=output_target(chosen,"Cuffie rinominate",Some("speakers-B"),Some("headset-C"),Some(0));
        assert!(first.label.contains("predefinita e comunicazioni"));
        assert!(!later.label.contains("predefinita"));assert_eq!(first.output,Some(chosen.into()));
        assert_eq!(first.pid,0);assert!(first.teams_root.is_none());assert!(same_identity(&first,&later));
        assert!(!same_identity(&first,&output_target("headphones-B","Cuffie",None,None,None)));
        let mut rows=vec![first];
        let ids=proposal_ids(&mut rows,&HashMap::new(),&HashSet::new());
        assert!(ids.is_empty(),"Merely listing an output never signals a call");
        let mut state=State::default();state.catalog(rows,&ids).unwrap();
        assert!(state.snapshot.suggested.is_none());assert!(state.snapshot.capture.is_none());
        let key=state.snapshot.candidates[0].key;
        state.catalog(vec![later],&HashSet::new()).unwrap();assert_eq!(state.snapshot.candidates[0].key,key);
    }

}
