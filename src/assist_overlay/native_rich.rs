// Original NotchLite module. SPDX-License-Identifier: Apache-2.0
//! Native plaintext readers, with bounded UTF-16 selection and exact leading.
use windows::core::{w,Error,Result,PCWSTR};
use std::cell::Cell;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::{HFONT,CreateFontIndirectW,DeleteObject,HGDIOBJ,GetObjectW,LOGFONTW};
use windows::Win32::System::LibraryLoader::{LoadLibraryExW,LOAD_LIBRARY_SEARCH_SYSTEM32};
use windows::Win32::System::SystemServices::{MK_CONTROL,MK_SHIFT};
use windows::Win32::UI::Controls::{RichEdit as re,EM_GETLINECOUNT,EM_GETRECT,EM_LINEINDEX,EM_POSFROMCHAR,EM_LINESCROLL};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Shell::{DefSubclassProc,RemoveWindowSubclass,SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::*;

const MAX_UNITS:usize=131_072;
const READER_SUBCLASS:usize=0x4e4c5244;
struct Wheel{remainder:Cell<i32>}
pub(super) struct Library(HMODULE);
impl Library {
    pub(super) fn load()->Result<Self>{unsafe{LoadLibraryExW(w!("Msftedit.dll"),None,LOAD_LIBRARY_SEARCH_SYSTEM32).map(Self)}}
}
impl Drop for Library{fn drop(&mut self){unsafe{let _=FreeLibrary(self.0);}}}
pub(super) fn class()->PCWSTR{re::MSFTEDIT_CLASS}

pub(super) fn initialize(hwnd:HWND)->Result<()> {unsafe{
    // Rich layout is needed for exact paragraph leading. The only insertion
    // path below is explicitly SF_TEXT|SF_UNICODE, never an RTF autodetector.
    if SendMessageW(hwnd,re::EM_SETTEXTMODE,WPARAM(re::TM_RICHTEXT.0 as usize),LPARAM(0)).0!=0{return Err(Error::new(E_FAIL,"Cannot configure native reader"));}
    SendMessageW(hwnd,re::EM_SETUNDOLIMIT,WPARAM(0),LPARAM(0));
    SendMessageW(hwnd,re::EM_EXLIMITTEXT,WPARAM(0),LPARAM(MAX_UNITS as isize));
    SendMessageW(hwnd,re::EM_AUTOURLDETECT,WPARAM(0),LPARAM(0));
    SendMessageW(hwnd,re::EM_SETEVENTMASK,WPARAM(0),LPARAM(0));
    SendMessageW(hwnd,re::EM_SETTYPOGRAPHYOPTIONS,WPARAM(re::TO_ADVANCEDTYPOGRAPHY as usize),LPARAM(re::TO_ADVANCEDTYPOGRAPHY as isize));
    let wheel=Box::into_raw(Box::new(Wheel{remainder:Cell::new(0)}));
    if !SetWindowSubclass(hwnd,Some(reader_procedure),READER_SUBCLASS,wheel as usize).as_bool(){drop(Box::from_raw(wheel));return Err(Error::from_win32());}
    Ok(())
}}
fn wheel_lines(remainder:&Cell<i32>,delta:i32,setting:u32,page:i32)->i32{
    if setting==0{remainder.set(0);return 0;}
    let total=remainder.get().saturating_add(delta);let steps=total/WHEEL_DELTA as i32;remainder.set(total%WHEEL_DELTA as i32);
    let lines=if setting==u32::MAX{i64::from(page.max(1))}else{i64::from(setting)};
    (-i64::from(steps)*lines).clamp(i64::from(i32::MIN),i64::from(i32::MAX))as i32
}
unsafe extern "system" fn reader_procedure(hwnd:HWND,message:u32,wparam:WPARAM,lparam:LPARAM,id:usize,data:usize)->LRESULT{
    if message==WM_NCDESTROY{
        let _=RemoveWindowSubclass(hwnd,Some(reader_procedure),id);let result=DefSubclassProc(hwnd,message,wparam,lparam);if data!=0{drop(Box::from_raw(data as *mut Wheel));}return result;
    }
    if message==WM_MOUSEWHEEL&&wparam.0&((MK_CONTROL.0|MK_SHIFT.0)as usize)==0{
        if let Some(wheel)=(data as *const Wheel).as_ref(){
            let mut setting=3u32;let _=SystemParametersInfoW(SPI_GETWHEELSCROLLLINES,0,Some((&mut setting as *mut u32).cast()),SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0));
            let mut rect=RECT::default();SendMessageW(hwnd,EM_GETRECT,WPARAM(0),LPARAM((&mut rect as *mut RECT)as isize));
            let mut paragraph=re::PARAFORMAT2{Base:re::PARAFORMAT{cbSize:std::mem::size_of::<re::PARAFORMAT2>()as u32,..Default::default()},..Default::default()};SendMessageW(hwnd,re::EM_GETPARAFORMAT,WPARAM(0),LPARAM((&mut paragraph as *mut re::PARAFORMAT2)as isize));
            let advance=(i64::from(paragraph.dyLineSpacing)*i64::from(GetDpiForWindow(hwnd).max(1))/1440).max(1)as i32;
            let delta=((wparam.0>>16)as u16)as i16 as i32;let lines=wheel_lines(&wheel.remainder,delta,setting,(rect.bottom-rect.top)/advance);
            if lines!=0{SendMessageW(hwnd,EM_LINESCROLL,WPARAM(0),LPARAM(lines as isize));}return LRESULT(0);
        }
    }
    DefSubclassProc(hwnd,message,wparam,lparam)
}
fn selection(hwnd:HWND)->re::CHARRANGE {unsafe{
    let mut value=re::CHARRANGE::default();SendMessageW(hwnd,re::EM_EXGETSEL,WPARAM(0),LPARAM((&mut value as *mut re::CHARRANGE)as isize));value
}}
fn select(hwnd:HWND,value:&re::CHARRANGE){unsafe{SendMessageW(hwnd,re::EM_EXSETSEL,WPARAM(0),LPARAM((value as *const re::CHARRANGE)as isize));}}
fn scroll(hwnd:HWND)->POINT {unsafe{
    let mut point=POINT::default();SendMessageW(hwnd,re::EM_GETSCROLLPOS,WPARAM(0),LPARAM((&mut point as *mut POINT)as isize));point
}}
fn restore_scroll(hwnd:HWND,point:&POINT){unsafe{SendMessageW(hwnd,re::EM_SETSCROLLPOS,WPARAM(0),LPARAM((point as *const POINT)as isize));}}
fn length(hwnd:HWND)->Option<usize>{unsafe{
    let options=re::GETTEXTLENGTHEX{flags:re::GTL_PRECISE|re::GTL_NUMCHARS,codepage:1200};
    let count=SendMessageW(hwnd,re::EM_GETTEXTLENGTHEX,WPARAM((&options as *const re::GETTEXTLENGTHEX)as usize),LPARAM(0)).0;
    usize::try_from(count).ok().filter(|v|*v<=MAX_UNITS)
}}
fn content(hwnd:HWND)->Option<Vec<u16>>{unsafe{
    let count=length(hwnd)?;let mut result=vec![0u16;count+1];
    let options=re::GETTEXTEX{cb:(result.len()*2)as u32,flags:re::GT_DEFAULT,codepage:1200,..Default::default()};
    let read=SendMessageW(hwnd,re::EM_GETTEXTEX,WPARAM((&options as *const re::GETTEXTEX)as usize),LPARAM(result.as_mut_ptr()as isize)).0;
    if read<0||read as usize!=count{return None;}result.truncate(count);Some(result)
}}
fn paragraph(hwnd:HWND,leading_dip:i32){unsafe{
    let selected=selection(hwnd);select(hwnd,&re::CHARRANGE{cpMin:0,cpMax:-1});
    let format=re::PARAFORMAT2{Base:re::PARAFORMAT{cbSize:std::mem::size_of::<re::PARAFORMAT2>()as u32,dwMask:re::PFM_LINESPACING|re::PFM_SPACEBEFORE|re::PFM_SPACEAFTER,..Default::default()},dyLineSpacing:leading_dip*15,bLineSpacingRule:4,..Default::default()};
    SendMessageW(hwnd,re::EM_SETPARAFORMAT,WPARAM(0),LPARAM((&format as *const re::PARAFORMAT2)as isize));select(hwnd,&selected);
}}
pub(super) fn configure(hwnd:HWND,font:HFONT,background:COLORREF,foreground:COLORREF,leading_dip:i32){unsafe{
    let selected=selection(hwnd);let point=scroll(hwnd);
    SendMessageW(hwnd,WM_SETFONT,WPARAM(font.0 as usize),LPARAM(0));
    SendMessageW(hwnd,re::EM_SETBKGNDCOLOR,WPARAM(0),LPARAM(background.0 as isize));
    let mut logical=LOGFONTW::default();
    let valid=GetObjectW(HGDIOBJ(font.0),std::mem::size_of::<LOGFONTW>()as i32,Some((&mut logical as *mut LOGFONTW).cast()))==std::mem::size_of::<LOGFONTW>()as i32;
    let mut format=re::CHARFORMAT2W{Base:re::CHARFORMATW{cbSize:std::mem::size_of::<re::CHARFORMAT2W>()as u32,dwMask:re::CFM_COLOR,crTextColor:foreground,..Default::default()},..Default::default()};
    if valid {
        format.Base.dwMask|=re::CFM_FACE|re::CFM_SIZE|re::CFM_WEIGHT|re::CFM_CHARSET;
        format.Base.szFaceName=logical.lfFaceName;format.Base.bCharSet=logical.lfCharSet;
        format.Base.yHeight=(i64::from(logical.lfHeight.abs())*1440/i64::from(GetDpiForWindow(hwnd).max(1)))as i32;format.wWeight=logical.lfWeight.clamp(1,1000)as u16;
    }
    SendMessageW(hwnd,re::EM_SETCHARFORMAT,WPARAM(re::SCF_ALL as usize),LPARAM((&format as *const re::CHARFORMAT2W)as isize));
    paragraph(hwnd,leading_dip);select(hwnd,&selected);restore_scroll(hwnd,&point);
}}
pub(super) fn rescale_scroll(hwnd:HWND,old_dpi:u32,new_dpi:u32){
    if old_dpi==0||new_dpi==0||old_dpi==new_dpi{return;}
    let point=scroll(hwnd);let scaled=|value:i32|((i64::from(value)*i64::from(new_dpi)+i64::from(old_dpi)/2)/i64::from(old_dpi)).clamp(0,i64::from(i32::MAX))as i32;
    restore_scroll(hwnd,&POINT{x:scaled(point.x),y:scaled(point.y)});
}
fn at_end(hwnd:HWND)->bool {unsafe{
    let mut rect=RECT::default();SendMessageW(hwnd,EM_GETRECT,WPARAM(0),LPARAM((&mut rect as *mut RECT)as isize));
    let Some(end)=length(hwnd)else{return false};let mut last=POINT{x:i32::MIN,y:i32::MIN};
    SendMessageW(hwnd,EM_POSFROMCHAR,WPARAM((&mut last as *mut POINT)as usize),LPARAM(end as isize));
    let mut format=re::CHARFORMAT2W{Base:re::CHARFORMATW{cbSize:std::mem::size_of::<re::CHARFORMAT2W>()as u32,..Default::default()},..Default::default()};SendMessageW(hwnd,re::EM_GETCHARFORMAT,WPARAM(0),LPARAM((&mut format as *mut re::CHARFORMAT2W)as isize));
    // EM_SCROLLCARET exposes the endpoint glyph/caret, not the unused leading
    // below its final line. Count the native endpoint rather than lines*leading.
    let height=((i64::from(format.Base.yHeight.max(1))*i64::from(GetDpiForWindow(hwnd).max(1))+1439)/1440).max(1);
    last.y>=rect.top-2&&i64::from(last.y)+height<=i64::from(rect.bottom)+2
}}
/// Keep an intentionally scrolled overflow reader at its end through a resize.
/// Content that already fits and manually scrolled middle text retain their anchor.
pub(super) fn follow_end_on_resize(hwnd:HWND)->bool{scroll(hwnd).y>0&&at_end(hwnd)}
pub(super) fn scroll_to_bottom(hwnd:HWND){unsafe{
    // EM_SCROLLCARET depends on keyboard focus. A call reader often leaves
    // focus on Stop, so calculate the bottom position from native geometry.
    let lines=SendMessageW(hwnd,EM_GETLINECOUNT,WPARAM(0),LPARAM(0)).0.clamp(1,MAX_UNITS as isize+1);
    let mut paragraph=re::PARAFORMAT2{Base:re::PARAFORMAT{cbSize:std::mem::size_of::<re::PARAFORMAT2>()as u32,..Default::default()},..Default::default()};SendMessageW(hwnd,re::EM_GETPARAFORMAT,WPARAM(0),LPARAM((&mut paragraph as *mut re::PARAFORMAT2)as isize));
    let advance=(i64::from(paragraph.dyLineSpacing.max(1))*i64::from(GetDpiForWindow(hwnd).max(1))+1439)/1440;
    let mut rect=RECT::default();SendMessageW(hwnd,EM_GETRECT,WPARAM(0),LPARAM((&mut rect as *mut RECT)as isize));
    let point=scroll(hwnd);restore_scroll(hwnd,&POINT{x:point.x,y:(lines as i64*advance-i64::from(rect.bottom-rect.top)).clamp(0,i64::from(i32::MAX))as i32});
}}
struct Input<'a>{bytes:&'a[u8],cursor:usize}
unsafe extern "system" fn input(cookie:usize,buffer:*mut u8,capacity:i32,written:*mut i32)->u32{
    if buffer.is_null()||written.is_null()||capacity<0{return 1;}
    let Some(source)=(cookie as *mut Input<'_>).as_mut()else{return 1};
    let count=(capacity as usize).min(source.bytes.len().saturating_sub(source.cursor));
    std::ptr::copy_nonoverlapping(source.bytes.as_ptr().add(source.cursor),buffer,count);*written=count as i32;source.cursor+=count;0
}
fn insert_plain(hwnd:HWND,units:&[u16])->bool{unsafe{
    let bytes=std::slice::from_raw_parts(units.as_ptr().cast::<u8>(),units.len()*2);
    let mut source=Input{bytes,cursor:0};let mut stream=re::EDITSTREAM{dwCookie:(&mut source as *mut Input<'_>)as usize,pfnCallback:Some(input),..Default::default()};
    SendMessageW(hwnd,re::EM_STREAMIN,WPARAM((re::SF_TEXT|re::SF_UNICODE)as usize),LPARAM((&mut stream as *mut re::EDITSTREAM)as isize));
    stream.dwError==0&&source.cursor==bytes.len()
}}
pub(super) fn replace(hwnd:HWND,value:&str,follow_tail:bool,leading_dip:i32,_dpi:u32){
    if hwnd.is_invalid(){return;}
    let selected=selection(hwnd);let point=scroll(hwnd);let has_selection=selected.cpMin!=selected.cpMax;
    let mut next=crate::assist_text::rich_payload(value);
    // The coordinator already bounds call history. Retain the same hard native
    // ceiling for a caller outside that path, without splitting a surrogate.
    if next.len()>MAX_UNITS+1 {next.truncate(MAX_UNITS);if next.last().is_some_and(|v|matches!(*v,0xD800..=0xDBFF)){next.pop();}next.push(0);}
    let keep=has_selection&&selected.cpMin>=0&&selected.cpMax>=0&&content(hwnd).is_some_and(|old|crate::assist_text::retains_selection(&old,&next[..next.len()-1],selected.cpMin as u32,selected.cpMax as u32));
    let follow=follow_tail&&!has_selection&&(length(hwnd)==Some(0)||at_end(hwnd));
    if !insert_plain(hwnd,&next[..next.len()-1]){return;}
    paragraph(hwnd,leading_dip);
    if keep {select(hwnd,&selected);}
    if follow {
        let end=(next.len()-1)as i32;select(hwnd,&re::CHARRANGE{cpMin:end,cpMax:end});scroll_to_bottom(hwnd);
    }else{restore_scroll(hwnd,&point);}
}

/// Runs only on the owned hidden synthetic fixture; never touches a clipboard.
pub(super) fn regression(question:HWND,answer:HWND,font:HFONT,dpi:u32)->Result<serde_json::Value>{unsafe{
    let literal=r"{\rtf1\ansi\b This is literal C++ text, not formatted RTF.}";
    replace(question,literal,false,25,dpi);let literal_units=crate::assist_text::rich_payload(literal);
    if content(question).as_deref()!=Some(&literal_units[..literal_units.len()-1]){return Err(Error::new(E_FAIL,"RTF lookalike was interpreted instead of inserted literally"));}
    replace(question,"Q\r\nC++ 🚀\nnext",false,25,dpi);
    let expected=crate::assist_text::rich_payload("Q\rC++ 🚀\rnext");
    let native=content(question).ok_or_else(||Error::new(E_FAIL,"Cannot read native fixture"))?;
    if native!=expected[..expected.len()-1]{return Err(Error::new(E_FAIL,"Native CR/UTF16 representation differs"));}
    select(question,&re::CHARRANGE{cpMin:6,cpMax:8});
    replace(question,"Q\nC++ 🚀\r\nnext\nappended",true,25,dpi);
    let retained=selection(question);if retained.cpMin!=6||retained.cpMax!=8{return Err(Error::new(E_FAIL,"Append lost native Unicode selection"));}
    let selected_emoji=content(question).and_then(|v|String::from_utf16(&v[6..8]).ok())==Some("🚀".into());
    let selected_scroll=scroll(question);
    configure(question,font,crate::assist_style::BODY,crate::assist_style::TRANSCRIPT,25);
    let configured=selection(question);let configured_scroll=scroll(question);
    if configured.cpMin!=6||configured.cpMax!=8||configured_scroll.y!=selected_scroll.y{return Err(Error::new(E_FAIL,"Formatting lost Unicode selection or viewport"));}
    replace(question,"Entirely replaced",true,25,dpi);
    let replaced=selection(question);if replaced.cpMin==6&&replaced.cpMax==8{return Err(Error::new(E_FAIL,"Stale selection retained after replacement"));}
    let long=(0..80).map(|i|format!("Line {i}: C++ 🚀")).collect::<Vec<_>>().join("\n");
    replace(question,&long,false,25,dpi);restore_scroll(question,&POINT{x:0,y:200});let before=scroll(question);
    replace(question,&format!("{long}\nappended"),true,25,dpi);let after=scroll(question);
    if (before.y-after.y).abs()>2{return Err(Error::new(E_FAIL,"Append moved manually scrolled reader"));}
    select(question,&re::CHARRANGE{cpMin:0,cpMax:4});
    configure(question,font,COLORREF(0x00101010),COLORREF(0x00FFFFFF),25);
    let palette_selection=selection(question);let palette_scroll=scroll(question);
    if palette_selection.cpMin!=0||palette_selection.cpMax!=4||(palette_scroll.y-after.y).abs()>2{return Err(Error::new(E_FAIL,"Palette formatting lost selection or viewport"));}
    // Recreate a differently sized font through the same configure path while
    // keeping the actual OS window DPI unchanged. This is not a monitor test.
    let mut logical=LOGFONTW::default();if GetObjectW(HGDIOBJ(font.0),std::mem::size_of::<LOGFONTW>()as i32,Some((&mut logical as *mut LOGFONTW).cast()))!=std::mem::size_of::<LOGFONTW>()as i32{return Err(Error::new(E_FAIL,"Fixture question HFONT invalid"));}logical.lfHeight=logical.lfHeight*3/2;
    let larger=CreateFontIndirectW(&logical);if larger.is_invalid(){return Err(Error::from_win32());}
    configure(question,larger,crate::assist_style::BODY,crate::assist_style::TRANSCRIPT,25);
    let font_selection=selection(question);let font_scroll=scroll(question);
    configure(question,font,crate::assist_style::BODY,crate::assist_style::TRANSCRIPT,25);let _=DeleteObject(HGDIOBJ(larger.0));
    if font_selection.cpMin!=0||font_selection.cpMax!=4||(font_scroll.y-after.y).abs()>2{return Err(Error::new(E_FAIL,format!("Font recreation lost selection or viewport: selection {}..{}, expected0..4; scroll {}, expected{}",font_selection.cpMin,font_selection.cpMax,font_scroll.y,after.y)));}
    let mut client=RECT::default();GetClientRect(question,&mut client)?;let mut wheel_point=[POINT{x:client.right/2,y:client.bottom/2}];windows::Win32::Graphics::Gdi::MapWindowPoints(question,HWND::default(),&mut wheel_point);
    let wheel_position=((wheel_point[0].x as u16)as u32)|(((wheel_point[0].y as u16)as u32)<<16);
    SendMessageW(question,WM_MOUSEWHEEL,WPARAM(((-120i16 as u16)as usize)<<16),LPARAM(wheel_position as isize));let wheeled=scroll(question);
    if wheeled.y<=after.y{return Err(Error::new(E_FAIL,format!("Native mouse wheel did not reach overflowing reader: before {}, after {}, point{},{}; native={}",after.y,wheeled.y,wheel_point[0].x,wheel_point[0].y,describe(question))));}
    let end=length(question).ok_or_else(||Error::new(E_FAIL,"Missing native tail"))?as i32;select(question,&re::CHARRANGE{cpMin:end,cpMax:end});scroll_to_bottom(question);let tail_before=scroll(question);
    if !at_end(question){return Err(Error::new(E_FAIL,format!("Fixture could not establish native tail precondition: scroll{}; native={}",tail_before.y,describe(question))));}
    replace(question,&format!("{long}\nappended\nnew1\nnew2\nnew3\nnew4"),true,25,dpi);let tail_after=scroll(question);
    if tail_after.y<=tail_before.y{return Err(Error::new(E_FAIL,format!("Reader stopped following appended text at tail: before{}, after{}; native={}",tail_before.y,tail_after.y,describe(question))));}
    let metrics=|hwnd:HWND,expected:i32|->Result<serde_json::Value>{
        let mut format=re::PARAFORMAT2{Base:re::PARAFORMAT{cbSize:std::mem::size_of::<re::PARAFORMAT2>()as u32,..Default::default()},..Default::default()};
        SendMessageW(hwnd,re::EM_GETPARAFORMAT,WPARAM(0),LPARAM((&mut format as *mut re::PARAFORMAT2)as isize));
        if format.dyLineSpacing!=expected*15||format.bLineSpacingRule!=4{return Err(Error::new(E_FAIL,"Native paragraph leading differs"));}
        let next=SendMessageW(hwnd,EM_LINEINDEX,WPARAM(1),LPARAM(0)).0;if next<0{return Err(Error::new(E_FAIL,"Native leading needs two visual lines"));}
        let(mut first,mut second)=(POINT::default(),POINT::default());
        SendMessageW(hwnd,EM_POSFROMCHAR,WPARAM((&mut first as *mut POINT)as usize),LPARAM(0));SendMessageW(hwnd,EM_POSFROMCHAR,WPARAM((&mut second as *mut POINT)as usize),LPARAM(next));
        let native_dpi=GetDpiForWindow(hwnd);let advance=((i64::from(expected)*i64::from(native_dpi)+48)/96)as i32;
        if second.y-first.y!=advance{return Err(Error::new(E_FAIL,format!("Native visual line advance {}, expected{} at{}DPI",second.y-first.y,advance,native_dpi)));}
        Ok(serde_json::json!({"twips":format.dyLineSpacing,"rule":format.bLineSpacingRule,"leadingDip":expected,"actualLineAdvancePixels":second.y-first.y,"nativeDpi":native_dpi}))
    };
    if !selected_emoji{return Err(Error::new(E_FAIL,"Selected UTF16 units do not contain the full emoji"));}
    Ok(serde_json::json!({"literalRtfLookalikePreserved":true,"nativeCrAndUtf16":true,"selectedEmojiPreserved":selected_emoji,"appendedSelectionPreserved":true,"replacedSelectionCleared":true,"manuallyScrolledAppendPreserved":true,"nativeWheelScrolledOverflow":true,"tailFollowedAppend":true,"formattingPreservedUnicodeSelection":true,"palettePreservedSelectionAndViewport":true,"fontRecreationPreservedSelectionAndViewport":true,"osMonitorDpiTransitionTested":false,"scrollBefore":before.y,"scrollAfter":after.y,"scrollAfterWheel":wheeled.y,"tailBefore":tail_before.y,"tailAfter":tail_after.y,"questionParagraph":metrics(question,25)?,"answerParagraph":metrics(answer,24)?,"clipboardReadOrWritten":false}))
}}

pub(super) fn describe(hwnd:HWND)->serde_json::Value{unsafe{
    let mut format=re::CHARFORMAT2W{Base:re::CHARFORMATW{cbSize:std::mem::size_of::<re::CHARFORMAT2W>()as u32,..Default::default()},..Default::default()};
    SendMessageW(hwnd,re::EM_GETCHARFORMAT,WPARAM(0),LPARAM((&mut format as *mut re::CHARFORMAT2W)as isize));
    let mut paragraph=re::PARAFORMAT2{Base:re::PARAFORMAT{cbSize:std::mem::size_of::<re::PARAFORMAT2>()as u32,..Default::default()},..Default::default()};
    SendMessageW(hwnd,re::EM_GETPARAFORMAT,WPARAM(0),LPARAM((&mut paragraph as *mut re::PARAFORMAT2)as isize));
    let lines=SendMessageW(hwnd,EM_GETLINECOUNT,WPARAM(0),LPARAM(0)).0.max(0).min(8);let mut positions=Vec::new();
    for line in 0..lines{
        let index=SendMessageW(hwnd,EM_LINEINDEX,WPARAM(line as usize),LPARAM(0)).0;
        let mut point=POINT{x:i32::MIN,y:i32::MIN};SendMessageW(hwnd,EM_POSFROMCHAR,WPARAM((&mut point as *mut POINT)as usize),LPARAM(index));
        positions.push(serde_json::json!({"line":line,"utf16Index":index,"x":point.x,"y":point.y}));
    }
    let end=format.Base.szFaceName.iter().position(|v|*v==0).unwrap_or(32);
    serde_json::json!({"face":String::from_utf16_lossy(&format.Base.szFaceName[..end]),"heightTwips":format.Base.yHeight,"weight":format.wWeight,"textColor":format.Base.crTextColor.0,"paragraphTwips":paragraph.dyLineSpacing,"paragraphRule":paragraph.bLineSpacingRule,"typographyOptions":SendMessageW(hwnd,re::EM_GETTYPOGRAPHYOPTIONS,WPARAM(0),LPARAM(0)).0,"linePositions":positions})
}}

#[cfg(test)]mod tests{
    use super::*;
    #[test]fn wheel_accumulates_partial_detents_and_respects_windows_line_policy(){
        let remainder=Cell::new(0);assert_eq!(wheel_lines(&remainder,-40,3,7),0);assert_eq!(wheel_lines(&remainder,-40,3,7),0);assert_eq!(wheel_lines(&remainder,-40,3,7),3);assert_eq!(remainder.get(),0);
        assert_eq!(wheel_lines(&remainder,240,3,7),-6);assert_eq!(wheel_lines(&remainder,-120,u32::MAX,7),7);assert_eq!(wheel_lines(&remainder,-120,0,7),0);assert_eq!(remainder.get(),0);
    }
}
