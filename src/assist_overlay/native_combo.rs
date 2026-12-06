// Original NotchLite module. SPDX-License-Identifier: Apache-2.0
//! Paint the native combo, preserving its selection, popup and input handling.
use super::*;
use windows::Win32::UI::Controls::{DRAWITEMSTRUCT,ODS_SELECTED,COMBOBOXINFO,GetComboBoxInfo};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetFocus,IsWindowEnabled};
use windows::Win32::UI::Shell::{DefSubclassProc,RemoveWindowSubclass,SetWindowSubclass};
const SUBCLASS:usize=0x4e4c4342;

pub(super) fn install(hwnd:HWND,state:&WindowState)->Result<()>{unsafe{
    if !SetWindowSubclass(hwnd,Some(procedure),SUBCLASS,(state as *const WindowState)as usize).as_bool(){return Err(Error::from_win32());}
    configure(hwnd,state.dpi.get());Ok(())
}}
pub(super) fn configure(hwnd:HWND,dpi:u32){unsafe{
    let target=scale(40,dpi);
    SendMessageW(hwnd,CB_SETITEMHEIGHT,WPARAM(usize::MAX),LPARAM(target as isize));
    let mut actual=RECT::default();
    if GetClientRect(hwnd,&mut actual).is_ok(){
        // Windows adds native closed-face padding to the selection row. Read
        // that actual padding instead of assuming a fixed caption height.
        let padding=(actual.bottom-actual.top-target).max(0);
        SendMessageW(hwnd,CB_SETITEMHEIGHT,WPARAM(usize::MAX),LPARAM((target-padding).max(1)as isize));
    }
    SendMessageW(hwnd,CB_SETITEMHEIGHT,WPARAM(0),LPARAM(scale(36,dpi)as isize));
    let _=InvalidateRect(hwnd,None,true);
}}
unsafe fn caption(hwnd:HWND,index:usize)->Vec<u16>{
    let count=SendMessageW(hwnd,CB_GETLBTEXTLEN,WPARAM(index),LPARAM(0)).0;
    if !(0..=4096).contains(&count){return Vec::new();}
    let mut value=vec![0u16;count as usize+1];let read=SendMessageW(hwnd,CB_GETLBTEXT,WPARAM(index),LPARAM(value.as_mut_ptr()as isize)).0;
    if read<0||read>count{return Vec::new();}value.truncate(read as usize);value
}
unsafe fn closed(hwnd:HWND,dc:HDC,state:&WindowState){
    let saved=SaveDC(dc);if saved==0{return;}
    let mut rect=RECT::default();if GetClientRect(hwnd,&mut rect).is_err(){let _=RestoreDC(dc,saved);return;}
    let paint=state.paint.borrow();let dpi=state.dpi.get();let enabled=IsWindowEnabled(hwnd).as_bool();
    FillRect(dc,&rect,paint.background);SelectObject(dc,GetStockObject(DC_BRUSH));SelectObject(dc,GetStockObject(DC_PEN));
    SetDCBrushColor(dc,paint.well_bg);SetDCPenColor(dc,if paint.high_contrast{paint.fg}else{paint.well_bg});
    let _=RoundRect(dc,0,0,rect.right-1,rect.bottom-1,scale(24,dpi),scale(24,dpi));
    let mut info=COMBOBOXINFO{cbSize:std::mem::size_of::<COMBOBOXINFO>()as u32,..Default::default()};
    let button_left=if GetComboBoxInfo(hwnd,&mut info).is_ok(){info.rcButton.left}else{rect.right-scale(26,dpi)};
    let ink=if enabled||paint.high_contrast{paint.fg}else if theme::graphite(){crate::assist_style::SECONDARY}else{paint.border_color};SetTextColor(dc,ink);SetBkMode(dc,TRANSPARENT);SelectObject(dc,HGDIOBJ(paint.form.0));
    let selected=SendMessageW(hwnd,CB_GETCURSEL,WPARAM(0),LPARAM(0)).0;
    if selected>=0{let mut text=caption(hwnd,selected as usize);let mut bounds=RECT{left:scale(12,dpi),right:button_left-scale(4,dpi),..rect};DrawTextW(dc,&mut text,&mut bounds,DT_LEFT|DT_VCENTER|DT_SINGLELINE|DT_END_ELLIPSIS|DT_NOPREFIX);}
    let cx=(button_left+rect.right)/2;let cy=rect.bottom/2;let r=scale(4,dpi);SetDCPenColor(dc,ink);
    let _=MoveToEx(dc,cx-r,cy-r/2,None);let _=LineTo(dc,cx,cy+r/2);let _=LineTo(dc,cx+r,cy-r/2);
    if GetFocus()==hwnd{
        if paint.high_contrast||!theme::graphite(){let inset=scale(3,dpi);FrameRect(dc,&RECT{left:inset,top:inset,right:rect.right-inset,bottom:rect.bottom-inset},paint.highlight);}
        else{FillRect(dc,&call_focus_mark(rect,dpi),paint.highlight);}
    }
    let _=RestoreDC(dc,saved);
}
pub(super) unsafe fn item(state:&WindowState,item:&DRAWITEMSTRUCT){
    let saved=SaveDC(item.hDC);if saved==0{return;}
    let paint=state.paint.borrow();let selected=item.itemState.0&ODS_SELECTED.0!=0;
    FillRect(item.hDC,&item.rcItem,if selected{paint.highlight}else{paint.input});
    SetBkMode(item.hDC,TRANSPARENT);SetTextColor(item.hDC,if selected{paint.accent_fg}else{paint.fg});SelectObject(item.hDC,HGDIOBJ(paint.form.0));
    if item.itemID!=u32::MAX{let mut text=caption(item.hwndItem,item.itemID as usize);let mut bounds=RECT{left:item.rcItem.left+scale(8,state.dpi.get()),right:item.rcItem.right-scale(8,state.dpi.get()),..item.rcItem};DrawTextW(item.hDC,&mut text,&mut bounds,DT_LEFT|DT_VCENTER|DT_SINGLELINE|DT_END_ELLIPSIS|DT_NOPREFIX);}
    let _=RestoreDC(item.hDC,saved);
}
unsafe extern "system" fn procedure(hwnd:HWND,message:u32,wparam:WPARAM,lparam:LPARAM,id:usize,data:usize)->LRESULT{
    let Some(state)=(data as *const WindowState).as_ref()else{return DefSubclassProc(hwnd,message,wparam,lparam)};
    match message{
        WM_SETFOCUS|WM_KILLFOCUS=>{let result=DefSubclassProc(hwnd,message,wparam,lparam);let _=InvalidateRect(hwnd,None,false);result},
        WM_PAINT=>{let mut ps=PAINTSTRUCT::default();let dc=BeginPaint(hwnd,&mut ps);if !dc.is_invalid(){closed(hwnd,dc,state);}let _=EndPaint(hwnd,&ps);LRESULT(0)},
        WM_PRINT|WM_PRINTCLIENT=>{let dc=HDC(wparam.0 as *mut core::ffi::c_void);if !dc.is_invalid(){closed(hwnd,dc,state);}LRESULT(0)},
        WM_ERASEBKGND|WM_NCPAINT=>LRESULT(1),
        WM_NCDESTROY=>{let _=RemoveWindowSubclass(hwnd,Some(procedure),id);DefSubclassProc(hwnd,message,wparam,lparam)},
        _=>DefSubclassProc(hwnd,message,wparam,lparam),
    }
}
