//! Opt-in coordinator. Call audio requires a new explicit confirmation per session.
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::HWND;
use windows::core::PCWSTR;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

use crate::assist_metrics::{MetricsWorker, ResourceSnapshot};
use crate::assist_overlay::*;
use crate::call_audio::{AudioMonitor, AudioSnapshot};
use crate::codex_bridge::{self, Bridge, Connection, Snapshot, Status};
use crate::{store, worker};

pub const DASHBOARD_KEY: &str = "codex_dashboard";
pub const CALL_KEY: &str = "call_panel";
pub const MONITOR_KEY: &str = "assistant_monitor";
pub const SOCKET_KEY: &str = "codex_socket";
pub const CLI_KEY: &str = "codex_cli";

pub fn enabled(map: &BTreeMap<String, String>, key: &str) -> bool {
    map.get(key).is_some_and(|value| value == "1")
}

#[derive(Default)]
struct Attention {
    message: String,
    status: Option<Status>,
    completed: bool,
    unread: bool,
    until: Option<Instant>,
}

fn update_attention(previous: &mut Attention, thread: &codex_bridge::ThreadView, selected: bool, now: Instant) {
    let initialized = previous.status.is_some();
    let message = initialized && previous.message != thread.last_message && !thread.last_message.is_empty();
    let completed = initialized && !previous.completed && thread.completed;
    let needs_input = matches!(thread.status, Status::WaitingInput | Status::WaitingApproval);
    if message || completed {
        previous.unread = !selected;
        previous.until = Some(now + Duration::from_secs(5));
    }
    if selected { previous.unread = false; }
    if needs_input { previous.until = Some(now + Duration::from_secs(5)); }
    previous.message = thread.last_message.clone();
    previous.status = Some(thread.status.clone());
    previous.completed = thread.completed;
}

fn audio_diagnostics(audio:&AudioSnapshot)->String {
    let Some(capture)=audio.capture.as_ref() else{return String::new()};
    let source=if capture.output.is_some(){"uscita audio scelta (tutte le app su questa uscita)".into()}else{format!("processo sessione {} · processo catturato {}",capture.pid,capture.teams_root.map_or(capture.pid,|root|root.0))};
    let meter=audio.session_peak_max.map(|peak|peak.to_string()).unwrap_or_else(||"non disponibile".into());
    let health=audio.input_health;
    format!("Diagnosi audio · {source}\nLivelli: sorgente {} / 32768 (non campionata durante ascolto), PCM {} / 32768 (massimo dal consenso)\nPacchetti {} · segnalati silenziosi da Windows {} · campioni {} · ultimo picco PCM {}. Il livello non identifica la voce.",
        meter,health.peak_max,health.packets,health.silent_packets,health.samples,health.peak)
}

#[derive(Clone, Copy)]
struct ReviewOwner { generation:u64, boundary:u64 }
struct TextJob { worker:crate::call_ai::Worker, kind:crate::call_ai::TextTask, epoch:u64, started:Instant, review:Option<ReviewOwner> }
const PREPARED_REVIEW_TTL:Duration=Duration::from_secs(60);
struct PreparedReview { worker:crate::call_ai::Worker, kind:crate::call_ai::TextTask, generation:u64, parked:Instant }
impl PreparedReview {
    fn matches(&self,generation:u64,kind:crate::call_ai::TextTask,now:Instant)->bool {
        self.generation==generation&&self.kind==kind&&now.checked_duration_since(self.parked).is_some_and(|age|age<PREPARED_REVIEW_TTL)
            &&!self.worker.is_finished()
    }
}
fn bounded_ai_error(error:&str)->String{
    let mut text=String::new();
    for character in error.chars(){
        let character=if character.is_control(){' '}else{character};
        if text.len()+character.len_utf8()>1024{break;}
        text.push(character);
    }
    let text=text.trim();
    if text.is_empty(){"Codex non ha completato la richiesta AI.".into()}else{text.into()}
}
fn call_ai_retry_remaining(retry_at:Option<Instant>,now:Instant)->Option<u64>{
    let remaining=retry_at?.checked_duration_since(now)?;
    if remaining.is_zero(){None}else{Some(remaining.as_secs()+u64::from(remaining.subsec_nanos()>0))}
}
fn call_ai_failure_message(error:&str,retry_seconds:Option<u64>)->String{
    if let Some(seconds)=retry_seconds{format!("{error}\nAttendi {seconds} s prima di premere Rispondi.")}
    else{format!("{error}\nPremi Rispondi per riprovare la stessa domanda.")}
}
fn text_job_status(snapshot:&crate::call_ai::AiSnapshot)->String{
    let mut status=snapshot.status.clone();
    if let Some(model)=&snapshot.model{status=format!("{model} · {status}");}
    if snapshot.model.is_some(){status.push_str(if snapshot.service_tier.as_deref()==Some("priority"){" · Fast · ragionamento leggero"}else{" · Standard · ragionamento leggero"});}
    status.push_str(&format!(" · {} richieste (avvio incluso)",snapshot.requests));
    if let(Some(input),Some(output))=(snapshot.input_tokens,snapshot.output_tokens){status.push_str(&format!(" · token noti {input} in/{output} out"));}
    if let Some(error)=&snapshot.last_error{status.push_str("\nErrore: ");status.push_str(&bounded_ai_error(error));}
    if let Some(seconds)=snapshot.retry_after_seconds{status.push_str(&format!(" · attesa richiesta dal servizio: {seconds} s"));}
    status
}

pub struct Assistant {
    overlays: OverlayManager,
    config: OverlayConfig,
    availability: OverlayAvailability,
    socket: Option<PathBuf>,
    cli: Option<PathBuf>,
    server_start: Option<crate::codex_server::StartWorker>,
    workspace: String,
    bridge: Option<Bridge>,
    bridge_attempted: bool,
    codex: Snapshot,
    metrics: Option<MetricsWorker>,
    resources: ResourceSnapshot,
    monitor: Option<AudioMonitor>,
    monitor_attempted: bool,
    monitor_error: Option<String>,
    audio: Option<AudioSnapshot>,
    call_session: Option<crate::call_session::CallSession>,
    call_transcript: String,
    call_suggestion: String,
    call_notice: Option<String>,
    call_ai_error: Option<String>,
    call_ai_retry_at: Option<Instant>,
    text_task: Option<TextJob>,
    prepared_review:Option<PreparedReview>,
    call_ai_diagnostics:String,
    last_audio_diagnostics:String,
    task_epoch: u64,
    translation: String,
    recap: String,
    call_context: String,
    call_vocabulary: String,
    context_revision: u64,
    selected_thread: Option<String>,
    observed_created_thread: Option<String>,
    selected_target: Option<u64>,
    call_language: CallLanguage,
    attention: BTreeMap<String, Attention>,
    manual_call: bool,
    dismissed_call: Option<u64>,
    note: Option<String>,
    capture_exclusion: bool,
}

impl Assistant {
    /// Revoke capture before shell teardown destroys its visible indicator.
    pub fn stop_before_exit(&mut self) { self.stop_call(); }

    pub fn new() -> Self {
        Self {
            overlays: OverlayManager::new(), config: OverlayConfig::default(), availability: OverlayAvailability::Off,
            socket: None, bridge: None, bridge_attempted: false,
            cli: None, server_start: None, workspace: String::new(),
            codex: Snapshot::unavailable("Pannello chat disattivato"), metrics: None, resources: ResourceSnapshot::default(),
            monitor: None, monitor_attempted: false, monitor_error: None, audio: None,
            call_session: None, call_transcript: String::new(), call_suggestion: String::new(), call_notice: None, call_ai_error: None, call_ai_retry_at: None,
            text_task: None, prepared_review:None, call_ai_diagnostics:String::new(), last_audio_diagnostics:String::new(), task_epoch: 0, translation: String::new(), recap: String::new(),
            call_context: String::new(), call_vocabulary: String::new(), context_revision: 0,
            selected_thread: None, selected_target: None, call_language: CallLanguage::Profile, attention: BTreeMap::new(), manual_call: false,
            observed_created_thread: None,
            dismissed_call: None, note: None,
            capture_exclusion: true,
        }
    }

    pub fn sync(&mut self, settings: &BTreeMap<String, String>, hwnd: HWND) -> Result<(), String> {
        // A settings reload can reapply affinity or recreate/hide a panel. Revoke
        // audio before that work, including when the OS rejects the new policy.
        let next_capture_exclusion = crate::window_policy::current().exclude_capture;
        let privacy_changed = self.capture_exclusion != next_capture_exclusion;
        let had_call = self.call_session.is_some();
        self.stop_call();
        self.capture_exclusion = next_capture_exclusion;
        if privacy_changed || had_call {
            self.call_notice = Some("Impostazioni aggiornate: conferma nuovamente la trascrizione per riprendere l'ascolto.".into());
        }
        let config = OverlayConfig {
            codex_dashboard: enabled(settings, DASHBOARD_KEY), call_panel: enabled(settings, CALL_KEY),
            monitor_device: settings.get(MONITOR_KEY).filter(|v| !v.is_empty() && *v != "auto").cloned(),
        };
        let socket = settings.get(SOCKET_KEY).filter(|value| !value.is_empty()).map(PathBuf::from);
        let cli = settings.get(CLI_KEY).filter(|value| !value.is_empty()).map(PathBuf::from);
        if config.call_panel != self.config.call_panel || config.monitor_device != self.config.monitor_device
            || socket != self.socket || cli != self.cli { self.stop_call(); }
        if config.codex_dashboard != self.config.codex_dashboard || socket != self.socket || cli != self.cli {
            self.bridge = None; self.bridge_attempted = false; self.attention.clear();
            self.selected_thread = None;
            self.observed_created_thread = None;
        }
        if config.call_panel != self.config.call_panel {
            self.monitor = None; self.monitor_attempted = false; self.audio = None;
            self.manual_call = config.call_panel; self.dismissed_call = None;
        }
        self.socket = socket;
        self.cli = cli;
        // Resolve the default folder on settings sync, never in painting.
        if self.workspace.is_empty() {
            self.workspace = std::env::current_dir().ok().and_then(|p| p.into_os_string().into_string().ok()).unwrap_or_default();
        }
        self.config = config.clone();
        self.overlays.set_wake_window(hwnd);
        let previous = self.availability;
        self.availability = match self.overlays.sync(config) {
            Ok(availability) => availability,
            Err(error) => {
                self.availability = OverlayAvailability::Off;
                self.manage_workers();
                return Err(format!("Pannelli assistente: {error}"));
            }
        };
        if self.availability != previous && (self.config.codex_dashboard || self.config.call_panel) {
            let message = match self.availability {
                OverlayAvailability::WaitingForSecondary => Some("Collega un secondo monitor: i pannelli non vengono spostati sul primario."),
                OverlayAvailability::ChooseSecondary => Some("Scegli il monitor secondario in Settings > Assistant monitor."),
                OverlayAvailability::InsufficientSpace => Some("Spazio insufficiente sul monitor scelto per entrambi i pannelli."),
                _ => None,
            };
            if let Some(message) = message {
                worker::peek(worker::Peek { icon: "\u{E7F4}".into(), emoji: false, accent: crate::theme::warn(),
                    title: "Assistant panels".into(), body: message.into(), seconds: 5.0 });
            }
        }
        self.manage_workers();
        self.render();
        Ok(())
    }

    fn manage_workers(&mut self) {
        if self.availability != OverlayAvailability::Ready {
            self.stop_call();
            self.bridge = None; self.bridge_attempted = false;
            self.metrics = None; self.monitor = None; self.monitor_attempted = false;
            self.audio = None;
            return;
        }
        if self.config.codex_dashboard {
            if !self.bridge_attempted {
                self.bridge_attempted = true;
                let result = match &self.cli {
                    Some(cli) => Bridge::start_with_cli(self.socket.clone(), cli.clone()),
                    None => Bridge::start(self.socket.clone()),
                };
                match result {
                    Ok(bridge) => { self.codex = bridge.snapshot(); self.bridge = Some(bridge); self.note = None; }
                    Err(error) => { self.codex = Snapshot::unavailable(error); }
                }
            }
            if self.metrics.is_none() {
                match MetricsWorker::start() {
                    Ok(metrics) => self.metrics = Some(metrics),
                    Err(error) => self.resources.error = Some(error),
                }
            }
        } else { self.bridge = None; self.metrics = None; }
        if self.config.call_panel {
            if !self.monitor_attempted {
                self.monitor_attempted = true;
                match AudioMonitor::start() {
                    Ok(monitor) => { self.monitor_error=None; self.monitor=Some(monitor); }
                    Err(error) => { self.monitor_error=Some(error.clone()); self.note=Some(error); }
                }
            }
        } else { self.stop_call(); self.monitor = None; self.monitor_error=None; self.audio = None; }
    }

    pub fn display_changed(&mut self) {
        // Never keep recording while a monitor/DPI transition hides the indicator.
        self.stop_call();
        match self.overlays.display_changed() {
            Ok(availability) => self.availability = availability,
            Err(error) => { self.availability = OverlayAvailability::WaitingForSecondary; self.note = Some(error.to_string()); }
        }
        self.manage_workers();
        self.render();
    }

    pub fn tick(&mut self) {
        if let Some(result) = self.server_start.as_ref().and_then(|worker| worker.poll()) {
            self.server_start = None;
            match result {
                Ok(_) => {
                    self.bridge = None; self.bridge_attempted = false;
                    self.manage_workers();
                    self.note = Some("Server locale disponibile. Le chat Desktop già aperte restano nell'app originale; qui puoi creare nuove chat in sola lettura.".into());
                }
                Err(error) => { self.note = Some(error); }
            }
        }
        if crate::assist_overlay::take_topology_dirty() { self.display_changed(); }
        if self.availability != OverlayAvailability::Ready { return; }
        if let Some(bridge) = &self.bridge { self.codex = bridge.snapshot(); }
        if let Some(metrics) = &self.metrics {
            if let Some(snapshot) = metrics.poll() { self.resources = snapshot; }
        }
        if let Some(monitor) = &self.monitor { self.audio = Some(monitor.snapshot()); }
        if let Some(audio)=&self.audio {if audio.capture.is_some()&&audio.input_health.packets>0 {self.last_audio_diagnostics=audio_diagnostics(audio);}}
        if self.audio.as_ref().is_some_and(|audio| audio.suggested.is_none()) { self.dismissed_call = None; }
        self.tick_call();
        self.expire_prepared_review();
        self.tick_review();
        self.tick_text_task();
        if !self.selected_target.is_some_and(|key| self.audio.as_ref().is_some_and(|s| s.candidates.iter().any(|c| c.key == key))) {
            self.selected_target = None;
        }
        let ids: BTreeSet<_> = self.codex.threads.iter().map(|thread| thread.id.clone()).collect();
        if self.codex.created_thread_id.is_some() && self.codex.created_thread_id != self.observed_created_thread {
            self.observed_created_thread = self.codex.created_thread_id.clone();
            self.selected_thread = self.codex.created_thread_id.clone().filter(|id| ids.contains(id));
        }
        self.attention.retain(|id, _| ids.contains(id));
        if !self.selected_thread.as_ref().is_some_and(|id| ids.contains(id)) {
            self.selected_thread = self.codex.threads.first().map(|thread| thread.id.clone());
        }
        let now = Instant::now();
        for thread in &self.codex.threads {
            update_attention(self.attention.entry(thread.id.clone()).or_default(), thread,
                self.selected_thread.as_deref() == Some(thread.id.as_str()), now);
        }
        self.render();
    }

    pub fn actions(&mut self) {
        if crate::assist_overlay::take_topology_dirty() { self.display_changed(); }
        for action in self.overlays.drain_actions() {
            let result = self.action(action);
            if let Err(error) = result { self.call_notice = Some(error.clone()); self.note = Some(error); }
        }
        self.render();
    }

    /// State for the notch shortcut. Reading it never starts audio or Codex.
    /// Returns (enabled, busy) only for the already confirmed AI call session.
    pub fn notch_review_state(&self)->Option<(bool,bool)> {
        if !self.config.call_panel{return None;}
        let session=self.call_session.as_ref().filter(|session|session.ai_enabled())?;
        let capture=self.audio.as_ref()?.capture.as_ref()?;
        if capture.generation!=session.generation{return None;}
        let busy=self.text_task.is_some()||session.review_busy();
        Some((!busy&&call_ai_retry_remaining(self.call_ai_retry_at,Instant::now()).is_none()&&capture.state==crate::call_audio::CapturePhase::Listening&&session.can_review(),busy))
    }

    /// Opening a panel never grants audio or AI consent.
    pub fn call_capture_active(&self) -> bool {
        self.call_session.is_some() || self.audio.as_ref().is_some_and(|audio|audio.capture.is_some())
    }

    pub fn open_call_panel_from_notch(&mut self) -> Result<(), String> {
        if !self.config.call_panel { return Err("Attiva Assistente call nelle impostazioni della notch.".into()); }
        if self.availability != OverlayAvailability::Ready { return Err("Assistente call: scegli un monitor disponibile nelle impostazioni.".into()); }
        self.action(OverlayAction::ShowCallPanel)?;
        self.render();
        Ok(())
    }

    pub fn request_notch_review(&mut self) {
        let result=if self.notch_review_state().is_some_and(|(enabled,_)|enabled){self.request_call_review()}
            else{Err("Risposta non disponibile: avvia Trascrivi + AI oppure attendi il lavoro corrente.".into())};
        if let Err(error)=result{self.call_notice=Some(error.clone());self.note=Some(error);}
        self.render();
    }

    fn action(&mut self, action: OverlayAction) -> Result<(), String> {
        match action {
            OverlayAction::StartSharedServer => {
                if self.server_start.is_some() { return Err("Avvio del server già in corso".into()); }
                if self.socket.is_some() { return Err("È configurato un socket personalizzato: avvia quel server dal suo client.".into()); }
                if self.codex.connection == Connection::Connected { return Err("Server già collegato".into()); }
                self.server_start = Some(crate::codex_server::StartWorker::start(self.cli.clone())?);
                self.note = Some("Avvio del server locale condiviso… rimarrà attivo dopo la chiusura del pannello per conservare le chat.".into());
            }
            OverlayAction::CreateThread { workspace } => {
                self.bridge.as_ref().ok_or("Codex non collegato")?.create_thread(&workspace)?;
                self.workspace = workspace;
                self.note = Some("Creazione richiesta: chat in sola lettura, autorizzazioni affidate all'utente. Nessun messaggio viene inviato automaticamente.".into());
            }
            OverlayAction::SelectThread(id) => {
                if !self.codex.threads.iter().any(|t| t.id == id) { return Err("Chat non più disponibile".into()); }
                self.selected_thread = Some(id.clone());
                if let Some(attention) = self.attention.get_mut(&id) { attention.unread = false; }
                self.note = None;
            }
            OverlayAction::SendFollowup { thread_id, text } => {
                self.bridge.as_ref().ok_or("Codex non collegato")?.follow_up(&thread_id, &text)?;
                self.note = Some("Invio richiesto: attendi la conferma del server Codex.".into());
            }
            OverlayAction::AnswerQuestion { key, answers } => {
                self.bridge.as_ref().ok_or("Codex non collegato")?.answer(key, answers)?;
                self.note = Some("Risposta in coda di invio alla richiesta selezionata.".into());
            }
            OverlayAction::Refresh => {
                self.note = None;
                if let Some(bridge) = &self.bridge { bridge.refresh()?; }
                else { self.bridge_attempted = false; self.manage_workers(); }
            }
            OverlayAction::OpenCodex { thread_id } => {
                let uri = thread_uri(&thread_id).ok_or("Identificatore chat Codex non valido")?;
                let uri: Vec<u16> = uri.encode_utf16().chain(Some(0)).collect();
                let result = unsafe { ShellExecuteW(HWND::default(), None, PCWSTR(uri.as_ptr()), None, None, SW_SHOWNORMAL) };
                if result.0 as usize <= 32 { return Err("Impossibile aprire il collegamento nell'app Codex".into()); }
            }
            OverlayAction::RequestCallReview => self.request_call_review()?,
            OverlayAction::ImportCallContext { text } => {
                if self.call_session.is_some() || self.text_task.is_some() { return Err("Ferma il lavoro corrente prima di cambiare contesto.".into()); }
                self.call_context = crate::call_tasks::context(text.as_bytes())?;
                self.context_revision = self.context_revision.wrapping_add(1);
                self.call_notice = Some(format!("Contesto importato: {} / 2048 byte. Anteprima in Controlli; nessun invio automatico.", self.call_context.len()));
            }
            OverlayAction::CallToolNotice(message) => self.call_notice = Some(message),
            OverlayAction::SummarizeCall { context } => {
                if self.call_session.is_some() || self.audio.as_ref().is_some_and(|s|s.capture.is_some()) { return Err("Premi Stop prima del riepilogo.".into()); }
                let input = crate::call_tasks::summary(&self.call_transcript)?;
                self.start_text_task(crate::call_ai::TextTask::Summarize, input, context)?;
            }
            OverlayAction::TranslateCall { english, context } => {
                let input=crate::call_tasks::last_phrase(&self.call_transcript)?;
                self.start_text_task(if english { crate::call_ai::TextTask::TranslateEnglish } else { crate::call_ai::TextTask::TranslateItalian }, input, context)?;
            }
            OverlayAction::ShowCallPanel => { self.manual_call = true; self.dismissed_call = None; }
            OverlayAction::SelectCallLanguage { language } => {
                if self.call_session.is_some() || self.text_task.is_some() || self.audio.as_ref().is_some_and(|audio|audio.capture.is_some()) {
                    return Err("Premi Stop prima di cambiare lingua della call.".into());
                }
                self.call_language=language;
            }
            OverlayAction::SelectCallTarget { target_key } => {
                if !self.audio.as_ref().is_some_and(|s| s.candidates.iter().any(|c| c.key == target_key)) {
                    return Err("La sessione audio selezionata non è più disponibile".into());
                }
                self.selected_target = Some(target_key); self.manual_call = true;
            }
            OverlayAction::ConfirmCall { candidate_key, context, vocabulary, with_ai, language } => {
                if let Err(error) = self.start_call(candidate_key, context, vocabulary, with_ai, language) {
                    self.call_notice = Some(error.clone()); return Err(error);
                }
            }
            OverlayAction::DeclineCall { candidate_key } => {
                self.stop_call();
                if let Some(monitor) = &self.monitor { monitor.decline(candidate_key); }
                self.dismissed_call = Some(candidate_key); self.manual_call = false;
            }
            OverlayAction::StopCall => {
                self.stop_call();
                self.manual_call = true;
                self.call_notice = Some("Ascolto interrotto. Il testo già trascritto resta visibile.".into());
            }
            OverlayAction::CloseCall => {
                self.stop_call();
                self.dismissed_call = self.audio.as_ref().and_then(|s| s.suggested).or(self.selected_target);
                self.manual_call = false;
            }
            OverlayAction::CloseDashboard => {
                // Stop first; even a settings write failure must not reconnect the panel.
                self.bridge = None; self.metrics = None; self.config.codex_dashboard = false;
                self.availability = self.overlays.sync(self.config.clone()).map_err(|e| e.to_string())?;
                let mut settings = store::try_read_kv("settings.txt").map_err(|e| e.to_string())?;
                settings.insert(DASHBOARD_KEY.into(), "0".into());
                store::write_kv("settings.txt", &settings).map_err(|e| e.to_string())?;
                worker::send(worker::ShellCmd::ReloadSettings);
            }
        }
        Ok(())
    }

    fn dashboard(&self) -> DashboardView {
        let now = Instant::now();
        let mut view = DashboardView { selected_id: self.selected_thread.clone(), resources: self.resources.display(), ..Default::default() };
        view.workspace = self.workspace.clone();
        view.can_start_server = self.server_start.is_none() && self.socket.is_none()
            && matches!(self.codex.connection, Connection::Unavailable(_));
        view.can_create_thread = self.codex.connection == Connection::Connected
            && self.codex.account.is_ready() && !self.codex.creating_thread;
        view.connection = match &self.codex.connection {
            Connection::Connecting => "Collegamento a Codex…".into(),
            Connection::Connected => "Codex collegato · server condiviso locale".into(),
            Connection::Unavailable(reason) => reason.clone(),
        };
        if self.codex.connection == Connection::Connected {
            match &self.codex.account {
                codex_bridge::AccountState::Checking => view.connection.push_str(" · verifica accesso ChatGPT…"),
                codex_bridge::AccountState::ChatGpt { .. } => {},
                codex_bridge::AccountState::Unavailable(reason) => { view.connection.push_str("\r\n"); view.connection.push_str(reason); }
            }
        }
        for thread in &self.codex.threads {
            let statuslabel = match thread.status {
                Status::Idle if thread.completed => "Conclusa",
                Status::Idle => "Inattiva",
                Status::Active => "In corso",
                Status::WaitingInput => "Domanda",
                Status::WaitingApproval => "Autorizzazione in Codex",
                Status::Unavailable => "Non disponibile",
            };
            let attention = self.attention.get(&thread.id).is_some_and(|a| a.unread || a.until.is_some_and(|until| until > now));
            view.rows.push(ChatRow { id: thread.id.clone(), title: thread.title.clone(), statuslabel: statuslabel.into(), attention });
        }
        let quotas = self.codex.quota.as_ref().map(|q| q.windows.iter()
            .map(|w| format!("{}: {}% usato", w.label, w.used_percent)).collect::<Vec<_>>().join(" · "));
        view.usage = quotas.filter(|q| !q.is_empty()).unwrap_or_else(|| "Limiti Codex non disponibili".into());
        if let Some(thread) = self.codex.threads.iter().find(|t| Some(&t.id) == self.selected_thread.as_ref()) {
            view.can_answer = self.codex.account.is_ready() && thread.subscription_eligible && thread.subscription_ready;
            view.detail = thread.last_message.clone();
            if !thread.subscription_ready {
                view.detail.push_str("\r\n\r\nCollegamento agli eventi della chat in attesa di conferma.");
                if thread.subscription_error.as_ref().is_some_and(|e| e.reason == "no_rollout") {
                    view.detail.push_str(" La sessione è ancora vuota: invia il primo messaggio dal client che l'ha creata.");
                }
            }
            if let Some(tokens) = &thread.token_usage {
                view.usage.push_str(&format!("\r\nChat: {} token · input {} · output {}", tokens.total, tokens.input, tokens.output));
            }
            view.can_followup = thread.status == Status::Idle && self.codex.connection == Connection::Connected
                && self.codex.account.is_ready() && thread.subscription_eligible && thread.subscription_ready;
            if let Some(request) = thread.questions.first() {
                if request.questions.iter().any(|q| q.is_secret) {
                    view.approval_notice = Some("Domanda con campo riservato: rispondi nell'app Codex.".into());
                } else {
                    // Keep option explanations readable in the scrollable detail,
                    // while combo values remain the exact protocol labels.
                    for question in &request.questions {
                        view.detail.push_str(&format!("\r\n\r\n{}: {}", question.header, question.text));
                        for option in &question.options {
                            if !option.description.is_empty() {
                                view.detail.push_str(&format!("\r\n{}: {}", option.label, option.description));
                            }
                        }
                    }
                    view.question = Some(QuestionForm { key: request.key.clone(), questions: request.questions.iter().map(|q| Prompt {
                        id: q.id.clone(), text: format!("{}: {}", q.header, q.text), options: q.options.iter().map(|o| o.label.clone()).collect(),
                    }).collect() });
                }
            }
            if !thread.approvals.is_empty() {
                view.approval_notice = Some("Richiesta di autorizzazione: controlla e decidi in un client Codex collegato allo stesso server.".into());
            }
        }
        if let Some(note) = self.codex.last_error.as_ref().or(self.note.as_ref()) {
            view.connection.push_str("\r\n"); view.connection.push_str(note);
        }
        view
    }

    fn call_view(&self) -> CallView {
        let suggested = self.audio.as_ref().and_then(|s| s.suggested);
        let key = self.selected_target.or(suggested);
        let candidate = key.and_then(|key| self.audio.as_ref()?.candidates.iter().find(|c| c.key == key));
        let capture = self.audio.as_ref().and_then(|s| s.capture.as_ref());
        let mut view = CallView { visible: self.config.call_panel && (capture.is_some() || self.manual_call || (suggested.is_some() && suggested != self.dismissed_call)),
            provider: "Scegli Trascrivi oppure Trascrivi + AI · audio elaborato localmente".into(),
            can_listen: self.monitor.is_some() && capture.is_none() && self.call_session.is_none(),
            listening: capture.is_some(), language: self.call_language, candidate_key: candidate.map(|c| c.key), ..Default::default() };
        view.status = if suggested.is_some() { "Possibile chiamata · apri Controlli per avviare" } else { "In attesa · apri Controlli per avviare" }.into();
        // Exact identity stays in the source selector. Keep the scope warning
        // short enough to read before consent in the compact setup surface.
        view.scope = candidate.map(|c| if c.output.is_some(){"Microfono escluso. Audio di tutte le app su questa uscita.".into()}else{"Microfono escluso. Processo e figli: può includere altri contenuti riprodotti dai figli.".into()})
            .unwrap_or_else(|| "Nessun ascolto: la rilevazione usa soltanto metadati delle sessioni audio.".into());
        if let Some(audio) = &self.audio {
            view.candidates = audio.candidates.iter().map(|c| CallTarget { key: c.key, label: if c.output.is_some(){c.label.clone()}else{format!("{} · PID {}",c.label,c.teams_root.map_or(c.pid,|root|root.0))} }).collect();
            if let Some(error) = &audio.last_error { view.status = error.clone(); }
        }
        if let Some(capture) = capture {
            view.status = match capture.state {
                crate::call_audio::CapturePhase::Starting => "Collegamento audio…",
                crate::call_audio::CapturePhase::Listening => "Trascrizione attiva",
                crate::call_audio::CapturePhase::Stopping => "Arresto in corso…",
            }.into();
            view.scope = if capture.output.is_some(){"Microfono escluso. Audio di tutte le app su questa uscita.".into()}else{"Microfono escluso. Processo e figli: può includere altri contenuti riprodotti dai figli.".into()};
            let profile=self.call_session.as_ref().map(|s|s.profile_label()).unwrap_or("Trascrizione locale");
            view.provider = if self.call_session.as_ref().is_some_and(|s| s.ai_enabled()) {
                self.call_session.as_ref().and_then(|s|s.ai_status())
                    .map(|status|format!("{profile}\n{status}"))
                    .unwrap_or_else(||format!("{profile}\nAI in preparazione"))
            } else { format!("{profile}\nSolo trascrizione · AI spenta") };
            if let Some(session)=&self.call_session {
                view.provider.push('\n');view.provider.push_str(&session.progress_label());
            }
            if let Some(warning)=self.audio.as_ref().and_then(|audio|audio.input_health.warning()) {
                view.status.push_str(" · ");view.status.push_str(warning);
            }
        }
        if let Some(audio)=&self.audio {if audio.capture.is_some(){view.provider.push('\n');view.provider.push_str(&audio_diagnostics(audio));}}
        if capture.is_none()&&!self.last_audio_diagnostics.is_empty(){view.provider.push_str("\nUltima acquisizione (fermata): ");view.provider.push_str(&self.last_audio_diagnostics);}
        if let Some(notice) = &self.call_notice { view.status.push_str(" · "); view.status.push_str(notice); }
        if let Some(error)=&self.monitor_error {view.status.push_str(" · ");view.status.push_str(error);}
        view.transcript = if self.call_transcript.is_empty() {
            if capture.is_some() {
                self.audio.as_ref().and_then(|audio|audio.input_health.warning())
                    .or_else(||self.call_session.as_ref().and_then(|session|session.reader_feedback()))
                    .unwrap_or("In attesa della prima frase…")
            } else {
                self.monitor_error.as_deref().or(self.call_notice.as_deref()).or_else(||self.audio.as_ref().and_then(|audio|audio.last_error.as_deref()))
                    .unwrap_or("Nessuna trascrizione")
            }.into()
        } else { self.call_transcript.clone() };
        let retry_seconds=call_ai_retry_remaining(self.call_ai_retry_at,Instant::now());
        view.suggestion = if self.call_ai_error.is_some()||retry_seconds.is_some() {
            call_ai_failure_message(self.call_ai_error.as_deref().unwrap_or("Codex richiede un'attesa prima della prossima richiesta."),retry_seconds)
        }else if self.call_suggestion.is_empty() {
            if self.call_session.as_ref().is_some_and(|s| s.ai_enabled()) {
                self.call_session.as_ref().and_then(|s|s.ai_feedback()).unwrap_or_else(||"In attesa di una frase trascritta…".into())
            } else { "Suggerimenti AI disattivati".into() }
        } else { self.call_suggestion.clone() };
        view.effective_language=self.call_session.as_ref().map(|session|session.recognition_language().to_string()).unwrap_or_default();
        view.ai_enabled=self.call_session.as_ref().is_some_and(|session|session.ai_enabled());
        view.review_pending=self.call_session.as_ref().is_some_and(|session|session.review_busy());
        view.can_review=call_ai_retry_remaining(self.call_ai_retry_at,Instant::now()).is_none()&&self.text_task.is_none()&&view.listening&&self.call_session.as_ref().is_some_and(|session|session.can_review());
        view.task_busy = self.text_task.is_some()||view.review_pending;
        if let Some(job)=&self.text_task {
            if job.review.is_some(){view.provider.push('\n');view.provider.push_str(&text_job_status(&job.worker.snapshot()));}
        }else if !self.call_ai_diagnostics.is_empty(){view.provider.push('\n');view.provider.push_str("Ultimo task AI: ");view.provider.push_str(&self.call_ai_diagnostics);}

        view.can_summarize = !view.listening && self.call_session.is_none() && !view.task_busy && crate::call_tasks::summary(&self.call_transcript).is_ok();
        view.can_translate = !view.task_busy && crate::call_tasks::last_phrase(&self.call_transcript).is_ok();
        view.context_revision = self.context_revision;
        view.context_text = self.call_context.clone();
        view.vocabulary_text = self.call_vocabulary.clone();
        if !self.translation.is_empty() { view.suggestion.push_str("\r\n\r\n"); view.suggestion.push_str(&self.translation); }
        if !self.recap.is_empty() { view.suggestion.push_str("\r\n\r\nRIEPILOGO · solo testo conservato (massimo 16 KiB)\r\n"); view.suggestion.push_str(&self.recap); }
        view.export_text = if self.call_transcript.is_empty() { String::new() } else {
            format!("TRASCRIZIONE · testo conservato\r\n{}\r\n\r\n{}",self.call_transcript,view.suggestion)
        };
        if let Some(job)=&self.text_task { view.status.push_str(" · Elaborazione testo: ");view.status.push_str(&job.worker.snapshot().status); }
        view
    }

    fn request_call_review(&mut self)->Result<(),String>{
        if let Some(seconds)=call_ai_retry_remaining(self.call_ai_retry_at,Instant::now()){
            return Err(format!("Codex richiede un'attesa: riprova tra {seconds} s. La domanda conservata non viene inviata."));
        }
        if self.text_task.is_some(){return Err("Un lavoro AI è già in corso: attendi oppure premi Stop.".into());}
        let session=self.call_session.as_mut().ok_or("Avvia prima Trascrivi + AI nei Controlli.")?;
        if !session.ai_enabled(){return Err("Per inviare una domanda serve la modalità Trascrivi + AI.".into());}
        let monitor=self.monitor.as_ref().ok_or("Sorgente audio non disponibile")?;
        let active=monitor.snapshot().capture.is_some_and(|capture|capture.generation==session.generation&&capture.state==crate::call_audio::CapturePhase::Listening);
        if !active{return Err("Attendi che l'ascolto della sorgente confermata sia attivo.".into());}
        for chunk in monitor.take_boundary_audio(){if let Err(error)=session.push_audio(chunk){self.call_notice=Some(error.clone());self.stop_call();return Err(error);}}
        session.begin_review()?;
        self.call_transcript=session.visible_transcript().into();
        self.call_ai_error=None;self.call_ai_retry_at=None;self.call_ai_diagnostics.clear();
        self.call_notice=Some("Domanda acquisita: completo la trascrizione già ricevuta, poi la rileggo con AI. L'ascolto continua.".into());
        Ok(())
    }

    fn tick_review(&mut self){
        if self.text_task.is_some(){return;}
        let next=match self.call_session.as_mut(){Some(session)=>session.take_review(),None=>return};
        match next{
            Ok(Some(question))=>{
                let owner=ReviewOwner{generation:question.generation,boundary:question.boundary};
                let kind=crate::call_ai::TextTask::for_review_language(&question.language);
                if let Err(error)=self.start_text_job(kind,question.text,question.context,Some(owner)){
                    if let Some(session)=&mut self.call_session{if session.generation==owner.generation{session.fail_review(owner.boundary);}}
                    self.record_call_ai_error(&error);
                }
            },
            Ok(None)=>{},
            Err(error)=>self.record_call_ai_error(&error),
        }
    }

    fn record_call_ai_error(&mut self,error:&str){
        let error=bounded_ai_error(error);
        self.call_ai_diagnostics=format!("Errore: {error}");
        self.call_notice=Some(call_ai_failure_message(&error,call_ai_retry_remaining(self.call_ai_retry_at,Instant::now())));self.call_ai_error=Some(error);
    }
    fn record_call_ai_retry(&mut self,seconds:Option<u64>,now:Instant){
        if let Some(deadline)=seconds.and_then(|seconds|now.checked_add(Duration::from_secs(seconds))){
            self.call_ai_retry_at=Some(self.call_ai_retry_at.map_or(deadline,|previous|previous.max(deadline)));
        }
    }

    fn start_text_task(&mut self,kind:crate::call_ai::TextTask,input:String,context:String)->Result<(),String>{
        self.start_text_job(kind,input,context,None)
    }
    fn start_text_job(&mut self,kind:crate::call_ai::TextTask,input:String,context:String,review:Option<ReviewOwner>)->Result<(),String>{
        if self.text_task.is_some(){return Err("Un lavoro testuale è già in corso; premi Stop per annullarlo.".into());}
        if review.is_none()&&self.call_session.as_ref().is_some_and(|session|session.review_busy()){return Err("La domanda è già in elaborazione: attendi oppure premi Stop.".into());}
        if context.len()>2048{return Err("Il contesto supera 2048 byte; accorcialo in Controlli.".into());}
        self.task_epoch=self.task_epoch.wrapping_add(1);
        let worker=if let Some(owner)=review {
            let prepared=self.prepared_review.take().filter(|prepared|prepared.matches(owner.generation,kind,Instant::now()));
            let worker=match prepared {
                Some(prepared)=>prepared.worker,
                None=>crate::call_ai::Worker::start_reusable_review(self.task_epoch,context.clone(),kind)?,
            };
            worker.submit_review(self.task_epoch,&context,&input)?;
            worker
        }else{
            self.discard_prepared_review();
            let worker=crate::call_ai::Worker::start_task(self.task_epoch,context,kind)?;
            worker.submit(self.task_epoch,&input)?;
            worker
        };
        self.text_task=Some(TextJob{worker,kind,epoch:self.task_epoch,started:Instant::now(),review});
        self.call_notice=Some(if review.is_some(){"Revisione e risposta in corso; le nuove frasi restano per il prossimo invio. Stop annulla."}else{"Richiesta AI testuale esplicita · Stop annulla. L'audio non viene avviato."}.into());
        Ok(())
    }

    fn cancel_text_task(&mut self){
        self.discard_prepared_review();
        self.task_epoch=self.task_epoch.wrapping_add(1);
        if let Some(mut job)=self.text_task.take(){
            // Stop can arrive after Retry-After but before the worker finishes
            // cleanup and publishes last_error. Preserve the service gate now.
            job.worker.stop();
            if job.review.is_some(){self.record_call_ai_retry(job.worker.snapshot().retry_after_seconds,Instant::now());}
            if let(Some(owner),Some(session))=(job.review,&mut self.call_session){if session.generation==owner.generation{session.fail_review(owner.boundary);}}
        }
    }
    fn discard_prepared_review(&mut self){
        if let Some(mut prepared)=self.prepared_review.take(){prepared.worker.stop();}
    }
    fn expire_prepared_review(&mut self){
        let keep=self.prepared_review.as_ref().is_none_or(|prepared|{
            prepared.matches(prepared.generation,prepared.kind,Instant::now())
                &&self.call_session.as_ref().is_some_and(|session|session.generation==prepared.generation&&session.ai_enabled())
                &&self.audio.as_ref().and_then(|audio|audio.capture.as_ref()).is_some_and(|capture|capture.generation==prepared.generation&&capture.state==crate::call_audio::CapturePhase::Listening)
        });
        if !keep{self.discard_prepared_review();}
    }
    fn finish_text_task(&mut self){
        self.task_epoch=self.task_epoch.wrapping_add(1);
        let Some(mut job)=self.text_task.take()else{return};
        let owner=job.review.filter(|owner|self.call_session.as_ref().is_some_and(|session|session.generation==owner.generation&&session.ai_enabled()));
        if let Some(owner)=owner{
            if job.worker.park_review().is_ok(){
                self.discard_prepared_review();
                self.prepared_review=Some(PreparedReview{worker:job.worker,kind:job.kind,generation:owner.generation,parked:Instant::now()});
                return;
            }
        }
        job.worker.stop();
    }
    fn tick_text_task(&mut self){
        let Some(job)=&self.text_task else{return};
        let snapshot=job.worker.snapshot();let kind=job.kind;let epoch=job.epoch;let review=job.review;
        if job.started.elapsed()>Duration::from_secs(90){
            if review.is_some(){
                self.record_call_ai_retry(snapshot.retry_after_seconds,Instant::now());
                self.record_call_ai_error(snapshot.last_error.as_deref().unwrap_or("Tempo massimo del lavoro AI raggiunto; richiesta annullata."));
                let mut failed=snapshot;failed.last_error=self.call_ai_error.clone();self.call_ai_diagnostics=text_job_status(&failed);
            }else{self.call_notice=Some("Tempo massimo del lavoro testuale raggiunto; richiesta annullata.".into());}
            self.cancel_text_task();return;
        }
        if let Some(owner)=review{if !self.call_session.as_ref().is_some_and(|session|session.generation==owner.generation){self.cancel_text_task();return;}}
        if let Some((sequence,text))=snapshot.suggestion.clone(){
            if crate::call_tasks::current_result(self.task_epoch,epoch,sequence){
                if let Some(owner)=review{
                    let Some(session)=&mut self.call_session else{self.cancel_text_task();return};
                    if !session.ack_review(owner.boundary){self.cancel_text_task();return;}
                    session.suggestion=text.clone();self.call_suggestion=text;
                    self.call_ai_error=None;self.call_ai_retry_at=None;
                    self.call_ai_diagnostics=text_job_status(&snapshot);
                    self.call_notice=Some("Domanda riletta e risposta pronta. L'ascolto continua; Ctrl+Caps Lock invia la prossima domanda.".into());
                }else{
                    match kind{
                        crate::call_ai::TextTask::Summarize=>self.recap=text,
                        crate::call_ai::TextTask::TranslateItalian=>self.translation=format!("TRADUZIONE IT · ultima frase completata\r\n{text}"),
                        crate::call_ai::TextTask::TranslateEnglish=>self.translation=format!("TRADUZIONE EN · ultima frase completata\r\n{text}"),
                        _=>{},
                    }
                    self.call_notice=Some("Elaborazione testuale completata. Il testo originale è conservato.".into());
                }
                self.finish_text_task();
            }
        }else if let Some(error)=&snapshot.last_error{
            if review.is_some(){self.record_call_ai_retry(snapshot.retry_after_seconds,Instant::now());self.record_call_ai_error(error);self.call_ai_diagnostics=text_job_status(&snapshot);}
            else{self.call_notice=Some(error.clone());}
            self.cancel_text_task();
        }
    }

    fn start_call(&mut self, key: u64, context: String, vocabulary: String, with_ai: bool, language: CallLanguage) -> Result<(), String> {
        if self.call_session.is_some() { return Err("Ascolto già in corso".into()); }
        if context.len() > 2048 { return Err("Obiettivo della call troppo lungo".into()); }
        crate::call_stt::validate_vocabulary(&vocabulary)?;
        self.cancel_text_task();
        let mut config = crate::call_stt::Configuration::discover()?;
        config.set_vocabulary(&vocabulary)?;
        if let Some(code)=language.stt_code(){config.language=code.into();}
        let monitor = self.monitor.as_ref().ok_or("Rilevamento sessioni audio non disponibile")?;
        monitor.confirm(key)?;
        let capture = match monitor.snapshot().capture {
            Some(capture) => capture,
            None => { monitor.stop_capture(); self.audio = Some(monitor.snapshot()); return Err("Conferma audio non disponibile".into()); }
        };
        let session = match crate::call_session::CallSession::new(capture.generation, config, context.clone(), with_ai) {
            Ok(session) => session,
            Err(error) => { monitor.stop_capture(); self.audio = Some(monitor.snapshot()); return Err(error); }
        };
        // A new call does not bypass a service-requested wait from the old one.
        if call_ai_retry_remaining(self.call_ai_retry_at,Instant::now()).is_none(){self.call_ai_error=None;self.call_ai_diagnostics.clear();}
        self.last_audio_diagnostics.clear();
        self.call_context=context; self.call_vocabulary=vocabulary; self.call_language=language; self.translation.clear(); self.recap.clear();
        self.call_session = Some(session);
        self.audio = Some(monitor.snapshot());
        self.call_transcript.clear(); self.call_suggestion.clear(); self.call_notice = None;
        self.manual_call = true;
        Ok(())
    }

    fn tick_call(&mut self) {
        let Some(session) = &mut self.call_session else { return; };
        let active = self.audio.as_ref().and_then(|s| s.capture.as_ref()).is_some_and(|s|
            s.generation == session.generation && s.state != crate::call_audio::CapturePhase::Stopping);
        if !active { self.stop_call(); return; }
        if let Some(monitor) = &self.monitor {
            for chunk in monitor.poll_audio() {
                if let Err(error) = session.push_audio(chunk) { self.call_notice = Some(error); self.stop_call(); return; }
            }
        }
        let result = session.tick();
        self.call_transcript = session.visible_transcript().into(); self.call_suggestion = session.suggestion.clone();
        if let Some(notice) = &session.notice { self.call_notice = Some(notice.clone()); }
        if let Err(error) = result { self.call_notice = Some(error); self.stop_call(); }
    }

    fn stop_call(&mut self) {
        self.call_vocabulary.clear();
        // Retain numeric diagnostics only, before Stop clears the monitor.
        if let Some(audio)=&self.audio {
            if audio.capture.is_some()&&audio.input_health.packets>0 {self.last_audio_diagnostics=audio_diagnostics(audio);}
        }
        // Revoke audio first, before waiting for IPC/STT cleanup.
        if let Some(monitor) = &self.monitor { monitor.stop_capture(); }
        self.cancel_text_task();
        if let Some(mut session) = self.call_session.take() {
            self.call_transcript=session.visible_transcript().into();session.stop();
            self.call_suggestion = std::mem::take(&mut session.suggestion);
        }
    }

    fn render(&mut self) {
        if self.availability != OverlayAvailability::Ready { return; }
        if self.config.codex_dashboard { let dashboard = self.dashboard(); self.overlays.apply_dashboard(dashboard); }
        if self.config.call_panel { let call = self.call_view(); self.overlays.apply_call(call); }
    }
}

impl Drop for Assistant {
    fn drop(&mut self) {
        self.stop_call();
        self.server_start = None;
        self.bridge = None; self.metrics = None; self.monitor = None;
        self.overlays.shutdown();
    }
}

fn thread_uri(id: &str) -> Option<String> {
    if id.len() != 36 || !id.bytes().enumerate().all(|(i, b)| {
        if [8, 13, 18, 23].contains(&i) { b == b'-' } else { b.is_ascii_hexdigit() }
    }) { return None; }
    Some(format!("codex://threads/{id}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn prepared_fixture(generation:u64,parked:Instant)->PreparedReview{
        PreparedReview{worker:crate::call_ai::Worker::parked_review_fixture(),kind:crate::call_ai::TextTask::ReviewReplyEnglish,generation,parked}
    }
    fn capture_fixture(generation:u64)->AudioSnapshot{
        AudioSnapshot{capture:Some(crate::call_audio::CaptureStatus{generation,key:1,label:"Synthetic output".into(),pid:0,teams_root:None,output:Some("fixture".into()),state:crate::call_audio::CapturePhase::Listening}),..Default::default()}
    }
    #[test]
    fn prepared_review_rejects_exact_ttl_clock_regression_and_scope_changes(){
        let now=Instant::now();let prepared=prepared_fixture(7,now);
        let kind=crate::call_ai::TextTask::ReviewReplyEnglish;
        assert!(prepared.matches(7,kind,now),"Synthetic live worker gives a non-vacuous positive control");
        assert!(prepared.matches(7,kind,now+Duration::from_secs(59)));
        assert!(!prepared.matches(7,kind,now+Duration::from_secs(60)));
        assert!(!prepared.matches(7,kind,now-Duration::from_millis(1)));
        assert!(!prepared.matches(8,kind,now));
        assert!(!prepared.matches(7,crate::call_ai::TextTask::ReviewReplyAuto,now));
    }
    #[test]
    fn finished_prepared_worker_is_not_eligible_even_within_the_same_scope(){
        let now=Instant::now();
        let prepared=PreparedReview{worker:crate::call_ai::Worker::snapshot_fixture(Default::default()),kind:crate::call_ai::TextTask::ReviewReplyEnglish,generation:7,parked:now};
        assert!(prepared.worker.is_finished());
        assert!(!prepared.matches(7,prepared.kind,now));
    }
    #[test]
    fn successful_review_parks_scrubbed_worker_but_stop_cannot_recreate_it(){
        let mut assistant=Assistant::new();assistant.call_session=Some(crate::call_session::CallSession::ai_fixture(7));assistant.audio=Some(capture_fixture(7));
        assistant.text_task=Some(TextJob{worker:crate::call_ai::Worker::completed_review_fixture(11),kind:crate::call_ai::TextTask::ReviewReplyEnglish,epoch:11,started:Instant::now(),review:Some(ReviewOwner{generation:7,boundary:1})});
        assistant.finish_text_task();
        let prepared=assistant.prepared_review.as_ref().expect("Matching completed review remains reusable");
        assert!(prepared.worker.snapshot().suggestion.is_none());
        assert!(!prepared.worker.is_finished());
        assistant.stop_call();assert!(assistant.prepared_review.is_none());
        assistant.audio=Some(capture_fixture(7));assistant.call_session=Some(crate::call_session::CallSession::ai_fixture(7));
        assistant.tick_review();assert!(assistant.prepared_review.is_none()&&assistant.text_task.is_none()&&assistant.server_start.is_none());
    }
    #[test]
    fn changed_capture_at_completion_and_idle_expiry_discard_preparation(){
        let mut assistant=Assistant::new();assistant.call_session=Some(crate::call_session::CallSession::ai_fixture(8));assistant.audio=Some(capture_fixture(8));
        assistant.text_task=Some(TextJob{worker:crate::call_ai::Worker::completed_review_fixture(11),kind:crate::call_ai::TextTask::ReviewReplyEnglish,epoch:11,started:Instant::now(),review:Some(ReviewOwner{generation:7,boundary:1})});
        assistant.finish_text_task();assert!(assistant.prepared_review.is_none());
        assistant.prepared_review=Some(prepared_fixture(7,Instant::now()));assistant.expire_prepared_review();assert!(assistant.prepared_review.is_none());
        assistant.prepared_review=Some(prepared_fixture(8,Instant::now()-Duration::from_secs(60)));assistant.expire_prepared_review();assert!(assistant.prepared_review.is_none());
    }
    #[test]
    fn failed_second_review_discards_preparation_keeps_retry_gate_and_hides_old_answer(){
        let mut assistant=Assistant::new();assistant.call_session=Some(crate::call_session::CallSession::ai_fixture(7));assistant.audio=Some(capture_fixture(7));
        assistant.call_suggestion="previous successful answer".into();
        let snapshot=crate::call_ai::AiSnapshot{last_error:Some("subscription rejected on second review".into()),retry_after_seconds:Some(37),..Default::default()};
        assistant.task_epoch=11;
        assistant.text_task=Some(TextJob{worker:crate::call_ai::Worker::snapshot_fixture(snapshot),kind:crate::call_ai::TextTask::ReviewReplyEnglish,epoch:11,started:Instant::now(),review:Some(ReviewOwner{generation:7,boundary:2})});
        assistant.tick_text_task();
        assert!(assistant.text_task.is_none()&&assistant.prepared_review.is_none());
        assert!(call_ai_retry_remaining(assistant.call_ai_retry_at,Instant::now()).is_some());
        assert!(assistant.call_view().suggestion.contains("subscription rejected on second review"));
        assert!(!assistant.call_view().suggestion.contains("previous successful answer"));
        let gate=assistant.call_ai_retry_at;assistant.stop_call();assert_eq!(assistant.call_ai_retry_at,gate);
        assert!(assistant.request_call_review().unwrap_err().contains("attesa"));
        assert!(assistant.text_task.is_none()&&assistant.prepared_review.is_none()&&assistant.server_start.is_none());
    }
    #[test]
    fn quick_call_requires_enabled_panel_and_available_monitor_without_starting_workers() {
        let mut assistant=Assistant::new();
        assert!(assistant.open_call_panel_from_notch().is_err());
        assistant.config.call_panel=true;
        assert!(assistant.open_call_panel_from_notch().is_err());
        assert!(!assistant.manual_call);
        assert!(assistant.call_session.is_none()&&assistant.monitor.is_none()&&assistant.text_task.is_none()&&assistant.server_start.is_none());
    }
    #[test]
    fn invalid_session_vocabulary_is_rejected_before_profile_or_capture_access() {
        let mut assistant=Assistant::new();
        let error=assistant.start_call(0,String::new(),"x".repeat(513),false,CallLanguage::English).unwrap_err();
        assert!(error.contains("512"));
        assert!(assistant.call_session.is_none()&&assistant.monitor.is_none());
        assert!(assistant.call_view().vocabulary_text.is_empty());
    }
    #[test]
    fn stopping_clears_session_glossary_without_persisting_it() {
        let mut assistant=Assistant::new();
        assistant.call_vocabulary="RAII, std::move".into();
        assert_eq!(assistant.call_view().vocabulary_text,"RAII, std::move");
        assistant.stop_call();
        assert!(assistant.call_view().vocabulary_text.is_empty());
        assert!(!assistant.call_capture_active());
    }
    fn thread(status: Status, message: &str, completed: bool) -> codex_bridge::ThreadView {
        codex_bridge::ThreadView { id: "synthetic".into(), title: "Test".into(), status, last_message: message.into(), questions: vec![], approvals: vec![], token_usage: None, completed, subscription_eligible: true, subscription_ready: true, subscription_error: None }
    }
    #[test]
    fn language_selection_is_local_and_does_not_start_audio_or_erase_text() {
        let mut assistant=Assistant::new();assistant.call_transcript="Question about C++".into();
        assert_eq!(assistant.call_view().language,CallLanguage::Profile);
        assistant.action(OverlayAction::SelectCallLanguage{language:CallLanguage::English}).unwrap();
        let view=assistant.call_view();assert_eq!(view.language,CallLanguage::English);
        assert!(!view.listening && !view.task_busy);assert!(assistant.call_session.is_none());
        assert_eq!(view.transcript,"Question about C++");
        assistant.stop_call();assert_eq!(assistant.call_view().language,CallLanguage::English);
    }

    #[test]
    fn text_outputs_preserve_original_suggestion_and_stop_retains_text() {
        let mut assistant=Assistant::new();assistant.call_transcript="Una frase.".into();assistant.call_suggestion="Risposta live".into();
        assistant.translation="TRADUZIONE EN: A sentence.".into();assistant.recap="Punto principale".into();
        let before=assistant.task_epoch;assistant.stop_call();assert_ne!(before,assistant.task_epoch);
        let view=assistant.call_view();assert!(!view.listening && !view.task_busy);assert!(view.can_summarize && view.can_translate);
        assert_eq!(view.transcript,"Una frase.");assert!(view.suggestion.contains("Risposta live")&&view.suggestion.contains("TRADUZIONE EN")&&view.suggestion.contains("RIEPILOGO"));
        assert!(view.export_text.contains("Una frase."));
    }

    #[test]
    fn initial_inventory_is_not_a_fake_new_message_or_completion() {
        let mut attention = Attention::default(); let now = Instant::now();
        update_attention(&mut attention, &thread(Status::Idle, "old", true), false, now);
        assert!(!attention.unread); assert!(attention.until.is_none());
    }
    #[test]
    fn new_message_completion_and_pending_question_raise_attention() {
        let mut attention = Attention::default(); let now = Instant::now();
        update_attention(&mut attention, &thread(Status::Active, "a", false), false, now);
        update_attention(&mut attention, &thread(Status::Idle, "b", true), false, now);
        assert!(attention.unread); assert!(attention.until.unwrap() > now);
        update_attention(&mut attention, &thread(Status::WaitingInput, "b", true), true, now);
        assert!(!attention.unread); assert!(attention.until.unwrap() > now);
    }
    #[test]
    fn panels_require_explicit_opt_in_and_call_audio_stays_off() {
        let map = BTreeMap::new(); assert!(!enabled(&map, DASHBOARD_KEY)); assert!(!enabled(&map, CALL_KEY));
        let assistant = Assistant::new(); let call = assistant.call_view();
        assert!(!call.visible); assert!(!call.can_listen); assert!(!call.listening);
        assert!(assistant.bridge.is_none()); assert!(assistant.monitor.is_none());
    }
    #[test]
    fn notch_shortcut_without_confirmed_ai_session_cannot_send_or_erase_text() {
        let mut assistant=Assistant::new();assistant.config.call_panel=true;
        assistant.call_transcript="Earlier unsent question".into();
        assert_eq!(assistant.notch_review_state(),None);assistant.request_notch_review();
        assert_eq!(assistant.call_transcript,"Earlier unsent question");assert!(assistant.call_notice.is_some());
        assert!(assistant.call_session.is_none()&&assistant.monitor.is_none()&&assistant.text_task.is_none()&&assistant.server_start.is_none());
    }
    #[test]
    fn actual_review_failure_stays_in_response_area_over_old_answer_and_other_notices() {
        let mut assistant=Assistant::new();assistant.config.call_panel=true;
        assistant.call_transcript="New speech while the failed answer was running".into();
        assistant.call_suggestion="Old successful answer".into();
        let cause="Codex non collegato: server locale non disponibile.";
        assistant.record_call_ai_error(cause);
        let failure=assistant.call_view();
        assert!(failure.suggestion.starts_with(cause));assert!(failure.suggestion.contains("Premi Rispondi"));
        assert!(!failure.suggestion.contains("Old successful answer"));assert!(failure.provider.contains(cause));
        assistant.action(OverlayAction::CallToolNotice("Another panel notice".into())).unwrap();
        assistant.request_notch_review(); // A rejected click must not hide the actual failure.
        assert_eq!(assistant.call_view().suggestion,failure.suggestion);
        assistant.stop_call();
        assert_eq!(assistant.call_view().suggestion,failure.suggestion);
        assert_eq!(assistant.call_view().transcript,"New speech while the failed answer was running");
        assert!(assistant.text_task.is_none()&&assistant.monitor.is_none()&&assistant.server_start.is_none());
    }
    #[test]
    fn review_failure_cause_is_bounded_and_details_retain_model_and_usage() {
        let mut assistant=Assistant::new();
        let cause=format!("Errore\0\n{}","è🙂".repeat(1_000));
        assistant.record_call_ai_error(&cause);
        let stored=assistant.call_ai_error.as_deref().unwrap();
        assert!(stored.len()<=1024);assert!(stored.chars().all(|character|!character.is_control()));
        assert!(stored.starts_with("Errore  "));
        let mut snapshot=crate::call_ai::AiSnapshot::default();
        snapshot.model=Some("synthetic-model".into());snapshot.status="AI non disponibile".into();
        snapshot.requests=2;snapshot.input_tokens=Some(120);snapshot.output_tokens=Some(0);snapshot.last_error=Some(cause);
        let details=text_job_status(&snapshot);
        assert!(details.contains("synthetic-model")&&details.contains("2 richieste")&&details.contains("120 in/0 out"));
        assert!(details.ends_with(stored));assert!(assistant.call_view().suggestion.starts_with(stored));
        snapshot.last_error=None;assert!(!text_job_status(&snapshot).contains("Errore:"));
        assert!(!bounded_ai_error("\0\n\t").is_empty());
    }
    #[test]
    fn stopping_before_worker_error_keeps_retry_metadata_and_a_new_session_shows_countdown(){
        let mut assistant=Assistant::new();
        let mut snapshot=crate::call_ai::AiSnapshot::default();snapshot.retry_after_seconds=Some(91);
        assert!(snapshot.last_error.is_none(),"The final worker error has not arrived yet");
        assistant.text_task=Some(TextJob{worker:crate::call_ai::Worker::snapshot_fixture(snapshot),kind:crate::call_ai::TextTask::ReviewReplyAuto,epoch:1,started:Instant::now(),review:Some(ReviewOwner{generation:1,boundary:1})});
        assistant.stop_call();
        assert!(call_ai_retry_remaining(assistant.call_ai_retry_at,Instant::now()).unwrap()>=90);
        assert!(assistant.call_ai_error.is_none());
        assert!(assistant.call_view().suggestion.contains("Attendi"),"A cleared error in a new session cannot hide the service countdown");
        let deadline=assistant.call_ai_retry_at;assistant.stop_call();assert_eq!(assistant.call_ai_retry_at,deadline);
        assert!(assistant.text_task.is_none()&&assistant.monitor.is_none());
    }
    #[test]
    fn service_retry_clock_rounds_up_and_releases_at_the_exact_deadline() {
        let now=Instant::now();let retry_at=now.checked_add(Duration::from_secs(91)).unwrap();
        assert_eq!(call_ai_retry_remaining(Some(retry_at),now),Some(91));
        assert_eq!(call_ai_retry_remaining(Some(retry_at),now+Duration::from_millis(500)),Some(91));
        assert_eq!(call_ai_retry_remaining(Some(retry_at),now+Duration::from_secs(90)),Some(1));
        assert_eq!(call_ai_retry_remaining(Some(retry_at),retry_at),None);
        assert_eq!(call_ai_retry_remaining(Some(retry_at),retry_at+Duration::from_secs(1)),None);
        assert_eq!(call_ai_retry_remaining(None,now),None);
        let cause="Codex è temporaneamente al completo.";
        let waiting=call_ai_failure_message(cause,Some(91));
        assert!(waiting.starts_with(cause)&&waiting.contains("Attendi 91 s"));
        assert!(!waiting.contains("Premi Rispondi per riprovare"));
        assert!(call_ai_failure_message(cause,None).contains("Premi Rispondi per riprovare"));
    }
    #[test]
    fn service_retry_cannot_be_shortened_by_stop_or_rejected_requests_and_expiry_reopens_gate() {
        let now=Instant::now();let mut assistant=Assistant::new();assistant.config.call_panel=true;
        assistant.call_transcript="New speech remains available for the next question".into();
        assistant.record_call_ai_retry(Some(91),now);let retry_at=assistant.call_ai_retry_at;
        assistant.record_call_ai_error("Codex è temporaneamente al completo.");
        assistant.record_call_ai_retry(Some(60),now+Duration::from_secs(1));
        assistant.record_call_ai_retry(None,now+Duration::from_secs(2));
        assert_eq!(assistant.call_ai_retry_at,retry_at);
        let blocked=assistant.request_call_review().unwrap_err();
        assert!(blocked.contains("attesa")&&blocked.contains("non viene inviata"));
        assistant.request_notch_review();assistant.stop_call();
        assert_eq!(assistant.call_ai_retry_at,retry_at);
        assert!(assistant.call_view().suggestion.contains("Attendi"));assert!(!assistant.call_view().can_review);
        assert_eq!(assistant.call_transcript,"New speech remains available for the next question");
        assert!(assistant.text_task.is_none()&&assistant.monitor.is_none()&&assistant.server_start.is_none());
        // Expiry removes only the service gate: explicit AI/audio consent is
        // still required, and no retry is started merely by the clock elapsing.
        assistant.call_ai_retry_at=Instant::now().checked_sub(Duration::from_secs(1));
        let expired=assistant.request_call_review().unwrap_err();assert!(expired.contains("Avvia prima Trascrivi + AI"));
        assert!(assistant.call_view().suggestion.contains("Premi Rispondi per riprovare"));
        assert!(assistant.text_task.is_none()&&assistant.call_session.is_none());
    }
    #[test]
    fn stopping_preserves_numeric_audio_diagnostics_without_call_content() {
        let mut assistant=Assistant::new();assistant.config.call_panel=true;
        assistant.call_transcript="PRIVATE SPOKEN WORDS".into();
        assistant.audio=Some(AudioSnapshot{capture:Some(crate::call_audio::CaptureStatus{
            generation:1,key:2,label:"PRIVATE WINDOW LABEL".into(),pid:30,teams_root:Some((10,20)),output:None,state:crate::call_audio::CapturePhase::Listening,
        }),input_health:crate::call_audio::InputHealth{packets:10,peak_max:123,silent_packets:4,..Default::default()},session_peak_max:Some(456),..Default::default()});
        let info=audio_diagnostics(assistant.audio.as_ref().unwrap());
        assert!(info.contains("sessione 30")&&info.contains("catturato 10"));
        assert!(info.contains("PCM 123")&&info.contains("sorgente 456"));assert!(!info.contains("PRIVATE"));
        assistant.stop_call();assistant.audio=None;
        assert_eq!(assistant.last_audio_diagnostics,info);assert!(assistant.call_view().provider.contains(&info));
    }
    #[test]
    fn every_capture_phase_keeps_the_indicator_visible_even_without_candidates() {
        let mut assistant = Assistant::new(); assistant.config.call_panel = true;
        assistant.manual_call = false;
        for phase in [crate::call_audio::CapturePhase::Starting, crate::call_audio::CapturePhase::Listening, crate::call_audio::CapturePhase::Stopping] {
            assistant.audio = Some(AudioSnapshot { capture: Some(crate::call_audio::CaptureStatus {
                generation: 1, key: 2, label: "Synthetic call".into(), pid: 42, teams_root:None, output:None, state: phase,
            }), ..Default::default() });
            let view = assistant.call_view();
            assert!(view.visible); assert!(view.listening); assert!(!view.can_listen);
        }
    }
    #[test]
    fn stop_retains_the_transcript_panel_and_close_hides_it() {
        let mut assistant = Assistant::new(); assistant.config.call_panel = true;
        assistant.call_transcript = "Synthetic transcript".into();
        assistant.action(OverlayAction::StopCall).unwrap();
        let view = assistant.call_view(); assert!(view.visible); assert!(!view.listening);
        assert_eq!(view.transcript,"Synthetic transcript");
        assistant.action(OverlayAction::CloseCall).unwrap(); assert!(!assistant.call_view().visible);
    }
    #[test]
    fn empty_reader_explains_a_failed_capture_without_opening_controls() {
        let mut assistant=Assistant::new();assistant.config.call_panel=true;assistant.manual_call=true;
        assistant.audio=Some(AudioSnapshot{last_error:Some("Synthetic audio activation failure".into()),..Default::default()});
        let view=assistant.call_view();assert!(view.visible&&!view.listening);
        assert_eq!(view.transcript,"Synthetic audio activation failure");
        assistant.call_transcript="Earlier transcript".into();
        assert_eq!(assistant.call_view().transcript,"Earlier transcript");
    }
    #[test]
    fn manual_reader_explains_monitor_start_failure_with_dashboard_disabled() {
        let mut assistant=Assistant::new();assistant.config.call_panel=true;assistant.manual_call=true;
        assistant.monitor_attempted=true;assistant.monitor_error=Some("Synthetic monitor initialization failure".into());
        let view=assistant.call_view();assert!(view.visible&&!view.can_listen&&!view.listening);
        assert_eq!(view.transcript,"Synthetic monitor initialization failure");
        assert!(view.status.contains("Synthetic monitor initialization failure"));
    }
    #[test]
    fn only_exact_thread_identifiers_become_deep_links() {
        assert!(thread_uri("00000000-0000-4000-8000-000000000001").is_some());
        for bad in ["", "a?prompt=run", "../thread", "00000000-0000-4000-8000-000000000001?x=1", "zzzzzzzz-0000-4000-8000-000000000001"] {
            assert!(thread_uri(bad).is_none());
        }
    }

    #[test]
    fn question_explanations_remain_readable_and_secret_forms_stay_in_codex() {
        let mut assistant = Assistant::new();
        let mut current = thread(Status::WaitingInput, "Context", false);
        current.questions.push(codex_bridge::QuestionRequest {
            key: codex_bridge::AnswerKey { epoch: 1, request_id: codex_bridge::RequestId::Number(42), thread_id: "synthetic".into(), turn_id: "turn".into() },
            item_id: "item".into(), is_blocking: true,
            questions: vec![codex_bridge::Question { id: "choice".into(), header: "Choice".into(), text: "Choose an option".into(),
                options: vec![codex_bridge::QuestionOption { label: "A".into(), description: "Explanation of A".into() }], is_secret: false, allows_other: false }],
        });
        assistant.selected_thread = Some("synthetic".into()); assistant.codex.threads.push(current);
        let view = assistant.dashboard();
        assert!(view.detail.contains("A: Explanation of A"));
        assert_eq!(view.question.unwrap().questions[0].options, ["A"]);
        assistant.codex.threads[0].questions[0].questions[0].is_secret = true;
        let view = assistant.dashboard(); assert!(view.question.is_none());
        assert!(view.approval_notice.unwrap().contains("riservato"));
    }
}
