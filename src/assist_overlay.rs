// Original NotchLite module. SPDX-License-Identifier: Apache-2.0
//! Two opt-in native UI windows. No provider, process, timer or capture starts here.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, VecDeque};
use std::rc::Rc;
use windows::core::{w, Error, PCWSTR, Result};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::Controls::{DRAWITEMSTRUCT, ODS_DISABLED, ODS_FOCUS, ODS_NOFOCUSRECT, ODS_SELECTED, EM_GETFIRSTVISIBLELINE, EM_GETSEL, EM_SETSEL, EM_LINESCROLL, EM_SETLIMITTEXT, EM_SETRECT, EM_SETRECTNP, EM_GETRECT};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{EnableWindow, GetFocus, SetFocus, RegisterHotKey, UnregisterHotKey, MOD_CONTROL, MOD_NOREPEAT, VK_CAPITAL};
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::assist_layout::{self, Monitor, PlacementError, ScreenRect};
use crate::codex_bridge::AnswerKey;
use crate::call_panel_size::{self, SizeDip};
use crate::call_panel_position::{self, PositionDip};
use crate::{theme, worker};

mod render_check;
mod native_rich;
mod native_combo;
mod answer;
mod shell;
pub fn run_render_diagnostic() -> std::result::Result<bool,String> { render_check::run() }

const MAX_ROWS: usize = 128;
const MAX_PROMPTS: usize = 3;
const MAX_ANSWER: usize = 4096;
const MAX_FOLLOWUP: usize = 8192;
const MAX_ACTIONS: usize = 64;
const CLOSE: i32 = 100;
const CONNECTION: i32 = 101;
const USAGE: i32 = 102;
const RESOURCES: i32 = 103;
const THREADS: i32 = 104;
const STATUS: i32 = 105;
const DETAIL: i32 = 106;
const REPLY: i32 = 107;
const SEND: i32 = 108;
const OPEN_CODEX: i32 = 109;
const REFRESH: i32 = 110;
const SHOW_CALL: i32 = 111;
const WORKSPACE: i32 = 112;
const START_SERVER: i32 = 113;
const NEW_CHAT: i32 = 114;
const WORKSPACE_LABEL: i32 = 115;
const QUESTION_LABEL: i32 = 120;
const QUESTION_INPUT: i32 = 130;
const CALL_STATUS: i32 = 200;
const CALL_SCOPE: i32 = 201;
const CALL_PROVIDER: i32 = 202;
const CALL_TARGET: i32 = 203;
const CALL_TRANSCRIPT: i32 = 204;
const CALL_SUGGESTION: i32 = 205;
const CONFIRM: i32 = 206;
const DECLINE: i32 = 207;
const STOP: i32 = 208;
const CALL_CONTEXT: i32 = 209;
const CALL_CONTEXT_LABEL: i32 = 210;
const CONFIRM_AI: i32 = 211;
const CALL_TRANSCRIPT_LABEL: i32 = 212;
const CALL_SUGGESTION_LABEL: i32 = 213;
const CALL_RESIZE: i32 = 214;
const CALL_CONTROLS: i32 = 215;
const CALL_IMPORT: i32 = 219;
const CALL_LANGUAGE: i32 = 221;
const CALL_REVIEW: i32 = 222;
const CALL_SOURCE_LABEL:i32=223;
const CALL_LANGUAGE_LABEL:i32=224;
const CALL_DETAILS:i32=225;
const CALL_ANSWER_TOGGLE:i32=226;
const CALL_VOCABULARY_LABEL:i32=227;
const CALL_VOCABULARY:i32=228;
const REVIEW_HOTKEY_ID: i32 = 0x4e4c;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OverlayConfig {
    pub codex_dashboard: bool,
    pub call_panel: bool,
    pub monitor_device: Option<String>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverlayAvailability { Off, WaitingForSecondary, ChooseSecondary, InsufficientSpace, Ready }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChatRow { pub id: String, pub title: String, pub statuslabel: String, pub attention: bool }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Prompt { pub id: String, pub text: String, pub options: Vec<String> }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionForm { pub key: AnswerKey, pub questions: Vec<Prompt> }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DashboardView {
    pub rows: Vec<ChatRow>, pub selected_id: Option<String>, pub detail: String,
    pub usage: String, pub resources: String, pub connection: String,
    pub question: Option<QuestionForm>, pub can_followup: bool, pub approval_notice: Option<String>,
    pub workspace: String, pub can_start_server: bool, pub can_create_thread: bool, pub can_answer: bool,
}
/// Trusted per-call override; Profile leaves the installed ASR profile unchanged.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CallLanguage { #[default] Profile, Italian, English, Automatic }
impl CallLanguage {
    pub const ALL: [Self;4] = [Self::Profile,Self::Italian,Self::English,Self::Automatic];
    fn from_index(index:isize)->Option<Self>{usize::try_from(index).ok().and_then(|index|Self::ALL.get(index)).copied()}
    pub fn stt_code(self)->Option<&'static str> {match self {Self::Profile=>None,Self::Italian=>Some("it"),Self::English=>Some("en"),Self::Automatic=>Some("auto")}}
    pub fn label(self)->&'static str {match self {Self::Profile=>"Profilo",Self::Italian=>"IT · Italiano",Self::English=>"EN · English",Self::Automatic=>"Auto"}}
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CallTarget { pub key: u64, pub label: String }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CallView {
    pub visible: bool, pub status: String, pub scope: String, pub provider: String,
    pub transcript: String, pub suggestion: String, pub candidates: Vec<CallTarget>,
    pub candidate_key: Option<u64>, pub can_listen: bool, pub listening: bool,
    pub language: CallLanguage,
    pub effective_language: String,
    pub ai_enabled: bool, pub can_review: bool, pub review_pending: bool,
    pub task_busy: bool, pub can_summarize: bool, pub can_translate: bool,
    pub context_revision: u64, pub context_text: String, pub export_text: String,
    pub vocabulary_text: String,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OverlayAction {
    SelectThread(String), SendFollowup { thread_id: String, text: String },
    AnswerQuestion { key: AnswerKey, answers: BTreeMap<String, Vec<String>> },
    OpenCodex { thread_id: String }, Refresh, ShowCallPanel,
    StartSharedServer, CreateThread { workspace: String },
    ConfirmCall { candidate_key: u64, context: String, vocabulary: String, with_ai: bool, language: CallLanguage }, DeclineCall { candidate_key: u64 }, StopCall,
    SelectCallTarget { target_key: u64 }, SelectCallLanguage { language: CallLanguage }, CloseDashboard, CloseCall,
    SummarizeCall { context: String }, TranslateCall { english: bool, context: String },
    ImportCallContext { text: String }, CallToolNotice(String), RequestCallReview,
}

thread_local! {
    static WINDOWS: RefCell<Vec<HWND>> = const { RefCell::new(Vec::new()) };
    static QUITTING: Cell<bool> = const { Cell::new(false) };
    static TOPOLOGY_DIRTY: Cell<bool> = const { Cell::new(false) };
}

/// Called from the monitor selector action, never from painting or idle polling.
pub fn secondary_devices() -> Result<Vec<String>> { Ok(secondary_device_names(enumerate_monitors()?)) }

fn secondary_device_names(monitors: Vec<Monitor>) -> Vec<String> {
    let mut devices: Vec<_> = monitors.into_iter().filter(|monitor| !monitor.primary).map(|monitor| monitor.device).collect();
    devices.sort_unstable(); devices.dedup(); devices
}

/// The coordinator consumes this before its availability guard and refreshes
/// its own worker lifecycle together with window placement.
pub fn take_topology_dirty() -> bool { TOPOLOGY_DIRTY.with(|flag| flag.replace(false)) }

/// Process-exit cleanup; independent of any App or OverlayManager borrow.
pub fn shutdown_all() {
    QUITTING.with(|flag| flag.set(true));
    let windows = WINDOWS.with(|items| std::mem::take(&mut *items.borrow_mut()));
    for hwnd in windows { unsafe { let _ = DestroyWindow(hwnd); } }
}

/// Call before TranslateMessage/DispatchMessage for native Tab/Shift+Tab routing.
pub fn translate_message(message: &MSG) -> bool {
    if message.message==WM_HOTKEY {return false;}
    let windows = WINDOWS.with(|items| items.borrow().clone());
    for hwnd in windows {
        unsafe {
            if message.message==WM_KEYDOWN&&message.wParam.0==0x1b
                &&(message.hwnd==hwnd||IsChild(hwnd,message.hwnd).as_bool()){
                if let Some(state)=(GetWindowLongPtrW(hwnd,GWLP_USERDATA)as *const WindowState).as_ref(){
                    if state.pointer.get().is_some(){SendMessageW(hwnd,WM_CANCELMODE,WPARAM(0),LPARAM(0));return true;}
                }
            }
            if IsWindowVisible(hwnd).as_bool()
                && (message.hwnd == hwnd || IsChild(hwnd, message.hwnd).as_bool())
                && IsDialogMessageW(hwnd, message).as_bool() { return true; }
        }
    }
    false
}

struct ActionQueue { actions: RefCell<VecDeque<OverlayAction>>, wake: Cell<HWND> }
impl ActionQueue {
    fn push(&self, action: OverlayAction) -> bool {
        let Ok(mut actions) = self.actions.try_borrow_mut() else { return false };
        if matches!(action,OverlayAction::RequestCallReview) && actions.iter().any(|queued| matches!(queued,OverlayAction::RequestCallReview|OverlayAction::StopCall|OverlayAction::CloseCall)) {return false;}
        let critical = matches!(action, OverlayAction::StopCall | OverlayAction::CloseCall | OverlayAction::CloseDashboard);
        if matches!(action, OverlayAction::StopCall) {
            actions.retain(|a| !matches!(a, OverlayAction::ConfirmCall { .. } | OverlayAction::DeclineCall { .. } | OverlayAction::SelectCallTarget { .. } | OverlayAction::SelectCallLanguage { .. } | OverlayAction::StopCall | OverlayAction::RequestCallReview | OverlayAction::SummarizeCall { .. } | OverlayAction::TranslateCall { .. }));
        }
        if actions.len() >= MAX_ACTIONS { if critical { actions.pop_back(); } else { return false; } }
        if matches!(action, OverlayAction::StopCall) { actions.push_front(action); } else { actions.push_back(action); }
        drop(actions);
        self.wake(); true
    }
    fn wake(&self) {
        let hwnd = self.wake.get();
        if !hwnd.is_invalid() { unsafe { let _ = PostMessageW(hwnd, worker::WM_APP_WAKE, WPARAM(0), LPARAM(0)); } }
    }
}

pub struct OverlayManager {
    config: OverlayConfig, dashboard: Option<OverlayWindow>, call: Option<OverlayWindow>,
    dashboard_view: DashboardView, call_view: CallView, queue: Option<Rc<ActionQueue>>,
    wake: HWND, availability: OverlayAvailability, dashboard_closed: bool,
    suppressed_call: Option<Option<u64>>, auto_device: Option<String>,
    call_size: Option<Rc<CallResizeState>>,
}

impl Default for OverlayManager { fn default() -> Self { Self::new() } }
impl OverlayManager {
    pub fn new() -> Self {
        Self { config: OverlayConfig::default(), dashboard: None, call: None,
            dashboard_view: DashboardView::default(), call_view: CallView::default(), queue: None,
            wake: HWND::default(), availability: OverlayAvailability::Off, dashboard_closed: false,
            suppressed_call: None, auto_device: None, call_size: None }
    }
    pub fn set_wake_window(&mut self, hwnd: HWND) {
        self.wake = hwnd;
        if let Some(queue) = &self.queue { queue.wake.set(hwnd); }
    }
    pub fn sync(&mut self, config: OverlayConfig) -> Result<OverlayAvailability> {
        if config.codex_dashboard != self.config.codex_dashboard { self.dashboard_closed = false; }
        if config.call_panel != self.config.call_panel { self.suppressed_call = None; }
        if self.reset_manual_position_on_monitor_change(config.monitor_device.as_deref()) {
            if let Some(size)=&self.call_size {
                size.position_failed.set(call_panel_position::save(None).is_err());
            }
        }
        self.config = config;
        if !self.config.codex_dashboard { self.dashboard = None; self.dashboard_view = DashboardView::default(); }
        if !self.config.call_panel {
            if self.call_view.listening { self.enqueue(OverlayAction::StopCall); }
            self.call = None; self.call_view = CallView::default();
        }
        let result = (|| {
            // Apply before placement can show an existing window again.
            for window in [&self.dashboard, &self.call].into_iter().flatten() { window.apply_capture_policy()?; }
            self.refresh_placement()?;
            for window in [&self.dashboard, &self.call].into_iter().flatten() { window.palette_changed()?; }
            Ok(self.availability)
        })();
        if result.is_err() { self.close_after_error(); }
        result
    }
    fn reset_manual_position_on_monitor_change(&mut self,device:Option<&str>)->bool {
        if device==self.config.monitor_device.as_deref(){return false;}
        self.auto_device=None;
        // Explicit settings selection can recover an unplugged saved display;
        // topology refreshes and unchanged settings retain the chosen identity.
        if let Some(size)=&self.call_size {
            size.position.replace(None);size.position_changed.set(false);
        }
        true
    }
    pub fn display_changed(&mut self) -> Result<OverlayAvailability> {
        // Hide before enumeration so an unplugged display cannot become a
        // request to move the panels onto Windows' automatic primary fallback.
        for window in [&self.dashboard, &self.call].into_iter().flatten() { window.hide(); }
        let result = (|| {
            for window in [&self.dashboard, &self.call].into_iter().flatten() { window.apply_capture_policy()?; }
            self.refresh_placement()?;
            Ok(self.availability)
        })();
        if result.is_err() { self.close_after_error(); }
        result
    }
    pub fn apply_dashboard(&mut self, view: DashboardView) {
        if !self.config.codex_dashboard { return; }
        self.prune_closed();
        self.dashboard_view = bounded_dashboard(view);
        if let Some(window) = &self.dashboard { window.dashboard(&self.dashboard_view); }
    }
    pub fn apply_call(&mut self, view: CallView) {
        if !self.config.call_panel { return; }
        self.prune_closed();
        self.call_view = bounded_call(view);
        if !self.call_view.visible {
            // A completed/dismissed occurrence must not suppress a later call
            // that reuses the same process and WASAPI session identity.
            self.suppressed_call = None;
            if self.call_view.listening { self.enqueue(OverlayAction::StopCall); }
            self.call = None;
        } else if self.suppressed_call != Some(self.call_view.candidate_key) && self.call.is_none() {
            // The coordinator owns availability and provider lifetimes.
            let queue = self.queue.get_or_insert_with(|| Rc::new(ActionQueue { actions: RefCell::new(VecDeque::new()), wake: Cell::new(self.wake) }));
            mark_topology_dirty(queue);
        }
        if let Some(window) = &self.call { window.call(&self.call_view); }
    }
    pub fn drain_actions(&mut self) -> Vec<OverlayAction> {
        self.prune_closed();
        let actions: Vec<_> = self.queue.as_ref().map(|queue| queue.actions.borrow_mut().drain(..).collect()).unwrap_or_default();
        if actions.iter().any(|a| matches!(a, OverlayAction::ShowCallPanel)) { self.suppressed_call = None; }
        actions
    }
    pub fn shutdown(&mut self) {
        if self.call_view.listening { self.enqueue(OverlayAction::StopCall); }
        self.dashboard = None; self.call = None;
        self.config = OverlayConfig::default(); self.dashboard_view = DashboardView::default(); self.call_view = CallView::default();
        self.auto_device = None; self.availability = OverlayAvailability::Off;
    }
    fn enqueue(&mut self, action: OverlayAction) {
        let queue = self.queue.get_or_insert_with(|| Rc::new(ActionQueue { actions: RefCell::new(VecDeque::new()), wake: Cell::new(self.wake) }));
        queue.push(action);
    }
    fn close_after_error(&mut self) {
        // The coordinator has already revoked capture before a settings/display
        // transition. Keep a Stop action as a backstop for other callers.
        if self.call_view.listening || self.call.is_some() { self.enqueue(OverlayAction::StopCall); }
        for window in [&self.dashboard, &self.call].into_iter().flatten() { window.hide(); }
        self.dashboard = None; self.call = None;
        self.dashboard_view = DashboardView::default(); self.call_view = CallView::default();
        self.availability = OverlayAvailability::Off;
    }
    fn prune_closed(&mut self) {
        if self.dashboard.as_ref().is_some_and(|w| w.state.destroyed.get()) { self.dashboard = None; self.dashboard_closed = true; }
        if self.call.as_ref().is_some_and(|w| w.state.destroyed.get()) {
            self.suppressed_call = Some(self.call_view.candidate_key); self.call = None;
        }
    }
    fn unavailable(&mut self, reason: PlacementError) {
        if self.call_view.listening || self.call.is_some() { self.enqueue(OverlayAction::StopCall); }
        self.dashboard = None; self.call = None;
        self.availability = match reason {
            PlacementError::MissingSecondary => OverlayAvailability::WaitingForSecondary,
            PlacementError::ChooseSecondary => OverlayAvailability::ChooseSecondary,
            _ => OverlayAvailability::InsufficientSpace,
        };
    }
    fn refresh_placement(&mut self) -> Result<()> {
        self.prune_closed();
        if !self.config.codex_dashboard && !self.config.call_panel { self.shutdown(); return Ok(()); }
        // Native move/size loops continue dispatching messages. Transcript/view
        // refresh must not overwrite the in-progress destination with the last
        // saved display. Real topology events clear sizing before reaching here.
        if self.call.as_ref().and_then(|w|w.state.resize.as_ref()).is_some_and(|s|s.sizing.get()) {
            return Ok(());
        }
        let monitors = match enumerate_monitors() {
            Ok(monitors) => monitors,
            Err(error) => { self.unavailable(PlacementError::MissingSecondary); return Err(error); }
        };
        let requested = self.config.monitor_device.as_deref().or(self.auto_device.as_deref());
        let anchor = assist_layout::select_secondary(&monitors, requested).cloned();
        if self.config.monitor_device.is_none() {
            if let Ok(monitor) = &anchor { self.auto_device = Some(monitor.device.clone()); }
        }
        let dashboard = self.config.codex_dashboard && !self.dashboard_closed;
        let call = self.config.call_panel && self.call_view.visible && self.suppressed_call != Some(self.call_view.candidate_key);
        if !call { self.call = None; }
        if !dashboard && !call { self.availability = OverlayAvailability::Ready; return Ok(()); }
        let main = self.owned_main_bounds()?;
        // Keep the original display identity. Explicit manual placement is the
        // only route onto a primary display; unplugging never selects a fallback.
        let mut areas = Vec::new();
        for monitor in &monitors {
            if let Ok(work) = assist_layout::work_below_main(monitor.work, main) {
                areas.push(Monitor { work, ..monitor.clone() });
            }
        }
        if call && self.call_size.is_none() {
            let state=CallResizeState::new(call_panel_size::load(),monitors.first().map(|m|m.work).unwrap_or(main));
            state.position.replace(call_panel_position::load());self.call_size=Some(Rc::new(state));
        }
        let anchor_area = anchor.as_ref().ok().and_then(|a|areas.iter().find(|m|m.device==a.device)).cloned();
        let saved_device = self.call_size.as_ref().and_then(|size|size.position.borrow().as_ref().map(|p|p.device.clone()));
        let call_monitor = if let Some(device)=saved_device.as_deref() {
            areas.iter().find(|m|m.device==device).cloned()
        } else { anchor_area.clone() };
        if dashboard && anchor_area.is_none() || call && call_monitor.is_none() {
            self.unavailable(anchor.err().unwrap_or(PlacementError::MissingSecondary));return Ok(());
        }
        let queue = Rc::clone(self.queue.get_or_insert_with(|| Rc::new(ActionQueue { actions: RefCell::new(VecDeque::new()), wake: Cell::new(self.wake) })));
        if dashboard && self.dashboard.is_none() { self.dashboard = Some(OverlayWindow::create(Kind::Dashboard, anchor_area.as_ref().unwrap().work, Rc::clone(&queue), None)?); }
        if let Some(size) = &self.call_size {
            size.anchor.replace(anchor_area.clone());size.monitors.replace(areas);
            if let Some(monitor)=&call_monitor {size.work.set(monitor.work);*size.device.borrow_mut()=monitor.device.clone();}
            size.dashboard.set(self.dashboard.as_ref().map(|window| window.hwnd).unwrap_or_default());
        }
        if call && self.call.is_none() { self.call = Some(OverlayWindow::create(Kind::Call, call_monitor.as_ref().unwrap().work, queue, self.call_size.clone())?); }
        // Each window can now have a different DPI. Correct each independently
        // after the initial hidden placement, without confusing a user move with
        // a real display-topology change.
        let mut placement_error=None;
        'windows: for window in [&self.dashboard,&self.call].into_iter().flatten() {
            let monitor=if window.state.kind==Kind::Call {call_monitor.as_ref().unwrap()} else {anchor_area.as_ref().unwrap()};
            let mut dpi=unsafe{GetDpiForWindow(window.hwnd)}.max(96);
            for _ in 0..2 {
                let size=self.call_size.as_ref();
                let preferred=size.map(|s|s.preferred.get()).unwrap_or_default();
                let preferred=assist_layout::call_display_size(preferred,self.call.as_ref().is_some_and(|call|call.state.call_controls.get()));
                let floating=window.state.kind==Kind::Call&&size.is_some_and(|s|s.manual());
                let share=dashboard&&call&&!size.is_some_and(|s|s.manual());
                let layout=match panel_layout(monitor.work,dpi,
                    window.state.kind==Kind::Dashboard||share,
                    window.state.kind==Kind::Call||share,preferred,floating) {
                    Ok(layout)=>layout,Err(error)=>{placement_error=Some(error);break 'windows;}
                };
                let rect=if window.state.kind==Kind::Call {layout.call} else {layout.dashboard};
                if let Some(rect)=rect {
                    if !window.state.resize.as_ref().is_some_and(|s|s.sizing.get()) {
                        let rect=window.state.resize.as_ref().map_or(rect,|s|s.place(rect,dpi));window.position(rect,dpi)?;
                    }
                }
                let actual=unsafe{GetDpiForWindow(window.hwnd)};
                if actual==0||actual==dpi {break;}dpi=actual;
            }
        }
        if let Some(error)=placement_error {self.unavailable(error);return Ok(());}
        if let Some(window) = &self.dashboard { window.dashboard(&self.dashboard_view); window.show(); }
        if let Some(window) = &self.call { window.call(&self.call_view); window.show(); }
        self.availability = OverlayAvailability::Ready;
        Ok(())
    }
    fn owned_main_bounds(&self) -> Result<ScreenRect> {
        if self.wake.is_invalid() { return Err(Error::new(E_FAIL, "Main notch window is unavailable")); }
        let mut owner = 0;
        if unsafe { GetWindowThreadProcessId(self.wake, Some(&mut owner)) } == 0
            || owner != unsafe { GetCurrentProcessId() } {
            return Err(Error::new(E_FAIL, "Main notch window is no longer owned by this app"));
        }
        let mut rect = RECT::default();
        unsafe { GetWindowRect(self.wake, &mut rect)?; }
        Ok(ScreenRect { left: rect.left, top: rect.top, right: rect.right, bottom: rect.bottom })
    }
}
impl Drop for OverlayManager { fn drop(&mut self) { self.shutdown(); } }

pub(crate) fn enumerate_monitors() -> Result<Vec<Monitor>> {
    unsafe extern "system" fn collect(monitor: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM) -> BOOL {
        let mut info = MONITORINFOEXW::default(); info.monitorInfo.cbSize = std::mem::size_of::<MONITORINFOEXW>() as u32;
        if !GetMonitorInfoW(monitor, &mut info as *mut MONITORINFOEXW as *mut MONITORINFO).as_bool() { return false.into(); }
        let Some(items) = (data.0 as *mut Vec<Monitor>).as_mut() else { return false.into() };
        let length = info.szDevice.iter().position(|&c| c == 0).unwrap_or(info.szDevice.len());
        let work = info.monitorInfo.rcWork;
        items.push(Monitor { device: String::from_utf16_lossy(&info.szDevice[..length]), primary: info.monitorInfo.dwFlags & MONITORINFOF_PRIMARY != 0,
            work: ScreenRect { left: work.left, top: work.top, right: work.right, bottom: work.bottom } });
        true.into()
    }
    let mut monitors = Vec::new();
    unsafe { EnumDisplayMonitors(None, None, Some(collect), LPARAM((&mut monitors as *mut Vec<Monitor>) as isize)).ok()?; }
    Ok(monitors)
}

fn mark_topology_dirty(queue: &ActionQueue) {
    if !TOPOLOGY_DIRTY.with(|flag| flag.replace(true)) { queue.wake(); }
}

fn bounded(value: &str, max: usize) -> String {
    value.chars().take(max).map(|c| if c == '\0' { '\u{FFFD}' } else { c }).collect()
}
fn bounded_dashboard(mut view: DashboardView) -> DashboardView {
    let selected = view.rows.iter().find(|r| Some(&r.id) == view.selected_id.as_ref()).cloned();
    view.rows.truncate(MAX_ROWS);
    if let Some(selected) = selected { if !view.rows.iter().any(|r| r.id == selected.id) { view.rows.pop(); view.rows.push(selected); } }
    view.detail = bounded(&view.detail, 65536); view.usage = bounded(&view.usage, 4096);
    view.resources = bounded(&view.resources, 4096); view.connection = bounded(&view.connection, 2048);
    view.workspace = bounded(&view.workspace, 2048);
    for row in &mut view.rows { row.title = bounded(&row.title, 160); row.statuslabel = bounded(&row.statuslabel, 160); }
    view
}
fn bounded_call(mut view: CallView) -> CallView {
    view.status = bounded(&view.status, 2048); view.scope = bounded(&view.scope, 2048); view.provider = bounded(&view.provider, 2048);
    view.context_text = bounded(&view.context_text, 2048); view.export_text = bounded(&view.export_text, 131072);
    view.transcript = bounded(&view.transcript, 65536); view.suggestion = bounded(&view.suggestion, 32768);
    view.candidates.truncate(64); for candidate in &mut view.candidates { candidate.label = bounded(&candidate.label, 256); }
    view
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind { Dashboard, Call }
fn custom_call_frame(kind:Kind,graphite:bool,high_contrast:bool)->bool {
    kind==Kind::Call&&graphite&&!high_contrast
}
fn overlay_style(kind:Kind,graphite:bool,high_contrast:bool)->WINDOW_STYLE {
    WS_POPUP|WS_CLIPCHILDREN|if kind==Kind::Dashboard{WS_BORDER}
        else if custom_call_frame(kind,graphite,high_contrast){WINDOW_STYLE(0)}else{WS_THICKFRAME}
}
fn call_extended_style(current:u32,custom:bool)->u32 {
    if custom{(current&!(WS_EX_WINDOWEDGE.0|WS_EX_CLIENTEDGE.0|WS_EX_STATICEDGE.0|WS_EX_DLGMODALFRAME.0))|WS_EX_LAYERED.0}
    else{current&!WS_EX_LAYERED.0}
}
fn initialize_call_composition(hwnd:HWND,custom:bool)->Result<()>{
    if custom{unsafe{SetLayeredWindowAttributes(hwnd,COLORREF(0),255,LWA_ALPHA)?;}}
    crate::window_policy::apply(hwnd)?;
    if custom&&crate::window_policy::current().exclude_capture{
        // The layered candidate supports documented readback. Do not expose a
        // protected call panel if Windows cannot confirm the exact policy.
        let mut affinity=0;unsafe{GetWindowDisplayAffinity(hwnd,&mut affinity)?;}
        if affinity!=WDA_EXCLUDEFROMCAPTURE.0{return Err(Error::new(E_FAIL,"Esclusione dalla cattura della capsula non verificata"));}
    }
    Ok(())
}
fn apply_shell_style(hwnd:HWND,state:&WindowState)->Result<()>{
    if state.kind!=Kind::Call{return Ok(());}
    let result=unsafe{apply_shell_style_inner(hwnd,state)};
    state.presentation_ready.set(result.is_ok());
    if result.is_err(){
        // Some theme/composition notifications have no Result caller. Revoke
        // and hide here; periodic placement must not show an unready panel.
        shell::revoke(hwnd,state);reset_review_hotkey(hwnd,state);
        unsafe{let _=ShowWindow(hwnd,SW_HIDE);}
        state.queue.push(OverlayAction::StopCall);
        state.queue.push(OverlayAction::CallToolNotice("Presentazione della capsula non disponibile: ascolto fermato.".into()));
    }
    result
}
unsafe fn apply_shell_style_inner(hwnd:HWND,state:&WindowState)->Result<()>{
    let custom=custom_call_frame(state.kind,theme::graphite(),state.paint.borrow().high_contrast);
    let current=GetWindowLongPtrW(hwnd,GWL_STYLE)as u32;
    let style=(current&!(WS_CAPTION.0|WS_THICKFRAME.0))|overlay_style(state.kind,theme::graphite(),state.paint.borrow().high_contrast).0;
    let ex=GetWindowLongPtrW(hwnd,GWL_EXSTYLE)as u32;
    let new_ex=call_extended_style(ex,custom);
    let changed=style!=current||new_ex!=ex;
    if changed{
        shell::finish(hwnd,state,false)?;
        for(index,value)in [(GWL_STYLE,style),(GWL_EXSTYLE,new_ex)]{
            SetLastError(ERROR_SUCCESS);
            if SetWindowLongPtrW(hwnd,index,value as isize)==0&&GetLastError()!=ERROR_SUCCESS{return Err(Error::from_win32());}
        }
    }
    initialize_call_composition(hwnd,custom)?;
    if changed{
        SetWindowPos(hwnd,None,0,0,0,0,SWP_FRAMECHANGED|SWP_NOMOVE|SWP_NOSIZE|SWP_NOZORDER|SWP_NOACTIVATE)?;
        let _=RedrawWindow(hwnd,None,None,RDW_ERASE|RDW_INVALIDATE|RDW_FRAME|RDW_ALLCHILDREN);
    }
    Ok(())
}
enum Content { Dashboard(DashboardView), Call(CallView) }
#[derive(Clone)]
struct CallGesture {
    rect: ScreenRect, work: ScreenRect, device: String, preferred: SizeDip,
    position: Option<PositionDip>, changed: bool, position_changed: bool,
    dashboard: Option<(HWND,ScreenRect)>,
}
impl CallGesture {
    fn dashboard_to_restore(&self,current:Option<HWND>)->Option<(HWND,ScreenRect)> {
        self.dashboard.filter(|(peer,_)|Some(*peer)==current)
    }
}
struct CallResizeState {
    preferred: Cell<SizeDip>, work: Cell<ScreenRect>, dashboard: Cell<HWND>,
    sizing: Cell<bool>, changed: Cell<bool>, save_failed: Cell<bool>,
    position: RefCell<Option<PositionDip>>, device: RefCell<String>, moving:Cell<bool>,
    position_changed:Cell<bool>, position_failed:Cell<bool>,
    monitors:RefCell<Vec<Monitor>>, anchor:RefCell<Option<Monitor>>, placing:Cell<bool>,
    gesture:RefCell<Option<CallGesture>>,
}
impl CallResizeState {
    fn new(preferred: SizeDip, work: ScreenRect) -> Self {
        Self { preferred: Cell::new(preferred), work: Cell::new(work), dashboard: Cell::new(HWND::default()),
            sizing: Cell::new(false), changed: Cell::new(false), save_failed: Cell::new(false),
            position:RefCell::new(None),device:RefCell::new(String::new()),moving:Cell::new(false),position_changed:Cell::new(false),position_failed:Cell::new(false),
            monitors:RefCell::new(Vec::new()),anchor:RefCell::new(None),placing:Cell::new(false),gesture:RefCell::new(None) }
    }
    fn snapshot(&self, rect:ScreenRect,dashboard:Option<(HWND,ScreenRect)>)->CallGesture {
        CallGesture { rect,work:self.work.get(),device:self.device.borrow().clone(),preferred:self.preferred.get(),
            position:self.position.borrow().clone(),changed:self.changed.get(),position_changed:self.position_changed.get(),dashboard }
    }
    fn restore(&self,gesture:&CallGesture) {
        self.work.set(gesture.work);self.device.replace(gesture.device.clone());self.preferred.set(gesture.preferred);
        self.position.replace(gesture.position.clone());self.changed.set(gesture.changed);self.position_changed.set(gesture.position_changed);
    }
    fn begin_gesture(&self,rect:ScreenRect,dashboard:Option<(HWND,ScreenRect)>) {
        self.gesture.replace(Some(self.snapshot(rect,dashboard)));self.sizing.set(true);self.moving.set(false);
    }
    fn take_gesture(&self)->Option<CallGesture> {
        let active=self.sizing.replace(false);self.moving.set(false);
        let gesture=self.gesture.borrow_mut().take();if active {gesture}else{None}
    }
    fn cancel_gesture(&self) {
        if let Some(gesture)=self.take_gesture(){self.restore(&gesture);}
    }
    fn restore_if_unchanged(&self,gesture:&CallGesture,actual:ScreenRect)->bool {
        if actual!=gesture.rect{return false;}
        // Native Escape restores the physical rectangle. Preserve the desired
        // logical size too: the initial rectangle may already be monitor-fitted.
        self.restore(gesture);true
    }
    fn manual(&self)->bool {self.position.borrow().as_ref().is_some_and(|position|position.device==*self.device.borrow())}
    fn place(&self,rect:ScreenRect,dpi:u32)->ScreenRect {
        self.position.borrow().as_ref().and_then(|position|call_panel_position::place(position,&self.device.borrow(),self.work.get(),dpi,rect.width(),rect.height())).unwrap_or(rect)
    }
    fn remember(&self,rect:ScreenRect,dpi:u32){
        if let Some(position)=call_panel_position::from_rect(&self.device.borrow(),self.work.get(),dpi,rect){
            if self.position.borrow().as_ref()!=Some(&position){self.position.replace(Some(position));self.position_changed.set(true);}
        }
    }
    fn persist(&self, hwnd: HWND) {
        if render_check::record_layout_persist(){self.changed.set(false);self.position_changed.set(false);return;}
        if self.changed.replace(false)||self.save_failed.get(){self.save_failed.set(call_panel_size::save(self.preferred.get()).is_err());}
        if self.position_changed.replace(false)||self.position_failed.get(){self.position_failed.set(call_panel_position::save(self.position.borrow().as_ref()).is_err());}
        set_text(hwnd, if self.save_failed.get()||self.position_failed.get(){"NotchLite · Assistente call · layout non salvato"}else{"NotchLite · Assistente call"});
    }
    fn dashboard_window(&self) -> Option<HWND> {
        let hwnd = self.dashboard.get();
        if owned_dashboard(hwnd) { Some(hwnd) } else { self.dashboard.set(HWND::default()); None }
    }
}

fn owned_dashboard(hwnd: HWND) -> bool {
    if hwnd.is_invalid() || !WINDOWS.with(|items| items.borrow().contains(&hwnd)) { return false; }
    let mut owner = 0;
    if unsafe { GetWindowThreadProcessId(hwnd, Some(&mut owner)) } == 0 || owner != unsafe { GetCurrentProcessId() } { return false; }
    // Registry membership and PID are checked before dereferencing our stable USERDATA box.
    unsafe { (GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const WindowState).as_ref() }
        .is_some_and(|state| state.kind == Kind::Dashboard && !state.destroyed.get())
}

fn clear_dashboard_peer(closed: HWND) {
    let windows = WINDOWS.with(|items| items.borrow().clone());
    for hwnd in windows {
        let mut owner = 0;
        if unsafe { GetWindowThreadProcessId(hwnd, Some(&mut owner)) } == 0 || owner != unsafe { GetCurrentProcessId() } { continue; }
        if let Some(state) = unsafe { (GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const WindowState).as_ref() } {
            if let Some(size) = &state.resize { if size.dashboard.get() == closed { size.dashboard.set(HWND::default()); } }
        }
    }
}
struct PaintResources { font: HFONT, heading: HFONT, body:HFONT, question:HFONT, form:HFONT, label:HFONT, status:HFONT, key:HFONT, background: HBRUSH, input: HBRUSH, card: HBRUSH, well: HBRUSH, highlight: HBRUSH,
    heading_metrics:TEXTMETRICW,label_metrics:TEXTMETRICW,status_metrics:TEXTMETRICW,
    bg: COLORREF, fg: COLORREF, accent: COLORREF, accent_fg: COLORREF, input_bg: COLORREF, card_bg: COLORREF, well_bg: COLORREF, border_color: COLORREF, high_contrast:bool }
impl PaintResources {
    fn new(dpi: u32, kind: Kind) -> Result<Self> {
        let contrast=kind==Kind::Call && crate::assist_glass::high_contrast();
        let bg = if contrast {COLORREF(unsafe{GetSysColor(COLOR_WINDOW)})} else {color(theme::bg(), theme::bg())};
        let fg = if contrast {COLORREF(unsafe{GetSysColor(COLOR_WINDOWTEXT)})} else {color(theme::text(), theme::bg())};
        let input_bg = if contrast {bg} else {color(if kind == Kind::Call { theme::card() } else { theme::card_hover() }, theme::bg())};
        let accent = if contrast {COLORREF(unsafe{GetSysColor(COLOR_HIGHLIGHT)})} else {color(theme::accent(), theme::bg())};
        let accent_fg = if contrast {COLORREF(unsafe{GetSysColor(COLOR_HIGHLIGHTTEXT)})} else {bg};
        let graphite_call=kind==Kind::Call&&theme::graphite()&&!contrast;
        let bg=if graphite_call{crate::assist_style::BODY}else{bg};let fg=if graphite_call{crate::assist_style::TEXT}else{fg};
        let input_bg=if graphite_call{crate::assist_style::BODY}else{input_bg};let accent=if graphite_call{crate::assist_style::ACCENT}else{accent};
        let accent_fg=if graphite_call{bg}else{accent_fg};
        let family=if kind==Kind::Call{crate::assist_style::font_family()}else{w!("Segoe UI")};
        let font = unsafe { CreateFontW(-scale(if kind == Kind::Call { crate::assist_style::UI_DIP } else { 13 }, dpi), 0, 0, 0, FW_NORMAL.0 as i32, 0, 0, 0,
            DEFAULT_CHARSET.0 as u32, OUT_DEFAULT_PRECIS.0 as u32, CLIP_DEFAULT_PRECIS.0 as u32,
            CLEARTYPE_QUALITY.0 as u32, DEFAULT_PITCH.0 as u32, family) };
        if font.is_invalid() { return Err(Error::new(E_FAIL, "Cannot create overlay font")); }
        let heading = unsafe { CreateFontW(-scale(if kind == Kind::Call { crate::assist_style::TITLE_DIP } else { 13 }, dpi), 0, 0, 0, FW_SEMIBOLD.0 as i32, 0, 0, 0,
            DEFAULT_CHARSET.0 as u32, OUT_DEFAULT_PRECIS.0 as u32, CLIP_DEFAULT_PRECIS.0 as u32,
            CLEARTYPE_QUALITY.0 as u32, DEFAULT_PITCH.0 as u32, family) };
        let create_text=|dip:i32,weight:i32|unsafe{CreateFontW(-scale(dip,dpi),0,0,0,weight,0,0,0,DEFAULT_CHARSET.0 as u32,OUT_DEFAULT_PRECIS.0 as u32,CLIP_DEFAULT_PRECIS.0 as u32,CLEARTYPE_QUALITY.0 as u32,DEFAULT_PITCH.0 as u32,family)};
        let body=if kind==Kind::Call{create_text(crate::assist_style::BODY_DIP,FW_NORMAL.0 as i32)}else{HFONT::default()};
        let question=if kind==Kind::Call{create_text(17,FW_NORMAL.0 as i32)}else{HFONT::default()};
        let form=if kind==Kind::Call{create_text(crate::assist_style::FORM_DIP,FW_NORMAL.0 as i32)}else{HFONT::default()};
        let label=if kind==Kind::Call{create_text(crate::assist_style::LABEL_DIP,FW_MEDIUM.0 as i32)}else{HFONT::default()};
        let status=if kind==Kind::Call{create_text(13,FW_NORMAL.0 as i32)}else{HFONT::default()};
        let key=if kind==Kind::Call{create_text(11,FW_MEDIUM.0 as i32)}else{HFONT::default()};
        let card_bg=if graphite_call{crate::assist_style::CARD}else{input_bg};
        let well_bg=if graphite_call{crate::assist_style::SURFACE}else{input_bg};
        let background = unsafe { CreateSolidBrush(bg) }; let input = unsafe { CreateSolidBrush(input_bg) };
        let card=unsafe{CreateSolidBrush(card_bg)};let well=unsafe{CreateSolidBrush(well_bg)};
        let border_color = if contrast {fg} else if graphite_call{crate::assist_style::BORDER}else{color(theme::border(), theme::bg())};
        let highlight = unsafe { CreateSolidBrush(accent) };
        let mut resources = Self { font, heading, body, question, form, label, status, key, background, input, card, well, highlight, bg, fg, accent, accent_fg, input_bg, card_bg, well_bg, border_color, high_contrast:contrast,heading_metrics:TEXTMETRICW::default(),label_metrics:TEXTMETRICW::default(),status_metrics:TEXTMETRICW::default() };
        if (kind==Kind::Call&&(body.is_invalid()||question.is_invalid()||form.is_invalid()||label.is_invalid()||status.is_invalid()||key.is_invalid())) || heading.is_invalid() || background.is_invalid() || input.is_invalid() || card.is_invalid() || well.is_invalid() || highlight.is_invalid() { return Err(Error::new(E_FAIL, "Cannot create overlay resources")); }
        if kind==Kind::Call{resources.heading_metrics=measure_font(heading)?;resources.label_metrics=measure_font(label)?;resources.status_metrics=measure_font(status)?;}
        Ok(resources)
    }
}
fn measure_font(font:HFONT)->Result<TEXTMETRICW>{unsafe{
    let dc=CreateCompatibleDC(None);if dc.is_invalid(){return Err(Error::new(E_FAIL,"Cannot measure call font"));}
    let previous=SelectObject(dc,HGDIOBJ(font.0));let mut metrics=TEXTMETRICW::default();
    let measured=!previous.is_invalid()&&GetTextMetricsW(dc,&mut metrics).as_bool();
    SelectObject(dc,previous);let _=DeleteDC(dc);
    if measured{Ok(metrics)}else{Err(Error::new(E_FAIL,"Cannot read call font metrics"))}
}}
fn baseline_rect(slot:ScreenRect,baseline:i32,metrics:TEXTMETRICW)->RECT{
    let top=baseline-metrics.tmAscent;RECT{left:slot.left,top,right:slot.right,bottom:top+metrics.tmHeight}
}
fn control_font(paint:&PaintResources,id:i32,kind:Kind)->HFONT{
    if id==99{return paint.heading;}
    if kind==Kind::Call{
        if matches!(id,CALL_STATUS|CALL_PROVIDER){return paint.status;}
        if id==CALL_SCOPE{return paint.font;}
        if matches!(id,CALL_TARGET|CALL_LANGUAGE|CALL_CONTEXT|CALL_VOCABULARY){return paint.form;}
        if id==CALL_TRANSCRIPT{return paint.question;}
        if id==CALL_SUGGESTION{return paint.body;}
        if matches!(id,CALL_TRANSCRIPT_LABEL|CALL_SUGGESTION_LABEL|CALL_SOURCE_LABEL|CALL_LANGUAGE_LABEL|CALL_CONTEXT_LABEL|CALL_VOCABULARY_LABEL|CALL_ANSWER_TOGGLE){return paint.label;}
    }paint.font
}
fn configure_reader(hwnd:HWND,id:i32,paint:&PaintResources){
    let ink=if paint.high_contrast||!theme::graphite(){paint.fg}else if id==CALL_TRANSCRIPT{crate::assist_style::TRANSCRIPT}else{crate::assist_style::TEXT};
    native_rich::configure(hwnd,control_font(paint,id,Kind::Call),paint.bg,ink,if id==CALL_TRANSCRIPT{25}else{24});
}
impl Drop for PaintResources {
    fn drop(&mut self) { unsafe {
        if !self.font.is_invalid() { let _ = DeleteObject(HGDIOBJ(self.font.0)); }
        if !self.heading.is_invalid() { let _ = DeleteObject(HGDIOBJ(self.heading.0)); }
        for font in [self.body,self.question,self.form,self.label,self.status,self.key]{if !font.is_invalid(){let _=DeleteObject(HGDIOBJ(font.0));}}
        if !self.background.is_invalid() { let _ = DeleteObject(HGDIOBJ(self.background.0)); }
        if !self.input.is_invalid() { let _ = DeleteObject(HGDIOBJ(self.input.0)); }
        for brush in [self.card,self.well]{if !brush.is_invalid(){let _=DeleteObject(HGDIOBJ(brush.0));}}
        if !self.highlight.is_invalid() { let _ = DeleteObject(HGDIOBJ(self.highlight.0)); }
    } }
}
struct WindowState {
    kind: Kind, destroyed: Cell<bool>, updating: Cell<bool>, initialized: Cell<bool>, presentation_ready:Cell<bool>, dpi: Cell<u32>, queue: Rc<ActionQueue>,
    content: RefCell<Content>, controls: RefCell<Vec<(i32, HWND)>>, paint: RefCell<PaintResources>,
    resize: Option<Rc<CallResizeState>>,
    call_controls: Cell<bool>, call_details:Cell<bool>, answer_expanded:Cell<bool>, glass: Cell<bool>, review_hotkey: Cell<ReviewHotkey>,
    rounded_size:Cell<(i32,i32,u32)>,
    pointer:Cell<Option<shell::Gesture>>,
    _rich:Option<native_rich::Library>,
}
impl WindowState {
    fn control(&self, id: i32) -> HWND { self.controls.borrow().iter().find(|(key, _)| *key == id).map(|(_, h)| *h).unwrap_or_default() }
}
struct OverlayWindow { hwnd: HWND, state: Box<WindowState> }
impl OverlayWindow {
    fn create(kind: Kind, work: ScreenRect, queue: Rc<ActionQueue>, resize: Option<Rc<CallResizeState>>) -> Result<Self> {
        if QUITTING.with(Cell::get) { return Err(Error::new(E_FAIL, "Application is shutting down")); }
        let state = Box::new(WindowState { kind, destroyed: Cell::new(false), updating: Cell::new(true), initialized: Cell::new(false), presentation_ready:Cell::new(false), dpi: Cell::new(96), queue,
            content: RefCell::new(if kind == Kind::Dashboard { Content::Dashboard(DashboardView::default()) } else { Content::Call(CallView::default()) }),
            controls: RefCell::new(Vec::new()), paint: RefCell::new(PaintResources::new(96, kind)?), resize,
            call_controls:Cell::new(false),call_details:Cell::new(false),answer_expanded:Cell::new(false),glass:Cell::new(false),review_hotkey:Cell::new(ReviewHotkey::Inactive),rounded_size:Cell::new((0,0,0)),pointer:Cell::new(None),_rich:if kind==Kind::Call{Some(native_rich::Library::load()?)}else{None} });
        let style=overlay_style(kind,theme::graphite(),state.paint.borrow().high_contrast);
        let custom=custom_call_frame(kind,theme::graphite(),state.paint.borrow().high_contrast);
        let ex=WS_EX_TOOLWINDOW|WS_EX_CONTROLPARENT|WS_EX_TOPMOST;
        let ex=if kind==Kind::Call{WINDOW_EX_STYLE(call_extended_style(ex.0,custom))}else{ex};
        let hwnd = unsafe {
            let instance = GetModuleHandleW(None)?;
            let class = WNDCLASSW { style:CS_DBLCLKS, lpfnWndProc: Some(wndproc), hInstance: instance.into(), lpszClassName: w!("NotchLiteAssistOverlay"),
                hCursor: LoadCursorW(None, IDC_ARROW)?, ..Default::default() };
            if RegisterClassW(&class) == 0 && GetLastError() != ERROR_CLASS_ALREADY_EXISTS { return Err(Error::from_win32()); }
            CreateWindowExW(ex, w!("NotchLiteAssistOverlay"),
                if kind == Kind::Dashboard { w!("NotchLite · Codex dashboard") } else { w!("NotchLite · Assistente call") },
                style, work.left, work.top, 2, 2, None, None, instance,
                Some((&*state as *const WindowState).cast()))?
        };
        let window = Self { hwnd, state };
        WINDOWS.with(|items| items.borrow_mut().push(hwnd));
        if kind==Kind::Call{initialize_call_composition(hwnd,custom)?;}else{window.apply_capture_policy()?;}
        window.state.presentation_ready.set(true);
        window.update_glass();
        create_controls(hwnd, &window.state)?;
        window.state.updating.set(false);
        if QUITTING.with(Cell::get) { return Err(Error::new(E_FAIL, "Application is shutting down")); }
        Ok(window)
    }
    fn hide(&self) { reset_review_hotkey(self.hwnd,&self.state); if !self.state.destroyed.get() { unsafe { let _ = ShowWindow(self.hwnd, SW_HIDE); } } }
    fn apply_capture_policy(&self) -> Result<()> {
        if self.state.destroyed.get() { return Err(Error::new(E_FAIL, "Overlay closed")); }
        crate::window_policy::apply(self.hwnd)
    }
    fn show(&self) { if !render_check::active() && !self.state.destroyed.get() && self.state.presentation_ready.get() && !QUITTING.with(Cell::get) { unsafe { let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE); } sync_review_hotkey_from_content(self.hwnd,&self.state); } }
    fn position(&self, rect: ScreenRect, dpi: u32) -> Result<()> {
        if self.state.destroyed.get() { return Err(Error::new(E_FAIL, "Overlay closed")); }
        if dpi == 0 { return Err(Error::new(E_FAIL, "Overlay DPI is unavailable")); }
        if self.state.kind==Kind::Call&&self.state.call_controls.get()&&assist_layout::call_controls_rects(rect.width(),rect.height(),dpi).is_err(){return Err(Error::new(E_FAIL,"Spazio insufficiente per Controlli"));}
        if self.state.dpi.get() != dpi { self.update_resources(dpi)?; }
        if let Some(size)=&self.state.resize {size.placing.set(true);}
        let positioned=unsafe { SetWindowPos(self.hwnd, None, rect.left, rect.top, rect.width(), rect.height(), SWP_NOZORDER | SWP_NOACTIVATE) };
        if let Some(size)=&self.state.resize {size.placing.set(false);}
        positioned?;
        if self.state.kind==Kind::Call {apply_call_region(self.hwnd,&self.state)?;}
        layout_controls(self.hwnd, &self.state);
        resize_label(&self.state);
        Ok(())
    }
    fn palette_changed(&self) -> Result<()> { self.update_resources(self.state.dpi.get()) }
    fn update_glass(&self) {
        if self.state.kind==Kind::Call {self.state.glass.set(crate::assist_glass::apply(self.hwnd,self.state.dpi.get(),theme::graphite()));}
    }
    fn update_resources(&self, dpi: u32) -> Result<()> {
        update_resources(self.hwnd,&self.state,dpi)
    }
    fn dashboard(&self, view: &DashboardView) { apply_dashboard(self.hwnd, &self.state, view); }
    fn call(&self, view: &CallView) { apply_call(self.hwnd, &self.state, view); }
}

fn update_resources(hwnd:HWND,state:&WindowState,dpi:u32)->Result<()> {
    let next=PaintResources::new(dpi,state.kind)?;
    // Native children must stop referring to the old HFONT before it drops.
    for (id,child) in state.controls.borrow().iter() {
        if state.kind==Kind::Call&&matches!(*id,CALL_TRANSCRIPT|CALL_SUGGESTION){configure_reader(*child,*id,&next);native_rich::rescale_scroll(*child,state.dpi.get(),dpi);}
        else{unsafe{SendMessageW(*child,WM_SETFONT,WPARAM(control_font(&next,*id,state.kind).0 as usize),LPARAM(1));}}
        if state.kind==Kind::Call&&matches!(*id,CALL_TARGET|CALL_LANGUAGE){native_combo::configure(*child,dpi);}
    }
    let previous=state.paint.replace(next);drop(previous);state.dpi.set(dpi);
    apply_shell_style(hwnd,state)?;
    if state.kind==Kind::Call {state.glass.set(crate::assist_glass::apply(hwnd,dpi,theme::graphite()));}
    unsafe{let _=InvalidateRect(hwnd,None,true);}Ok(())
}
impl Drop for OverlayWindow {
    fn drop(&mut self) {
        reset_review_hotkey(self.hwnd,&self.state);
        if !self.state.destroyed.get() {
            crate::window_policy::unregister(self.hwnd);
            unsafe { let _ = DestroyWindow(self.hwnd); }
        }
        // Child windows are gone before their fonts/brushes and USERDATA Box.
    }
}

fn scale(dip: i32, dpi: u32) -> i32 { ((i64::from(dip) * i64::from(dpi) + 48) / 96).clamp(1, i64::from(i32::MAX)) as i32 }
fn color(fg: crate::gfx::Color, bg: crate::gfx::Color) -> COLORREF {
    let channel = |a: f32, b: f32| ((a * fg.a + b * (1.0 - fg.a)).clamp(0.0, 1.0) * 255.0).round() as u32;
    COLORREF(channel(fg.r, bg.r) | channel(fg.g, bg.g) << 8 | channel(fg.b, bg.b) << 16)
}
fn wide(text: &str) -> Vec<u16> { text.chars().map(|c| if c == '\0' { '\u{FFFD}' } else { c }).collect::<String>().encode_utf16().chain(Some(0)).collect() }
fn set_text(hwnd: HWND, text: &str) { if !hwnd.is_invalid() { let text = wide(text); unsafe { let _ = SetWindowTextW(hwnd, PCWSTR(text.as_ptr())); } } }
// Only short native chrome labels use this comparison. Editable content keeps
// its existing explicit replacement/selection rules and no cached HWND state.
fn set_label_if_changed(hwnd:HWND,value:&str){
    if hwnd.is_invalid(){return;}
    let mut current=[0u16;128];
    let length=unsafe{GetWindowTextLengthW(hwnd)};
    if length>=0&&(length as usize)<current.len(){
        let copied=unsafe{GetWindowTextW(hwnd,&mut current)};
        if copied==length&&value.encode_utf16().eq(current[..copied as usize].iter().copied()){return;}
    }
    set_text(hwnd,value);
}
fn visible(hwnd: HWND, show: bool) { if !hwnd.is_invalid() { unsafe {
    if (GetWindowLongPtrW(hwnd,GWL_STYLE)as u32&WS_VISIBLE.0!=0)==show{return;}
    if render_check::active() {
        // Fixture children remain behind a never-shown parent. Set only their
        // style so WM_PRINT can inspect the same page without ShowWindow.
        let style=GetWindowLongPtrW(hwnd,GWL_STYLE) as u32;
        SetWindowLongPtrW(hwnd,GWL_STYLE,(if show{style|WS_VISIBLE.0}else{style&!WS_VISIBLE.0}) as isize);
    }else{let _ = ShowWindow(hwnd, if show { SW_SHOWNA } else { SW_HIDE });}
} } }
fn enabled(hwnd: HWND, allow: bool) { if !hwnd.is_invalid() { unsafe { if windows::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled(hwnd).as_bool()!=allow { let _ = EnableWindow(hwnd, allow); } } } }
fn text(hwnd: HWND, max: usize) -> Option<String> {
    let length = unsafe { GetWindowTextLengthW(hwnd) };
    if length < 0 || length as usize > max { return None; }
    let mut value = vec![0u16; length as usize + 1];
    let length = unsafe { GetWindowTextW(hwnd, &mut value) };
    String::from_utf16(&value[..length.max(0) as usize]).ok()
}

fn create_controls(hwnd: HWND, state: &WindowState) -> Result<()> {
    let child = |id: i32, class: PCWSTR, value: &str, extra: u32, tab: bool| -> Result<()> {
        let value = wide(value);
        let button_style = if state.kind == Kind::Call && matches!(id, CLOSE | CALL_RESIZE | CALL_CONTROLS | CONFIRM | CONFIRM_AI | DECLINE | STOP | CALL_REVIEW | CALL_IMPORT|CALL_DETAILS|CALL_ANSWER_TOGGLE) { BS_OWNERDRAW as u32 } else { 0 };
        let style = WS_CHILD | WS_VISIBLE | WINDOW_STYLE(extra | button_style) | if tab { WS_TABSTOP } else { WINDOW_STYLE(0) };
        let control = unsafe { CreateWindowExW(WINDOW_EX_STYLE(0), class, PCWSTR(value.as_ptr()), style,
            0, 0, 1, 1, hwnd, HMENU(id as usize as *mut core::ffi::c_void), GetModuleHandleW(None)?, None)? };
        state.controls.borrow_mut().push((id, control));
        let paint = state.paint.borrow();
        if state.kind==Kind::Call&&matches!(id,CALL_TRANSCRIPT|CALL_SUGGESTION){native_rich::initialize(control)?;configure_reader(control,id,&paint);}
        else{unsafe { SendMessageW(control, WM_SETFONT, WPARAM(control_font(&paint,id,state.kind).0 as usize), LPARAM(0)); }}
        if state.kind==Kind::Call&&matches!(id,CALL_TARGET|CALL_LANGUAGE){native_combo::install(control,state)?;}
        Ok(())
    };
    if state.kind==Kind::Dashboard {child(99,w!("STATIC"),"Codex dashboard",0,false)?;}
    child(CLOSE, w!("BUTTON"), if state.kind == Kind::Call { "Chiudi" } else { "Close" }, 0, true)?;
    if state.kind == Kind::Dashboard {
        for id in [CONNECTION, USAGE, RESOURCES, STATUS] { child(id, w!("STATIC"), "", 0, false)?; }
        child(THREADS, w!("COMBOBOX"), "", (CBS_DROPDOWNLIST | CBS_HASSTRINGS | WS_VSCROLL.0 as i32) as u32, true)?;
        child(DETAIL, w!("EDIT"), "", (ES_MULTILINE | ES_AUTOVSCROLL | ES_READONLY) as u32 | WS_VSCROLL.0, true)?;
        child(REPLY, w!("EDIT"), "", (ES_MULTILINE | ES_AUTOVSCROLL | ES_WANTRETURN) as u32 | WS_VSCROLL.0, true)?;
        child(WORKSPACE_LABEL, w!("STATIC"), "Cartella", 0, false)?;
        child(WORKSPACE, w!("EDIT"), "", ES_AUTOHSCROLL as u32, true)?;
        child(START_SERVER, w!("BUTTON"), "Avvia server locale", 0, true)?;
        child(NEW_CHAT, w!("BUTTON"), "Nuova chat", 0, true)?;
        unsafe { SendMessageW(state.control(WORKSPACE), EM_SETLIMITTEXT, WPARAM(2048), LPARAM(0)); }
        for i in 0..MAX_PROMPTS {
            child(QUESTION_LABEL + i as i32, w!("STATIC"), "", 0, false)?;
            child(QUESTION_INPUT + i as i32, w!("COMBOBOX"), "", (CBS_DROPDOWN | CBS_HASSTRINGS) as u32 | WS_VSCROLL.0, true)?;
            unsafe { SendMessageW(state.control(QUESTION_INPUT + i as i32), CB_LIMITTEXT, WPARAM(MAX_ANSWER), LPARAM(0)); }
        }
        for (id, label) in [(SEND, "Send"), (OPEN_CODEX, "Open Codex"), (REFRESH, "Refresh"), (SHOW_CALL, "Calls")] { child(id, w!("BUTTON"), label, 0, true)?; }
        unsafe { SendMessageW(state.control(REPLY), EM_SETLIMITTEXT, WPARAM(MAX_FOLLOWUP), LPARAM(0)); }
    } else {
        child(CALL_CONTROLS,w!("BUTTON"),"Controlli",0,true)?;
        child(CALL_RESIZE, w!("BUTTON"), "Ingrandisci", 0, true)?;
        for id in [CALL_STATUS, CALL_SCOPE] { child(id, w!("STATIC"), "", 0, false)?; }
        child(CALL_SOURCE_LABEL,w!("STATIC"),"&Sorgente audio",0,false)?;
        child(CALL_TARGET, w!("COMBOBOX"), "", (CBS_DROPDOWNLIST | CBS_HASSTRINGS | CBS_OWNERDRAWFIXED) as u32 | WS_VSCROLL.0, true)?;
        child(CALL_LANGUAGE_LABEL,w!("STATIC"),"&Lingua",0,false)?;
        child(CALL_LANGUAGE, w!("COMBOBOX"), "", (CBS_DROPDOWNLIST | CBS_HASSTRINGS | CBS_OWNERDRAWFIXED) as u32 | WS_VSCROLL.0, true)?;
        child(CALL_REVIEW, w!("BUTTON"), "Rispondi", 0, true)?;
        child(CALL_IMPORT, w!("BUTTON"), "Importa", 0, true)?;
        child(CALL_CONTEXT_LABEL, w!("STATIC"), "Contesto facoltativo · 0 / 2048 byte", 0, false)?;
        child(CALL_CONTEXT, w!("EDIT"), "", (ES_MULTILINE | ES_AUTOVSCROLL) as u32, true)?;
        unsafe { SendMessageW(state.control(CALL_CONTEXT), EM_SETLIMITTEXT, WPARAM(2048), LPARAM(0)); }
        child(CALL_VOCABULARY_LABEL,w!("STATIC"),"Termini facoltativi · 0 / 512 byte",0,false)?;
        child(CALL_VOCABULARY,w!("EDIT"),"",ES_AUTOHSCROLL as u32,true)?;
        unsafe { SendMessageW(state.control(CALL_VOCABULARY), EM_SETLIMITTEXT, WPARAM(512), LPARAM(0)); }
        child(CALL_PROVIDER, w!("EDIT"), "", (ES_MULTILINE | ES_AUTOVSCROLL | ES_READONLY) as u32, true)?;
        child(CALL_DETAILS,w!("BUTTON"),"Dettagli",0,true)?;
        child(CALL_TRANSCRIPT_LABEL, w!("STATIC"), "Trascrizione", 0, false)?;
        child(CALL_SUGGESTION_LABEL, w!("STATIC"), "Risposta AI", 0, false)?;
        child(CALL_ANSWER_TOGGLE,w!("BUTTON"),"Domanda riletta",0,true)?;
        for id in [CALL_TRANSCRIPT, CALL_SUGGESTION] { child(id, native_rich::class(), "", (ES_MULTILINE | ES_AUTOVSCROLL | ES_READONLY) as u32, true)?; }
        for (id, label) in [(CONFIRM, "Trascrivi"), (CONFIRM_AI, "Trascrivi + AI"), (DECLINE, "Ignora"), (STOP, "Stop")] { child(id, w!("BUTTON"), label, 0, true)?; }
    }
    layout_controls(hwnd, state);
    Ok(())
}

fn valid_question(form: &QuestionForm) -> bool {
    !form.questions.is_empty() && form.questions.len() <= MAX_PROMPTS
        && form.questions.iter().all(|p| !p.id.is_empty() && p.options.len() <= 64 && p.options.iter().all(|s| s.encode_utf16().count() <= 512))
        && form.questions.iter().enumerate().all(|(i, p)| !form.questions[..i].iter().any(|previous| previous.id == p.id))
}

fn same_input_context(previous: &DashboardView, next: &DashboardView) -> bool {
    previous.selected_id == next.selected_id
        && previous.question.as_ref().map(|form| &form.key) == next.question.as_ref().map(|form| &form.key)
        && previous.question.as_ref().map(|form| form.questions.iter().map(|prompt| &prompt.id).collect::<Vec<_>>())
            == next.question.as_ref().map(|form| form.questions.iter().map(|prompt| &prompt.id).collect::<Vec<_>>())
}

fn layout_controls(hwnd:HWND,state:&WindowState){layout_controls_inner(hwnd,state,false);}
fn layout_controls_inner(hwnd: HWND, state: &WindowState,defer_redraw:bool) {
    let mut client = RECT::default();
    if unsafe { GetClientRect(hwnd, &mut client) }.is_err() { return; }
    let dpi = state.dpi.get(); let px = |value| scale(value, dpi);
    let margin = px(12); let gap = px(4); let width = (client.right - margin * 2).max(1);
    let mut y = margin;
    let place = |id, x: i32, top: i32, w: i32, h: i32| {
        let child = state.control(id);
        if !child.is_invalid() { unsafe {
            let (w,h)=(w.max(1),h.max(1));
            if state.kind==Kind::Call {
                let mut actual=RECT::default();
                if GetWindowRect(child,&mut actual).is_ok(){
                    let mut origin=POINT{x:actual.left,y:actual.top};
                    if ScreenToClient(hwnd,&mut origin).as_bool()&&origin.x==x&&origin.y==top&&actual.right-actual.left==w&&actual.bottom-actual.top==h{return;}
                }
            }
            let flags=SWP_NOZORDER|SWP_NOACTIVATE|if defer_redraw{SWP_NOREDRAW|SWP_NOCOPYBITS}else{SET_WINDOW_POS_FLAGS(0)};
            let _ = SetWindowPos(child,None,x,top,w,h,flags);
        } }
    };
    let was_updating = state.updating.replace(true);
    if state.kind == Kind::Dashboard {
        place(99,margin,y,(width-px(62)).max(1),px(24));
        place(CLOSE,client.right-margin-px(58),y,px(58),px(24));y+=px(28);
        for (id, height) in [(CONNECTION, 36), (USAGE, 32), (RESOURCES, 32)] {
            place(id, margin, y, width, px(height)); y += px(height) + gap;
        }
        place(WORKSPACE_LABEL, margin, y, px(54), px(24));
        place(WORKSPACE, margin + px(58), y, width - px(58), px(24)); y += px(28);
        let setup_w = (width - gap) / 2;
        place(START_SERVER, margin, y, setup_w, px(26));
        place(NEW_CHAT, margin + setup_w + gap, y, setup_w, px(26)); y += px(30);
        place(THREADS, margin, y, width, px(240)); y += px(28);
        place(STATUS, margin, y, width, px(18)); y += px(22);
        let content = state.content.borrow();
        let form = if let Content::Dashboard(view) = &*content { view.question.as_ref().filter(|f| valid_question(f)) } else { None };
        let questions = form.map(|f| f.questions.len()).unwrap_or(0);
        let answer_h = if questions > 0 { px(50) * questions as i32 } else { px(72) };
        let buttons_y = client.bottom - margin - px(28);
        let answer_y = buttons_y - gap - answer_h;
        place(DETAIL, margin, y, width, (answer_y - y - gap).max(px(32)));
        visible(state.control(REPLY), questions == 0);
        place(REPLY, margin, answer_y, width, answer_h);
        for i in 0..MAX_PROMPTS {
            let show = i < questions;
            visible(state.control(QUESTION_LABEL + i as i32), show);
            visible(state.control(QUESTION_INPUT + i as i32), show);
            let row_y = answer_y + px(50) * i as i32;
            place(QUESTION_LABEL + i as i32, margin, row_y, width, px(22));
            place(QUESTION_INPUT + i as i32, margin, row_y + px(24), width, px(200));
        }
        let button_w = ((width - gap * 3) / 4).max(1);
        for (i, id) in [SEND, OPEN_CODEX, REFRESH, SHOW_CALL].into_iter().enumerate() { place(id, margin + (button_w + gap) * i as i32, buttons_y, button_w, px(28)); }
    } else {
        let controls=state.call_controls.get();
        let header=if controls{assist_layout::call_header_rects(client.right,dpi)}else{assist_layout::call_reader_header_rects(client.right,dpi)};
        if let Ok(header)=header{
            let metrics=state.paint.borrow().status_metrics;
            place(CALL_STATUS,header.status.left+px(14),header.baseline-metrics.tmAscent,(header.status.width()-px(14)).max(1),metrics.tmHeight);
            for (id,rect) in [(CALL_CONTROLS,header.controls),(CALL_RESIZE,header.resize),(CLOSE,header.close)]{
                place(id,rect.left,rect.top,rect.width(),rect.height());
            }
        }
        set_label_if_changed(state.control(CALL_CONTROLS),if controls {"Torna alla lettura"}else{"Controlli"});
        enabled(state.control(CALL_RESIZE),!controls);
        for id in [CALL_SCOPE,CALL_PROVIDER,CALL_TARGET,CALL_LANGUAGE,CALL_SOURCE_LABEL,CALL_LANGUAGE_LABEL,CALL_DETAILS] {visible(state.control(id),controls);}
        let active=if let Content::Call(view)=&*state.content.borrow(){!setup_available(view)}else{false};
        for id in [CONFIRM,CONFIRM_AI,DECLINE]{visible(state.control(id),controls&&!active);}
        visible(state.control(STOP),!controls||active);
        let details=controls&&state.call_details.get();
        for id in [CALL_CONTEXT_LABEL,CALL_CONTEXT,CALL_IMPORT,CALL_VOCABULARY_LABEL,CALL_VOCABULARY]{visible(state.control(id),controls&&!details);}
        set_label_if_changed(state.control(CALL_DETAILS),if details{"Riduci"}else{"Dettagli"});
        for id in [CALL_TRANSCRIPT_LABEL,CALL_SUGGESTION_LABEL,CALL_TRANSCRIPT,CALL_SUGGESTION,CALL_REVIEW] {visible(state.control(id),!controls);}
        let split=if let Content::Call(view)=&*state.content.borrow(){answer::suggested_answer(&view.suggestion).is_some()}else{false};
        visible(state.control(CALL_ANSWER_TOGGLE),!controls&&split);
        if let Content::Call(view)=&*state.content.borrow(){set_label_if_changed(state.control(CALL_STATUS),&call_status_text(view,controls));}
        let position=|id,rect:ScreenRect|place(id,rect.left,rect.top,rect.width(),rect.height());
        let text_rects=if controls {
            if let Ok(body)=assist_layout::call_controls_rects(client.right,client.bottom,dpi) {
            for (id, rect) in [CALL_STATUS, CALL_SCOPE, CALL_PROVIDER, CALL_TARGET, CALL_CONTEXT_LABEL, CALL_CONTEXT].into_iter().zip(body.information) {
                // Combo height includes its native dropdown, while the closed row stays compact.
                if !matches!(id,CALL_STATUS|CALL_TARGET|CALL_PROVIDER){position(id,rect);}
            }
            position(CALL_SOURCE_LABEL,body.source_label);position(CALL_LANGUAGE_LABEL,body.language_label);position(CALL_DETAILS,body.details);
            let provider=if details{ScreenRect{left:body.information[4].left,top:body.information[4].top,right:body.details.left-px(12),bottom:body.details.bottom}}else{body.information[2]};
            position(CALL_PROVIDER,provider);
            position(CALL_TARGET,ScreenRect{bottom:body.target.top+px(220),..body.target});
            position(CALL_LANGUAGE,ScreenRect{bottom:body.language.top+px(160),..body.language});
            unsafe { SendMessageW(state.control(CALL_TARGET), CB_SETDROPPEDWIDTH, WPARAM(body.information[1].width() as usize), LPARAM(0)); }
            position(CALL_IMPORT,body.import);
            position(CALL_VOCABULARY_LABEL,body.vocabulary_label);position(CALL_VOCABULARY,body.vocabulary);
            for (id,rect) in [CONFIRM,CONFIRM_AI,DECLINE,STOP].into_iter().zip(body.buttons){position(id,rect);}
            None
            }else{None}
        }else{
            if let Ok(body)=assist_layout::call_reader_rects(client.right,client.bottom,dpi) {
                // Resize already occupies the common header slot above.
                for (id,rect) in [CALL_REVIEW,STOP].into_iter().zip(body.buttons.into_iter().skip(1)){position(id,rect);}
                position(CALL_ANSWER_TOGGLE,body.answer_toggle);
                let mut labels=body.labels;
                if !split{labels[1].right=body.editors[1].right;}
                Some((labels,body.editors))
            }else{None}
        };
        if let Some((labels,editors))=text_rects {
            for (id,rect) in [CALL_TRANSCRIPT_LABEL,CALL_SUGGESTION_LABEL].into_iter().zip(labels){position(id,ScreenRect{top:rect.top-px(5),bottom:rect.bottom-px(5),..rect});}
            for (id, rect) in [CALL_TRANSCRIPT, CALL_SUGGESTION].into_iter().zip(editors) {
                let child=state.control(id);let follow_end=native_rich::follow_end_on_resize(child);
                let offset=if id==CALL_TRANSCRIPT{9}else{6};position(id,ScreenRect{top:rect.top-px(offset),..rect});
                let mut editor = RECT::default();
                if unsafe { GetClientRect(child, &mut editor) }.is_ok() {
                    // Both readers end on complete native leading rows. A
                    // partial answer row looked broken at the minimum size.
                    let advance=scale(if id==CALL_TRANSCRIPT{25}else{24},unsafe{GetDpiForWindow(child)}.max(1)).max(1);
                    let rows=((editor.bottom-editor.top)/advance).max(1);
                    editor.bottom=editor.top+rows*advance;
                    let mut current=RECT::default();
                    unsafe {
                        SendMessageW(child,EM_GETRECT,WPARAM(0),LPARAM((&mut current as *mut RECT)as isize));
                        if current.left!=editor.left||current.top!=editor.top||current.right!=editor.right||current.bottom!=editor.bottom{
                            // During staging, avoid an independent editor paint
                            // before the parent requests the completed frame.
                            SendMessageW(child,if defer_redraw{EM_SETRECTNP}else{EM_SETRECT},WPARAM(0),LPARAM((&editor as *const RECT)as isize));
                        }
                    }
                    if follow_end{native_rich::scroll_to_bottom(child);}
                }
            }
        }
    }
    state.updating.set(was_updating);
}

fn resize_label(state: &WindowState) {
    if let Some(resize) = &state.resize {
        let size = resize.preferred.get();
        set_label_if_changed(state.control(CALL_RESIZE), if resize.save_failed.get()||resize.position_failed.get() { "Non salvato" }
            else if size.width > SizeDip::COMPACT.width || size.height > SizeDip::COMPACT.height { "Compatto" } else { "Ingrandisci" });
    }
}

/// Apply the same bounded layout as periodic refresh, without any coordinator or audio action.
fn resize_call(hwnd: HWND, state: &WindowState, requested: SizeDip, drag: Option<&mut RECT>) -> Result<()> {
    let Some(resize) = &state.resize else { return Ok(()); };
    let sheet=state.call_controls.get();
    let requested=assist_layout::call_display_size(requested,sheet);
    if resize.manual(){
        let fit=assist_layout::overlay_rects_sized(resize.work.get(),state.dpi.get(),false,true,requested)
            .ok().and_then(|layout|layout.call).ok_or_else(||Error::new(E_FAIL,"Call panel does not fit its monitor"))?;
        if sheet&&assist_layout::call_controls_rects(fit.width(),fit.height(),state.dpi.get()).is_err(){return Err(Error::new(E_FAIL,"Spazio insufficiente per Controlli"));}
        let mut current=RECT::default();
        if let Some(proposed)=drag.as_ref(){current=**proposed;}else{unsafe{GetWindowRect(hwnd,&mut current)?;}}
        let candidate=ScreenRect{left:current.left,top:current.top,right:current.left.saturating_add(fit.width()),bottom:current.top.saturating_add(fit.height())};
        let rect=call_panel_position::clamp_rect(resize.work.get(),candidate).ok_or_else(||Error::new(E_FAIL,"Invalid call panel bounds"))?;
        if !sheet{resize.remember(rect,state.dpi.get());}
        if let Some(proposed)=drag{*proposed=RECT{left:rect.left,top:rect.top,right:rect.right,bottom:rect.bottom};}
        else{unsafe{SetWindowPos(hwnd,None,rect.left,rect.top,rect.width(),rect.height(),SWP_NOZORDER|SWP_NOACTIVATE)?;}}
        let actual=SizeDip::from_pixels(rect.width(),rect.height(),state.dpi.get()).ok_or_else(||Error::new(E_FAIL,"Invalid DPI"))?;
        if !sheet&&resize.preferred.replace(actual)!=actual{resize.changed.set(true);}
        resize_label(state);return Ok(());
    }
    let peer = resize.dashboard_window();
    let dashboard = peer.is_some();
    let layout = assist_layout::overlay_rects_sized(resize.work.get(), state.dpi.get(), dashboard, true, requested)
        .map_err(|_| Error::new(E_FAIL, "Call panel does not fit the selected display"))?;
    let call = layout.call.ok_or_else(|| Error::new(E_FAIL, "Call panel placement unavailable"))?;
    if sheet&&assist_layout::call_controls_rects(call.width(),call.height(),state.dpi.get()).is_err(){return Err(Error::new(E_FAIL,"Spazio insufficiente per Controlli"));}
    if let (Some(peer), Some(rect)) = (peer, layout.dashboard) {
        unsafe { SetWindowPos(peer, None, rect.left, rect.top, rect.width(), rect.height(), SWP_NOZORDER | SWP_NOACTIVATE)?; }
    }
    if let Some(rect) = drag { *rect = RECT { left: call.left, top: call.top, right: call.right, bottom: call.bottom }; }
    else { unsafe { SetWindowPos(hwnd, None, call.left, call.top, call.width(), call.height(), SWP_NOZORDER | SWP_NOACTIVATE)?; } }
    let actual = SizeDip::from_pixels(call.width(), call.height(), state.dpi.get()).ok_or_else(|| Error::new(E_FAIL, "Call panel DPI unavailable"))?;
    if !sheet&&resize.preferred.replace(actual) != actual { resize.changed.set(true); }
    resize_label(state);
    Ok(())
}

/// A configuration sheet is a temporary projection of the reader preference.
/// Even a work-area clamp must not be persisted as a reader resize or move.
fn change_call_view(hwnd:HWND,state:&WindowState,controls:bool)->Result<()> {
    let previous=state.call_controls.get();if previous==controls{return Ok(());}
    // A modeless pointer gesture cannot outlive a different layout projection.
    // Roll it back before taking the Controls snapshot, including its peer.
    shell::finish(hwnd,state,false)?;
    let previous_details=state.call_details.get();
    if !controls{state.call_details.set(false);}
    let Some(size)=&state.resize else{state.call_controls.set(controls);return Ok(())};
    let mut rect=RECT::default();unsafe{GetWindowRect(hwnd,&mut rect)?;}
    let peer=size.dashboard_window().map(|peer|{let mut bounds=RECT::default();unsafe{GetWindowRect(peer,&mut bounds)}.map(|_|(peer,ScreenRect{left:bounds.left,top:bounds.top,right:bounds.right,bottom:bounds.bottom}))}).transpose()?;
    let snapshot=size.snapshot(ScreenRect{left:rect.left,top:rect.top,right:rect.right,bottom:rect.bottom},peer);
    state.call_controls.set(controls);size.placing.set(true);
    let result=resize_call(hwnd,state,snapshot.preferred,None).and_then(|_|{
        size.restore(&snapshot);
        if snapshot.position.is_some(){
            let mut actual=RECT::default();unsafe{GetWindowRect(hwnd,&mut actual)?;}
            let rect=size.place(ScreenRect{left:actual.left,top:actual.top,right:actual.right,bottom:actual.bottom},state.dpi.get());
            unsafe{SetWindowPos(hwnd,None,rect.left,rect.top,rect.width(),rect.height(),SWP_NOZORDER|SWP_NOACTIVATE)?;}
        }
        Ok(())
    });
    if result.is_err(){
        state.call_controls.set(previous);state.call_details.set(previous_details);size.restore(&snapshot);
        let restored=unsafe{restore_gesture_dashboard(size,&snapshot)}.and_then(|_|unsafe{SetWindowPos(hwnd,None,rect.left,rect.top,rect.right-rect.left,rect.bottom-rect.top,SWP_NOZORDER|SWP_NOACTIVATE)});
        if restored.is_err(){unsafe{let _=ShowWindow(hwnd,SW_HIDE);}state.queue.push(OverlayAction::StopCall);}
    }
    size.placing.set(false);result
}

unsafe fn restore_gesture_dashboard(size:&CallResizeState,gesture:&CallGesture)->Result<()> {
    // The peer may have closed during the native loop. Its handle is only used
    // after the existing registry/PID/kind guard confirms the same current peer.
    if let Some((peer,rect))=gesture.dashboard_to_restore(size.dashboard_window()) {
        SetWindowPos(peer,None,rect.left,rect.top,rect.width(),rect.height(),SWP_NOZORDER|SWP_NOACTIVATE)?;
    }
    Ok(())
}

fn combo_items(hwnd: HWND, values: impl IntoIterator<Item = String>, selected: Option<usize>) {
    unsafe {
        SendMessageW(hwnd, CB_RESETCONTENT, WPARAM(0), LPARAM(0));
        for value in values { let value = wide(&value); SendMessageW(hwnd, CB_ADDSTRING, WPARAM(0), LPARAM(value.as_ptr() as isize)); }
        SendMessageW(hwnd, CB_SETCURSEL, WPARAM(selected.unwrap_or(usize::MAX)), LPARAM(0));
    }
}

fn readonly_text(hwnd: HWND, value: &str, follow_tail: bool) {
    if hwnd.is_invalid() { return; }
    let previous = unsafe { SendMessageW(hwnd, EM_GETFIRSTVISIBLELINE, WPARAM(0), LPARAM(0)).0.max(0) };
    let (mut start, mut end) = (0u32, 0u32);
    unsafe { SendMessageW(hwnd, EM_GETSEL, WPARAM((&mut start as *mut u32) as usize), LPARAM((&mut end as *mut u32) as isize)); }
    let selected = start != end;
    let next = crate::assist_text::payload(value);
    // Read old text only for a selection. Call views fit <=131072 EDIT units;
    // a larger composed dashboard detail exceeds this cap and clears its
    // selection safely instead of allocating more history.
    let restore_selection = selected && text(hwnd, 131_072).is_some_and(|old| {
        crate::assist_text::retains_selection(&old.encode_utf16().collect::<Vec<_>>(), &next[..next.len()-1], start, end)
    });
    let mut scroll = SCROLLINFO { cbSize: std::mem::size_of::<SCROLLINFO>() as u32, fMask: SIF_RANGE | SIF_PAGE | SIF_POS, ..Default::default() };
    let follow_end = follow_tail && !selected && unsafe { GetScrollInfo(hwnd, SB_VERT, &mut scroll) }.is_ok()
        && assist_layout::scroll_is_at_end(scroll.nMin, scroll.nMax, scroll.nPage, scroll.nPos);
    if unsafe { SetWindowTextW(hwnd, PCWSTR(next.as_ptr())) }.is_err() { return; }
    if restore_selection { unsafe { SendMessageW(hwnd, EM_SETSEL, WPARAM(start as usize), LPARAM(end as isize)); } }
    if follow_end { unsafe { SendMessageW(hwnd, WM_VSCROLL, WPARAM(SB_BOTTOM.0 as usize), LPARAM(0)); } }
    else {
        let current = unsafe { SendMessageW(hwnd, EM_GETFIRSTVISIBLELINE, WPARAM(0), LPARAM(0)).0.max(0) };
        if current != previous { unsafe { SendMessageW(hwnd, EM_LINESCROLL, WPARAM(0), LPARAM(previous - current)); } }
    }
}

fn apply_dashboard(hwnd: HWND, state: &WindowState, view: &DashboardView) {
    if state.destroyed.get() { return; }
    let previous = { let content = state.content.borrow(); if let Content::Dashboard(v) = &*content { v.clone() } else { DashboardView::default() } };
    if state.initialized.get() && previous == *view { return; }
    state.updating.set(true);
    set_text(state.control(CONNECTION), &view.connection);
    // A refresh must never overwrite a path the user is editing.
    if !state.initialized.get() { set_text(state.control(WORKSPACE), &view.workspace); }
    enabled(state.control(START_SERVER), view.can_start_server);
    enabled(state.control(NEW_CHAT), view.can_create_thread);
    set_text(state.control(USAGE), &format!("Codex tokens / limits: {}", view.usage));
    set_text(state.control(RESOURCES), &format!("Process RAM / CPU (shared): {}", view.resources));
    if previous.rows != view.rows || previous.selected_id != view.selected_id {
        let selected = view.rows.iter().position(|r| Some(&r.id) == view.selected_id.as_ref());
        combo_items(state.control(THREADS), view.rows.iter().map(|r| format!("{}{} · {}", if r.attention { "● " } else { "" }, r.title, r.statuslabel)), selected);
    }
    let selected = view.rows.iter().find(|r| Some(&r.id) == view.selected_id.as_ref());
    set_text(state.control(STATUS), selected.map(|r| r.statuslabel.as_str()).unwrap_or("Select a Codex chat"));
    let mut detail = format!("{}\r\n\r\n{}", view.connection, view.detail);
    if let Some(notice) = &view.approval_notice { detail.push_str("\r\n\r\nApproval in Codex: "); detail.push_str(&bounded(notice, 4096)); }
    if let Some(form) = &view.question {
        detail.push_str("\r\n\r\nQuestions:\r\n");
        for (index, prompt) in form.questions.iter().take(MAX_PROMPTS).enumerate() { detail.push_str(&format!("{}. {}\r\n", index + 1, bounded(&prompt.text, 8192))); }
        if !valid_question(form) { detail.push_str("This request cannot be answered here. Open Codex to continue."); }
    }
    let same_context = same_input_context(&previous, view);
    if previous.connection != view.connection || previous.detail != view.detail || previous.approval_notice != view.approval_notice || previous.question != view.question { readonly_text(state.control(DETAIL), &detail, false); }
    let valid_form = view.question.as_ref().filter(|form| valid_question(form) && view.selected_id.as_deref() == Some(form.key.thread_id.as_str()));
    if previous.question != view.question || !same_context {
        for index in 0..MAX_PROMPTS {
            let input = state.control(QUESTION_INPUT + index as i32);
            if let Some(prompt) = valid_form.and_then(|f| f.questions.get(index)) {
                let answer = if same_context { text(input, MAX_ANSWER).unwrap_or_default() } else { String::new() };
                set_text(state.control(QUESTION_LABEL + index as i32), &format!("{}. {}", index + 1, bounded(&prompt.text, 180)));
                combo_items(input, prompt.options.iter().take(64).map(|s| bounded(s, 512)), None);
                set_text(input, &answer);
            } else { set_text(input, ""); }
        }
    }
    if !same_context { set_text(state.control(REPLY), ""); }
    let may_send = if view.question.is_some() { view.can_answer && valid_form.is_some() } else { view.can_followup && view.selected_id.is_some() && view.approval_notice.is_none() };
    for index in 0..MAX_PROMPTS { enabled(state.control(QUESTION_INPUT + index as i32), view.can_answer); }
    set_text(state.control(SEND), if view.question.is_some() { "Answer" } else { "Send" });
    enabled(state.control(SEND), may_send);
    enabled(state.control(REPLY), view.question.is_none() && may_send);
    enabled(state.control(OPEN_CODEX), view.selected_id.is_some());
    state.content.replace(Content::Dashboard(view.clone()));
    state.initialized.set(true);
    layout_controls(hwnd, state);
    state.updating.set(false);
    unsafe { let _ = InvalidateRect(hwnd, None, false); }
}

fn apply_call(hwnd: HWND, state: &WindowState, view: &CallView) {
    if state.destroyed.get() { return; }
    let previous = { let content = state.content.borrow(); if let Content::Call(v) = &*content { v.clone() } else { CallView::default() } };
    if state.initialized.get() && previous == *view { sync_review_hotkey(hwnd,state,view); return; }
    let was_controls=state.call_controls.get();
    let controls=call_controls_after_update(was_controls,previous.listening,view.listening);
    if change_call_view(hwnd,state,controls).is_err(){state.queue.push(OverlayAction::CallToolNotice("Spazio insufficiente per cambiare vista.".into()));}
    let layout_changed = !state.initialized.get() || was_controls != state.call_controls.get() || setup_available(&previous)!=setup_available(view)
        || answer::suggested_answer(&previous.suggestion).is_some()!=answer::suggested_answer(&view.suggestion).is_some();
    state.updating.set(true);
    set_text(state.control(CALL_STATUS), &call_status_text(view,state.call_controls.get()));
    set_text(state.control(CALL_SCOPE), &view.scope);
    if previous.provider != view.provider||previous.status!=view.status||previous.scope!=view.scope||previous.candidate_key!=view.candidate_key||previous.candidates!=view.candidates||previous.ai_enabled!=view.ai_enabled||was_controls!=state.call_controls.get()||!state.initialized.get() {readonly_text(state.control(CALL_PROVIDER),&call_provider_text(view,state.call_details.get()),false);}
    if previous.candidates != view.candidates || previous.candidate_key != view.candidate_key {
        combo_items(state.control(CALL_TARGET), view.candidates.iter().map(|v| v.label.clone()), view.candidates.iter().position(|v| Some(v.key) == view.candidate_key));
    }
    enabled(state.control(CALL_TARGET), !view.listening && !view.task_busy && !view.review_pending && !view.candidates.is_empty());
    if !state.initialized.get() || previous.language!=view.language {
        combo_items(state.control(CALL_LANGUAGE),CallLanguage::ALL.iter().map(|language|language.label().into()),CallLanguage::ALL.iter().position(|language|*language==view.language));
    }
    enabled(state.control(CALL_LANGUAGE), !view.listening && !view.task_busy && !view.review_pending);
    enabled(state.control(CALL_CONTEXT), !view.listening && !view.task_busy && !view.review_pending);
    enabled(state.control(CALL_IMPORT), !view.listening && !view.task_busy && !view.review_pending);
    enabled(state.control(CALL_VOCABULARY),session_fields_editable(view));
    enabled(state.control(CALL_REVIEW),setup_available(view)||review_action(view,true).is_some());
    set_text(state.control(CALL_REVIEW),review_button_caption(view));
    if context_needs_update(state.initialized.get(),&previous,view) {
        set_text(state.control(CALL_CONTEXT), &view.context_text);
        set_text(state.control(CALL_CONTEXT_LABEL), &format!("Contesto facoltativo · {} / 2048 byte",view.context_text.len()));
    }
    if !state.initialized.get()||previous.vocabulary_text!=view.vocabulary_text {
        set_text(state.control(CALL_VOCABULARY),&view.vocabulary_text);
        vocabulary_caption(state,&view.vocabulary_text);
    }
    if previous.transcript != view.transcript { native_rich::replace(state.control(CALL_TRANSCRIPT), &view.transcript, true,25,state.dpi.get()); }
    if previous.suggestion != view.suggestion {
        state.answer_expanded.set(false);
        update_answer_reader(state,view);
    }
    enabled(state.control(CONFIRM), view.can_listen && !view.listening && !view.task_busy && !view.review_pending && view.candidate_key.is_some());
    enabled(state.control(CONFIRM_AI), view.can_listen && !view.listening && !view.task_busy && !view.review_pending && view.candidate_key.is_some());
    enabled(state.control(DECLINE), !view.listening && view.candidate_key.is_some());
    enabled(state.control(STOP),view.listening || view.task_busy || view.review_pending);
    state.content.replace(Content::Call(view.clone()));
    state.initialized.set(true);
    sync_review_hotkey(hwnd,state,view);
    review_caption(state);
    // Text/counter snapshots do not change geometry. Size/DPI callbacks and the
    // controls/reader transition already own native child placement.
    if layout_changed {
        layout_controls(hwnd, state);
    }
    state.updating.set(false);
    if was_controls && !state.call_controls.get() && unsafe{GetForegroundWindow()}==hwnd {unsafe{let _=SetFocus(state.control(STOP));}}
    unsafe { let _ = InvalidateRect(hwnd, None, false); }
}

/// A queued/failed start does not hide the form; only actual capture startup does.
fn call_controls_after_update(open:bool,was_listening:bool,listening:bool)->bool {open&&(was_listening||!listening)}

/// Restore retained context on a newly created native window, including revision
/// zero; ordinary snapshots must leave the user's current edits alone.
fn context_needs_update(initialized:bool,previous:&CallView,next:&CallView)->bool {
    !initialized || previous.context_revision!=next.context_revision || previous.context_text!=next.context_text
}

fn session_fields_editable(view:&CallView)->bool { !view.listening&&!view.task_busy&&!view.review_pending }
fn valid_vocabulary(value:&str)->bool {crate::call_stt::validate_vocabulary(value).is_ok()}
fn vocabulary_caption(state:&WindowState,value:&str) {
    let label=if valid_vocabulary(value){format!("Termini facoltativi · {} / 512 byte",value.len())}
        else{format!("Termini · {} / 512 byte · accorcia prima di avviare",value.len())};
    set_text(state.control(CALL_VOCABULARY_LABEL),&label);
}
fn update_answer_reader(state:&WindowState,view:&CallView) {
    let value=if state.answer_expanded.get(){&view.suggestion}else{answer::suggested_answer(&view.suggestion).unwrap_or(&view.suggestion)};
    // A completed answer opens at its beginning, rather than following its tail.
    native_rich::replace(state.control(CALL_SUGGESTION),value,false,24,state.dpi.get());
    unsafe {SendMessageW(state.control(CALL_SUGGESTION),EM_SETSEL,WPARAM(0),LPARAM(0));SendMessageW(state.control(CALL_SUGGESTION),EM_LINESCROLL,WPARAM(0),LPARAM(-1_000_000));}
    set_text(state.control(CALL_ANSWER_TOGGLE),if state.answer_expanded.get(){"Solo risposta"}else{"Domanda riletta"});
    set_text(state.control(CALL_SUGGESTION_LABEL),answer_caption(view,state.answer_expanded.get(),state.review_hotkey.get()));
}

fn language_action(view:&CallView,controls:bool,index:isize)->Option<OverlayAction> {
    if !controls || view.listening || view.task_busy || view.review_pending {return None;}
    CallLanguage::from_index(index).map(|language|OverlayAction::SelectCallLanguage{language})
}

fn selected_call_options(view:&CallView,target_index:isize,language_index:isize)->Option<(u64,CallLanguage)> {
    let target=usize::try_from(target_index).ok().and_then(|index|view.candidates.get(index))?;
    Some((target.key,CallLanguage::from_index(language_index)?))
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum ReviewHotkey { Inactive, Registered, Unavailable }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum HotkeyChange { Keep, Register, Reset }
fn hotkey_change(current:ReviewHotkey,eligible:bool)->HotkeyChange {
    if !eligible {if current==ReviewHotkey::Inactive {HotkeyChange::Keep}else{HotkeyChange::Reset}}
    else if current==ReviewHotkey::Inactive {HotkeyChange::Register}else{HotkeyChange::Keep}
}
fn review_hotkey_eligible(view:&CallView,panel_visible:bool)->bool {panel_visible&&view.visible&&view.listening&&view.ai_enabled}
fn setup_available(view:&CallView)->bool {!view.listening&&!view.task_busy&&!view.review_pending}
fn review_action(view:&CallView,panel_visible:bool)->Option<OverlayAction> {
    (review_hotkey_eligible(view,panel_visible)&&view.can_review&&!view.review_pending&&!view.task_busy).then_some(OverlayAction::RequestCallReview)
}
fn review_hotkey_message(id:usize,packed:usize,registered:bool)->bool {
    let modifiers=packed as u32&0xffff;
    registered&&id==REVIEW_HOTKEY_ID as usize&&(packed as u32>>16)==u32::from(VK_CAPITAL.0)
        && modifiers&0x0f==MOD_CONTROL.0
}
fn review_panel_visible(hwnd:HWND)->bool {unsafe{IsWindowVisible(hwnd).as_bool()&&!IsIconic(hwnd).as_bool()}}
fn review_button_caption(view:&CallView)->&'static str {
    if view.task_busy||view.review_pending{"Attendi…"}
    else if !view.listening{"Configura ascolto"}
    else if !view.ai_enabled{"AI spenta"}
    else if !view.can_review{"Non pronto"}else{"Rispondi"}
}
fn audio_interrupted(view:&CallView)->bool {
    if view.listening{return false;}
    let status=view.status.to_ascii_lowercase();
    status.contains("discontin") || status.contains("interruzione")&&status.contains("audio")
}
fn answer_caption(view:&CallView,expanded:bool,hotkey:ReviewHotkey)->&'static str {
    if view.task_busy||view.review_pending{"Elaborazione…"}
    else if expanded&&answer::suggested_answer(&view.suggestion).is_some(){"Domanda e risposta"}
    else if audio_interrupted(view){"Audio interrotto"}
    else if !view.listening{"Ascolto spento"}
    else if !view.ai_enabled{"AI spenta"}
    else if hotkey==ReviewHotkey::Unavailable{"Usa Rispondi"}
    else{"Risposta suggerita"}
}
fn review_caption(state:&WindowState) {
    let text=state.content.try_borrow().ok().and_then(|content|if let Content::Call(view)=&*content{
        Some(answer_caption(view,state.answer_expanded.get(),state.review_hotkey.get()))
    }else{None}).unwrap_or("Risposta suggerita");
    set_text(state.control(CALL_SUGGESTION_LABEL),text);
}
fn reset_review_hotkey(hwnd:HWND,state:&WindowState) {
    let previous=state.review_hotkey.replace(ReviewHotkey::Inactive);
    if previous==ReviewHotkey::Registered {unsafe{let _=UnregisterHotKey(hwnd,REVIEW_HOTKEY_ID);}}
    if previous!=ReviewHotkey::Inactive&&state.kind==Kind::Call&&!state.destroyed.get(){review_caption(state);}
}
fn sync_review_hotkey(hwnd:HWND,state:&WindowState,view:&CallView) {
    let previous=state.review_hotkey.get();
    let stop_queued=state.queue.actions.try_borrow().map_or(true,|actions|actions.iter().any(|action|matches!(action,OverlayAction::StopCall|OverlayAction::CloseCall)));
    let eligible=state.kind==Kind::Call&&!state.destroyed.get()&&!stop_queued&&review_hotkey_eligible(view,true)&&review_panel_visible(hwnd);
    match hotkey_change(previous,eligible){
        HotkeyChange::Keep=>{},HotkeyChange::Reset=>reset_review_hotkey(hwnd,state),
        HotkeyChange::Register=>{
            let registered=unsafe{RegisterHotKey(hwnd,REVIEW_HOTKEY_ID,MOD_CONTROL|MOD_NOREPEAT,u32::from(VK_CAPITAL.0))}.is_ok();
            state.review_hotkey.set(if registered{ReviewHotkey::Registered}else{ReviewHotkey::Unavailable});
            if !registered{state.queue.push(OverlayAction::CallToolNotice("Ctrl+Caps Lock non disponibile: usa il pulsante Rispondi. La trascrizione continua.".into()));}
        },
    }
    if previous!=state.review_hotkey.get()&&state.kind==Kind::Call&&!state.destroyed.get(){review_caption(state);}
}
fn sync_review_hotkey_from_content(hwnd:HWND,state:&WindowState) {
    let view=state.content.try_borrow().ok().and_then(|content|if let Content::Call(view)=&*content{Some(view.clone())}else{None});
    if let Some(view)=view{sync_review_hotkey(hwnd,state,&view);}else{reset_review_hotkey(hwnd,state);}
}

fn call_action(view: &CallView, id: i32) -> Option<OverlayAction> {
    match id {
        CALL_REVIEW=>review_action(view,true),
        CONFIRM | CONFIRM_AI if view.can_listen && !view.listening && !view.task_busy && !view.review_pending => view.candidate_key.map(|candidate_key| OverlayAction::ConfirmCall { candidate_key, context: String::new(), vocabulary: String::new(), with_ai: id == CONFIRM_AI, language: view.language }),
        DECLINE if !view.listening => view.candidate_key.map(|candidate_key| OverlayAction::DeclineCall { candidate_key }),
        STOP => Some(OverlayAction::StopCall),
        _ => None,
    }
}

fn command(state: &WindowState, id: i32, notification: u32) {
    if state.updating.get() { return; }
    if state.kind==Kind::Call&&matches!(id,CALL_CONTEXT|CALL_VOCABULARY)&&matches!(notification,EN_SETFOCUS|EN_KILLFOCUS){
        let owner=unsafe{GetAncestor(state.control(id),GA_ROOT)};unsafe{let _=InvalidateRect(owner,None,false);}return;
    }
    if id==CALL_ANSWER_TOGGLE&&notification==BN_CLICKED&&state.kind==Kind::Call&&!state.call_controls.get(){
        if let Content::Call(view)=&*state.content.borrow(){if answer::suggested_answer(&view.suggestion).is_some(){
            state.answer_expanded.set(!state.answer_expanded.get());update_answer_reader(state,view);
        }}
        return;
    }
    if id == CLOSE && notification == BN_CLICKED { close_action(state); return; }
    if id==CALL_DETAILS&&notification==BN_CLICKED&&state.kind==Kind::Call&&state.call_controls.get(){
        let details=!state.call_details.get();state.call_details.set(details);
        if let Content::Call(view)=&*state.content.borrow(){readonly_text(state.control(CALL_PROVIDER),&call_provider_text(view,details),false);}
        let owner=unsafe{GetAncestor(state.control(CALL_STATUS),GA_ROOT)};layout_controls(owner,state);
        unsafe{let _=InvalidateRect(owner,None,false);}return;
    }
    if notification==BN_CLICKED && id==CALL_IMPORT && state.kind==Kind::Call {
        let view={let content=state.content.borrow();if let Content::Call(view)=&*content {view.clone()}else{return}};
        let owner=unsafe{GetAncestor(state.control(CALL_STATUS),GA_ROOT)};
        if state.call_controls.get() && !view.listening && !view.task_busy && !view.review_pending {
            match crate::call_tasks::import(owner) {
                Ok(Some(text))=>{state.queue.push(OverlayAction::ImportCallContext{text});},
                Ok(None)=>{},Err(error)=>{state.queue.push(OverlayAction::CallToolNotice(error));}
            }
        }
        return;
    }
    if id==CALL_REVIEW&&notification==BN_CLICKED&&state.kind==Kind::Call&&!state.call_controls.get(){
        let setup=matches!(&*state.content.borrow(),Content::Call(view)if setup_available(view));
        if setup{
            let owner=unsafe{GetAncestor(state.control(CALL_STATUS),GA_ROOT)};
            if change_call_view(owner,state,true).is_ok(){
                layout_controls(owner,state);
                unsafe{let _=InvalidateRect(owner,None,false);if GetForegroundWindow()==owner{let _=SetFocus(state.control(CALL_TARGET));}}
            }else{state.queue.push(OverlayAction::CallToolNotice("Spazio insufficiente per aprire i controlli.".into()));}
            return;
        }
    }
    let content = state.content.borrow();
    match &*content {
        Content::Dashboard(view) => {
            if id == THREADS && notification == CBN_SELCHANGE {
                let index = unsafe { SendMessageW(state.control(THREADS), CB_GETCURSEL, WPARAM(0), LPARAM(0)).0 };
                if let Some(row) = usize::try_from(index).ok().and_then(|i| view.rows.get(i)) { state.queue.push(OverlayAction::SelectThread(row.id.clone())); }
                return;
            }
            if notification != BN_CLICKED { return; }
            match id {
                START_SERVER if view.can_start_server => { state.queue.push(OverlayAction::StartSharedServer); }
                NEW_CHAT if view.can_create_thread => {
                    if let Some(workspace) = text(state.control(WORKSPACE), 2048).filter(|s| !s.trim().is_empty()) {
                        state.queue.push(OverlayAction::CreateThread { workspace });
                    } else { set_text(state.control(CONNECTION), "Inserisci il percorso assoluto della cartella del progetto."); }
                }
                REFRESH => { state.queue.push(OverlayAction::Refresh); }
                SHOW_CALL => { state.queue.push(OverlayAction::ShowCallPanel); }
                OPEN_CODEX => { if let Some(thread_id) = &view.selected_id { state.queue.push(OverlayAction::OpenCodex { thread_id: thread_id.clone() }); } }
                SEND => {
                    if let Some(form) = &view.question {
                        if !view.can_answer { return; }
                        if !valid_question(form) || view.selected_id.as_deref() != Some(form.key.thread_id.as_str()) { return; }
                        let mut answers = BTreeMap::new();
                        for (index, prompt) in form.questions.iter().enumerate() {
                            let Some(answer) = text(state.control(QUESTION_INPUT + index as i32), MAX_ANSWER).filter(|s| !s.trim().is_empty()) else {
                                set_text(state.control(CONNECTION), "Answer each question, or open Codex to continue."); return;
                            };
                            answers.insert(prompt.id.clone(), vec![answer]);
                        }
                        state.queue.push(OverlayAction::AnswerQuestion { key: form.key.clone(), answers });
                    } else if view.can_followup && view.approval_notice.is_none() {
                        if let (Some(thread_id), Some(text)) = (&view.selected_id, text(state.control(REPLY), MAX_FOLLOWUP).filter(|s| !s.trim().is_empty())) {
                            state.queue.push(OverlayAction::SendFollowup { thread_id: thread_id.clone(), text });
                        }
                    }
                }
                _ => {}
            }
        }
        Content::Call(view) => {
            if matches!(id,CONFIRM|CONFIRM_AI|DECLINE|CALL_TARGET|CALL_LANGUAGE) && !state.call_controls.get(){return;}
            if id==CALL_REVIEW && (state.call_controls.get()||review_action(view,review_panel_visible(unsafe{GetAncestor(state.control(CALL_STATUS),GA_ROOT)})).is_none()){return;}
            if id==STOP && notification==BN_CLICKED {reset_review_hotkey(unsafe{GetAncestor(state.control(CALL_STATUS),GA_ROOT)},state);}
            if id==CALL_CONTEXT && notification==EN_CHANGE {
                if let Some(value)=text(state.control(CALL_CONTEXT),2048) {set_text(state.control(CALL_CONTEXT_LABEL), &format!("Contesto facoltativo · {} / 2048 byte",value.len()));}
                return;
            }
            if id==CALL_VOCABULARY&&notification==EN_CHANGE {
                if session_fields_editable(view){if let Some(value)=text(state.control(CALL_VOCABULARY),512){vocabulary_caption(state,&value);}}
                return;
            }
            if id==CALL_LANGUAGE && notification==CBN_SELCHANGE {
                let index=unsafe{SendMessageW(state.control(CALL_LANGUAGE),CB_GETCURSEL,WPARAM(0),LPARAM(0)).0};
                if let Some(action)=language_action(view,state.call_controls.get(),index){state.queue.push(action);}
            } else if id == CALL_TARGET && notification == CBN_SELCHANGE && !view.listening && !view.task_busy && !view.review_pending {
                let index = unsafe { SendMessageW(state.control(CALL_TARGET), CB_GETCURSEL, WPARAM(0), LPARAM(0)).0 };
                if let Some(target) = usize::try_from(index).ok().and_then(|i| view.candidates.get(i)) { state.queue.push(OverlayAction::SelectCallTarget { target_key: target.key }); }
            } else if notification == BN_CLICKED { if let Some(mut action) = call_action(view, id) {
                if let OverlayAction::ConfirmCall { candidate_key, language, .. } = &mut action {
                    // A fast Confirm can precede the coordinator's next snapshot.
                    // Capture both current native choices, never a stale source.
                    let target_index=unsafe{SendMessageW(state.control(CALL_TARGET),CB_GETCURSEL,WPARAM(0),LPARAM(0)).0};
                    let language_index=unsafe{SendMessageW(state.control(CALL_LANGUAGE),CB_GETCURSEL,WPARAM(0),LPARAM(0)).0};
                    let Some((target,selected))=selected_call_options(view,target_index,language_index) else {return};
                    *candidate_key=target;*language=selected;
                }
                if let OverlayAction::ConfirmCall { context, vocabulary, .. } = &mut action {
                    let Some(value) = text(state.control(CALL_CONTEXT), 2048) else { return; };
                    *context = value;
                    let Some(value)=text(state.control(CALL_VOCABULARY),512) else{return;};
                    if !valid_vocabulary(&value){state.queue.push(OverlayAction::CallToolNotice("Accorcia i termini della sessione: massimo 512 byte UTF-8.".into()));return;}
                    *vocabulary=value;
                }
                state.queue.push(action);
            } }
        }
    }
}

fn close_action(state: &WindowState) {
    if state.kind == Kind::Call { state.queue.push(OverlayAction::StopCall); state.queue.push(OverlayAction::CloseCall); }
    else { state.queue.push(OverlayAction::CloseDashboard); }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AttentionTone { Normal, Question, Complete, Message }
fn attention_tone(row: &ChatRow) -> AttentionTone {
    if !row.attention { return AttentionTone::Normal; }
    let text = row.statuslabel.to_ascii_lowercase();
    if matches!(text.as_str(), "question"|"waiting input"|"waitinginput"|"domanda"|"awaiting input"|"autorizzazione in codex") { AttentionTone::Question }
    else if matches!(text.as_str(), "complete"|"completed"|"done"|"idle"|"completata"|"terminata"|"conclusa"|"concluso") { AttentionTone::Complete }
    else { AttentionTone::Message }
}
fn attention_color(row: &ChatRow, normal: COLORREF) -> COLORREF {
    match attention_tone(row) {
        AttentionTone::Normal => normal,
        AttentionTone::Question => color(theme::warn(), theme::bg()),
        AttentionTone::Complete => COLORREF(0x005CDB33),
        AttentionTone::Message => color(theme::blue(), theme::bg()),
    }
}

fn call_focus_mark(rect:RECT,dpi:u32)->RECT {
    let inset=scale(12,dpi);let bottom=rect.bottom-scale(5,dpi);
    RECT{left:rect.left+inset,top:bottom-scale(2,dpi),right:rect.right-inset,bottom}
}
unsafe fn draw_call_button(state:&WindowState,item:&DRAWITEMSTRUCT){
    let saved=SaveDC(item.hDC);if saved==0{return;}
    let paint=state.paint.borrow();let dc=item.hDC;let rect=item.rcItem;
    let disabled=item.itemState.0&ODS_DISABLED.0!=0;let selected=item.itemState.0&ODS_SELECTED.0!=0;
    let header=matches!(item.CtlID as i32,CALL_CONTROLS|CALL_RESIZE|CLOSE);
    let reader_action=!state.call_controls.get()&&matches!(item.CtlID as i32,CALL_REVIEW|STOP|CALL_ANSWER_TOGGLE);
    let primary=matches!(item.CtlID as i32,CONFIRM_AI|CALL_REVIEW);
    let ghost=matches!(item.CtlID as i32,DECLINE|STOP|CALL_IMPORT|CALL_DETAILS|CALL_ANSWER_TOGGLE);
    let filled=!disabled&&(primary||selected&&!ghost);
    let flat=theme::graphite()&&!paint.high_contrast;
    let fill=if filled{paint.accent}else if ghost&&selected&&!disabled{paint.well_bg}else if header||ghost{paint.bg}else if paint.high_contrast||!theme::graphite(){paint.input_bg}else{crate::assist_style::SURFACE};
    FillRect(dc,&rect,paint.background);
    SelectObject(dc,GetStockObject(DC_BRUSH));SetDCBrushColor(dc,fill);
    SelectObject(dc,GetStockObject(DC_PEN));SetDCPenColor(dc,if flat{fill}else if ghost&&paint.high_contrast{paint.fg}else if (header||ghost)&&!selected{paint.bg}else if filled{paint.accent}else{paint.border_color});
    let diameter=if reader_action||state.call_controls.get(){24}else{12};
    let _=RoundRect(dc,rect.left,rect.top,rect.right-1,rect.bottom-1,scale(diameter,state.dpi.get()),scale(diameter,state.dpi.get()));
    SetBkMode(dc,TRANSPARENT);let ink=if filled{paint.accent_fg}else if disabled{paint.border_color}else if flat&&item.CtlID==CALL_ANSWER_TOGGLE as u32{crate::assist_style::SECONDARY}else{paint.fg};SetTextColor(dc,ink);
    if header{
        SelectObject(dc,GetStockObject(DC_PEN));SetDCPenColor(dc,ink);
        let cx=(rect.left+rect.right)/2;let cy=(rect.top+rect.bottom)/2;let r=scale(4,state.dpi.get());
        match item.CtlID as i32 {
            CLOSE=>{let _=MoveToEx(dc,cx-r,cy-r,None);let _=LineTo(dc,cx+r,cy+r);let _=MoveToEx(dc,cx+r,cy-r,None);let _=LineTo(dc,cx-r,cy+r);},
            CALL_RESIZE=>{let down=state.resize.as_ref().is_some_and(|size|size.preferred.get().height>crate::call_panel_size::SizeDip::COMPACT.height);let direction=if down{1}else{-1};let _=MoveToEx(dc,cx-r,cy-direction*r/2,None);let _=LineTo(dc,cx,cy+direction*r/2);let _=LineTo(dc,cx+r,cy-direction*r/2);},
            _ if state.call_controls.get()=>{let _=MoveToEx(dc,cx+r,cy,None);let _=LineTo(dc,cx-r,cy);let _=MoveToEx(dc,cx,cy-r,None);let _=LineTo(dc,cx-r,cy);let _=LineTo(dc,cx,cy+r);},
            _=>{SetDCBrushColor(dc,ink);let brush=HBRUSH(GetStockObject(DC_BRUSH).0);for offset in [-5i32,0,5]{let x=cx+scale(offset.abs(),state.dpi.get())*offset.signum();let r=scale(1,state.dpi.get());FillRect(dc,&RECT{left:x-r,top:cy-r,right:x+r+1,bottom:cy+r+1},brush);}},
        }
    }else{
        SelectObject(dc,HGDIOBJ(if item.CtlID==CALL_ANSWER_TOGGLE as u32{paint.label.0}else{paint.font.0}));
        let mut text=[0u16;128];let length=GetWindowTextW(item.hwndItem,&mut text).max(0)as usize;
        let mut label=RECT{left:rect.left+scale(12,state.dpi.get()),right:rect.right-scale(12,state.dpi.get()),..rect};
        if item.CtlID==STOP as u32{
            SetDCBrushColor(dc,ink);let x=rect.left+scale(18,state.dpi.get());let cy=(rect.top+rect.bottom)/2;
            FillRect(dc,&RECT{left:x,top:cy-scale(3,state.dpi.get()),right:x+scale(6,state.dpi.get()),bottom:cy+scale(3,state.dpi.get())},HBRUSH(GetStockObject(DC_BRUSH).0));
            label.left=rect.left+scale(35,state.dpi.get());DrawTextW(dc,&mut text[..length],&mut label,DT_LEFT|DT_VCENTER|DT_SINGLELINE|DT_END_ELLIPSIS);
        }else{DrawTextW(dc,&mut text[..length],&mut label,DT_CENTER|DT_VCENTER|DT_SINGLELINE|DT_END_ELLIPSIS);}
    }
    if item.itemState.0&ODS_FOCUS.0!=0&&item.itemState.0&ODS_NOFOCUSRECT.0==0{
        if custom_call_frame(state.kind,theme::graphite(),paint.high_contrast){
            let focus=call_focus_mark(rect,state.dpi.get());
            // ACCENT on a quiet target, dark readable ink on an accent-filled
            // primary. The mark stays visible without drawing another box.
            FillRect(dc,&focus,if filled{paint.background}else{paint.highlight});
        }else{
            let inset=scale(3,state.dpi.get());let focus=RECT{left:rect.left+inset,top:rect.top+inset,right:rect.right-inset,bottom:rect.bottom-inset};FrameRect(dc,&focus,if filled{paint.background}else{paint.highlight});
        }
    }
    let _=RestoreDC(dc,saved);
}

fn panel_layout(work:ScreenRect,dpi:u32,dashboard:bool,call:bool,size:SizeDip,floating:bool)->std::result::Result<assist_layout::OverlayRects,PlacementError>{
    if call&&floating {
        let call=assist_layout::overlay_rects_sized(work,dpi,false,true,size)?.call;
        let dashboard=if dashboard{assist_layout::overlay_rects_sized(work,dpi,true,false,size)?.dashboard}else{None};
        Ok(assist_layout::OverlayRects{dashboard,call})
    }else{assist_layout::overlay_rects_sized(work,dpi,dashboard,call,size)}
}
fn caption_drag_hit(x:i32,y:i32,width:i32,dpi:u32)->bool {
    let Ok(header)=assist_layout::call_header_rects(width,dpi)else{return false};
    x>=scale(8,dpi)&&x<header.controls.left-scale(8,dpi)&&y>=scale(6,dpi)&&y<scale(52,dpi)
}
fn call_status_text(view:&CallView,_controls:bool)->String {
    if audio_interrupted(view){"Interrotto"}else if view.listening{"Ascolto"}else{"Spento"}.into()
}
fn call_provider_text(view:&CallView,details:bool)->String {
    let ai=if view.ai_enabled{"AI attiva"}else{"AI spenta"};
    if details{
        let source=view.candidate_key.and_then(|key|view.candidates.iter().find(|candidate|candidate.key==key)).map(|candidate|candidate.label.as_str()).unwrap_or("Nessuna sorgente selezionata");
        format!("Sorgente: {}\n{}\n{}\n\n{}\n\n{}",source,view.status,ai,view.provider,view.scope)
    }else{format!("{} · {}",view.status,ai)}
}
fn call_language_caption(view:&CallView)->String {
    if !view.effective_language.is_empty(){
        if view.effective_language=="auto"{"Auto".into()}else{view.effective_language.to_uppercase()}
    }else{match view.language{CallLanguage::Profile=>"Profilo",CallLanguage::Italian=>"IT",CallLanguage::English=>"EN",CallLanguage::Automatic=>"Auto"}.into()}
}
fn apply_call_region(hwnd:HWND,state:&WindowState)->Result<()> {
    let mut bounds=RECT::default();unsafe{GetWindowRect(hwnd,&mut bounds)?;}
    let (width,height)=(bounds.right.saturating_sub(bounds.left),bounds.bottom.saturating_sub(bounds.top));
    if width<=0||height<=0{return Err(Error::new(E_FAIL,"Dimensioni capsula non valide"));}
    let key=(width,height,state.dpi.get());if state.rounded_size.get()==key{return Ok(());}
    let diameter=scale(crate::assist_style::CORNER_DIP*2,state.dpi.get()).min(width).min(height);
    let region=unsafe{CreateRoundRectRgn(0,0,width.saturating_add(1),height.saturating_add(1),diameter,diameter)};
    if region.is_invalid(){return Err(Error::new(E_FAIL,"Impossibile creare la sagoma arrotondata"));}
    let previous=state.rounded_size.replace(key);
    // SetWindowRgn owns the HRGN only after success; no per-frame region lives here.
    render_check::record_region_replace();
    if unsafe{SetWindowRgn(hwnd,region,false)}==0 {
        state.rounded_size.set(previous);unsafe{let _=DeleteObject(HGDIOBJ(region.0));}
        return Err(Error::new(E_FAIL,"Impossibile applicare la sagoma arrotondata"));
    }
    Ok(())
}
unsafe fn draw_call_title(dc:HDC,state:&WindowState,client:RECT){
    let header=if state.call_controls.get(){assist_layout::call_header_rects(client.right,state.dpi.get())}else{assist_layout::call_reader_header_rects(client.right,state.dpi.get())};
    let Ok(header)=header else{return};
    let saved=SaveDC(dc);if saved==0{return;}
    let paint=state.paint.borrow();SetBkMode(dc,TRANSPARENT);SetTextColor(dc,paint.fg);
    if let Some(title)=header.title {
        SelectObject(dc,HGDIOBJ(paint.heading.0));
        let mut bounds=baseline_rect(title,header.baseline,paint.heading_metrics);
        let mut text:Vec<u16>="Assistente call".encode_utf16().collect();
        DrawTextW(dc,&mut text,&mut bounds,DT_SINGLELINE|DT_TOP|DT_END_ELLIPSIS);
    }
    if let Ok(content)=state.content.try_borrow(){if let Content::Call(view)=&*content{
        SelectObject(dc,GetStockObject(DC_BRUSH));SelectObject(dc,GetStockObject(DC_PEN));
        let dot=if paint.high_contrast{paint.fg}else if view.listening{crate::assist_style::LISTENING}else{paint.border_color};SetDCBrushColor(dc,dot);SetDCPenColor(dc,dot);
        let x=header.status.left;let y=header.baseline-(paint.status_metrics.tmAscent-paint.status_metrics.tmInternalLeading)/2-scale(3,state.dpi.get());
        let _=Ellipse(dc,x,y,x+scale(7,state.dpi.get()),y+scale(7,state.dpi.get()));
        let chip=header.language;
        SetTextColor(dc,if paint.high_contrast{paint.fg}else{paint.accent});SelectObject(dc,HGDIOBJ(paint.label.0));
        let mut bounds=baseline_rect(chip,header.baseline,paint.label_metrics);
        let mut text:Vec<u16>=call_language_caption(view).encode_utf16().collect();
        DrawTextW(dc,&mut text,&mut bounds,DT_SINGLELINE|DT_TOP|DT_LEFT|DT_END_ELLIPSIS);
    }}
    // The short grab mark belongs to the window, not a second floating card.
    SelectObject(dc,GetStockObject(DC_BRUSH));SelectObject(dc,GetStockObject(NULL_PEN));SetDCBrushColor(dc,paint.border_color);
    let mid=client.right/2;let _=RoundRect(dc,mid-scale(15,state.dpi.get()),scale(7,state.dpi.get()),mid+scale(15,state.dpi.get()),scale(10,state.dpi.get()),scale(3,state.dpi.get()),scale(3,state.dpi.get()));
    let _=RestoreDC(dc,saved);
}
unsafe fn draw_call_cards(dc:HDC,state:&WindowState,client:RECT){
    let dpi=state.dpi.get();let px=|v|scale(v,dpi);
    let saved=SaveDC(dc);if saved==0{return;}
    let paint=state.paint.borrow();SelectObject(dc,GetStockObject(DC_BRUSH));SelectObject(dc,GetStockObject(DC_PEN));
    SetDCBrushColor(dc,paint.card_bg);SetDCPenColor(dc,if paint.high_contrast{paint.fg}else{paint.card_bg});
    if state.call_controls.get(){
        if let Ok(body)=assist_layout::call_controls_rects(client.right,client.bottom,dpi){
            if paint.high_contrast||!theme::graphite(){
                let plane=body.source_plane;
                let _=RoundRect(dc,plane.left,plane.top,plane.right,plane.bottom,px(24),px(24));
            }
            if !state.call_details.get(){
                for(id,well)in [(CALL_CONTEXT,body.context_plane),(CALL_VOCABULARY,body.vocabulary_plane)]{
                    SetDCBrushColor(dc,paint.well_bg);SetDCPenColor(dc,if paint.high_contrast{paint.fg}else{paint.well_bg});
                    let _=RoundRect(dc,well.left,well.top,well.right,well.bottom,px(24),px(24));
                    if !paint.high_contrast&&theme::graphite()&&GetFocus()==state.control(id){
                        let focus=RECT{left:well.left+px(12),right:well.right-px(12),top:well.bottom-px(4),bottom:well.bottom-px(2)};
                        FillRect(dc,&focus,paint.highlight);
                    }
                }
            }
        }
    }else if let Ok(body)=assist_layout::call_reader_rects(client.right,client.bottom,dpi){
        let line=body.separator;SetDCBrushColor(dc,paint.border_color);
        FillRect(dc,&RECT{left:line.left,top:line.top,right:line.right,bottom:line.bottom},HBRUSH(GetStockObject(DC_BRUSH).0));
        if state.review_hotkey.get()==ReviewHotkey::Registered&&body.buttons[1].left-body.buttons[2].right>=px(112){
            if let Content::Call(view)=&*state.content.borrow(){if review_action(view,true).is_some(){
                let action=body.buttons[1];let mut hint=RECT{left:action.left-px(96),right:action.left-px(12),top:action.top,bottom:action.bottom};
                SetBkMode(dc,TRANSPARENT);SetTextColor(dc,if paint.high_contrast{paint.fg}else{crate::assist_style::SECONDARY});SelectObject(dc,HGDIOBJ(paint.key.0));
                let mut text:Vec<u16>="Ctrl+Caps".encode_utf16().collect();DrawTextW(dc,&mut text,&mut hint,DT_RIGHT|DT_VCENTER|DT_SINGLELINE);
            }}
        }
    }
    let _=RestoreDC(dc,saved);
}

unsafe fn paint_client(dc:HDC,state:&WindowState,rect:RECT) {
    FillRect(dc,&rect,state.paint.borrow().background);
    if state.kind==Kind::Call{
        draw_call_title(dc,state,rect);draw_call_cards(dc,state,rect);
        let saved=SaveDC(dc);if saved!=0{
            let paint=state.paint.borrow();SelectObject(dc,GetStockObject(DC_PEN));SelectObject(dc,GetStockObject(NULL_BRUSH));
            // The window region already supplies the capsule silhouette. A
            // decorative client-edge stroke made it look like a light frame.
            // Keep an explicit boundary for high contrast and other palettes.
            if !custom_call_frame(state.kind,theme::graphite(),paint.high_contrast){
                SetDCPenColor(dc,if paint.high_contrast{paint.fg}else{paint.border_color});
                let radius=scale(crate::assist_style::CORNER_DIP*2,state.dpi.get());let _=RoundRect(dc,0,0,rect.right-1,rect.bottom-1,radius,radius);
            }
            if !state.call_controls.get(){
                SetDCPenColor(dc,paint.border_color);let px=|v|scale(v,state.dpi.get());
                let _=MoveToEx(dc,rect.right-px(20),rect.bottom-px(13),None);let _=LineTo(dc,rect.right-px(12),rect.bottom-px(21));
                let _=MoveToEx(dc,rect.right-px(15),rect.bottom-px(13),None);let _=LineTo(dc,rect.right-px(12),rect.bottom-px(16));
            }let _=RestoreDC(dc,saved);
        }
    }
}

fn message_point(value:LPARAM)->POINT{
    POINT{x:(value.0 as u16 as i16)as i32,y:((value.0 as u32>>16)as u16 as i16)as i32}
}
fn refresh_call_frame(hwnd:HWND,state:&WindowState)->Result<()>{unsafe{
    apply_call_region(hwnd,state)?;
    // Discard copied child pixels while all geometry is being changed. Paint
    // only after the rounded region and every child use the new client size.
    layout_controls_inner(hwnd,state,true);
    let flags=RDW_INVALIDATE|RDW_ERASE|RDW_FRAME|RDW_ALLCHILDREN|RDW_UPDATENOW;
    let accepted=RedrawWindow(hwnd,None,None,flags).as_bool();
    let mut client=RECT::default();GetClientRect(hwnd,&mut client)?;
    render_check::record_resize_redraw(client.right,client.bottom,flags.0,accepted);
    Ok(())
}}
unsafe fn pointer_failed(hwnd:HWND,state:&WindowState){
    let _=shell::finish(hwnd,state,false);shell::revoke(hwnd,state);
    reset_review_hotkey(hwnd,state);let _=ShowWindow(hwnd,SW_HIDE);mark_topology_dirty(&state.queue);
}

unsafe extern "system" fn wndproc(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if message == WM_NCCREATE {
        let Some(create) = (lparam.0 as *const CREATESTRUCTW).as_ref() else { return LRESULT(0) };
        if create.lpCreateParams.is_null() { return LRESULT(0); }
        SetLastError(ERROR_SUCCESS);
        if SetWindowLongPtrW(hwnd, GWLP_USERDATA, create.lpCreateParams as isize) == 0 && GetLastError() != ERROR_SUCCESS { return LRESULT(0); }
        return LRESULT(1);
    }
    let pointer = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const WindowState;
    let Some(state) = pointer.as_ref() else { return DefWindowProcW(hwnd, message, wparam, lparam) };
    match message {
        WM_NCDESTROY => {
            shell::revoke(hwnd,state);
            if let Some(size)=&state.resize {size.cancel_gesture();}
            state.destroyed.set(true);
            reset_review_hotkey(hwnd,state);
            crate::window_policy::unregister(hwnd);
            if state.kind == Kind::Call { state.queue.push(OverlayAction::StopCall); }
            state.destroyed.set(true); SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            WINDOWS.with(|items| items.borrow_mut().retain(|h| *h != hwnd));
            if state.kind == Kind::Dashboard { clear_dashboard_peer(hwnd); }
        }
        WM_HOTKEY if state.kind==Kind::Call => {
            if review_hotkey_message(wparam.0,lparam.0 as usize,state.review_hotkey.get()==ReviewHotkey::Registered) {
                if let Ok(content)=state.content.try_borrow(){if let Content::Call(view)=&*content{
                    if let Some(action)=review_action(view,review_panel_visible(hwnd)){state.queue.push(action);}
                }}
            }
            return LRESULT(0);
        }
        WM_SHOWWINDOW if state.kind==Kind::Call => {
            if wparam.0==0{let _=shell::finish(hwnd,state,false);reset_review_hotkey(hwnd,state);}else{sync_review_hotkey_from_content(hwnd,state);}
        }
        WM_CLOSE => { close_action(state); let _ = DestroyWindow(hwnd); return LRESULT(0); }
        WM_COMMAND => {
            let id = (wparam.0 & 0xFFFF) as i32; let notification = ((wparam.0 >> 16) & 0xFFFF) as u32;
            if id == CLOSE && notification == BN_CLICKED { close_action(state); let _ = DestroyWindow(hwnd); }
            else if id==CALL_CONTROLS && notification==BN_CLICKED && state.kind==Kind::Call {
                if change_call_view(hwnd,state,!state.call_controls.get()).is_err(){state.queue.push(OverlayAction::CallToolNotice("Spazio insufficiente per Controlli. Ingrandisci il pannello o spostalo su un monitor più grande.".into()));}
                if let Content::Call(view)=&*state.content.borrow(){readonly_text(state.control(CALL_PROVIDER),&call_provider_text(view,state.call_details.get()),false);}
                layout_controls(hwnd,state);let _=InvalidateRect(hwnd,None,true);
            }
            else if id == CALL_RESIZE && notification == BN_CLICKED && !state.call_controls.get() {
                if shell::finish(hwnd,state,false).is_err(){pointer_failed(hwnd,state);return LRESULT(0);}
                if let Some(size) = &state.resize {
                    if size.save_failed.get()||size.position_failed.get() { size.changed.set(true);size.position_changed.set(true); }
                    else {
                        let current = size.preferred.get();
                        let target = if current.width > SizeDip::COMPACT.width || current.height > SizeDip::COMPACT.height { SizeDip::COMPACT } else { SizeDip::EXPANDED };
                        if resize_call(hwnd, state, target, None).is_err() { return LRESULT(0); }
                        size.changed.set(true);
                    }
                    size.persist(hwnd); resize_label(state);
                }
            }
            else { command(state, id, notification); }
            return LRESULT(0);
        }
        WM_NCLBUTTONDOWN if custom_call_frame(state.kind,theme::graphite(),state.paint.borrow().high_contrast)=>{
            match shell::begin(hwnd,state,wparam.0 as u32,message_point(lparam)){
                Ok(true)=>return LRESULT(0),Ok(false)=>{},Err(_)=>{pointer_failed(hwnd,state);return LRESULT(0);}
            }
        }
        WM_MOUSEMOVE if state.pointer.get().is_some()=>{
            let mut point=message_point(lparam);
            if !ClientToScreen(hwnd,&mut point).as_bool()||shell::update(hwnd,state,point).is_err(){pointer_failed(hwnd,state);}
            return LRESULT(0);
        }
        WM_LBUTTONUP if state.pointer.get().is_some()=>{
            if shell::finish(hwnd,state,true).is_err(){pointer_failed(hwnd,state);}return LRESULT(0);
        }
        WM_CANCELMODE | WM_CAPTURECHANGED if state.pointer.get().is_some()=>{
            if shell::finish(hwnd,state,false).is_err(){pointer_failed(hwnd,state);}return LRESULT(0);
        }
        WM_KEYDOWN if wparam.0==0x1b&&state.pointer.get().is_some()=>{
            if shell::finish(hwnd,state,false).is_err(){pointer_failed(hwnd,state);}return LRESULT(0);
        }
        WM_SETCURSOR if custom_call_frame(state.kind,theme::graphite(),state.paint.borrow().high_contrast)=>{
            let hit=lparam.0 as u32&0xffff;
            let cursor=match hit{HTLEFT|HTRIGHT=>Some(IDC_SIZEWE),HTBOTTOM=>Some(IDC_SIZENS),HTBOTTOMLEFT=>Some(IDC_SIZENESW),HTBOTTOMRIGHT=>Some(IDC_SIZENWSE),_=>None};
            if let Some(cursor)=cursor{if let Ok(cursor)=LoadCursorW(None,cursor){windows::Win32::UI::WindowsAndMessaging::SetCursor(cursor);return LRESULT(1);}}
        }
        // The entire rounded surface is client-owned; no native frame inset.
        // The proposed client rect is already the full window for both NCCALCSIZE forms.
        WM_NCCALCSIZE if state.kind == Kind::Call => return LRESULT(0),
        // Normal graphite has no sizing-frame style or native frame painter.
        WM_NCPAINT if custom_call_frame(state.kind,theme::graphite(),state.paint.borrow().high_contrast) => return LRESULT(0),
        WM_NCACTIVATE if custom_call_frame(state.kind,theme::graphite(),state.paint.borrow().high_contrast)&&!IsIconic(hwnd).as_bool()=>{
            // Documented -1 lParam updates active state without repainting NC.
            return DefWindowProcW(hwnd,message,wparam,LPARAM(-1));
        }
        WM_NCHITTEST if state.kind == Kind::Call => {
            let mut rect = RECT::default();
            if GetWindowRect(hwnd, &mut rect).is_ok() {
                // Sign-extension is required for monitors left of/above the primary.
                let x = (lparam.0 as u32 as u16 as i16) as i32;
                let y = (((lparam.0 as u32 >> 16) as u16) as i16) as i32;
                let edge = scale(6, state.dpi.get());
                let left = !state.call_controls.get()&&x >= rect.left && x < rect.left + edge;
                let bottom = !state.call_controls.get()&&y < rect.bottom && y >= rect.bottom - edge;
                let hit=if custom_call_frame(state.kind,theme::graphite(),state.paint.borrow().high_contrast){shell::hit_test(x.saturating_sub(rect.left),y.saturating_sub(rect.top),rect.right-rect.left,rect.bottom-rect.top,state.dpi.get(),state.call_controls.get())}
                    else if left&&bottom{HTBOTTOMLEFT}else if left{HTLEFT}else if bottom{HTBOTTOM}else{HTCLIENT};
                return LRESULT(if hit!=HTCLIENT{hit}else if caption_drag_hit(x.saturating_sub(rect.left),y.saturating_sub(rect.top),rect.right.saturating_sub(rect.left),state.dpi.get()){HTCAPTION}else{HTCLIENT}as isize);
            }
        }
        WM_GETMINMAXINFO if state.kind == Kind::Call => {
            if let (Some(size), Some(info)) = (&state.resize, (lparam.0 as *mut MINMAXINFO).as_mut()) {
                if let Ok(layout) = assist_layout::overlay_rects_sized(size.work.get(), state.dpi.get(), !size.manual()&&size.dashboard_window().is_some(), true, SizeDip { width: 4096, height: 4096 }) {
                    if let Some(call) = layout.call {
                        info.ptMinTrackSize = POINT { x: scale(if state.call_controls.get(){520}else{300}, state.dpi.get()), y: scale(if state.call_controls.get(){440}else{320}, state.dpi.get()) };
                        info.ptMaxTrackSize = POINT { x: call.width(), y: call.height() };
                        return LRESULT(0);
                    }
                }
            }
        }
        WM_ENTERSIZEMOVE if state.kind == Kind::Call => {
            if let Some(size)=&state.resize{
                let mut rect=RECT::default();
                let peer=size.dashboard_window().map(|peer|{
                    let mut bounds=RECT::default();GetWindowRect(peer,&mut bounds)
                        .map(|_|(peer,ScreenRect{left:bounds.left,top:bounds.top,right:bounds.right,bottom:bounds.bottom}))
                }).transpose();
                if GetWindowRect(hwnd,&mut rect).is_ok()&&peer.is_ok(){
                    size.begin_gesture(ScreenRect{left:rect.left,top:rect.top,right:rect.right,bottom:rect.bottom},peer.unwrap());
                }else{
                    size.cancel_gesture();reset_review_hotkey(hwnd,state);let _=ShowWindow(hwnd,SW_HIDE);mark_topology_dirty(&state.queue);
                }
            }return LRESULT(0);
        }
        WM_MOVING if state.kind==Kind::Call=>{
            if let(Some(size),Some(rect))=(&state.resize,(lparam.0 as *mut RECT).as_mut()){
                let proposed=ScreenRect{left:rect.left,top:rect.top,right:rect.right,bottom:rect.bottom};
                let mut cursor=POINT::default();
                // Follow the drag handle, not the panel centre. Clamping to the
                // old monitor's bounds would otherwise trap it at their border.
                let destination=if GetCursorPos(&mut cursor).is_ok() {
                    call_panel_position::monitor_at(&size.monitors.borrow(),cursor.x,cursor.y).cloned()
                } else {None};
                if let Some(monitor)=destination {
                    if call_panel_position::drag_rect(monitor.work,proposed).is_some(){
                        size.work.set(monitor.work);*size.device.borrow_mut()=monitor.device;
                    }
                }
                if let Some(bounded)=call_panel_position::drag_rect(size.work.get(),proposed){
                    *rect=RECT{left:bounded.left,top:bounded.top,right:bounded.right,bottom:bounded.bottom};size.moving.set(true);
                }else{let _=GetWindowRect(hwnd,rect);}
            }return LRESULT(1);
        }
        WM_NCLBUTTONDBLCLK if state.kind==Kind::Call&&wparam.0==HTCAPTION as usize=>{
            if let Some(size)=&state.resize{
                let anchor=size.anchor.borrow().clone();
                if let Some(anchor)=anchor {
                    let mut original=RECT::default();
                    if GetWindowRect(hwnd,&mut original).is_err(){return LRESULT(0);}
                    let previous=size.position.replace(None);let position_changed=size.position_changed.get();
                    let previous_device=size.device.replace(anchor.device);let previous_work=size.work.replace(anchor.work);
                    let preferred=size.preferred.get();let changed=size.changed.get();
                    let peer=size.dashboard_window().and_then(|peer|{let mut rect=RECT::default();GetWindowRect(peer,&mut rect).ok().map(|_|(peer,rect))});
                    size.placing.set(true);
                    let result=resize_call(hwnd,state,preferred,None).and_then(|_|resize_call(hwnd,state,preferred,None));
                    match result {
                        Ok(())=>{size.position_changed.set(true);size.persist(hwnd);},
                        Err(_)=>{
                            size.position.replace(previous);size.device.replace(previous_device);size.work.set(previous_work);
                            size.preferred.set(preferred);size.changed.set(changed);size.position_changed.set(position_changed);
                            // The first pass may already have crossed a DPI
                            // boundary before the final anchor fit fails. Roll
                            // back physical windows as well as saved metadata.
                            if let Some((peer,rect))=peer{let _=SetWindowPos(peer,None,rect.left,rect.top,rect.right-rect.left,rect.bottom-rect.top,SWP_NOZORDER|SWP_NOACTIVATE);}
                            if SetWindowPos(hwnd,None,original.left,original.top,original.right-original.left,original.bottom-original.top,SWP_NOZORDER|SWP_NOACTIVATE).is_err(){
                                size.sizing.set(false);let _=ShowWindow(hwnd,SW_HIDE);mark_topology_dirty(&state.queue);
                            }
                            state.queue.push(OverlayAction::CallToolNotice("Spazio insufficiente per la posizione predefinita. Il pannello resta dove lo hai spostato.".into()));
                        },
                    }
                    size.placing.set(false);resize_label(state);
                }else{state.queue.push(OverlayAction::CallToolNotice("Il monitor predefinito non è disponibile. Il pannello resta dove lo hai spostato.".into()));}
            }return LRESULT(0);
        }
        WM_SIZING if state.kind == Kind::Call => {
            if let Some(rect) = (lparam.0 as *mut RECT).as_mut() {
                if state.call_controls.get(){let _=GetWindowRect(hwnd,rect);return LRESULT(1);}
                if let Some(requested) = SizeDip::from_pixels(rect.right.saturating_sub(rect.left), rect.bottom.saturating_sub(rect.top), state.dpi.get()) {
                    if resize_call(hwnd, state, requested, Some(rect)).is_err() { let _ = GetWindowRect(hwnd, rect); }
                }
                return LRESULT(1);
            }
        }
        WM_EXITSIZEMOVE if state.kind == Kind::Call => {
            if let Some(size) = &state.resize {
                let moving=size.moving.get();
                // A topology/resource transition may already have revoked this
                // gesture. Its later exit must not restore an obsolete monitor.
                let Some(start)=size.take_gesture() else{return LRESULT(0);};
                let mut actual = RECT::default();
                if GetWindowRect(hwnd, &mut actual).is_ok() {
                    let final_rect=ScreenRect{left:actual.left,top:actual.top,right:actual.right,bottom:actual.bottom};
                    if size.restore_if_unchanged(&start,final_rect){
                        size.placing.set(true);
                        if restore_gesture_dashboard(size,&start).is_err(){
                            reset_review_hotkey(hwnd,state);let _=ShowWindow(hwnd,SW_HIDE);mark_topology_dirty(&state.queue);
                        }
                        size.placing.set(false);resize_label(state);return LRESULT(0);
                    }
                    let moved=moving&&(start.rect.left!=actual.left||start.rect.top!=actual.top);
                    if let Some(monitor)=call_panel_position::monitor_for_rect(&size.monitors.borrow(),final_rect).cloned() {
                        size.work.set(monitor.work);*size.device.borrow_mut()=monitor.device;
                    }
                    if moved {size.remember(final_rect,state.dpi.get());}
                    let requested=if moved {Some(size.preferred.get())} else {SizeDip::from_pixels(actual.right.saturating_sub(actual.left),actual.bottom.saturating_sub(actual.top),state.dpi.get())};
                    size.placing.set(true);
                    let result=requested.ok_or_else(||Error::new(E_FAIL,"Invalid call panel dimensions"))
                        .and_then(|requested|resize_call(hwnd,state,requested,None));
                    if result.is_ok() {size.persist(hwnd);} else {
                        // Roll back the complete gesture, including a desired
                        // size that was larger than its original physical fit.
                        size.restore(&start);
                        let rect=start.rect;
                        let peer_result=restore_gesture_dashboard(size,&start);
                        let call_result=SetWindowPos(hwnd,None,rect.left,rect.top,rect.width(),rect.height(),SWP_NOZORDER|SWP_NOACTIVATE);
                        if peer_result.is_err()||call_result.is_err(){
                            reset_review_hotkey(hwnd,state);let _=ShowWindow(hwnd,SW_HIDE);mark_topology_dirty(&state.queue);
                        }
                        state.queue.push(OverlayAction::CallToolNotice("Il pannello non entra in questo monitor. Prova a ridurlo prima di spostarlo.".into()));
                    }
                    size.placing.set(false);
                }else{
                    size.restore(&start);let _=restore_gesture_dashboard(size,&start);
                    reset_review_hotkey(hwnd,state);let _=ShowWindow(hwnd,SW_HIDE);mark_topology_dirty(&state.queue);
                }
                resize_label(state);
            }
            return LRESULT(0);
        }
        WM_MEASUREITEM if state.kind==Kind::Call=>{
            if let Some(item)=(lparam.0 as *mut windows::Win32::UI::Controls::MEASUREITEMSTRUCT).as_mut(){if item.CtlType==windows::Win32::UI::Controls::ODT_COMBOBOX{item.itemHeight=scale(36,state.dpi.get())as u32;return LRESULT(1);}}
        }
        WM_DRAWITEM if state.kind == Kind::Call => {
            if let Some(item) = (lparam.0 as *const DRAWITEMSTRUCT).as_ref() {if item.CtlType==windows::Win32::UI::Controls::ODT_COMBOBOX{native_combo::item(state,item);}else{draw_call_button(state, item);}return LRESULT(1); }
        }
        WM_SIZE => {
            if state.kind==Kind::Call{
                if wparam.0==SIZE_MINIMIZED as usize{reset_review_hotkey(hwnd,state);return LRESULT(0);}
                if refresh_call_frame(hwnd,state).is_err(){state.presentation_ready.set(false);reset_review_hotkey(hwnd,state);let _=ShowWindow(hwnd,SW_HIDE);state.queue.push(OverlayAction::StopCall);return LRESULT(0);}
                sync_review_hotkey_from_content(hwnd,state);
            }else{layout_controls(hwnd,state);}return LRESULT(0);
        }
        WM_POWERBROADCAST if state.kind==Kind::Call => {
            state.glass.set(crate::assist_glass::apply(hwnd,state.dpi.get(),theme::graphite()));
            let _=InvalidateRect(hwnd,None,true);return LRESULT(1);
        }
        WM_DWMCOMPOSITIONCHANGED | WM_THEMECHANGED if state.kind==Kind::Call => {
            let _=update_resources(hwnd,state,state.dpi.get());return LRESULT(0);
        }
        WM_DPICHANGED if state.kind==Kind::Call&&state.resize.as_ref().is_some_and(|s|s.sizing.get()||s.placing.get())=>{
            let dpi=(wparam.0&0xffff) as u32;
            if dpi>0&&update_resources(hwnd,state,dpi).is_ok(){
                if let (Some(size),Some(suggested))=(&state.resize,(lparam.0 as *const RECT).as_ref()) {
                    let proposed=ScreenRect{left:suggested.left,top:suggested.top,right:suggested.right,bottom:suggested.bottom};
                    if let Ok(layout)=assist_layout::overlay_rects_sized(size.work.get(),dpi,false,true,assist_layout::call_display_size(size.preferred.get(),state.call_controls.get())) {
                        if let Some(fit)=layout.call {
                            let candidate=ScreenRect{right:proposed.left.saturating_add(fit.width()),bottom:proposed.top.saturating_add(fit.height()),..proposed};
                            if let Some(rect)=call_panel_position::clamp_rect(size.work.get(),candidate){
                                let _=SetWindowPos(hwnd,None,rect.left,rect.top,rect.width(),rect.height(),SWP_NOZORDER|SWP_NOACTIVATE);
                            }
                        }
                    }
                }
                if refresh_call_frame(hwnd,state).is_err()||shell::rebase(hwnd,state).is_err(){pointer_failed(hwnd,state);}return LRESULT(0);
            }
            // Resource failure is handled by the same fail-closed transition as
            // an actual topology change, never by leaving stale DPI resources.
            shell::revoke(hwnd,state);if let Some(size)=&state.resize {size.cancel_gesture();}
            reset_review_hotkey(hwnd,state);let _=ShowWindow(hwnd,SW_HIDE);mark_topology_dirty(&state.queue);return LRESULT(0);
        }
        WM_DISPLAYCHANGE | WM_SETTINGCHANGE | WM_DPICHANGED => {
            reset_review_hotkey(hwnd,state);
            shell::revoke(hwnd,state);
            if message==WM_SETTINGCHANGE && state.kind==Kind::Call {let _=update_resources(hwnd,state,state.dpi.get());}
            if let Some(size) = &state.resize { size.cancel_gesture(); }
            let _ = ShowWindow(hwnd, SW_HIDE);
            mark_topology_dirty(&state.queue); return LRESULT(0);
        }
        WM_ERASEBKGND => return LRESULT(1),
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default(); let dc = BeginPaint(hwnd, &mut ps);
            if !dc.is_invalid() { let mut rect = RECT::default(); if GetClientRect(hwnd, &mut rect).is_ok() {
                paint_client(dc,state,rect);
            } }
            let _ = EndPaint(hwnd, &ps); return LRESULT(0);
        }
        WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX | WM_CTLCOLORBTN => {
            let dc = HDC(wparam.0 as *mut core::ffi::c_void);
            let control = HWND(lparam.0 as *mut core::ffi::c_void);
            let id = GetDlgCtrlID(control);
            let resources = state.paint.borrow();
            let is_input = message == WM_CTLCOLOREDIT || message == WM_CTLCOLORLISTBOX || matches!(id, DETAIL|REPLY|CALL_PROVIDER|CALL_TRANSCRIPT|CALL_SUGGESTION|CALL_TRANSCRIPT_LABEL|CALL_SUGGESTION_LABEL);
            let mut ink = resources.fg;
            if id == STATUS { if let Ok(content) = state.content.try_borrow() { if let Content::Dashboard(view) = &*content {
                if let Some(row) = view.rows.iter().find(|r| Some(&r.id) == view.selected_id.as_ref()) { ink = attention_color(row, ink); }
            } } }
            if matches!(id,CALL_TRANSCRIPT_LABEL|CALL_SOURCE_LABEL|CALL_LANGUAGE_LABEL|CALL_CONTEXT_LABEL|CALL_VOCABULARY_LABEL)&&!resources.high_contrast&&theme::graphite(){ink=crate::assist_style::SECONDARY;}
            if id==CALL_SUGGESTION_LABEL&&!resources.high_contrast&&theme::graphite(){ink=crate::assist_style::ACCENT;}
            if id==CALL_STATUS&&!resources.high_contrast{ink=crate::assist_style::SECONDARY;}
            let (background,brush)=if state.kind==Kind::Call{
                match id{
                    CALL_SOURCE_LABEL|CALL_LANGUAGE_LABEL|CALL_SCOPE=>(resources.bg,resources.background),
                    CALL_CONTEXT|CALL_VOCABULARY=>(resources.well_bg,resources.well),
                    CALL_PROVIDER|CALL_TRANSCRIPT|CALL_TRANSCRIPT_LABEL|CALL_SUGGESTION|CALL_SUGGESTION_LABEL=>(resources.bg,resources.background),
                    _ if message==WM_CTLCOLORLISTBOX=>(resources.input_bg,resources.input),
                    _=>(resources.bg,resources.background),
                }
            }else if is_input{(resources.input_bg,resources.input)}else{(resources.bg,resources.background)};
            SetTextColor(dc,ink);SetBkColor(dc,background);
            return LRESULT(brush.0 as isize);
        }
        _ => {}
    }
    DefWindowProcW(hwnd, message, wparam, lparam)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layered_call_variant_preserves_activation_and_child_navigation_without_frame_edges(){
        let common=(WS_EX_TOOLWINDOW|WS_EX_CONTROLPARENT|WS_EX_TOPMOST).0;
        let edges=(WS_EX_WINDOWEDGE|WS_EX_CLIENTEDGE|WS_EX_STATICEDGE|WS_EX_DLGMODALFRAME).0;
        let layered=call_extended_style(common|edges,true);
        assert_eq!(layered&common,common);assert_ne!(layered&WS_EX_LAYERED.0,0);
        assert_eq!(layered&edges,0);
        assert_eq!(layered&(WS_EX_TRANSPARENT|WS_EX_NOACTIVATE|WS_EX_NOREDIRECTIONBITMAP).0,0);
        assert_eq!(call_extended_style(layered,false),common,"Accessible/native fallback releases only our layering bit");
        assert_eq!(call_extended_style(layered,true),layered,"Stable style never needs a transient bit toggle");
        assert_eq!(overlay_style(Kind::Call,true,false).0&(WS_THICKFRAME|WS_CAPTION).0,0);
        assert_ne!(overlay_style(Kind::Call,true,true).0&WS_THICKFRAME.0,0);
    }
    #[test]
    fn call_focus_is_an_interior_underline_at_each_supported_dpi(){
        for dpi in [96,120,144,192]{
            for(width,height)in [(32,32),(80,36),(128,28),(140,36)]{
                let button=RECT{left:0,top:0,right:scale(width,dpi),bottom:scale(height,dpi)};
                let mark=call_focus_mark(button,dpi);
                assert_eq!(mark.left,scale(12,dpi));assert_eq!(mark.right,button.right-scale(12,dpi));
                assert_eq!(mark.bottom,button.bottom-scale(5,dpi));assert_eq!(mark.bottom-mark.top,scale(2,dpi));
                assert!(mark.left<mark.right&&mark.top>button.top&&mark.bottom<button.bottom);
            }
        }
    }
    #[test]
    fn answer_heading_follows_expansion_while_busy_state_keeps_priority(){
        let mut view=CallView{listening:true,ai_enabled:true,suggestion:"Question reviewed: Why?\nSuggested answer: Because.".into(),..Default::default()};
        assert_eq!(answer_caption(&view,false,ReviewHotkey::Inactive),"Risposta suggerita");
        assert_eq!(answer_caption(&view,true,ReviewHotkey::Inactive),"Domanda e risposta");
        view.task_busy=true;
        assert_eq!(answer_caption(&view,true,ReviewHotkey::Inactive),"Elaborazione…");
        view.task_busy=false;view.review_pending=true;
        assert_eq!(answer_caption(&view,true,ReviewHotkey::Inactive),"Elaborazione…");
        view.review_pending=false;view.suggestion="Unknown output stays visible".into();
        assert_eq!(answer_caption(&view,true,ReviewHotkey::Inactive),"Risposta suggerita");
    }
    #[test]
    fn borderless_frame_policy_retains_accessibility_and_other_window_frames(){
        assert!(custom_call_frame(Kind::Call,true,false));
        assert!(!custom_call_frame(Kind::Call,true,true));
        assert!(!custom_call_frame(Kind::Call,false,false));
        assert!(!custom_call_frame(Kind::Dashboard,true,false));
    }
    use crate::codex_bridge::RequestId;
    fn key() -> AnswerKey { AnswerKey { epoch: 1, request_id: RequestId::Number(3), thread_id: "thread".into(), turn_id: "turn".into() } }
    #[test]
    fn an_unregistered_dashboard_peer_is_cleared_without_querying_native_windows() {
        let size = CallResizeState::new(SizeDip::COMPACT, ScreenRect { left: -1080, top: 190, right: 0, bottom: 1920 });
        size.dashboard.set(HWND(0x1234usize as *mut core::ffi::c_void));
        assert!(size.dashboard_window().is_none());
        assert!(size.dashboard.get().is_invalid());
    }
    #[test]
    fn caption_drag_does_not_take_controls_resize_edges_or_editor_selection() {
        for dpi in [96,120,144,192] {
            let px=|value|scale(value,dpi);let width=px(420);
            assert!(caption_drag_hit(px(20),px(18),width,dpi));
            for (x,y) in [(2,18),(350,18),(20,60),(20,200)]{assert!(!caption_drag_hit(px(x),px(y),width,dpi));}
        }
    }
    #[test]
    fn second_request_and_stopped_audio_have_visible_reasons_in_compact_reader(){
        let mut view=CallView{listening:true,ai_enabled:true,can_review:true,suggestion:"Previous answer".into(),..Default::default()};
        assert_eq!(review_button_caption(&view),"Rispondi");
        view.review_pending=true;assert_eq!(review_button_caption(&view),"Attendi…");
        view.review_pending=false;view.listening=false;view.status="Interruzione del flusso audio: ascolto fermato".into();
        assert_eq!(call_status_text(&view,false),"Interrotto");
        assert_eq!(call_status_text(&view,true),"Interrotto");
        assert!(call_provider_text(&view,true).contains(&view.status));
        assert_eq!(review_button_caption(&view),"Configura ascolto");
        view.listening=true;view.ai_enabled=false;assert_eq!(review_button_caption(&view),"AI spenta");
    }
    #[test]
    fn setup_is_local_and_never_weakens_review_or_hotkey_guards(){
        let idle=CallView{visible:true,..Default::default()};
        assert!(setup_available(&idle));assert_eq!(review_button_caption(&idle),"Configura ascolto");
        assert!(review_action(&idle,true).is_none());assert!(!review_hotkey_eligible(&idle,true));
        assert_eq!(call_action(&idle,CALL_REVIEW),None);
        for view in [CallView{listening:true,..idle.clone()},CallView{task_busy:true,..idle.clone()},CallView{review_pending:true,..idle}]{assert!(!setup_available(&view));}
    }
    #[test]
    fn language_chip_uses_the_effective_session_instead_of_guessing_profile(){
        let mut view=CallView{language:CallLanguage::Profile,..Default::default()};
        assert_eq!(call_language_caption(&view),"Profilo");
        view.effective_language="auto".into();assert_eq!(call_language_caption(&view),"Auto");
        view.effective_language="en".into();assert_eq!(call_language_caption(&view),"EN");
    }
    #[test]
    fn manual_layout_keeps_size_and_position_when_dashboard_visibility_changes() {
        let work=ScreenRect{left:-1080,top:190,right:0,bottom:1920};
        let desired=SizeDip{width:1000,height:900};
        let alone=panel_layout(work,96,false,true,desired,true).unwrap().call.unwrap();
        let both=panel_layout(work,96,true,true,desired,true).unwrap().call.unwrap();
        assert_eq!((alone.width(),alone.height()),(both.width(),both.height()));
        let size=CallResizeState::new(desired,work);*size.device.borrow_mut()="secondary".into();
        size.remember(ScreenRect{left:-1050,top:500,right:-50,bottom:1400},96);
        assert!(size.manual());assert_eq!(size.place(alone,96),size.place(both,96));
        *size.device.borrow_mut()="different display".into();assert!(!size.manual());
        assert_eq!(size.place(both,96),both);
        let narrow=ScreenRect{left:0,top:0,right:640,bottom:1000};
        assert!(panel_layout(narrow,96,true,true,SizeDip::COMPACT,true).is_ok());
        assert!(panel_layout(narrow,96,true,true,SizeDip::COMPACT,false).is_err(),"Reset must retain the manual position when anchored peers cannot fit");
    }
    #[test]
    fn explicit_primary_position_survives_refresh_and_default_anchor_is_independent() {
        let primary=ScreenRect{left:0,top:200,right:1920,bottom:1080};
        let secondary=ScreenRect{left:-1920,top:0,right:0,bottom:1080};
        let size=CallResizeState::new(SizeDip::COMPACT,primary);
        size.anchor.replace(Some(Monitor{device:"SECONDARY".into(),primary:false,work:secondary}));
        size.device.replace("PRIMARY".into());
        size.remember(ScreenRect{left:200,top:300,right:620,bottom:1020},96);
        assert!(size.manual());
        assert_eq!(size.position.borrow().as_ref().unwrap().device,"PRIMARY");
        assert_eq!(size.anchor.borrow().as_ref().unwrap().device,"SECONDARY");
        let default=panel_layout(primary,96,false,true,SizeDip::COMPACT,true).unwrap().call.unwrap();
        assert_eq!(size.place(default,96).left,200);
        // The already selected primary keeps its DIP offset after a DPI change.
        let resized=ScreenRect{left:0,top:0,right:525,bottom:600};
        assert_eq!(size.place(resized,120),ScreenRect{left:250,top:325,right:775,bottom:925});
    }
    #[test]
    fn canceled_native_gesture_preserves_unfitted_preference_and_pending_saves() {
        let work=ScreenRect{left:0,top:0,right:1920,bottom:800};
        let original=assist_layout::overlay_rects_sized(work,96,false,true,SizeDip::EXPANDED).unwrap().call.unwrap();
        assert_eq!(original.height(),768);
        for pending in [false,true] {
            let size=CallResizeState::new(SizeDip::EXPANDED,work);
            size.device.replace("PRIMARY".into());size.remember(original,96);
            let position=size.position.borrow().clone();
            size.changed.set(pending);size.position_changed.set(pending);
            size.save_failed.set(true);size.position_failed.set(true);
            size.begin_gesture(original,None);
            // WM_SIZING and an intermediate move update transient state.
            size.preferred.set(SizeDip::COMPACT);size.changed.set(true);
            size.work.set(ScreenRect{left:2000,top:0,right:3920,bottom:1080});
            size.position.replace(Some(PositionDip{device:"SECONDARY".into(),x:20,y:40}));
            size.device.replace("SECONDARY".into());size.position_changed.set(true);size.moving.set(true);
            let start=size.take_gesture().unwrap();
            assert!(size.restore_if_unchanged(&start,original));
            assert_eq!(size.preferred.get(),SizeDip::EXPANDED,"Escape must not save the clipped768DIP as the desired900DIP");
            assert_eq!(*size.position.borrow(),position);
            assert_eq!(*size.device.borrow(),"PRIMARY");assert_eq!(size.work.get(),work);
            assert_eq!(size.changed.get(),pending);assert_eq!(size.position_changed.get(),pending);
            assert!(size.save_failed.get()&&size.position_failed.get());
            assert!(!size.sizing.get()&&!size.moving.get());
        }
    }
    #[test]
    fn revoked_gesture_cannot_commit_a_late_exit_or_restore_an_old_monitor() {
        let work=ScreenRect{left:-1920,top:0,right:0,bottom:1080};
        let original=ScreenRect{left:-1000,top:100,right:-360,bottom:1000};
        let size=CallResizeState::new(SizeDip::EXPANDED,work);size.device.replace("SECONDARY".into());
        size.begin_gesture(original,None);size.device.replace("PRIMARY".into());size.preferred.set(SizeDip::COMPACT);
        size.cancel_gesture();
        assert_eq!(*size.device.borrow(),"SECONDARY");assert_eq!(size.preferred.get(),SizeDip::EXPANDED);
        // A genuine topology refresh may now choose fresh bounds. A delayed
        // WM_EXITSIZEMOVE must not reapply the cancelled snapshot afterwards.
        size.device.replace("FRESH".into());
        assert!(size.take_gesture().is_none());assert_eq!(*size.device.borrow(),"FRESH");
        size.begin_gesture(original,None);let start=size.take_gesture().unwrap();
        let moved=ScreenRect{left:original.left+20,right:original.right+20,..original};
        assert!(!size.restore_if_unchanged(&start,moved),"A completed move still follows ordinary layout and persistence");
    }
    #[test]
    fn canceled_anchored_resize_restores_original_owned_dashboard_bounds() {
        let work=ScreenRect{left:0,top:0,right:1200,bottom:1000};
        let original=assist_layout::overlay_rects_sized(work,96,true,true,SizeDip::COMPACT).unwrap();
        let enlarged=assist_layout::overlay_rects_sized(work,96,true,true,SizeDip{width:800,height:720}).unwrap();
        let dashboard=original.dashboard.unwrap();
        assert_eq!(dashboard.width(),480);assert_eq!(enlarged.dashboard.unwrap().width(),352);
        let peer=HWND(0x1234usize as *mut core::ffi::c_void);
        let size=CallResizeState::new(SizeDip::COMPACT,work);
        size.begin_gesture(original.call.unwrap(),Some((peer,dashboard)));
        let start=size.take_gesture().unwrap();
        assert!(size.restore_if_unchanged(&start,original.call.unwrap()));
        assert_eq!(start.dashboard_to_restore(Some(peer)),Some((peer,dashboard)),"Native rollback must restore480px, not retain the transient352px");
        assert!(start.dashboard_to_restore(None).is_none(),"Do not restore a closed peer");
        assert!(start.dashboard_to_restore(Some(HWND(0x5678usize as *mut core::ffi::c_void))).is_none(),"Do not apply another window's saved bounds");
    }
    #[test]
    fn explicit_monitor_selection_recovers_missing_position_but_refresh_does_not() {
        let mut manager=OverlayManager::new();
        let size=Rc::new(CallResizeState::new(SizeDip::COMPACT,ScreenRect{left:0,top:0,right:1920,bottom:1080}));
        let saved=PositionDip{device:"UNPLUGGED".into(),x:40,y:80};
        size.position.replace(Some(saved.clone()));manager.call_size=Some(Rc::clone(&size));
        assert!(!manager.reset_manual_position_on_monitor_change(None));
        assert_eq!(*size.position.borrow(),Some(saved));
        assert!(manager.reset_manual_position_on_monitor_change(Some("SECONDARY")));
        assert!(size.position.borrow().is_none());
        manager.config.monitor_device=Some("SECONDARY".into());
        size.position.replace(Some(PositionDip{device:"PRIMARY".into(),x:10,y:20}));
        assert!(!manager.reset_manual_position_on_monitor_change(Some("SECONDARY")));
        assert_eq!(size.position.borrow().as_ref().unwrap().device,"PRIMARY");
    }
    #[test]
    fn disabled_manager_has_no_windows_queue_or_retained_provider_data() {
        let mut manager = OverlayManager::new();
        manager.apply_dashboard(DashboardView { detail: "unused provider data".into(), ..Default::default() });
        manager.apply_call(CallView { visible: true, ..Default::default() });
        assert!(manager.dashboard.is_none() && manager.call.is_none() && manager.queue.is_none());
        assert!(manager.dashboard_view.detail.is_empty());
        assert_eq!(manager.sync(OverlayConfig::default()).unwrap(), OverlayAvailability::Off);
        assert!(manager.drain_actions().is_empty());
    }
    #[test]
    fn stop_is_never_dropped_and_removes_queued_call_start_actions() {
        let queue = ActionQueue { actions: RefCell::new(VecDeque::new()), wake: Cell::new(HWND::default()) };
        queue.push(OverlayAction::ConfirmCall { candidate_key: 1, context: String::new(), vocabulary: String::new(), with_ai: true, language: CallLanguage::Profile });
        while queue.actions.borrow().len() < MAX_ACTIONS { queue.push(OverlayAction::Refresh); }
        assert!(!queue.push(OverlayAction::SelectThread("overflow".into())));
        assert!(queue.push(OverlayAction::StopCall));
        assert!(queue.push(OverlayAction::CloseCall));
        let actions = queue.actions.borrow();
        assert!(matches!(actions.front(), Some(OverlayAction::StopCall)));
        assert!(!actions.iter().any(|a| matches!(a, OverlayAction::ConfirmCall { .. })));
        assert!(actions.iter().any(|a| matches!(a, OverlayAction::CloseCall)));
    }
    #[test]
    fn manual_review_requires_confirmed_visible_ai_and_never_repeats_queued_requests() {
        let ready=CallView{visible:true,listening:true,ai_enabled:true,can_review:true,..Default::default()};
        assert_eq!(review_action(&ready,true),Some(OverlayAction::RequestCallReview));
        assert!(review_action(&ready,false).is_none());
        for view in [CallView{visible:false,..ready.clone()},CallView{listening:false,..ready.clone()},CallView{ai_enabled:false,..ready.clone()},CallView{can_review:false,..ready.clone()},CallView{review_pending:true,..ready.clone()},CallView{task_busy:true,..ready.clone()}]{assert!(review_action(&view,true).is_none());}
        let busy=CallView{review_pending:true,task_busy:true,..ready.clone()};
        assert!(review_hotkey_eligible(&busy,true)); // The reserved chord stays owned, but cannot send.
        let queue=ActionQueue{actions:RefCell::new(VecDeque::new()),wake:Cell::new(HWND::default())};
        assert!(queue.push(OverlayAction::RequestCallReview));assert!(!queue.push(OverlayAction::RequestCallReview));
        assert!(queue.push(OverlayAction::StopCall));assert!(!queue.push(OverlayAction::RequestCallReview));
        let actions=queue.actions.borrow();assert_eq!(actions.len(),1);assert!(matches!(actions.front(),Some(OverlayAction::StopCall)));
    }
    #[test]
    fn review_hotkey_checks_exact_chord_and_failed_registration_is_not_retried_each_frame() {
        assert_eq!(hotkey_change(ReviewHotkey::Inactive,true),HotkeyChange::Register);
        assert_eq!(hotkey_change(ReviewHotkey::Unavailable,true),HotkeyChange::Keep);
        assert_eq!(hotkey_change(ReviewHotkey::Registered,true),HotkeyChange::Keep);
        assert_eq!(hotkey_change(ReviewHotkey::Registered,false),HotkeyChange::Reset);
        assert_eq!(hotkey_change(ReviewHotkey::Unavailable,false),HotkeyChange::Reset);
        assert_eq!(hotkey_change(ReviewHotkey::Inactive,false),HotkeyChange::Keep);
        let chord=usize::from(VK_CAPITAL.0)<<16|MOD_CONTROL.0 as usize;
        assert!(review_hotkey_message(REVIEW_HOTKEY_ID as usize,chord,true));
        assert!(!review_hotkey_message(REVIEW_HOTKEY_ID as usize,usize::from(VK_CAPITAL.0)<<16,true));
        assert!(!review_hotkey_message(REVIEW_HOTKEY_ID as usize,(0x20usize<<16)|0x3,true)); // Former Ctrl+Alt+Space is no longer bound.
        assert!(!review_hotkey_message(REVIEW_HOTKEY_ID as usize,chord,false));
        assert!(!review_hotkey_message(REVIEW_HOTKEY_ID as usize+1,chord,true));
        assert!(!review_hotkey_message(REVIEW_HOTKEY_ID as usize,chord|4,true));
        assert!(!review_hotkey_message(REVIEW_HOTKEY_ID as usize,chord^(1<<16),true));
        let message=MSG{message:WM_HOTKEY,..Default::default()};assert!(!translate_message(&message));
    }
    #[test]
    fn unsupported_or_ambiguous_question_forms_cannot_emit_partial_answers() {
        let mut form = QuestionForm { key: key(), questions: vec![Prompt { id: "a".into(), text: "Question".into(), options: vec!["Choice".into()] }] };
        assert!(valid_question(&form));
        form.questions.push(form.questions[0].clone()); assert!(!valid_question(&form));
        form.questions.clear(); assert!(!valid_question(&form));
        for i in 0..4 { form.questions.push(Prompt { id: i.to_string(), text: String::new(), options: Vec::new() }); }
        assert!(!valid_question(&form));
    }
    #[test]
    fn confirmation_requires_capability_and_a_current_candidate() {
        let mut view = CallView { candidate_key: Some(42), ..Default::default() };
        assert!(call_action(&view, CONFIRM).is_none());
        view.can_listen = true;
        assert_eq!(call_action(&view, CONFIRM), Some(OverlayAction::ConfirmCall { candidate_key: 42, context: String::new(), vocabulary: String::new(), with_ai: false, language: CallLanguage::Profile }));
        assert_eq!(call_action(&view, CONFIRM_AI), Some(OverlayAction::ConfirmCall { candidate_key: 42, context: String::new(), vocabulary: String::new(), with_ai: true, language: CallLanguage::Profile }));
        view.listening = true; assert!(call_action(&view, CONFIRM).is_none());
        assert_eq!(call_action(&view, STOP), Some(OverlayAction::StopCall));
    }
    #[test]
    fn call_language_is_a_bounded_trusted_choice_and_is_frozen_while_busy() {
        assert_eq!(CallLanguage::default(),CallLanguage::Profile);
        assert_eq!(CallLanguage::Profile.stt_code(),None);
        assert_eq!(CallLanguage::English.stt_code(),Some("en"));
        assert_eq!(CallLanguage::Italian.stt_code(),Some("it"));
        assert_eq!(CallLanguage::Automatic.stt_code(),Some("auto"));
        let mut view=CallView{can_listen:true,candidate_key:Some(7),language:CallLanguage::English,..Default::default()};
        assert_eq!(language_action(&view,true,2),Some(OverlayAction::SelectCallLanguage{language:CallLanguage::English}));
        assert!(language_action(&view,false,2).is_none());
        for index in [-1,4,isize::MAX]{assert!(language_action(&view,true,index).is_none());}
        assert!(matches!(call_action(&view,CONFIRM_AI),Some(OverlayAction::ConfirmCall{language:CallLanguage::English,..})));
        view.task_busy=true;assert!(language_action(&view,true,1).is_none());assert!(call_action(&view,CONFIRM_AI).is_none());
        view.task_busy=false;view.review_pending=true;assert!(language_action(&view,true,1).is_none());assert!(call_action(&view,CONFIRM_AI).is_none());
        view.review_pending=false;view.listening=true;assert!(language_action(&view,true,1).is_none());assert!(call_action(&view,CONFIRM_AI).is_none());
        let queue=ActionQueue{actions:RefCell::new(VecDeque::new()),wake:Cell::new(HWND::default())};
        queue.push(OverlayAction::SelectCallLanguage{language:CallLanguage::English});queue.push(OverlayAction::StopCall);
        assert_eq!(queue.actions.borrow().len(),1);assert!(matches!(queue.actions.borrow().front(),Some(OverlayAction::StopCall)));
    }

    #[test]
    fn confirmation_uses_current_native_choices_before_selection_snapshot_catches_up() {
        let view=CallView{candidate_key:Some(1),candidates:vec![CallTarget{key:1,label:"App A".into()},CallTarget{key:2,label:"App B".into()}],..Default::default()};
        assert_eq!(selected_call_options(&view,1,2),Some((2,CallLanguage::English)));
        for (target,language) in [(-1,2),(2,2),(1,-1),(1,4)]{assert_eq!(selected_call_options(&view,target,language),None);}
    }

    #[test]
    fn recreated_context_is_restored_without_overwriting_ordinary_user_edits() {
        let default=CallView::default();
        let retained=CallView{context_text:"Manually typed call context".into(),..Default::default()};
        assert!(context_needs_update(false,&default,&default));
        // Disable clears the manager view. Re-enable first initializes a native
        // window with that empty view, then the Assistant restores revision-zero
        // retained context. This second update must populate the native edit.
        assert!(context_needs_update(true,&default,&retained));
        // Unchanged model snapshots leave any newer in-progress native edits alone.
        assert!(!context_needs_update(true,&retained,&retained));
        let imported=CallView{context_revision:1,..retained.clone()};
        assert!(context_needs_update(true,&retained,&imported));
        assert!(!context_needs_update(true,&imported,&imported));
    }
    #[test]
    fn vocabulary_limit_counts_utf8_bytes_and_all_activity_locks_session_fields() {
        assert!(valid_vocabulary(""));
        assert!(valid_vocabulary("std::move, noexcept, unique_ptr"));
        assert!(valid_vocabulary(&"é".repeat(256)));
        assert!(!valid_vocabulary(&"é".repeat(257)));
        assert!(!valid_vocabulary(&"a".repeat(513)));
        assert!(!valid_vocabulary("a\0b"));
        let idle=CallView::default();assert!(session_fields_editable(&idle));
        for active in [CallView{listening:true,..idle.clone()},CallView{task_busy:true,..idle.clone()},CallView{review_pending:true,..idle.clone()}] {
            assert!(!session_fields_editable(&active));
        }
    }

    #[test]
    fn only_review_is_an_ai_action_and_retired_command_ids_are_inert() {
        let mut view=CallView {visible:true,listening:true,ai_enabled:true,can_review:true,
            can_summarize:true,can_translate:true,export_text:"retained transcript".into(),..Default::default()};
        assert_eq!(call_action(&view,CALL_REVIEW),Some(OverlayAction::RequestCallReview));
        // Retired native IDs: Riassumi, Trad.IT, Trad.EN, Esporta. Capability
        // data retained by the backend must not reactivate these UI commands.
        for id in [216,217,218,220] {assert_eq!(call_action(&view,id),None);}
        view.ai_enabled=false;assert_eq!(call_action(&view,CALL_REVIEW),None);
        view.listening=false;view.task_busy=true;
        assert_eq!(call_action(&view,CALL_REVIEW),None);
        assert_eq!(call_action(&view,STOP),Some(OverlayAction::StopCall));
        let queue=ActionQueue{actions:RefCell::new(VecDeque::new()),wake:Cell::new(HWND::default())};
        queue.push(OverlayAction::SummarizeCall{context:String::new()});queue.push(OverlayAction::TranslateCall{english:false,context:String::new()});queue.push(OverlayAction::StopCall);
        assert_eq!(queue.actions.borrow().len(),1);
    }
    #[test]
    fn call_controls_stay_explicit_and_only_close_after_actual_startup() {
        assert!(!call_controls_after_update(false,false,false));
        assert!(!call_controls_after_update(false,false,true));
        assert!(call_controls_after_update(true,false,false));
        assert!(!call_controls_after_update(true,false,true));
        assert!(call_controls_after_update(true,true,true));
        assert!(call_controls_after_update(true,true,false));
    }
    #[test]
    fn failed_window_update_closes_provider_views_and_requests_stop() {
        let mut manager = OverlayManager::new();
        manager.config.call_panel = true; manager.config.codex_dashboard = true;
        manager.availability = OverlayAvailability::Ready;
        manager.call_view = CallView { visible: true, listening: true, transcript: "Synthetic private text".into(), ..Default::default() };
        manager.dashboard_view.detail = "Synthetic chat".into();
        manager.close_after_error();
        assert_eq!(manager.availability, OverlayAvailability::Off);
        assert!(manager.call.is_none() && manager.dashboard.is_none());
        assert_eq!(manager.call_view, CallView::default());
        assert_eq!(manager.dashboard_view, DashboardView::default());
        assert!(manager.drain_actions().iter().any(|action| matches!(action, OverlayAction::StopCall)));
        assert!(manager.config.call_panel && manager.config.codex_dashboard);
    }
    #[test]
    fn an_invisible_interval_rearms_a_later_call_with_the_same_identity() {
        let mut manager = OverlayManager::new(); manager.config.call_panel = true;
        manager.suppressed_call = Some(Some(7));
        manager.apply_call(CallView { visible: false, candidate_key: Some(7), ..Default::default() });
        assert!(manager.suppressed_call.is_none());
        take_topology_dirty();
        manager.apply_call(CallView { visible: true, candidate_key: Some(7), ..Default::default() });
        assert!(take_topology_dirty());
    }
    #[test]
    fn readonly_content_is_bounded_and_keeps_the_selected_chat_visible() {
        let rows = (0..200).map(|i| ChatRow { id: i.to_string(), title: "title".into(), ..Default::default() }).collect();
        let view = bounded_dashboard(DashboardView { rows, selected_id: Some("199".into()), detail: "x".repeat(70000), ..Default::default() });
        assert_eq!(view.rows.len(), MAX_ROWS);
        assert!(view.rows.iter().any(|r| r.id == "199"));
        assert_eq!(view.detail.len(), 65536);
        assert_eq!(bounded("a\0b", 10), "a\u{FFFD}b");
    }
    #[test]
    fn monitor_choices_are_sorted_unique_and_never_primary() {
        let work = ScreenRect { left: 0, top: 0, right: 1920, bottom: 1080 };
        let monitors = [("primary", true), ("right", false), ("left", false), ("left", false)]
            .into_iter().map(|(device, primary)| Monitor { device: device.into(), primary, work }).collect();
        assert_eq!(secondary_device_names(monitors), vec!["left", "right"]);
        assert!(secondary_device_names(Vec::new()).is_empty());
    }
    #[test]
    fn dpi_topology_signal_is_consumed_once_without_monitor_enumeration() {
        TOPOLOGY_DIRTY.with(|flag| flag.set(true));
        assert!(take_topology_dirty()); assert!(!take_topology_dirty());
    }
    #[test]
    fn call_visibility_requests_coordinator_layout_and_never_rearms_a_closed_candidate() {
        let mut manager = OverlayManager::new();
        manager.config.call_panel = true;
        let view = CallView { visible: true, candidate_key: Some(7), ..Default::default() };
        manager.apply_call(view.clone());
        assert!(take_topology_dirty());
        assert!(manager.call.is_none());
        assert_eq!(manager.availability, OverlayAvailability::Off);
        manager.suppressed_call = Some(Some(7));
        for _ in 0..5 { manager.apply_call(view.clone()); assert!(!take_topology_dirty()); }
        manager.apply_call(CallView { candidate_key: Some(8), ..view });
        assert!(take_topology_dirty());
    }
    #[test]
    fn input_context_changes_only_for_thread_request_or_prompt_identity() {
        let mut previous = DashboardView { selected_id: Some("thread".into()),
            question: Some(QuestionForm { key: key(), questions: vec![Prompt { id: "p".into(), text: "Question".into(), options: Vec::new() }] }), ..Default::default() };
        let mut next = previous.clone(); next.detail = "New message".into(); next.usage = "Updated metrics".into();
        assert!(same_input_context(&previous, &next));
        next.question.as_mut().unwrap().questions[0].text = "Updated label".into();
        assert!(same_input_context(&previous, &next));
        next.question.as_mut().unwrap().key.epoch += 1;
        assert!(!same_input_context(&previous, &next));
        next = previous.clone(); next.selected_id = Some("another thread".into());
        assert!(!same_input_context(&previous, &next));
        next = previous.clone(); next.question.as_mut().unwrap().questions[0].id = "different prompt".into();
        assert!(!same_input_context(&previous, &next));
        previous.question = None; next.question = None; next.selected_id = previous.selected_id.clone();
        assert!(same_input_context(&previous, &next));
    }
    #[test]
    fn localized_attention_colors_distinguish_question_completion_and_message() {
        let mut row = ChatRow { attention: true, ..Default::default() };
        for (label, expected) in [("Domanda", AttentionTone::Question), ("Conclusa", AttentionTone::Complete), ("In corso", AttentionTone::Message)] {
            row.statuslabel = label.into(); assert_eq!(attention_tone(&row), expected);
        }
        row.attention = false; assert_eq!(attention_tone(&row), AttentionTone::Normal);
    }
}
