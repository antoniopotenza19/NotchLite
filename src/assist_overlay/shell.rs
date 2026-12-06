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
/// Resize zones belong to the client surface. The interior corner target stays
/// reachable inside the rounded region instead of relying on its clipped tip.
pub(super) fn hit_test(x:i32,y:i32,width:i32,height:i32,dpi:u32,controls:bool)->u32 {
    if controls||dpi==0||dpi>65_535||x<0||y<0||x>=width||y>=height{return HTCLIENT;}
    let edge=scale(6,dpi);let corner=scale(24,dpi);
    let left=x<edge;let right=x>=width-edge;let bottom=y>=height-edge;
    if x>=width-corner&&y>=height-corner{HTBOTTOMRIGHT}
    else if left&&bottom{HTBOTTOMLEFT}else if left{HTLEFT}else if right{HTRIGHT}else if bottom{HTBOTTOM}else{HTCLIENT}
}
fn right_resize(hit:u32)->bool {matches!(hit,HTRIGHT|HTBOTTOMRIGHT)}
fn bounds(hwnd:HWND)->Result<ScreenRect>{
    let mut rect=RECT::default();unsafe{GetWindowRect(hwnd,&mut rect)?;}
    Ok(ScreenRect{left:rect.left,top:rect.top,right:rect.right,bottom:rect.bottom})
}
fn translated(gesture:Gesture,screen:POINT)->Option<ScreenRect>{
    let(dx,dy)=gesture.delta(screen);let r=gesture.rect;
    Some(ScreenRect{left:(i64::from(r.left)+dx).try_into().ok()?,right:(i64::from(r.right)+dx).try_into().ok()?,
        top:(i64::from(r.top)+dy).try_into().ok()?,bottom:(i64::from(r.bottom)+dy).try_into().ok()?})
}
fn anchored(width:i32,height:i32,original:ScreenRect,hit:u32)->Option<ScreenRect>{
    if width<=0||height<=0{return None;}
    let left=if right_resize(hit){i64::from(original.left)}else{i64::from(original.right)-i64::from(width)};
    Some(ScreenRect{left:left.try_into().ok()?,right:(left+i64::from(width)).try_into().ok()?,top:original.top,
        bottom:(i64::from(original.top)+i64::from(height)).try_into().ok()?})
}
fn resized(gesture:Gesture,screen:POINT,work:ScreenRect,dpi:u32)->Option<ScreenRect>{
    if dpi==0||dpi>65_535{return None;}
    let(dx,dy)=gesture.delta(screen);let r=gesture.rect;
    let left=matches!(gesture.hit,HTLEFT|HTBOTTOMLEFT);let right=right_resize(gesture.hit);
    let bottom=matches!(gesture.hit,HTBOTTOM|HTBOTTOMLEFT|HTBOTTOMRIGHT);
    if !left&&!right&&!bottom{return None;}
    let max_w=if right{i64::from(work.right)-i64::from(r.left)}else{i64::from(r.right)-i64::from(work.left)};
    let max_h=i64::from(work.bottom)-i64::from(r.top);
    let min_w=i64::from(scale(300,dpi));let min_h=i64::from(scale(320,dpi));
    if r.right>work.right||r.top<work.top||(right&&r.left<work.left)||max_w<min_w||max_h<min_h{return None;}
    let width=(i64::from(r.right)-i64::from(r.left)+if right{dx}else if left{-dx}else{0}).clamp(min_w,max_w);
    let height=(i64::from(r.bottom)-i64::from(r.top)+if bottom{dy}else{0}).clamp(min_h,max_h);
    anchored(width.try_into().ok()?,height.try_into().ok()?,r,gesture.hit)
}
fn release_owned_capture(hwnd:HWND){
    if !render_check::active()&&unsafe{GetCapture()}==hwnd{unsafe{let _=ReleaseCapture();}}
}

pub(super) fn begin(hwnd:HWND,state:&WindowState,hit:u32,screen:POINT)->Result<bool>{
    if state.pointer.get().is_some()||state.destroyed.get()
        ||!custom_call_frame(state.kind,theme::graphite(),state.paint.borrow().high_contrast)
        ||!matches!(hit,HTCAPTION|HTLEFT|HTRIGHT|HTBOTTOM|HTBOTTOMLEFT|HTBOTTOMRIGHT)
        ||(hit!=HTCAPTION&&state.call_controls.get()){return Ok(false);}
    let Some(size)=&state.resize else{return Ok(false);};
    let rect=bounds(hwnd)?;
    // Reuse the complete existing metadata/peer snapshot. No settings are saved
    // until the ordinary commit path receives WM_EXITSIZEMOVE.
    unsafe{SendMessageW(hwnd,WM_ENTERSIZEMOVE,WPARAM(0),LPARAM(0));}
    if !size.sizing.get()||size.gesture.borrow().is_none(){return Err(Error::new(E_FAIL,"Impossibile iniziare lo spostamento della capsula"));}
    state.pointer.set(Some(Gesture{base:screen,last:screen,rect,hit}));
    if right_resize(hit){
        // A rightward resize deliberately fixes the current left edge. Record
        // that position only in memory so the ordinary commit cannot snap back
        // to the automatic right anchor; the gesture snapshot still cancels it.
        size.remember(rect,state.dpi.get());
        if !size.manual(){
            finish(hwnd,state,false)?;
            return Err(Error::new(E_FAIL,"Posizione della capsula non disponibile per il ridimensionamento"));
        }
    }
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
        // Preserve the actual edge opposite the selected grip in both modes.
        let rect=anchored(fitted.right-fitted.left,fitted.bottom-fitted.top,gesture.rect,gesture.hit)
            .filter(|r|r.left>=size.work.get().left&&r.top>=size.work.get().top&&r.right<=size.work.get().right&&r.bottom<=size.work.get().bottom)
            .ok_or_else(||Error::new(E_FAIL,"Dimensioni della capsula fuori dal monitor"))?;
        if manual{size.remember(rect,state.dpi.get());}
        rect
    };
    if state.pointer.get().is_none()||!size.sizing.get(){return Ok(());}
    if rect==bounds(hwnd)?{return Ok(());}
    let mut flags=SWP_NOZORDER|SWP_NOACTIVATE;
    if gesture.hit!=HTCAPTION{flags|=SWP_NOCOPYBITS;}
    unsafe{SetWindowPos(hwnd,None,rect.left,rect.top,rect.width(),rect.height(),flags)?;}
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
    fn right_corner_target_is_inside_the_grip_and_avoids_actions_at_supported_dpi(){
        for dpi in [96,120,144,192]{
            let px=|v|scale(v,dpi);let(w,h)=(px(560),px(360));
            assert_eq!(hit_test(w-px(18),h-px(18),w,h,dpi,false),HTBOTTOMRIGHT);
            assert_eq!(hit_test(w-1,h/2,w,h,dpi,false),HTRIGHT);
            assert_eq!(hit_test(1,h/2,w,h,dpi,false),HTLEFT);
            assert_eq!(hit_test(w/2,h-1,w,h,dpi,false),HTBOTTOM);
            assert_eq!(hit_test(w-px(30),h-px(20),w,h,dpi,false),HTCLIENT,"The primary action stays outside the corner target");
            assert_eq!(hit_test(w-px(18),h-px(18),w,h,dpi,true),HTCLIENT);
            for(x,y)in [(-1,0),(w,h-1),(0,h)]{assert_eq!(hit_test(x,y,w,h,dpi,false),HTCLIENT);}
        }
        assert_eq!(hit_test(1,1,560,360,0,false),HTCLIENT);
    }
    #[test]
    fn right_and_bottom_right_resize_keep_left_top_at_minimum_and_work_limits(){
        let g=gesture(HTBOTTOMRIGHT);
        let grow=resized(g,POINT{x:-700,y:-620},WORK,96).unwrap();
        assert_eq!(grow,ScreenRect{left:-800,top:-700,right:-140,bottom:-260});
        let small=resized(g,POINT{x:i32::MIN,y:i32::MIN},WORK,96).unwrap();
        assert_eq!(small,ScreenRect{left:-800,top:-700,right:-500,bottom:-380});
        let large=resized(g,POINT{x:i32::MAX,y:i32::MAX},WORK,96).unwrap();
        assert_eq!(large,ScreenRect{left:-800,top:-700,right:0,bottom:0});
        let g=Gesture{hit:HTRIGHT,rect:ScreenRect{left:-1000,top:-1000,right:-300,bottom:-200},..g};
        let rect=resized(g,POINT{x:i32::MIN,y:i32::MAX},WORK,192).unwrap();
        assert_eq!(rect,ScreenRect{left:-1000,top:-1000,right:-400,bottom:-200},"A horizontal drag keeps height while clamping width in DIP");
    }
    #[test]
    fn right_resize_rejects_unrepresentable_extents_without_wrapping(){
        let work=ScreenRect{left:i32::MIN,top:i32::MIN,right:i32::MAX,bottom:i32::MAX};
        let g=Gesture{rect:ScreenRect{left:i32::MIN,top:i32::MIN,right:i32::MIN+560,bottom:i32::MIN+360},base:POINT{x:i32::MIN,y:i32::MIN},..gesture(HTBOTTOMRIGHT)};
        assert!(resized(g,POINT{x:i32::MAX,y:i32::MAX},work,96).is_none());
        assert!(resized(g,g.base,work,u32::MAX).is_none());
        let invalid=ScreenRect{left:-700,..WORK};
        assert!(resized(gesture(HTRIGHT),POINT{x:0,y:0},invalid,96).is_none(),"Do not move a left anchor that is outside its work area");
    }
    #[test]
    fn right_resize_manual_position_is_part_of_cancel_and_no_motion_rollback(){
        for moved in [false,true]{
            let original=gesture(HTRIGHT).rect;
            let size=CallResizeState::new(SizeDip::EXPANDED,WORK);size.device.replace("DISPLAY2".into());
            size.changed.set(true);size.begin_gesture(original,None);
            size.remember(original,96);assert!(size.manual());assert!(size.position_changed.get());
            let actual=if moved{resized(gesture(HTRIGHT),POINT{x:-700,y:-700},WORK,96).unwrap()}else{original};
            size.remember(actual,96);size.preferred.set(SizeDip::COMPACT);
            let snapshot=size.take_gesture().unwrap();
            if moved{size.restore(&snapshot);}else{assert!(size.restore_if_unchanged(&snapshot,actual));}
            assert!(size.position.borrow().is_none());assert!(!size.position_changed.get());
            assert_eq!(size.preferred.get(),SizeDip::EXPANDED);assert!(size.changed.get(),"Preserve saves pending before the gesture");
            assert!(!size.sizing.get());
        }
    }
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
