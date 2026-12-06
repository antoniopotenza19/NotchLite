// Original NotchLite module. SPDX-License-Identifier: Apache-2.0
//! Pointer gestures for the ordinary graphite popup, without a sizing frame.
use super::*;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetCapture,ReleaseCapture,SetCapture};

#[derive(Clone,Copy)]
pub(super) struct Gesture {
    base:POINT,
    last:POINT,
    rect:ScreenRect,
    hit:u32,
}
impl Gesture {
    fn rebased(self,rect:ScreenRect)->Self {Self{base:self.last,rect,..self}}
    fn delta(self,screen:POINT)->(i64,i64) {
        (i64::from(screen.x)-i64::from(self.base.x),i64::from(screen.y)-i64::from(self.base.y))
    }
}
fn bounds(hwnd:HWND)->Result<ScreenRect>{
    let mut rect=RECT::default();unsafe{GetWindowRect(hwnd,&mut rect)?;}
    Ok(ScreenRect{left:rect.left,top:rect.top,right:rect.right,bottom:rect.bottom})
}
fn translated(gesture:Gesture,screen:POINT)->Option<ScreenRect>{
    let(dx,dy)=gesture.delta(screen);let r=gesture.rect;
    Some(ScreenRect{left:(i64::from(r.left)+dx).try_into().ok()?,right:(i64::from(r.right)+dx).try_into().ok()?,
        top:(i64::from(r.top)+dy).try_into().ok()?,bottom:(i64::from(r.bottom)+dy).try_into().ok()?})
}
fn anchored(width:i32,height:i32,right:i32,top:i32)->Option<ScreenRect>{
    if width<=0||height<=0{return None;}
    Some(ScreenRect{left:(i64::from(right)-i64::from(width)).try_into().ok()?,right,top,
        bottom:(i64::from(top)+i64::from(height)).try_into().ok()?})
}
fn resized(gesture:Gesture,screen:POINT,work:ScreenRect,dpi:u32)->Option<ScreenRect>{
    if dpi==0{return None;}
    let(dx,dy)=gesture.delta(screen);let r=gesture.rect;
    let left=matches!(gesture.hit,HTLEFT|HTBOTTOMLEFT);let bottom=matches!(gesture.hit,HTBOTTOM|HTBOTTOMLEFT);
    if !left&&!bottom{return None;}
    let max_w=i64::from(r.right)-i64::from(work.left);let max_h=i64::from(work.bottom)-i64::from(r.top);
    let min_w=i64::from(scale(300,dpi));let min_h=i64::from(scale(320,dpi));
    if r.right>work.right||r.top<work.top||max_w<min_w||max_h<min_h{return None;}
    let width=(i64::from(r.width())-if left{dx}else{0}).clamp(min_w,max_w);
    let height=(i64::from(r.height())+if bottom{dy}else{0}).clamp(min_h,max_h);
    anchored(width.try_into().ok()?,height.try_into().ok()?,r.right,r.top)
}
fn release_owned_capture(hwnd:HWND){
    if !render_check::active()&&unsafe{GetCapture()}==hwnd{unsafe{let _=ReleaseCapture();}}
}

pub(super) fn begin(hwnd:HWND,state:&WindowState,hit:u32,screen:POINT)->Result<bool>{
    if state.pointer.get().is_some()||state.destroyed.get()
        ||!custom_call_frame(state.kind,theme::graphite(),state.paint.borrow().high_contrast)
        ||!matches!(hit,HTCAPTION|HTLEFT|HTBOTTOM|HTBOTTOMLEFT)
        ||(hit!=HTCAPTION&&state.call_controls.get()){return Ok(false);}
    let Some(size)=&state.resize else{return Ok(false);};
    let rect=bounds(hwnd)?;
    // Reuse the complete existing metadata/peer snapshot. No settings are saved
    // until the ordinary commit path receives WM_EXITSIZEMOVE.
    unsafe{SendMessageW(hwnd,WM_ENTERSIZEMOVE,WPARAM(0),LPARAM(0));}
    if !size.sizing.get()||size.gesture.borrow().is_none(){return Err(Error::new(E_FAIL,"Impossibile iniziare lo spostamento della capsula"));}
    state.pointer.set(Some(Gesture{base:screen,last:screen,rect,hit}));
    if !render_check::active(){
        unsafe{SetCapture(hwnd);}
        if unsafe{GetCapture()}!=hwnd{
            finish(hwnd,state,false)?;
            return Err(Error::new(E_FAIL,"Acquisizione del puntatore non disponibile"));
        }
    }
    Ok(true)
}

pub(super) fn update(hwnd:HWND,state:&WindowState,screen:POINT)->Result<()>{
    let Some(mut gesture)=state.pointer.get()else{return Ok(());};
    let Some(size)=&state.resize else{return Err(Error::new(E_FAIL,"Stato della capsula non disponibile"));};
    if !size.sizing.get(){return Err(Error::new(E_FAIL,"Spostamento della capsula revocato"));}
    gesture.last=screen;
    // SetWindowPos can synchronously enter WM_DPICHANGED. Its rebase must see
    // this event's point, and must not be overwritten when this call returns.
    state.pointer.set(Some(gesture));
    let rect=if gesture.hit==HTCAPTION{
        let destination=call_panel_position::monitor_at(&size.monitors.borrow(),screen.x,screen.y).cloned();
        if let Some(monitor)=destination {size.work.set(monitor.work);size.device.replace(monitor.device);}
        let proposed=translated(gesture,screen).ok_or_else(||Error::new(E_FAIL,"Coordinate della capsula fuori intervallo"))?;
        let rect=call_panel_position::drag_rect(size.work.get(),proposed).ok_or_else(||Error::new(E_FAIL,"La capsula non entra nel monitor"))?;
        size.moving.set(true);rect
    }else{
        let wanted=resized(gesture,screen,size.work.get(),state.dpi.get()).ok_or_else(||Error::new(E_FAIL,"Dimensioni della capsula non disponibili"))?;
        let requested=SizeDip::from_pixels(wanted.width(),wanted.height(),state.dpi.get()).ok_or_else(||Error::new(E_FAIL,"DPI della capsula non disponibile"))?;
        let manual=size.manual();
        let mut fitted=RECT{left:wanted.left,top:wanted.top,right:wanted.right,bottom:wanted.bottom};
        resize_call(hwnd,state,requested,Some(&mut fitted))?;
        // The layout helper may choose its default anchor or round DIP to px.
        // Keep this pointer gesture's physical right/top anchor in both modes.
        let rect=anchored(fitted.right-fitted.left,fitted.bottom-fitted.top,gesture.rect.right,gesture.rect.top)
            .filter(|r|r.left>=size.work.get().left&&r.top>=size.work.get().top&&r.right<=size.work.get().right&&r.bottom<=size.work.get().bottom)
            .ok_or_else(||Error::new(E_FAIL,"Dimensioni della capsula fuori dal monitor"))?;
        if manual{size.remember(rect,state.dpi.get());}
        rect
    };
    if state.pointer.get().is_none()||!size.sizing.get(){return Ok(());}
    unsafe{SetWindowPos(hwnd,None,rect.left,rect.top,rect.width(),rect.height(),SWP_NOZORDER|SWP_NOACTIVATE)?;}
    Ok(())
}

pub(super) fn rebase(hwnd:HWND,state:&WindowState)->Result<()>{
    if let Some(gesture)=state.pointer.get(){state.pointer.set(Some(gesture.rebased(bounds(hwnd)?)));}
    Ok(())
}

pub(super) fn finish(hwnd:HWND,state:&WindowState,commit:bool)->Result<()>{
    // ReleaseCapture sends WM_CAPTURECHANGED even for our own release. Clear
    // first so that the reentrant cancellation cannot roll back a real commit.
    if state.pointer.take().is_none(){return Ok(());}
    release_owned_capture(hwnd);
    let Some(size)=&state.resize else{return Ok(());};
    if commit{
        unsafe{SendMessageW(hwnd,WM_EXITSIZEMOVE,WPARAM(0),LPARAM(0));}
        return Ok(());
    }
    let Some(snapshot)=size.take_gesture()else{return Ok(());};
    size.restore(&snapshot);
    let placing=size.placing.replace(true);
    let peer=unsafe{restore_gesture_dashboard(size,&snapshot)};
    let r=snapshot.rect;
    let own=unsafe{SetWindowPos(hwnd,None,r.left,r.top,r.width(),r.height(),SWP_NOZORDER|SWP_NOACTIVATE)};
    // A cross-DPI rollback can synchronously re-fit the HWND. Preserve the
    // original desired size and pending-save flags, not that temporary fit.
    size.restore(&snapshot);
    size.placing.set(placing);resize_label(state);
    peer?;own
}

/// Topology/destruction revokes a gesture without moving HWNDs onto a stale
/// display. The coordinator will choose current placement and stop capture.
pub(super) fn revoke(hwnd:HWND,state:&WindowState){
    state.pointer.take();release_owned_capture(hwnd);
    if let Some(size)=&state.resize{size.cancel_gesture();}
}

#[cfg(test)]
mod tests{
    use super::*;
    fn gesture(hit:u32)->Gesture {Gesture{base:POINT{x:-800,y:-700},last:POINT{x:-800,y:-700},rect:ScreenRect{left:-800,top:-700,right:-240,bottom:-340},hit}}
    const WORK:ScreenRect=ScreenRect{left:-1920,top:-1080,right:0,bottom:0};
    #[test]
    fn resize_preserves_right_top_and_clamps_minimum_without_sign_loss(){
        let g=gesture(HTBOTTOMLEFT);
        let small=resized(g,POINT{x:200,y:-1200},WORK,96).unwrap();
        assert_eq!(small,ScreenRect{left:-540,top:-700,right:-240,bottom:-380});
        let large=resized(g,POINT{x:i32::MIN,y:i32::MAX},WORK,96).unwrap();
        assert_eq!(large,ScreenRect{left:-1920,top:-700,right:-240,bottom:0});
        assert_eq!(resized(g,POINT{x:0,y:0},WORK,0),None);
    }
    #[test]
    fn one_axis_resize_keeps_the_other_axis_and_obeys_dpi_minimum(){
        let g=Gesture{rect:ScreenRect{left:-1000,top:-1000,right:-300,bottom:-200},..gesture(HTLEFT)};
        let rect=resized(g,POINT{x:200,y:100},WORK,192).unwrap();
        assert_eq!(rect,ScreenRect{left:-900,top:-1000,right:-300,bottom:-200});
        let g=Gesture{hit:HTBOTTOM,..g};
        let rect=resized(g,POINT{x:200,y:-2000},WORK,192).unwrap();
        assert_eq!(rect,ScreenRect{left:-1000,top:-1000,right:-300,bottom:-360});
    }
    #[test]
    fn move_uses_screen_deltas_and_dpi_rebase_keeps_the_last_pointer_anchor(){
        let mut g=gesture(HTCAPTION);g.last=POINT{x:-600,y:-500};
        assert_eq!(translated(g,g.last).unwrap(),ScreenRect{left:-600,top:-500,right:-40,bottom:-140});
        let adjusted=ScreenRect{left:-600,top:-500,right:240,bottom:40};
        let g=g.rebased(adjusted);
        assert_eq!(translated(g,POINT{x:-590,y:-480}).unwrap(),ScreenRect{left:-590,top:-480,right:250,bottom:60});
        assert_eq!(translated(g,POINT{x:i32::MAX,y:i32::MAX}),None);
    }
    #[test]
    fn cancel_restores_the_original_snapshot_after_pointer_rebase_and_unsaved_changes(){
        let start=gesture(HTLEFT).rect;let size=CallResizeState::new(SizeDip::EXPANDED,WORK);
        size.device.replace("original".into());size.begin_gesture(start,None);
        size.preferred.set(SizeDip::COMPACT);size.changed.set(true);size.position_changed.set(true);size.device.replace("other".into());
        let snapshot=size.take_gesture().unwrap();size.restore(&snapshot);
        assert_eq!(size.preferred.get(),SizeDip::EXPANDED);assert_eq!(&*size.device.borrow(),"original");
        assert!(!size.changed.get()&&!size.position_changed.get()&&!size.sizing.get());
    }
}
