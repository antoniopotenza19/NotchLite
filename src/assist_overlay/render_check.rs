// Original NotchLite module. SPDX-License-Identifier: Apache-2.0
//! Render a synthetic, never-shown native fixture into memory. No screen read.
use super::*;
use std::ffi::OsString;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Component,Path,PathBuf,Prefix};
use windows::Win32::UI::HiDpi::{SetThreadDpiAwarenessContext,DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,DPI_AWARENESS_CONTEXT};
use windows::Win32::UI::Controls::{EM_GETRECT,EM_GETLINECOUNT,EM_LINEINDEX,EM_POSFROMCHAR,EM_SETRECTNP,RichEdit as re};
use windows::Win32::UI::Shell::{DefSubclassProc,RemoveWindowSubclass,SetWindowSubclass};

thread_local!{static ACTIVE:Cell<bool>=const{Cell::new(false)};static LAYOUT_PERSISTS:Cell<u32>=const{Cell::new(0)};}
thread_local!{static RESIZE_REDRAW:Cell<(u64,i32,i32,u32,bool)>=const{Cell::new((0,0,0,0,false))};}
thread_local!{static REGION_REPLACES:Cell<u64>=const{Cell::new(0)};}
/// Count the real production SetWindowRgn call, never an inferred replacement.
pub(super) fn record_region_replace(){if active(){REGION_REPLACES.with(|count|count.set(count.get().saturating_add(1)));}}
pub(super) fn record_resize_redraw(width:i32,height:i32,flags:u32,accepted:bool){
    if active(){RESIZE_REDRAW.with(|value|value.set((value.get().0.saturating_add(1),width,height,flags,accepted)));}
}
pub(super) fn active()->bool{ACTIVE.with(Cell::get)}
pub(super) fn record_layout_persist()->bool{
    if !active(){return false;}
    LAYOUT_PERSISTS.with(|count|count.set(count.get().saturating_add(1)));true
}
struct FixtureScope{dpi:DPI_AWARENESS_CONTEXT}
impl FixtureScope{
    fn new()->Self{
        ACTIVE.with(|flag|flag.set(true));
        LAYOUT_PERSISTS.with(|count|count.set(0));
        REGION_REPLACES.with(|count|count.set(0));
        RESIZE_REDRAW.with(|value|value.set((0,0,0,0,false)));
        Self{dpi:unsafe{SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2)}}
    }
}
impl Drop for FixtureScope{fn drop(&mut self){ACTIVE.with(|flag|flag.set(false));if !self.dpi.0.is_null(){unsafe{SetThreadDpiAwarenessContext(self.dpi);}}}}

#[derive(Debug,PartialEq,Eq)]
struct Request{output:PathBuf,dpi:u32,state:String}
fn request(args:&[OsString])->std::result::Result<Option<Request>,String>{
    if args.first().is_none_or(|value|value!="--call-render-check"){return Ok(None);}
    let(mut output,mut dpi,mut state)=(None,None,None);let mut i=1;
    while i<args.len(){
        let key=args[i].to_str().ok_or("Invalid render option")?;i+=1;
        let value=args.get(i).ok_or("Missing render option value")?;i+=1;
        match key{
            "--output-file" if output.is_none()=>output=Some(PathBuf::from(value)),
            "--dpi" if dpi.is_none()=>dpi=Some(value.to_str().and_then(|v|v.parse::<u32>().ok()).filter(|v|matches!(v,96|144|192)).ok_or("Use DPI96,144 or192")?),
            "--state" if state.is_none()=>state=Some(value.to_str().filter(|v|matches!(*v,"reference"|"idle"|"busy"|"controls"|"details"|"selection"|"setup"|"filled-context"|"error"|"transcribe-only"|"controls-active"|"controls-busy"|"response"|"response-expanded"|"vocabulary"|"small-busy"|"controls-min-busy")).ok_or("Use reference, idle, busy, controls, details, selection, setup, filled-context, error, transcribe-only, controls-active, controls-busy, response, response-expanded, vocabulary, small-busy or controls-min-busy")?.to_string()),
            _=>return Err("Use --call-render-check --output-file ABS.bmp [--dpi 96|144|192] [--state reference|idle|busy|controls]".into()),
        }
    }
    let output=output.ok_or("A new absolute BMP output is required")?;
    let local_disk=matches!(output.components().next(),Some(Component::Prefix(prefix))if matches!(prefix.kind(),Prefix::Disk(_)));
    let no_stream=output.components().all(|component|!matches!(component,Component::Normal(value)if value.to_string_lossy().contains(':')));
    if !output.is_absolute()||!local_disk||!no_stream||!output.extension().and_then(|v|v.to_str()).is_some_and(|v|v.eq_ignore_ascii_case("bmp")){
        return Err("Render output must be a new local absolute .bmp file".into());
    }
    Ok(Some(Request{output,dpi:dpi.unwrap_or(96),state:state.unwrap_or_else(||"reference".into())}))
}
fn ensure_new(path:&Path)->std::result::Result<(),String>{
    use std::os::windows::fs::MetadataExt;
    if std::fs::symlink_metadata(path).is_ok(){return Err("Render outputs must not already exist".into());}
    let parent=path.parent().filter(|p|p.is_dir()).ok_or("Render output directory must already exist")?;
    for ancestor in parent.ancestors(){
        let metadata=std::fs::symlink_metadata(ancestor).map_err(|e|e.to_string())?;
        if metadata.file_attributes()&0x400!=0{return Err("Render output cannot traverse a reparse point".into());}
    }
    Ok(())
}
struct Dib{dc:HDC,bitmap:HBITMAP,previous:HGDIOBJ,bits:*mut core::ffi::c_void,width:i32,height:i32}
// V5 + explicit RGBA masks: BI_RGB's unused fourth byte is not transparency.
fn bmp_header(width:i32,height:i32)->Vec<u8>{
    let bytes=(width as u32)*(height as u32)*4;let mut result=Vec::with_capacity(138);
    result.extend_from_slice(b"BM");result.extend_from_slice(&(138+bytes).to_le_bytes());result.extend_from_slice(&[0;4]);result.extend_from_slice(&138u32.to_le_bytes());
    result.extend_from_slice(&124u32.to_le_bytes());result.extend_from_slice(&width.to_le_bytes());result.extend_from_slice(&(-height).to_le_bytes());result.extend_from_slice(&1u16.to_le_bytes());result.extend_from_slice(&32u16.to_le_bytes());
    result.extend_from_slice(&3u32.to_le_bytes());result.extend_from_slice(&bytes.to_le_bytes());result.extend_from_slice(&[0;16]);
    for mask in [0x00ff0000u32,0x0000ff00,0x000000ff,0xff000000,0x73524742]{result.extend_from_slice(&mask.to_le_bytes());}
    result.extend_from_slice(&[0;48]);result.extend_from_slice(&4u32.to_le_bytes());result.extend_from_slice(&[0;12]);result
}
fn region_bands(region:HRGN)->Result<Vec<[i32;4]>>{unsafe{
    let size=GetRegionData(region,0,None)as usize;
    let header_size=std::mem::size_of::<RGNDATAHEADER>();
    if size<header_size||size>65536{return Err(Error::new(E_FAIL,"Invalid fixture region data size"));}
    // DWORD alignment for Win32, even though the fields are read unaligned below.
    let mut buffer=vec![0u32;size.div_ceil(4)];
    if GetRegionData(region,size as u32,Some(buffer.as_mut_ptr().cast()))as usize!=size{return Err(Error::new(E_FAIL,"Cannot read fixture region bands"));}
    let ptr=buffer.as_ptr().cast::<u8>();let header=ptr.cast::<RGNDATAHEADER>().read_unaligned();
    let count=header.nCount as usize;
    if header.dwSize as usize!=header_size||header.iType!=1||count>(size-header_size)/std::mem::size_of::<RECT>(){return Err(Error::new(E_FAIL,"Malformed fixture region bands"));}
    Ok((0..count).map(|i|{let rect=ptr.add(header_size+i*std::mem::size_of::<RECT>()).cast::<RECT>().read_unaligned();[rect.left,rect.top,rect.right,rect.bottom]}).collect())
}}
impl Dib{
    fn new(width:i32,height:i32)->Result<Self>{unsafe{
        let dc=CreateCompatibleDC(None);if dc.is_invalid(){return Err(Error::from_win32());}
        let info=BITMAPINFO{bmiHeader:BITMAPINFOHEADER{biSize:std::mem::size_of::<BITMAPINFOHEADER>()as u32,biWidth:width,biHeight:-height,biPlanes:1,biBitCount:32,biCompression:BI_RGB.0,..Default::default()},..Default::default()};
        let mut bits=std::ptr::null_mut();
        let bitmap=match CreateDIBSection(dc,&info,DIB_RGB_COLORS,&mut bits,None,0){Ok(value)=>value,Err(error)=>{let _=DeleteDC(dc);return Err(error);}};
        let previous=SelectObject(dc,HGDIOBJ(bitmap.0));
        if bits.is_null()||previous.is_invalid(){let _=DeleteObject(HGDIOBJ(bitmap.0));let _=DeleteDC(dc);return Err(Error::new(E_FAIL,"Cannot select fixture bitmap"));}
        Ok(Self{dc,bitmap,previous,bits,width,height})
    }}
    fn pixel_rgb(&self,x:i32,y:i32)->Option<[u8;3]>{
        if x<0||y<0||x>=self.width||y>=self.height{return None;}
        let offset=((y as usize)*(self.width as usize)+x as usize)*4;
        unsafe{let bytes=std::slice::from_raw_parts(self.bits.cast::<u8>().add(offset),4);Some([bytes[2],bytes[1],bytes[0]])}
    }
    fn apply_region_alpha(&mut self,region:HRGN){unsafe{
        let pixels=std::slice::from_raw_parts_mut(self.bits.cast::<u8>(),self.width as usize*self.height as usize*4);
        for y in 0..self.height{for x in 0..self.width{
            let pixel=&mut pixels[((y*self.width+x)*4)as usize..][..4];
            if PtInRegion(region,x,y).as_bool(){pixel[3]=255;}else{pixel.fill(0);}
        }}
    }}
    fn bmp(&self)->Vec<u8>{unsafe{
        let bytes=(self.width as usize)*(self.height as usize)*4;let mut result=bmp_header(self.width,self.height);
        result.extend_from_slice(std::slice::from_raw_parts(self.bits.cast::<u8>(),bytes));result
    }}
}
impl Drop for Dib{fn drop(&mut self){unsafe{SelectObject(self.dc,self.previous);let _=DeleteObject(HGDIOBJ(self.bitmap.0));let _=DeleteDC(self.dc);}}}
struct Region(HRGN);
impl Drop for Region{fn drop(&mut self){unsafe{let _=DeleteObject(HGDIOBJ(self.0.0));}}}
fn fixture(state:&str)->std::result::Result<CallView,String>{
    let tokens:serde_json::Value=serde_json::from_str(include_str!("../../docs/design/call-capsule23/tokens.json")).map_err(|e|e.to_string())?;
    let source=&tokens["fixture"];
    let mut view=CallView{visible:true,status:"Fixture pubblica, nessuna acquisizione".into(),scope:"Uscita audio sintetica · microfono escluso".into(),provider:"Profilo sintetico per il solo rendering".into(),
        candidates:vec![CallTarget{key:1,label:"Uscita audio · esempio".into()}],candidate_key:Some(1),can_listen:true,language:CallLanguage::Automatic,effective_language:"auto".into(),..Default::default()};
    if !matches!(state,"idle"|"controls"|"details"|"setup"|"filled-context"|"vocabulary"){
        view.listening=true;view.ai_enabled=true;view.can_review=true;
        view.transcript=source["question"].as_str().ok_or("Fixture question missing")?.into();
        view.suggestion=source["answer"].as_str().ok_or("Fixture answer missing")?.into();
    }
    if state=="busy"{view.task_busy=true;view.can_review=false;}
    if state=="small-busy"{
        view.task_busy=true;view.review_pending=true;view.can_review=false;
        view.status="Errore sintetico molto lungo: richiesta AI temporaneamente indisponibile; conserva la domanda, l’ascolto continua. Nessun dispositivo o servizio è stato contattato.".into();
        view.suggestion=format!("Question reviewed: Explain exception safety, ownership and the difference between unique_ptr and shared_ptr.\nSuggested answer: {}",view.status.repeat(6));
    }
    if matches!(state,"controls"|"details"|"filled-context"){
        view.status="Pronto · uscita sintetica selezionata".into();view.scope="Solo l’audio riprodotto dall’uscita scelta. Il microfono resta escluso; l’ascolto parte dopo la conferma.".into();
        view.provider="Diagnostica sintetica pubblica: nessun dispositivo è stato aperto. Esempio errore: campioni audio non disponibili. Verificare che l’uscita selezionata corrisponda a quella della call.\nTrascrizione locale · suggerimenti su richiesta · nessun invio eseguito.".into();
    }
    if matches!(state,"controls-active"|"controls-busy"){
        view.scope="Solo l’audio riprodotto dall’uscita scelta. Il microfono resta escluso.".into();
        view.status=if state=="controls-active"{"Ascolto sintetico attivo"}else{"Elaborazione sintetica in corso"}.into();
    }
    if state=="controls-busy"{view.listening=false;view.task_busy=true;view.can_review=false;}
    if state=="controls-min-busy"{
        view.task_busy=true;view.review_pending=true;view.can_review=false;
        let prefix="Synthetic audio output with a long shared device identity for source selection regression - ".repeat(2);
        view.candidates=vec![CallTarget{key:1,label:format!("{prefix}A")},CallTarget{key:2,label:format!("{prefix}B")}];view.candidate_key=Some(2);
        view.scope="Solo l'uscita sintetica scelta; microfono escluso. Identita completa disponibile nei dettagli. ".repeat(4);
        view.status="Elaborazione sintetica in corso; ascolto ancora attivo. ".repeat(3);
        view.provider="Diagnostica pubblica sintetica: nessun dispositivo, servizio o modello e stato aperto. ".repeat(6);
    }
    if state=="filled-context"{view.context_text="Call sul progetto C++. Obiettivo: spiegare proprietà esclusiva e durata delle risorse.".into();view.context_revision=1;}
    if state=="vocabulary"{view.vocabulary_text="std::move, noexcept, unique_ptr, RAII".into();}
    if matches!(state,"response"|"response-expanded"){
        view.suggestion="Question reviewed: What is the difference between unique_ptr and shared_ptr?\nSuggested answer: unique_ptr owns an object exclusively; shared_ptr shares its lifetime through reference counting. Prefer unique_ptr unless ownership really needs to be shared.".into();
    }
    if state=="error"{view.listening=false;view.can_review=false;view.status="Interruzione del flusso audio: ascolto fermato".into();}
    if state=="transcribe-only"{view.ai_enabled=false;view.can_review=false;view.suggestion.clear();}
    if state=="details"{
        let prefix="Uscita audio · dispositivo sintetico con nome lungo per verificare l’identità completa della sorgente";
        view.candidates=vec![CallTarget{key:1,label:format!("{prefix} · A")},CallTarget{key:2,label:format!("{prefix} · B")}];
    }
    Ok(view)
}

pub(super) fn run()->std::result::Result<bool,String>{
    let args:Vec<_>=std::env::args_os().skip(1).collect();let Some(request)=request(&args)?else{return Ok(false)};
    ensure_new(&request.output)?;let metadata_path=request.output.with_extension("json");ensure_new(&metadata_path)?;
    let _scope=FixtureScope::new();theme::apply(theme::Preset::Graphite);
    let result=(||->Result<(Vec<u8>,serde_json::Value)>{
        let mut view=fixture(&request.state).map_err(|e|Error::new(E_FAIL,e))?;
        let controls=matches!(request.state.as_str(),"controls"|"details"|"filled-context"|"vocabulary");
        let reader_size=if matches!(request.state.as_str(),"small-busy"|"controls-min-busy"){SizeDip{width:300,height:320}}else{SizeDip::COMPACT};
        let size=assist_layout::call_display_size(reader_size,controls||matches!(request.state.as_str(),"controls-active"|"controls-busy"|"controls-min-busy"|"setup"));
        let(width,height)=(scale(size.width,request.dpi),scale(size.height,request.dpi));
        let queue=Rc::new(ActionQueue{actions:RefCell::new(VecDeque::new()),wake:Cell::new(HWND::default())});
        let work=ScreenRect{left:-30000,top:-30000,right:-20000,bottom:-20000};
        let resize=Rc::new(CallResizeState::new(reader_size,work));
        let window=OverlayWindow::create(Kind::Call,work,queue,Some(resize))?;
        window.state.call_controls.set(controls);window.state.call_details.set(request.state=="details");
        window.position(ScreenRect{left:work.left,top:work.top,right:work.left+width,bottom:work.top+height},request.dpi)?;
        window.call(&view);
        let shell_regression=if request.state=="response"{Some(shell_regression(&window)?)}else{None};
        let resize_regression=if request.state=="response"{Some(resize38_regression(&window,&request.output)?)}else{None};
        let resize39=if request.state=="response"{Some(resize39_regression(&window)?)}else{None};
        let near_tail39=if request.state=="response"{Some(resize39_tail_regression(&window)?)}else{None};
        let answer_presentation=if matches!(request.state.as_str(),"response"|"response-expanded"|"small-busy"){
            Some(response_regression(&window,&view,request.state=="response-expanded")?)
        }else{None};
        let vocabulary=if request.state=="vocabulary"{Some(vocabulary_regression(&window,&view)?)}else{None};
        if matches!(request.state.as_str(),"controls-active"|"controls-busy"|"controls-min-busy"){
            // Apply the active snapshot first, preserving the real startup
            // transition; then reopen its controls without showing the window.
            change_call_view(window.hwnd,&window.state,true)?;
            layout_controls(window.hwnd,&window.state);
        }
        let minimum_controls=if request.state=="controls-min-busy"{Some(minimum_controls_regression(&window,&view)?)}else{None};
        let setup_regression=if request.state=="setup"{Some(setup_regression(&window,&view)?)}else{None};
        let source_identity=if request.state=="details"{
            // Only the stable selection key changes; status, provider and scope
            // stay identical. Exercise the real snapshot-to-control refresh.
            let first=view.candidates[0].label.clone();view.candidate_key=Some(2);window.call(&view);
            let full=text(window.state.control(CALL_PROVIDER),8192).ok_or_else(||Error::new(E_FAIL,"Cannot read synthetic source details"))?;
            if !full.contains(&view.candidates[1].label)||full.contains(&first){return Err(Error::new(E_FAIL,"Full source identity did not follow native selection snapshot"));}
            Some(serde_json::json!({"longSelectedLabelVisibleInDetails":true,"stableKeyOnlyChangeRefreshedDetails":true,"audioCaptureStarted":false}))
        }else{None};
        // Isolated fixture annotation for drawing the reference keycap only.
        // No RegisterHotKey call is made while the top-level window is hidden.
        if request.state=="reference"{window.state.review_hotkey.set(ReviewHotkey::Registered);}
        let regression=if request.state=="selection"{let font=window.state.paint.borrow().question;Some(native_rich::regression(window.state.control(CALL_TRANSCRIPT),window.state.control(CALL_SUGGESTION),font,request.dpi)?)}else{None};
        let rendered=(||->Result<(Vec<u8>,serde_json::Value)>{unsafe{
            if IsWindowVisible(window.hwnd).as_bool()||GetWindowLongPtrW(window.hwnd,GWL_STYLE)as u32&WS_VISIBLE.0!=0{return Err(Error::new(E_FAIL,"Fixture must never become visible"));}
            let mut client=RECT::default();GetClientRect(window.hwnd,&mut client)?;
            if client.right!=width||client.bottom!=height{return Err(Error::new(E_FAIL,"Unexpected fixture client geometry"));}
            let mut dib=Dib::new(width,height)?;
            // Exercise the production hook and its real graphite/contrast gate;
            // do not force a policy that could hide a broken production decision.
            window.update_glass();
            let mut nc_enabled=BOOL(1);
            let nc_read=windows::Win32::Graphics::Dwm::DwmGetWindowAttribute(window.hwnd,windows::Win32::Graphics::Dwm::DWMWA_NCRENDERING_ENABLED,(&mut nc_enabled as *mut BOOL).cast(),std::mem::size_of::<BOOL>()as u32).is_ok();
            if !nc_read||nc_enabled.as_bool(){return Err(Error::new(E_FAIL,"Hidden custom frame must disable DWM non-client rendering"));}
            let backdrop=CreateSolidBrush(COLORREF(0x00EAE5E1));if backdrop.is_invalid(){return Err(Error::from_win32());}
            FillRect(dib.dc,&client,backdrop);let _=DeleteObject(HGDIOBJ(backdrop.0));
            let region=Region(CreateRectRgn(0,0,0,0));if region.0.is_invalid()||GetWindowRgn(window.hwnd,region.0).0==ERROR{return Err(Error::new(E_FAIL,"Fixture region unavailable"));}
            if SelectClipRgn(dib.dc,region.0).0==ERROR{return Err(Error::new(E_FAIL,"Cannot clip fixture region"));}
            // Same production painter, without adding a WM_PRINTCLIENT path to
            // real app windows or changing the production capture policy.
            paint_client(dib.dc,&window.state,client);
            let mut printed=Vec::new();
            for(id,child)in window.state.controls.borrow().iter(){
                if GetWindowLongPtrW(*child,GWL_STYLE)as u32&WS_VISIBLE.0==0{continue;}
                let mut bounds=RECT::default();GetWindowRect(*child,&mut bounds)?;
                let mut points=[POINT{x:bounds.left,y:bounds.top},POINT{x:bounds.right,y:bounds.bottom}];
                MapWindowPoints(HWND::default(),window.hwnd,&mut points);
                let saved=SaveDC(dib.dc);if saved==0{return Err(Error::from_win32());}
                let _=SetViewportOrgEx(dib.dc,points[0].x,points[0].y,None);
                IntersectClipRect(dib.dc,0,0,points[1].x-points[0].x,points[1].y-points[0].y);
                SendMessageW(*child,WM_PRINT,WPARAM(dib.dc.0 as usize),LPARAM((PRF_CLIENT|PRF_ERASEBKGND|PRF_NONCLIENT|PRF_CHILDREN)as isize));
                if matches!(request.state.as_str(),"small-busy"|"controls-min-busy")&&*id==STOP{
                    // A hidden HWND cannot demonstrate OS keyboard focus. Draw
                    // that explicit fixture state with the production painter.
                    let item=DRAWITEMSTRUCT{CtlType:windows::Win32::UI::Controls::ODT_BUTTON,CtlID:STOP as u32,itemAction:windows::Win32::UI::Controls::ODA_DRAWENTIRE,itemState:ODS_FOCUS,hwndItem:*child,hDC:dib.dc,rcItem:RECT{left:0,top:0,right:points[1].x-points[0].x,bottom:points[1].y-points[0].y},..Default::default()};
                    draw_call_button(&window.state,&item);
                }
                let _=RestoreDC(dib.dc,saved);printed.push(*id);
            }
            let _=GdiFlush();
            if IsWindowVisible(window.hwnd).as_bool(){return Err(Error::new(E_FAIL,"Fixture became visible"));}
            if request.state=="small-busy"{
                let body=assist_layout::call_reader_rects(width,height,request.dpi).map_err(|_|Error::new(E_FAIL,"Small reader geometry unavailable"))?;
                let paint=window.state.paint.borrow();let colour=paint.accent.0;
                let expected=[(colour&255)as u8,((colour>>8)&255)as u8,((colour>>16)&255)as u8];
                let focus=dib.pixel_rgb(body.buttons[2].left+scale(12,request.dpi),body.buttons[2].bottom-scale(6,request.dpi));
                if focus!=Some(expected)||!windows::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled(window.state.control(STOP)).as_bool()
                    ||windows::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled(window.state.control(CALL_REVIEW)).as_bool(){
                    return Err(Error::new(E_FAIL,"Small busy reader must retain visible Stop focus and disabled primary"));
                }
            }
            if request.state=="controls-min-busy"{
                let body=assist_layout::call_controls_rects(width,height,request.dpi).map_err(|_|Error::new(E_FAIL,"Minimum Controls geometry unavailable"))?;
                let colour=window.state.paint.borrow().accent.0;let expected=[(colour&255)as u8,((colour>>8)&255)as u8,((colour>>16)&255)as u8];
                if dib.pixel_rgb(body.buttons[3].left+scale(12,request.dpi),body.buttons[3].bottom-scale(6,request.dpi))!=Some(expected){return Err(Error::new(E_FAIL,"Minimum Controls must paint a visible Stop focus mark"));}
            }
            let frame_regression=frame_regression(&window,&dib,region.0)?;
            let fonts=font_metadata(dib.dc,&window.state.paint.borrow());
            let readers=serde_json::json!({"question":native_rich::describe(window.state.control(CALL_TRANSCRIPT)),"answer":native_rich::describe(window.state.control(CALL_SUGGESTION))});
            let target=window.state.control(CALL_TARGET);let selected=SendMessageW(target,CB_GETCURSEL,WPARAM(0),LPARAM(0)).0;
            let activity_footer=if window.state.call_controls.get(){
                let visible=|id|GetWindowLongPtrW(window.state.control(id),GWL_STYLE)as u32&WS_VISIBLE.0!=0;
                let enabled=|id|windows::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled(window.state.control(id)).as_bool();
                let active=!setup_available(&view);
                let footer_consistent=visible(STOP)==active&&[CONFIRM,CONFIRM_AI,DECLINE].into_iter().all(|id|visible(id)!=active);
                let fields_disabled=[CALL_TARGET,CALL_LANGUAGE,CALL_CONTEXT,CALL_IMPORT,CALL_VOCABULARY].into_iter().all(|id|!enabled(id));
                if !footer_consistent||(active&&!fields_disabled){return Err(Error::new(E_FAIL,"Activity controls must expose Stop only and disable source/context fields"));}
                Some(serde_json::json!({"consistent":true,"active":active,"stopVisible":visible(STOP),"confirmVisible":visible(CONFIRM),"confirmAiVisible":visible(CONFIRM_AI),"declineVisible":visible(DECLINE),"allSourceAndContextFieldsDisabled":fields_disabled}))
            }else{None};
            let metadata=serde_json::json!({"syntheticFixtureOnly":true,"state":request.state,"requestedDpi":request.dpi,"nativeWindowDpi":GetDpiForWindow(window.hwnd),"width":width,"height":height,"topLevelShown":false,"desktopCaptured":false,"otherWindowsRead":false,"sameProductionPaintAndControls":true,"hiddenTopLevelCreated":true,"nativeControlIdsPrinted":printed,"sourceComboSelectedIndex":selected,"sourceComboItems":view.candidates.iter().map(|v|v.label.clone()).collect::<Vec<_>>(),"resolvedFonts":fonts,"nativeReaders":readers,"nativeReaderRegression":regression,"capturePolicyDisabled":false,"hotkeyRegistered":false,"referenceHotkeyHintSynthetic":request.state=="reference","audioCapture":false,"microphoneOpened":false,"sttInvoked":false,"aiInvoked":false,"appSettingsReadOrWritten":false,"nativeOsPreferencesRead":true,"dwmShadowRendered":false,"note":"Production painter and WM_PRINT native children into an owned memory DIB; not a screenshot or real-call interaction check. Native text/leading scales with nativeWindowDpi; requested DPI alone only verifies layout geometry. Hidden combo WM_PRINT may omit its closed caption; inspect selected index/items in metadata."});
            let mut metadata=metadata;
            metadata["nativeSourceIdentityRegression"]=source_identity.clone().unwrap_or(serde_json::Value::Null);
            metadata["nativeSetupRegression"]=setup_regression.clone().unwrap_or(serde_json::Value::Null);
            metadata["controlsOpen"]=serde_json::json!(window.state.call_controls.get());
            metadata["activityFooterConsistency"]=activity_footer.unwrap_or(serde_json::Value::Null);
            metadata["answerPresentationRegression"]=answer_presentation.clone().unwrap_or(serde_json::Value::Null);
            metadata["vocabularyRegression"]=vocabulary.clone().unwrap_or(serde_json::Value::Null);
            metadata["borderlessFrameRegression"]=frame_regression;
            metadata["readerChromeGeometry"]=reader_geometry(&window,dib.dc)?;
            metadata["transcriptViewportRegression"]=transcript_viewport(&window)?;
            metadata["syntheticStopFocusPaint"]=serde_json::json!(matches!(request.state.as_str(),"small-busy"|"controls-min-busy"));
            metadata["nativeShellRegression"]=shell_regression.clone().unwrap_or(serde_json::Value::Null);
            metadata["minimumControlsRegression"]=minimum_controls.clone().unwrap_or(serde_json::Value::Null);
            metadata["nativeFramePolicy"]=serde_json::json!({"accepted":nc_read&&!nc_enabled.as_bool(),"productionApplyHook":true,"directPolicySetter":false,"nonClientRenderingEnabled":nc_enabled.as_bool(),"getterSucceeded":nc_read,"compositorVerified":false});
            metadata["nativeLayeredComposition"]=composition_snapshot(&window,true)?;
            metadata["resize38Regression"]=resize_regression.clone().unwrap_or(serde_json::Value::Null);
            metadata["resize39Regression"]=resize39.clone().unwrap_or(serde_json::Value::Null);
            metadata["nearTail39Regression"]=near_tail39.clone().unwrap_or(serde_json::Value::Null);
            metadata["headerBaselineRegression"]=header_baseline(&window)?;
            metadata["nativeWindowRegionBands"]=serde_json::json!(region_bands(region.0)?);
            metadata["exportAlpha"]=serde_json::json!({"format":"BMP V5 RGBA bitfields","insideRegion":255,"outsideRegion":[0,0,0,0],"maskSource":"GetWindowRgn / PtInRegion","focusStyle":"accent underline for normal graphite"});
            dib.apply_region_alpha(region.0);
            Ok((dib.bmp(),metadata))
        }})();
        window.state.review_hotkey.set(ReviewHotkey::Inactive);
        rendered
    })().map_err(|e|e.to_string())?;
    let mut bitmap=OpenOptions::new().write(true).create_new(true).open(&request.output).map_err(|e|e.to_string())?;
    bitmap.write_all(&result.0).map_err(|e|e.to_string())?;
    let mut metadata=OpenOptions::new().write(true).create_new(true).open(&metadata_path).map_err(|e|e.to_string())?;
    metadata.write_all(serde_json::to_string_pretty(&result.1).map_err(|e|e.to_string())?.as_bytes()).map_err(|e|e.to_string())?;
    println!("{}",result.1);Ok(true)
}

fn header_baseline(window:&OverlayWindow)->Result<serde_json::Value>{unsafe{
    let mut client=RECT::default();GetClientRect(window.hwnd,&mut client)?;
    let header=assist_layout::call_header_rects(client.right,window.state.dpi.get()).map_err(|_|Error::new(E_FAIL,"Cannot describe header grid"))?;
    let paint=window.state.paint.borrow();
    let mut status=RECT::default();GetWindowRect(window.state.control(CALL_STATUS),&mut status)?;
    let mut points=[POINT{x:status.left,y:status.top},POINT{x:status.right,y:status.bottom}];MapWindowPoints(HWND::default(),window.hwnd,&mut points);
    let native_font=HFONT(SendMessageW(window.state.control(CALL_STATUS),WM_GETFONT,WPARAM(0),LPARAM(0)).0 as *mut core::ffi::c_void);
    let actual=measure_font(native_font)?;
    let status_baseline=points[0].y+actual.tmAscent;
    let language=baseline_rect(header.language,header.baseline,paint.label_metrics);
    let title=header.title.map(|r|baseline_rect(r,header.baseline,paint.heading_metrics));
    if status_baseline!=header.baseline||language.top+paint.label_metrics.tmAscent!=header.baseline||title.is_some_and(|r|r.top+paint.heading_metrics.tmAscent!=header.baseline)
        ||points[0].y<header.status.top||points[1].y>header.status.bottom{return Err(Error::new(E_FAIL,"Native status, title and language baselines diverge or clip"));}
    let mut descriptors=Vec::new();
    for id in [CALL_SOURCE_LABEL,CALL_LANGUAGE_LABEL]{
        let child=window.state.control(id);if GetWindowLongPtrW(child,GWL_STYLE)as u32&WS_VISIBLE.0==0{continue;}
        let mut r=RECT::default();GetWindowRect(child,&mut r)?;let mut p=POINT{x:r.left,y:r.top};ScreenToClient(window.hwnd,&mut p);
        let font=HFONT(SendMessageW(child,WM_GETFONT,WPARAM(0),LPARAM(0)).0 as *mut core::ffi::c_void);let metrics=measure_font(font)?;
        descriptors.push(serde_json::json!({"id":id,"top":p.y,"baseline":p.y+metrics.tmAscent,"glyphHeight":metrics.tmHeight,"nativeFontMatchesLabel":font==paint.label,"text":text(child,128)}));
    }
    if descriptors.len()==2&&descriptors[0]["baseline"]!=descriptors[1]["baseline"]{return Err(Error::new(E_FAIL,"Source and language descriptors have different baselines"));}
    Ok(serde_json::json!({"width":client.right,"controls":window.state.call_controls.get(),"baseline":header.baseline,"statusBaseline":status_baseline,"languageBaseline":language.top+paint.label_metrics.tmAscent,"titleBaseline":title.map(|r|r.top+paint.heading_metrics.tmAscent),"statusActualBounds":[points[0].x,points[0].y,points[1].x,points[1].y],"descriptors":descriptors,"actualNativeStatusFontMeasured":true}))
}}

fn resize38_regression(window:&OverlayWindow,output:&Path)->Result<serde_json::Value>{unsafe{
    let check=|ok:bool,message:&str|->Result<()>{if ok{Ok(())}else{Err(Error::new(E_FAIL,message.to_string()))}};
    let bounds=||->Result<ScreenRect>{let mut r=RECT::default();GetWindowRect(window.hwnd,&mut r)?;Ok(ScreenRect{left:r.left,top:r.top,right:r.right,bottom:r.bottom})};
    let point=|p:POINT|LPARAM((u32::from(p.x as u16)|(u32::from(p.y as u16)<<16))as isize);
    let size=window.state.resize.as_ref().ok_or_else(||Error::new(E_FAIL,"Missing resize state"))?;
    let original=bounds()?;let original_snapshot=size.snapshot(original,None);
    let previous_view=match &*window.state.content.borrow(){Content::Call(view)=>view.clone(),_=>return Err(Error::new(E_FAIL,"Not a call fixture"))};
    let mut view=previous_view.clone();view.suggestion="Question reviewed: Explain ownership.\nSuggested answer: Ownership remains explicit.\nstd::unique_ptr<int> p = std::make_unique<int>(42);\nconst int& value = *p;\n// The resource follows the owner.".into();window.call(&view);
    size.device.replace("synthetic-resize-38".into());size.position.replace(None);
    let start=ScreenRect{left:size.work.get().left+1000,top:size.work.get().top+1000,right:size.work.get().left+1560,bottom:size.work.get().top+1360};
    SetWindowPos(window.hwnd,None,start.left,start.top,start.width(),start.height(),SWP_NOZORDER|SWP_NOACTIVATE)?;
    let base=size.snapshot(start,None);let answer=window.state.control(CALL_SUGGESTION);let raw=text(answer,32768);
    SendMessageW(answer,EM_SETSEL,WPARAM(3),LPARAM(30));let selection=SendMessageW(answer,EM_GETSEL,WPARAM(0),LPARAM(0));
    let begin=||->Result<()>{let r=bounds()?;let p=POINT{x:r.right-scale(18,window.state.dpi.get()),y:r.bottom-scale(18,window.state.dpi.get())};
        let region=Region(CreateRectRgn(0,0,0,0));GetWindowRgn(window.hwnd,region.0);
        check(PtInRegion(region.0,p.x-r.left,p.y-r.top).as_bool()&&SendMessageW(window.hwnd,WM_NCHITTEST,WPARAM(0),point(p)).0==HTBOTTOMRIGHT as isize,"Bottom-right grip is not reachable in the real rounded region")?;
        SendMessageW(window.hwnd,WM_NCLBUTTONDOWN,WPARAM(HTBOTTOMRIGHT as usize),point(p));check(window.state.pointer.get().is_some(),"Bottom-right route did not start")};
    let move_size=|width:i32,height:i32|->Result<()>{let p=POINT{x:start.left+width-scale(18,window.state.dpi.get()),y:start.top+height-scale(18,window.state.dpi.get())};let mut local=p;ScreenToClient(window.hwnd,&mut local);
        SendMessageW(window.hwnd,WM_MOUSEMOVE,WPARAM(1),point(local));check(bounds()?.left==start.left&&bounds()?.top==start.top,"Right resize shifted its left or top anchor")};
    let verify=||->Result<serde_json::Value>{let r=bounds()?;let mut region_rect=RECT::default();let region=Region(CreateRectRgn(0,0,0,0));GetWindowRgn(window.hwnd,region.0);GetRgnBox(region.0,&mut region_rect);
        check(region_rect.right>=r.width()&&region_rect.right<=r.width()+1&&region_rect.bottom>=r.height()&&region_rect.bottom<=r.height()+1,"Rounded region dimensions lag behind the current HWND")?;
        check(window.state.rounded_size.get()==(r.width(),r.height(),window.state.dpi.get()),"Rounded geometry cache is stale")?;
        let repaint=RESIZE_REDRAW.with(Cell::get);check(repaint.1==r.width()&&repaint.2==r.height()&&repaint.3&(RDW_ALLCHILDREN|RDW_UPDATENOW|RDW_INVALIDATE|RDW_ERASE).0==(RDW_ALLCHILDREN|RDW_UPDATENOW|RDW_INVALIDATE|RDW_ERASE).0,"Resize did not request a full repaint after geometry")?;
        check(text(answer,32768)==raw&&SendMessageW(answer,EM_GETSEL,WPARAM(0),LPARAM(0))==selection,"Resize changed raw text or native selection")?;
        let layout=assist_layout::call_reader_rects(r.width(),r.height(),window.state.dpi.get()).map_err(|_|Error::new(E_FAIL,"Resized reader invalid"))?;
        for(id,slot,offset)in [(CALL_TRANSCRIPT,layout.editors[0],9),(CALL_SUGGESTION,layout.editors[1],6)]{let expected=ScreenRect{top:slot.top-scale(offset,window.state.dpi.get()),..slot};let mut rect=RECT::default();GetWindowRect(window.state.control(id),&mut rect)?;let mut p=POINT{x:rect.left,y:rect.top};ScreenToClient(window.hwnd,&mut p);check(p.x==expected.left&&p.y==expected.top&&rect.right-rect.left==expected.width()&&rect.bottom-rect.top==expected.height(),"Resized native reader child lags behind layout")?;}
        check(repaint.4,"Windows rejected the complete resize redraw request")?;
        Ok(serde_json::json!({"bounds":[r.left,r.top,r.right,r.bottom],"nativeWindowRegionBands":region_bands(region.0)?,"redrawSequence":repaint.0,"redrawFlags":repaint.3,"redrawApiAccepted":repaint.4,"header":header_baseline(window)?,"composition":composition_snapshot(window,true)?,"rawSelectionRetained":true,"roundedRegionMatchesCurrentSize":true}))};
    let mut frames=vec![verify()?];begin()?;
    for(index,(w,h))in [(820,520),(300,320),(680,440),(420,360),(520,440)].into_iter().enumerate(){move_size(scale(w,window.state.dpi.get()),scale(h,window.state.dpi.get()))?;frames.push(verify()?);
        if index<3{let name=output.with_file_name(format!("{}-resize-{index}.bmp",output.file_stem().and_then(|v|v.to_str()).unwrap_or("fixture")));ensure_new(&name).map_err(|e|Error::new(E_FAIL,e))?;paint_intermediate(window,&name)?;}}
    check(translate_message(&MSG{hwnd:answer,message:WM_KEYDOWN,wParam:WPARAM(0x1b),..Default::default()}),"Escape from selected answer did not cancel right resize")?;
    check(bounds()?==start&&size.preferred.get()==base.preferred&&*size.position.borrow()==base.position&&!size.sizing.get(),"Cancel did not restore automatic reader state")?;
    begin()?;move_size(scale(760,window.state.dpi.get()),scale(500,window.state.dpi.get()))?;
    SendMessageW(window.hwnd,WM_CAPTURECHANGED,WPARAM(0),LPARAM(0));check(bounds()?==start&&*size.position.borrow()==base.position,"Capture loss did not restore the original state")?;
    let saves=LAYOUT_PERSISTS.with(Cell::get);begin()?;move_size(scale(760,window.state.dpi.get()),scale(500,window.state.dpi.get()))?;
    check(LAYOUT_PERSISTS.with(Cell::get)==saves,"Resize wrote preferences before release")?;
    SendMessageW(window.hwnd,WM_LBUTTONUP,WPARAM(0),LPARAM(0));check(LAYOUT_PERSISTS.with(Cell::get)==saves+1,"Resize release did not commit exactly once")?;
    resize_call(window.hwnd,&window.state,size.preferred.get(),None)?;
    check(bounds()?.left==start.left&&bounds()?.top==start.top&&size.manual(),"Placement refresh snapped the committed right resize back to its old anchor")?;
    size.restore(&original_snapshot);SetWindowPos(window.hwnd,None,original.left,original.top,original.width(),original.height(),SWP_NOZORDER|SWP_NOACTIVATE)?;window.call(&previous_view);
    check(window.state.queue.actions.borrow().is_empty(),"Resize queued an audio or AI action")?;
    Ok(serde_json::json!({"reachableBottomRight":true,"frames":frames,"leftTopAnchorStable":true,"cancelAndCaptureLossRestore":true,"noPerMoveWrites":true,"releaseWritesOnce":true,"placementRefreshKeepsPosition":true,"intermediatePaints":3,"physicalCompositorMotionVerified":false}))
}}

// Diagnostic subclasses are attached only to this fixture's owned windows.
// Keep their backing allocation alive until every subclass has been removed.
const RESIZE39_SUBCLASS:usize=0x4e4c3339;
struct Resize39Messages{parent:HWND,counts:Cell<[u64;9]>}
struct Resize39Probe{windows:Vec<HWND>,messages:Box<Resize39Messages>}
impl Resize39Probe{
    fn new(window:&OverlayWindow)->Result<Self>{unsafe{
        let mut probe=Self{windows:Vec::new(),messages:Box::new(Resize39Messages{parent:window.hwnd,counts:Cell::new([0;9])})};
        let children:Vec<HWND>=window.state.controls.borrow().iter().map(|(_,child)|*child).collect();
        for hwnd in std::iter::once(window.hwnd).chain(children){
            if !SetWindowSubclass(hwnd,Some(resize39_procedure),RESIZE39_SUBCLASS,(&*probe.messages as *const Resize39Messages)as usize).as_bool(){return Err(Error::from_win32());}
            probe.windows.push(hwnd);
        }Ok(probe)
    }}
    fn snapshot(&self)->[u64;11]{
        let native=self.messages.counts.get();let mut result=[0;11];result[..9].copy_from_slice(&native);
        result[9]=RESIZE_REDRAW.with(|value|value.get().0);result[10]=REGION_REPLACES.with(Cell::get);result
    }
}
impl Drop for Resize39Probe{fn drop(&mut self){unsafe{for hwnd in self.windows.drain(..){let _=RemoveWindowSubclass(hwnd,Some(resize39_procedure),RESIZE39_SUBCLASS);}}}}
unsafe extern "system" fn resize39_procedure(hwnd:HWND,message:u32,wparam:WPARAM,lparam:LPARAM,_id:usize,data:usize)->LRESULT{
    if let Some(probe)=(data as *const Resize39Messages).as_ref(){
        let child=hwnd!=probe.parent;
        let index=match(message,child){
            (WM_WINDOWPOSCHANGING,false)=>Some(0),(WM_WINDOWPOSCHANGING,true)=>Some(1),
            (WM_SETTEXT,true)=>Some(2),(EM_SETRECT,true)=>Some(3),(EM_SETRECTNP,true)=>Some(4),
            (WM_SHOWWINDOW,true)=>Some(5),(WM_ENABLE,true)=>Some(6),(WM_PAINT,false)=>Some(7),(WM_PAINT,true)=>Some(8),_=>None,
        };
        if let Some(index)=index{let mut counts=probe.counts.get();counts[index]=counts[index].saturating_add(1);probe.counts.set(counts);}
    }
    DefSubclassProc(hwnd,message,wparam,lparam)
}
fn resize39_delta(after:[u64;11],before:[u64;11])->[u64;11]{std::array::from_fn(|i|after[i].saturating_sub(before[i]))}
fn resize39_counts(value:[u64;11])->serde_json::Value{serde_json::json!({
    "parentWindowPosChanging":value[0],"childWindowPosChanging":value[1],"childSetText":value[2],"childSetRect":value[3],"childSetRectNp":value[4],
    "childShowWindow":value[5],"childEnable":value[6],"parentPaint":value[7],"childPaint":value[8],"resizeRedrawCalls":value[9],"regionReplaceCalls":value[10]
})}
fn resize39_no_work(value:[u64;11])->bool{[0,1,2,3,4,5,6,9,10].into_iter().all(|i|value[i]==0)}
#[derive(Clone,Copy,PartialEq,Eq)]
struct Resize39Reader{bounds:[i32;4],format:[i32;4],selection:[i32;2],scroll:[i32;2],first_line:isize,first_char:isize,lines:isize}
impl Resize39Reader{
    fn read(hwnd:HWND,parent:HWND)->Result<Self>{unsafe{
        let mut bounds=RECT::default();GetWindowRect(hwnd,&mut bounds)?;
        let mut points=[POINT{x:bounds.left,y:bounds.top},POINT{x:bounds.right,y:bounds.bottom}];MapWindowPoints(HWND::default(),parent,&mut points);
        let mut format=RECT::default();SendMessageW(hwnd,EM_GETRECT,WPARAM(0),LPARAM((&mut format as *mut RECT)as isize));
        let mut selection=re::CHARRANGE::default();SendMessageW(hwnd,re::EM_EXGETSEL,WPARAM(0),LPARAM((&mut selection as *mut re::CHARRANGE)as isize));
        let mut scroll=POINT::default();SendMessageW(hwnd,re::EM_GETSCROLLPOS,WPARAM(0),LPARAM((&mut scroll as *mut POINT)as isize));
        let first_line=SendMessageW(hwnd,EM_GETFIRSTVISIBLELINE,WPARAM(0),LPARAM(0)).0;
        let first_char=SendMessageW(hwnd,EM_LINEINDEX,WPARAM(first_line.max(0)as usize),LPARAM(0)).0;
        Ok(Self{bounds:[points[0].x,points[0].y,points[1].x,points[1].y],format:[format.left,format.top,format.right,format.bottom],selection:[selection.cpMin,selection.cpMax],scroll:[scroll.x,scroll.y],first_line,first_char,lines:SendMessageW(hwnd,EM_GETLINECOUNT,WPARAM(0),LPARAM(0)).0})
    }}
    fn json(self)->serde_json::Value{serde_json::json!({"bounds":self.bounds,"formatRect":self.format,"selectionUtf16":self.selection,"scrollPixels":self.scroll,"firstVisibleLine":self.first_line,"firstVisibleChar":self.first_char,"nativeLineCount":self.lines})}
    fn restore_view(self,hwnd:HWND){unsafe{
        let selection=re::CHARRANGE{cpMin:self.selection[0],cpMax:self.selection[1]};SendMessageW(hwnd,re::EM_EXSETSEL,WPARAM(0),LPARAM((&selection as *const re::CHARRANGE)as isize));
        let scroll=POINT{x:self.scroll[0],y:self.scroll[1]};SendMessageW(hwnd,re::EM_SETSCROLLPOS,WPARAM(0),LPARAM((&scroll as *const POINT)as isize));
    }}
}
fn resize39_native_rows(hwnd:HWND,reader:Resize39Reader)->Result<serde_json::Value>{unsafe{
    let mut client=RECT::default();GetClientRect(hwnd,&mut client)?;
    let mut paragraph=re::PARAFORMAT2{Base:re::PARAFORMAT{cbSize:std::mem::size_of::<re::PARAFORMAT2>()as u32,..Default::default()},..Default::default()};
    SendMessageW(hwnd,re::EM_GETPARAFORMAT,WPARAM(0),LPARAM((&mut paragraph as *mut re::PARAFORMAT2)as isize));
    let mut origins=[POINT::default();2];
    for(line,origin)in origins.iter_mut().enumerate(){
        let index=SendMessageW(hwnd,EM_LINEINDEX,WPARAM(line),LPARAM(0)).0;
        if index<0{return Err(Error::new(E_FAIL,"Resize39 requires two native lines for its row oracle"));}
        SendMessageW(hwnd,EM_POSFROMCHAR,WPARAM((origin as *mut POINT)as usize),LPARAM(index));
    }
    let advance=origins[1].y-origins[0].y;
    if advance<=0{return Err(Error::new(E_FAIL,"Resize39 native line advance is invalid"));}
    let mut positions=Vec::new();
    for line in reader.first_line.saturating_sub(1).max(0)..(reader.first_line+16).min(reader.lines){
        let index=SendMessageW(hwnd,EM_LINEINDEX,WPARAM(line as usize),LPARAM(0)).0;
        let mut point=POINT{x:i32::MIN,y:i32::MIN};SendMessageW(hwnd,EM_POSFROMCHAR,WPARAM((&mut point as *mut POINT)as usize),LPARAM(index));
        positions.push(serde_json::json!({"line":line,"utf16Index":index,"x":point.x,"y":point.y,"lineBoxBottom":point.y+advance,"lineBoxIntersectsFormattingRect":point.y<reader.format[3]&&point.y+advance>reader.format[1],"lineBoxFitsFormattingRect":point.y>=reader.format[1]&&point.y+advance<=reader.format[3]}));
    }
    Ok(serde_json::json!({"clientRect":[client.left,client.top,client.right,client.bottom],"formatRect":reader.format,"nativeDpi":GetDpiForWindow(hwnd),"paragraphTwips":paragraph.dyLineSpacing,"paragraphRule":paragraph.bLineSpacingRule,"lineMetricSource":"Actual adjacent EM_POSFROMCHAR native row origins","lineAdvancePixels":advance,"inkBoundsVerified":false,"note":"Native row boxes, not per-glyph Unicode fallback ink bounds. ASCII-code pixels are reviewed separately; neither WM_GETFONT nor a possibly mixed SCF_SELECTION face is an authoritative ink oracle.","visibleNeighborhood":positions,"nativeTypography":native_rich::describe(hwnd)}))
}}

fn resize39_regression(window:&OverlayWindow)->Result<serde_json::Value>{unsafe{
    let check=|ok:bool,message:&str|->Result<()>{if ok{Ok(())}else{Err(Error::new(E_FAIL,message.to_string()))}};
    let bounds=||->Result<ScreenRect>{let mut r=RECT::default();GetWindowRect(window.hwnd,&mut r)?;Ok(ScreenRect{left:r.left,top:r.top,right:r.right,bottom:r.bottom})};
    let point=|p:POINT|LPARAM((u32::from(p.x as u16)|(u32::from(p.y as u16)<<16))as isize);
    let dpi=window.state.dpi.get();let size=window.state.resize.as_ref().ok_or_else(||Error::new(E_FAIL,"Resize39 state missing"))?;
    let original=bounds()?;let original_snapshot=size.snapshot(original,None);
    let previous_view=match &*window.state.content.borrow(){Content::Call(view)=>view.clone(),_=>return Err(Error::new(E_FAIL,"Resize39 needs a call fixture"))};
    let original_expanded=window.state.answer_expanded.get();
    let readers=[window.state.control(CALL_TRANSCRIPT),window.state.control(CALL_SUGGESTION)];
    let original_readers=[Resize39Reader::read(readers[0],window.hwnd)?,Resize39Reader::read(readers[1],window.hwnd)?];
    let result=(||->Result<serde_json::Value>{
        let payload=(0..40).map(|i|format!("{i:02} é e\u{301} 🚀 C++")).collect::<Vec<_>>().join("\n");
        let mut view=previous_view.clone();view.transcript=payload.clone();view.suggestion=payload;window.call(&view);
        size.device.replace("synthetic-resize-39".into());size.position.replace(None);
        let start=ScreenRect{left:size.work.get().left+1000,top:size.work.get().top+1000,right:size.work.get().left+1000+scale(560,dpi),bottom:size.work.get().top+1000+scale(360,dpi)};
        SetWindowPos(window.hwnd,None,start.left,start.top,start.width(),start.height(),SWP_NOZORDER|SWP_NOACTIVATE)?;
        let base=size.snapshot(start,None);let raw=[text(readers[0],32768),text(readers[1],32768)];
        for child in readers{
            let selection=re::CHARRANGE{cpMin:3,cpMax:10};SendMessageW(child,re::EM_EXSETSEL,WPARAM(0),LPARAM((&selection as *const re::CHARRANGE)as isize));
            let scroll=POINT{x:0,y:scale(240,dpi)};SendMessageW(child,re::EM_SETSCROLLPOS,WPARAM(0),LPARAM((&scroll as *const POINT)as isize));
        }
        let initial=[Resize39Reader::read(readers[0],window.hwnd)?,Resize39Reader::read(readers[1],window.hwnd)?];
        check(initial.iter().all(|v|v.selection==[3,10]&&v.scroll[1]>0&&v.first_char>0&&v.lines==40),"Resize39 Unicode selection, middle scroll or short nonwrapping lines were not established")?;
        let probe=Resize39Probe::new(window)?;
        let grip=POINT{x:start.right-scale(18,dpi),y:start.bottom-scale(18,dpi)};
        let region=Region(CreateRectRgn(0,0,0,0));GetWindowRgn(window.hwnd,region.0);
        check(PtInRegion(region.0,grip.x-start.left,grip.y-start.top).as_bool()&&SendMessageW(window.hwnd,WM_NCHITTEST,WPARAM(0),point(grip)).0==HTBOTTOMRIGHT as isize,"Resize39 grip is unreachable")?;
        SendMessageW(window.hwnd,WM_NCLBUTTONDOWN,WPARAM(HTBOTTOMRIGHT as usize),point(grip));
        check(window.state.pointer.get().is_some(),"Resize39 pointer gesture did not start")?;
        let move_size=|width:i32,height:i32|{let mut p=POINT{x:start.left+scale(width,dpi)-scale(18,dpi),y:start.top+scale(height,dpi)-scale(18,dpi)};ScreenToClient(window.hwnd,&mut p);SendMessageW(window.hwnd,WM_MOUSEMOVE,WPARAM(1),point(p));};
        let mut steps=Vec::new();let(mut repeat_quiet,mut selection_retained,mut anchor_stable,mut no_wrap,mut repeat_view_stable)=(true,true,true,true,true);
        for(width,height)in [(419,360),(420,440),(499,360),(500,440),(300,320),(560,360),(500,440),(560,360)]{
            let before=probe.snapshot();move_size(width,height);let changed=resize39_delta(probe.snapshot(),before);
            let changed_readers=[Resize39Reader::read(readers[0],window.hwnd)?,Resize39Reader::read(readers[1],window.hwnd)?];
            let mut repeated=Vec::new();let repeat_start=probe.snapshot();let mut this_repeat_stable=true;
            for _ in 0..4{let before=probe.snapshot();move_size(width,height);let delta=resize39_delta(probe.snapshot(),before);repeat_quiet&=resize39_no_work(delta);repeated.push(resize39_counts(delta));
                this_repeat_stable&=Resize39Reader::read(readers[0],window.hwnd)?==changed_readers[0]&&Resize39Reader::read(readers[1],window.hwnd)?==changed_readers[1];}
            repeat_view_stable&=this_repeat_stable;
            let r=bounds()?;let region=Region(CreateRectRgn(0,0,0,0));GetWindowRgn(window.hwnd,region.0);let mut region_rect=RECT::default();GetRgnBox(region.0,&mut region_rect);
            let retained=(0..2).all(|i|text(readers[i],32768)==raw[i]&&changed_readers[i].selection==initial[i].selection);selection_retained&=retained;
            let anchored=r.left==start.left&&r.top==start.top&&r.width()==scale(width,dpi)&&r.height()==scale(height,dpi);anchor_stable&=anchored;
            let unwrapped=changed_readers.iter().all(|v|v.lines==40);no_wrap&=unwrapped;
            steps.push(serde_json::json!({"requestedDip":[width,height],"bounds":[r.left,r.top,r.right,r.bottom],"changedCounts":resize39_counts(changed),"repeatedCounts":repeated,"repeatedTotal":resize39_counts(resize39_delta(probe.snapshot(),repeat_start)),"repeatsPreserveNativeView":this_repeat_stable,"rawAndUtf16SelectionRetained":retained,"leftTopAnchorStable":anchored,"nonwrappingFortyLines":unwrapped,"readers":[changed_readers[0].json(),changed_readers[1].json()],"nativeReaderRows":[resize39_native_rows(readers[0],changed_readers[0])?,resize39_native_rows(readers[1],changed_readers[1])?],"nativeWindowRegionBands":region_bands(region.0)?,"regionBounds":[region_rect.left,region_rect.top,region_rect.right,region_rect.bottom],"roundedCacheMatches":window.state.rounded_size.get()==(r.width(),r.height(),dpi),"header":header_baseline(window)?,"composition":composition_snapshot(window,true)?}));
        }
        let saves=LAYOUT_PERSISTS.with(Cell::get);let escape=translate_message(&MSG{hwnd:readers[1],message:WM_KEYDOWN,wParam:WPARAM(0x1b),..Default::default()});
        let metadata_restored=bounds()?==start&&size.preferred.get()==base.preferred&&*size.position.borrow()==base.position&&*size.device.borrow()==base.device&&size.work.get()==base.work&&size.changed.get()==base.changed&&size.position_changed.get()==base.position_changed&&!size.sizing.get()&&window.state.pointer.get().is_none();
        let final_readers=[Resize39Reader::read(readers[0],window.hwnd)?,Resize39Reader::read(readers[1],window.hwnd)?];
        let end_anchor=(0..2).all(|i|final_readers[i].first_char==initial[i].first_char&&final_readers[i].scroll==initial[i].scroll);
        Ok(serde_json::json!({"syntheticFixtureOnly":true,"negativeOrigin":start.left<0&&start.top<0,"nativeMessagesObservedWithOwnedWindowSubclasses":true,"countsAreActualMessagesNotInferredGeometry":true,"unicodePayload":"40 short lines containing é, e + combining acute, and a surrogate-pair rocket","initialReaders":[initial[0].json(),initial[1].json()],"steps":steps,"sameSizeRepeatsNoWork":repeat_quiet,"sameSizeRepeatsPreserveNativeView":repeat_view_stable,"rawAndUtf16SelectionRetained":selection_retained,"leftTopAnchorStable":anchor_stable,"nonwrappingFortyLines":no_wrap,"escapeHandled":escape,"escapeRestoresGeometryPreferenceAndMetadata":metadata_restored,"escapeDoesNotPersist":LAYOUT_PERSISTS.with(Cell::get)==saves,"returnToOriginalSizeRestoresReadingAnchor":end_anchor,"finalReaders":[final_readers[0].json(),final_readers[1].json()],"audioAiActionsQueued":!window.state.queue.actions.borrow().is_empty(),"physicalCompositorMotionVerified":false,"paintCountsExcludeWmPrint":true}))
    })();
    // Restore the caller's fixture even when an instrumentation/setup API fails.
    if window.state.pointer.get().is_some(){let _=shell::finish(window.hwnd,&window.state,false);}
    size.restore(&original_snapshot);SetWindowPos(window.hwnd,None,original.left,original.top,original.width(),original.height(),SWP_NOZORDER|SWP_NOACTIVATE)?;
    window.state.answer_expanded.set(original_expanded);window.call(&previous_view);
    for(i,child)in readers.into_iter().enumerate(){original_readers[i].restore_view(child);}
    result
}}

/// A separate tail case leaves the measured eight-size message sequence intact.
fn resize39_tail_regression(window:&OverlayWindow)->Result<serde_json::Value>{unsafe{
    let bounds=||->Result<ScreenRect>{let mut r=RECT::default();GetWindowRect(window.hwnd,&mut r)?;Ok(ScreenRect{left:r.left,top:r.top,right:r.right,bottom:r.bottom})};
    let size=window.state.resize.as_ref().ok_or_else(||Error::new(E_FAIL,"Near-tail39 resize state missing"))?;
    let original=bounds()?;let original_snapshot=size.snapshot(original,None);
    let previous_view=match &*window.state.content.borrow(){Content::Call(view)=>view.clone(),_=>return Err(Error::new(E_FAIL,"Near-tail39 needs a call fixture"))};
    let original_expanded=window.state.answer_expanded.get();let readers=[window.state.control(CALL_TRANSCRIPT),window.state.control(CALL_SUGGESTION)];
    let original_readers=[Resize39Reader::read(readers[0],window.hwnd)?,Resize39Reader::read(readers[1],window.hwnd)?];
    let result=(||->Result<serde_json::Value>{
        let mut view=previous_view.clone();view.suggestion=(0..40).map(|i|format!("{i:02} é e\u{301} 🚀 C++")).collect::<Vec<_>>().join("\n");window.call(&view);
        size.device.replace("synthetic-near-tail-39".into());size.position.replace(None);
        let(left,top)=(size.work.get().left+1000,size.work.get().top+1000);let dpi=window.state.dpi.get();let answer=readers[1];
        let place=|width,height|SetWindowPos(window.hwnd,None,left,top,scale(width,dpi),scale(height,dpi),SWP_NOZORDER|SWP_NOACTIVATE|SWP_NOCOPYBITS);
        place(560,440)?;
        let selection=re::CHARRANGE{cpMin:3,cpMax:10};SendMessageW(answer,re::EM_EXSETSEL,WPARAM(0),LPARAM((&selection as *const re::CHARRANGE)as isize));
        let before_scroll=Resize39Reader::read(answer,window.hwnd)?;let native_dpi=GetDpiForWindow(answer).max(1);
        let requested_scroll=POINT{x:0,y:(40*scale(24,native_dpi)-(before_scroll.format[3]-before_scroll.format[1])).max(0)};
        SendMessageW(answer,re::EM_SETSCROLLPOS,WPARAM(0),LPARAM((&requested_scroll as *const POINT)as isize));
        let raw=text(answer,32768);let initial=Resize39Reader::read(answer,window.hwnd)?;
        if raw.is_none()||initial.lines!=40||initial.selection!=[3,10]||initial.scroll[1]<=0{return Err(Error::new(E_FAIL,"Near-tail39 Unicode, selection or initial native scroll setup failed"));}
        let snapshot=|requested:[i32;2]|->Result<serde_json::Value>{
            let reader=Resize39Reader::read(answer,window.hwnd)?;let native=resize39_native_rows(answer,reader)?;
            let last_line=reader.lines.saturating_sub(1).max(0);let last_index=SendMessageW(answer,EM_LINEINDEX,WPARAM(last_line as usize),LPARAM(0)).0;
            let length_options=re::GETTEXTLENGTHEX{flags:re::GTL_PRECISE|re::GTL_NUMCHARS,codepage:1200};
            let end_index=SendMessageW(answer,re::EM_GETTEXTLENGTHEX,WPARAM((&length_options as *const re::GETTEXTLENGTHEX)as usize),LPARAM(0)).0;
            let mut last=POINT{x:i32::MIN,y:i32::MIN};let mut end=last;
            SendMessageW(answer,EM_POSFROMCHAR,WPARAM((&mut last as *mut POINT)as usize),LPARAM(last_index));
            SendMessageW(answer,EM_POSFROMCHAR,WPARAM((&mut end as *mut POINT)as usize),LPARAM(end_index));
            let line_advance=native["lineAdvancePixels"].as_i64().unwrap_or(0)as i32;
            let last_visible=last.y>=reader.format[1]&&last.y+line_advance<=reader.format[3];
            let no_partial=native["visibleNeighborhood"].as_array().is_some_and(|rows|rows.iter().all(|row|row["lineBoxIntersectsFormattingRect"]!=true||row["lineBoxFitsFormattingRect"]==true));
            let r=bounds()?;
            Ok(serde_json::json!({"requestedDip":requested,"bounds":[r.left,r.top,r.right,r.bottom],"reader":reader.json(),"nativeReaderRows":native,"rawText":text(answer,32768),"rawAndUtf16SelectionRetained":text(answer,32768)==raw&&reader.selection==initial.selection,"nativeLineCountRetained":reader.lines==40,"lastLine":{"line":last_line,"utf16Index":last_index,"origin":[last.x,last.y],"lineBoxBottom":last.y+line_advance},"end":{"utf16Index":end_index,"position":[end.x,end.y]},"lastLineVisible":last_visible,"intersectingNativeRowsFullyVisible":no_partial,"scrollChangedFromInitial":reader.scroll!=initial.scroll,"scrollDecreasedFromInitial":reader.scroll[1]<initial.scroll[1]}))
        };
        let mut frames=vec![snapshot([560,440])?];
        for(width,height)in [(300,320),(560,440),(300,360),(560,440)]{place(width,height)?;frames.push(snapshot([width,height])?);}
        let raw_retained=frames.iter().all(|frame|frame["rawAndUtf16SelectionRetained"]==true);
        let tail_visible=frames.iter().all(|frame|frame["lastLineVisible"]==true);
        let no_partial=frames.iter().all(|frame|frame["intersectingNativeRowsFullyVisible"]==true);
        Ok(serde_json::json!({"syntheticFixtureOnly":true,"separateFromMeasuredResize39Workload":true,"selectionUtf16":[3,10],"initialRequestedScrollPixels":[requested_scroll.x,requested_scroll.y],"initialActualScrollPixels":initial.scroll,"onlyInitialScrollExplicitlySet":true,"frames":frames,"rawAndUtf16SelectionRetained":raw_retained,"lastLineVisibleAtEverySize":tail_visible,"intersectingNativeRowsFullyVisibleAtEverySize":no_partial,"naturalScrollClampAllowed":true,"audioAiActionsQueued":!window.state.queue.actions.borrow().is_empty(),"physicalCompositorMotionVerified":false}))
    })();
    size.restore(&original_snapshot);SetWindowPos(window.hwnd,None,original.left,original.top,original.width(),original.height(),SWP_NOZORDER|SWP_NOACTIVATE|SWP_NOCOPYBITS)?;
    window.call(&previous_view);window.state.answer_expanded.set(original_expanded);update_answer_reader(&window.state,&previous_view);
    for(i,child)in readers.into_iter().enumerate(){original_readers[i].restore_view(child);}
    result
}}

fn paint_intermediate(window:&OverlayWindow,output:&Path)->Result<()>{unsafe{
    let mut client=RECT::default();GetClientRect(window.hwnd,&mut client)?;let mut dib=Dib::new(client.right,client.bottom)?;
    let region=Region(CreateRectRgn(0,0,0,0));
    if region.0.is_invalid()||GetWindowRgn(window.hwnd,region.0).0==ERROR||SelectClipRgn(dib.dc,region.0).0==ERROR{return Err(Error::new(E_FAIL,"Cannot clip intermediate frame to its actual window region"));}
    paint_client(dib.dc,&window.state,client);
    for(_,child)in window.state.controls.borrow().iter(){if GetWindowLongPtrW(*child,GWL_STYLE)as u32&WS_VISIBLE.0==0{continue;}
        let mut rect=RECT::default();GetWindowRect(*child,&mut rect)?;let mut p=POINT{x:rect.left,y:rect.top};ScreenToClient(window.hwnd,&mut p);
        let saved=SaveDC(dib.dc);if saved==0{return Err(Error::from_win32());}
        let _=SetViewportOrgEx(dib.dc,p.x,p.y,None);IntersectClipRect(dib.dc,0,0,rect.right-rect.left,rect.bottom-rect.top);
        SendMessageW(*child,WM_PRINT,WPARAM(dib.dc.0 as usize),LPARAM((PRF_CLIENT|PRF_ERASEBKGND|PRF_NONCLIENT|PRF_CHILDREN)as isize));
        if !RestoreDC(dib.dc,saved).as_bool(){return Err(Error::from_win32());}
    }let _=GdiFlush();dib.apply_region_alpha(region.0);
    let mut file=OpenOptions::new().write(true).create_new(true).open(output).map_err(|e|Error::new(E_FAIL,e.to_string()))?;file.write_all(&dib.bmp()).map_err(|e|Error::new(E_FAIL,e.to_string()))?;Ok(())
}}

fn composition_snapshot(window:&OverlayWindow,expected_layered:bool)->Result<serde_json::Value>{unsafe{
    let ex=GetWindowLongPtrW(window.hwnd,GWL_EXSTYLE)as u32;
    let layered=ex&WS_EX_LAYERED.0!=0;
    if layered!=expected_layered||ex&(WS_EX_TRANSPARENT.0|WS_EX_NOREDIRECTIONBITMAP.0|WS_EX_NOACTIVATE.0)!=0{return Err(Error::new(E_FAIL,"Unexpected call composition variant or input-transparent style"));}
    let(mut key,mut alpha,mut flags)=(COLORREF(0),0u8,LAYERED_WINDOW_ATTRIBUTES_FLAGS(0));
    let alpha_read=GetLayeredWindowAttributes(window.hwnd,Some(&mut key),Some(&mut alpha),Some(&mut flags)).is_ok();
    if layered&&(!alpha_read||alpha!=255||flags!=LWA_ALPHA){return Err(Error::new(E_FAIL,"Layered call must be fully opaque without colour-key transparency"));}
    let mut affinity=0u32;let affinity_read=GetWindowDisplayAffinity(window.hwnd,&mut affinity).is_ok();
    if (layered&&!affinity_read)||(affinity_read&&affinity!=WDA_EXCLUDEFROMCAPTURE.0)||crate::window_policy::has_failures(){return Err(Error::new(E_FAIL,"Call composition lost its capture exclusion request"));}
    let region=Region(CreateRectRgn(0,0,0,0));let mut client=RECT::default();GetClientRect(window.hwnd,&mut client)?;
    if GetWindowRgn(window.hwnd,region.0).0==ERROR||PtInRegion(region.0,0,0).as_bool()||!PtInRegion(region.0,client.right/2,client.bottom/2).as_bool(){return Err(Error::new(E_FAIL,"Call composition lost its rounded native region"));}
    let mut bounds=RECT::default();GetWindowRect(window.hwnd,&mut bounds)?;
    let mut extended=RECT::default();let extended_read=windows::Win32::Graphics::Dwm::DwmGetWindowAttribute(window.hwnd,windows::Win32::Graphics::Dwm::DWMWA_EXTENDED_FRAME_BOUNDS,(&mut extended as *mut RECT).cast(),std::mem::size_of::<RECT>()as u32).is_ok();
    Ok(serde_json::json!({"layered":layered,"nativeExtendedStyle":ex,"alphaReadbackSucceeded":alpha_read,"constantAlpha":alpha,"alphaFlags":flags.0,"colourKeyEnabled":flags.0&LWA_COLORKEY.0!=0,"captureAffinityReadbackSucceeded":affinity_read,"captureAffinity":if affinity_read{Some(affinity)}else{None},"roundedWindowRegionRetained":true,"windowBounds":[bounds.left,bounds.top,bounds.right,bounds.bottom],"extendedFrameBounds":if extended_read{Some([extended.left,extended.top,extended.right,extended.bottom])}else{None},"physicalCompositorVerified":false,"rectangularOutlineVisuallyResolved":false}))
}}

fn minimum_controls_regression(window:&OverlayWindow,view:&CallView)->Result<serde_json::Value>{unsafe{
    let check=|ok:bool,message:&str|->Result<()>{if ok{Ok(())}else{Err(Error::new(E_FAIL,message.to_string()))}};
    let size=window.state.resize.as_ref().ok_or_else(||Error::new(E_FAIL,"Missing minimum Controls preference"))?;
    let preferred=size.preferred.get();let position=size.position.borrow().clone();
    let answer=window.state.control(CALL_SUGGESTION);let raw=text(answer,32768);
    SendMessageW(answer,EM_SETSEL,WPARAM(2),LPARAM(10));let selection=SendMessageW(answer,EM_GETSEL,WPARAM(0),LPARAM(0));
    for _ in 0..2{SendMessageW(window.hwnd,WM_COMMAND,WPARAM(CALL_CONTROLS as usize),LPARAM(window.state.control(CALL_CONTROLS).0 as isize));}
    check(window.state.call_controls.get()&&size.preferred.get()==preferred&&*size.position.borrow()==position&&text(answer,32768)==raw&&SendMessageW(answer,EM_GETSEL,WPARAM(0),LPARAM(0))==selection,"Controls round trip changed reader preference or selected raw answer")?;
    SendMessageW(window.hwnd,WM_COMMAND,WPARAM(CALL_DETAILS as usize),LPARAM(window.state.control(CALL_DETAILS).0 as isize));
    check(window.state.call_details.get(),"Minimum Controls details did not open")?;
    let mut client=RECT::default();GetClientRect(window.hwnd,&mut client)?;
    check(client.right==scale(520,window.state.dpi.get())&&client.bottom==scale(440,window.state.dpi.get()),"Minimum Controls dimensions are not 520 by 440 DIP")?;
    let body=assist_layout::call_controls_rects(client.right,client.bottom,window.state.dpi.get()).map_err(|_|Error::new(E_FAIL,"Invalid minimum Controls layout"))?;
    let mut native_fields=Vec::new();
    for id in [CALL_TARGET,CALL_LANGUAGE,CALL_CONTEXT,CALL_VOCABULARY]{
        let child=window.state.control(id);let font=HFONT(SendMessageW(child,WM_GETFONT,WPARAM(0),LPARAM(0)).0 as *mut core::ffi::c_void);
        check(font==window.state.paint.borrow().form,"Controls value HWND did not receive the 16 DIP form font")?;
        let dc=CreateCompatibleDC(None);check(!dc.is_invalid(),"Cannot measure native form font")?;
        let previous=SelectObject(dc,HGDIOBJ(font.0));let mut metrics=TEXTMETRICW::default();let measured=GetTextMetricsW(dc,&mut metrics).as_bool();
        let mut logical=LOGFONTW::default();let logical_read=GetObjectW(HGDIOBJ(font.0),std::mem::size_of::<LOGFONTW>()as i32,Some((&mut logical as *mut LOGFONTW).cast()))!=0;
        SelectObject(dc,previous);let _=DeleteDC(dc);
        check(measured&&logical_read&&logical.lfHeight.abs()==scale(16,window.state.dpi.get()),"Actual form font metrics differ from the 16 DIP value role")?;
        let mut field=RECT::default();GetClientRect(child,&mut field)?;
        let combo=matches!(id,CALL_TARGET|CALL_LANGUAGE);
        let selection_row=if combo{Some(SendMessageW(child,CB_GETITEMHEIGHT,WPARAM(usize::MAX),LPARAM(0)).0)}else{None};
        if combo{check(field.bottom-field.top==body.target.height()&&selection_row.is_some_and(|height|height>=metrics.tmHeight as isize),"Actual closed combo face or selection row clips the value font")?;}
        native_fields.push(serde_json::json!({"id":id,"clientHeight":field.bottom-field.top,"selectionRowHeight":selection_row,"logicalFontHeight":logical.lfHeight,"glyphHeight":metrics.tmHeight,"expectedFormFontInstalled":true}));
    }
    let mut controls=Vec::new();
    for id in [CALL_SOURCE_LABEL,CALL_LANGUAGE_LABEL,CALL_TARGET,CALL_LANGUAGE,CALL_SCOPE,CALL_PROVIDER,CALL_DETAILS,STOP]{
        let child=window.state.control(id);let visible=GetWindowLongPtrW(child,GWL_STYLE)as u32&WS_VISIBLE.0!=0;
        let mut r=RECT::default();GetWindowRect(child,&mut r)?;let mut points=[POINT{x:r.left,y:r.top},POINT{x:r.right,y:r.bottom}];MapWindowPoints(HWND::default(),window.hwnd,&mut points);
        let mut field=RECT::default();GetClientRect(child,&mut field)?;
        let bottom=if matches!(id,CALL_TARGET|CALL_LANGUAGE){points[0].y+field.bottom-field.top}else{points[1].y};
        check(visible&&points[0].x>=0&&points[0].y>=0&&points[1].x<=client.right&&bottom<=client.bottom,"Minimum Controls contains a clipped visible control")?;
        controls.push(serde_json::json!({"id":id,"bounds":[points[0].x,points[0].y,points[1].x,bottom],"visible":visible,"enabled":windows::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled(child).as_bool()}));
    }
    let provider=text(window.state.control(CALL_PROVIDER),8192).ok_or_else(||Error::new(E_FAIL,"Details missing"))?;
    check(provider.contains(&view.candidates[1].label)&&!provider.contains(&view.candidates[0].label)&&provider.contains(&view.scope),"Minimum Controls lost the full selected B source or scope")?;
    check(SendMessageW(window.state.control(CALL_TARGET),CB_GETCURSEL,WPARAM(0),LPARAM(0)).0==1,"Minimum Controls silently changed the selected source")?;
    check([CALL_TARGET,CALL_LANGUAGE,CALL_CONTEXT,CALL_IMPORT,CALL_VOCABULARY].into_iter().all(|id|!windows::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled(window.state.control(id)).as_bool()),"Busy source or context controls became editable")?;
    check(windows::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled(window.state.control(STOP)).as_bool()&&[CONFIRM,CONFIRM_AI,DECLINE].into_iter().all(|id|GetWindowLongPtrW(window.state.control(id),GWL_STYLE)as u32&WS_VISIBLE.0==0),"Busy Controls lost its exclusive enabled Stop footer")?;
    check(window.state.queue.actions.borrow().is_empty()&&LAYOUT_PERSISTS.with(Cell::get)==0,"Controls round trip queued an action or persisted its projection")?;
    Ok(serde_json::json!({"width":client.right,"height":client.bottom,"readerPreference":[preferred.width,preferred.height],"selectedSourceIndex":1,"fullSelectedBIdentityAndScopeAvailable":true,"sourceAndContextLocked":true,"exclusiveEnabledStop":true,"readerRoundTripPreservesRawSelectionAndPreference":true,"nativeFieldMetrics":native_fields,"controls":controls,"audioAiActionsQueued":false,"settingsWrites":false,"focusPaintSynthetic":true}))
}}

fn shell_regression(window:&OverlayWindow)->Result<serde_json::Value>{unsafe{
    let check=|ok:bool,message:&str|->Result<()>{if ok{Ok(())}else{Err(Error::new(E_FAIL,message.to_string()))}};
    let bounds=|hwnd:HWND|->Result<ScreenRect>{let mut r=RECT::default();GetWindowRect(hwnd,&mut r)?;Ok(ScreenRect{left:r.left,top:r.top,right:r.right,bottom:r.bottom})};
    let place=|hwnd:HWND,r:ScreenRect|SetWindowPos(hwnd,None,r.left,r.top,r.width(),r.height(),SWP_NOZORDER|SWP_NOACTIVATE);
    let point=|p:POINT|LPARAM((u32::from(p.x as u16)|(u32::from(p.y as u16)<<16))as isize);
    let composition_samples=RefCell::new(Vec::new());
    let style=||->Result<[u32;2]>{
        let s=GetWindowLongPtrW(window.hwnd,GWL_STYLE)as u32;let e=GetWindowLongPtrW(window.hwnd,GWL_EXSTYLE)as u32;
        check(s&(WS_CAPTION.0|WS_THICKFRAME.0)==0&&e&(WS_EX_WINDOWEDGE.0|WS_EX_CLIENTEDGE.0|WS_EX_STATICEDGE.0|WS_EX_DLGMODALFRAME.0)==0,"Frameless shell acquired a native frame style")?;composition_samples.borrow_mut().push(composition_snapshot(window,true)?);Ok([s,e])
    };
    let size=window.state.resize.as_ref().ok_or_else(||Error::new(E_FAIL,"Fixture resize state missing"))?;
    let peer=OverlayWindow::create(Kind::Dashboard,size.work.get(),window.state.queue.clone(),None)?;
    size.dashboard.set(peer.hwnd);
    resize_call(window.hwnd,&window.state,size.preferred.get(),None)?;
    let original=bounds(window.hwnd)?;let peer_original=bounds(peer.hwnd)?;
    let snapshot=size.snapshot(original,Some((peer.hwnd,peer_original)));
    let answer=window.state.control(CALL_SUGGESTION);let raw=text(answer,32768);
    SendMessageW(answer,EM_SETSEL,WPARAM(1),LPARAM(8));let selection=SendMessageW(answer,EM_GETSEL,WPARAM(0),LPARAM(0));
    let restored=||->Result<()>{
        check(bounds(window.hwnd)?==original&&bounds(peer.hwnd)?==peer_original,"Cancelled shell gesture did not restore both windows")?;
        check(size.preferred.get()==snapshot.preferred&&*size.position.borrow()==snapshot.position&&*size.device.borrow()==snapshot.device&&size.work.get()==snapshot.work&&size.changed.get()==snapshot.changed&&size.position_changed.get()==snapshot.position_changed,"Cancelled shell gesture changed saved layout metadata")?;
        check(window.state.pointer.get().is_none()&&!size.sizing.get(),"Cancelled shell gesture remains active")?;
        check(text(answer,32768)==raw&&SendMessageW(answer,EM_GETSEL,WPARAM(0),LPARAM(0))==selection,"Shell gesture changed answer text or selection")?;
        check(LAYOUT_PERSISTS.with(Cell::get)==0,"Layout persisted during an unfinished or cancelled gesture")?;style()?;Ok(())
    };
    let mut samples=vec![style()?];let mut reachable=Vec::new();
    let begin=|hit:u32,p:POINT|->Result<()>{
        let r=bounds(window.hwnd)?;let region=Region(CreateRectRgn(0,0,0,0));GetWindowRgn(window.hwnd,region.0);
        check(PtInRegion(region.0,p.x-r.left,p.y-r.top).as_bool(),"Synthetic resize point is outside the actual rounded region")?;
        check(SendMessageW(window.hwnd,WM_NCHITTEST,WPARAM(0),point(p)).0==hit as isize,"Synthetic start does not match the production hit test")?;
        SendMessageW(window.hwnd,WM_NCLBUTTONDOWN,WPARAM(hit as usize),point(p));
        check(window.state.pointer.get().is_some()&&size.sizing.get(),"Production shell pointer route did not start")
    };
    let move_to=|p:POINT|->Result<()>{let mut client=p;check(ScreenToClient(window.hwnd,&mut client).as_bool(),"Cannot map fixture pointer")?;SendMessageW(window.hwnd,WM_MOUSEMOVE,WPARAM(1),point(client));Ok(())};
    let left=POINT{x:original.left+1,y:original.top+original.height()/2};begin(HTLEFT,left)?;reachable.push("left");
    move_to(POINT{x:original.right+10000,y:left.y})?;samples.push(style()?);
    let clamped_width=bounds(window.hwnd)?;
    check(clamped_width.width()==scale(300,window.state.dpi.get())&&clamped_width.right==original.right&&clamped_width.top==original.top,"Left resize did not clamp at the minimum with its right edge anchored")?;
    let escape=MSG{hwnd:answer,message:WM_KEYDOWN,wParam:WPARAM(0x1b),..Default::default()};
    check(translate_message(&escape),"Escape from the answer child bypassed shell cancellation")?;restored()?;samples.push(style()?);
    let bottom=POINT{x:original.left+original.width()/2,y:original.bottom-1};begin(HTBOTTOM,bottom)?;reachable.push("bottom");
    move_to(POINT{x:bottom.x,y:original.top-10000})?;samples.push(style()?);
    let clamped_height=bounds(window.hwnd)?;
    check(clamped_height.height()==scale(320,window.state.dpi.get())&&clamped_height.top==original.top&&clamped_height.right==original.right,"Bottom resize did not clamp at the minimum with its top edge anchored")?;
    SendMessageW(window.hwnd,WM_CANCELMODE,WPARAM(0),LPARAM(0));restored()?;
    begin(HTLEFT,left)?;move_to(POINT{x:left.x+48,y:left.y})?;
    SendMessageW(window.hwnd,WM_COMMAND,WPARAM(CALL_CONTROLS as usize),LPARAM(window.state.control(CALL_CONTROLS).0 as isize));
    SendMessageW(window.hwnd,WM_CANCELMODE,WPARAM(0),LPARAM(0));
    let controls_bounds=bounds(window.hwnd)?;
    check(window.state.pointer.get().is_none()&&window.state.call_controls.get()
        &&assist_layout::call_controls_rects(controls_bounds.width(),controls_bounds.height(),window.state.dpi.get()).is_ok(),"Controls opened during resize retained an old reader gesture and became clipped after cancellation")?;
    check(GetWindowLongPtrW(window.state.control(STOP),GWL_STYLE)as u32&WS_VISIBLE.0!=0,"Stop disappeared from the active Controls projection")?;
    SendMessageW(window.hwnd,WM_COMMAND,WPARAM(CALL_CONTROLS as usize),LPARAM(window.state.control(CALL_CONTROLS).0 as isize));restored()?;
    // Purely synthetic adjacent work areas, without enumerating real displays.
    let adjacent=ScreenRect{left:snapshot.work.right,top:snapshot.work.top,right:snapshot.work.right+10000,bottom:snapshot.work.bottom};
    let previous_monitors=size.monitors.replace(vec![Monitor{device:"synthetic-origin".into(),primary:false,work:snapshot.work},Monitor{device:"synthetic-adjacent".into(),primary:true,work:adjacent}]);
    let caption=POINT{x:original.left+30,y:original.top+25};begin(HTCAPTION,caption)?;
    move_to(POINT{x:adjacent.left+100,y:adjacent.top+100})?;samples.push(style()?);
    check(size.work.get()==adjacent&&*size.device.borrow()=="synthetic-adjacent","Custom drag did not follow its handle onto the adjacent synthetic display")?;
    SendMessageW(window.hwnd,WM_CAPTURECHANGED,WPARAM(0),LPARAM(0));restored()?;size.monitors.replace(previous_monitors);
    // A real release reaches the existing commit path exactly once; fixture
    // persistence counts calls but deliberately performs no settings I/O.
    begin(HTBOTTOM,bottom)?;move_to(POINT{x:bottom.x,y:bottom.y+48})?;
    check(LAYOUT_PERSISTS.with(Cell::get)==0,"Pointer move persisted before release")?;
    SendMessageW(window.hwnd,WM_LBUTTONUP,WPARAM(0),LPARAM(0));SendMessageW(window.hwnd,WM_LBUTTONUP,WPARAM(0),LPARAM(0));
    check(LAYOUT_PERSISTS.with(Cell::get)==1&&window.state.pointer.get().is_none(),"Pointer release did not commit exactly once")?;samples.push(style()?);
    size.restore(&snapshot);place(peer.hwnd,peer_original)?;place(window.hwnd,original)?;size.dashboard.set(HWND::default());
    check(window.state.queue.actions.borrow().is_empty(),"Shell interaction queued an audio or AI action")?;
    // Exercise persistent palette style selection without changing Windows prefs.
    let high_contrast=window.state.paint.borrow().high_contrast;window.state.paint.borrow_mut().high_contrast=true;
    apply_shell_style(window.hwnd,&window.state)?;
    check(GetWindowLongPtrW(window.hwnd,GWL_STYLE)as u32&WS_THICKFRAME.0!=0,"Accessible native frame fallback was removed")?;
    composition_samples.borrow_mut().push(composition_snapshot(window,false)?);
    window.state.paint.borrow_mut().high_contrast=high_contrast;apply_shell_style(window.hwnd,&window.state)?;samples.push(style()?);
    Ok(serde_json::json!({"negativeScreenOrigin":original.left<0&&original.top<0,"reachableResizeStarts":reachable,"minimumWidth":clamped_width.width(),"minimumHeight":clamped_height.height(),"rightAndTopAnchorsRetained":true,"escapeFromAnswerChildRestores":true,"cancelModeRestores":true,"controlsTransitionRevokesOldGesture":true,"activeControlsStopVisible":true,"captureLossRestores":true,"peerAndMetadataRestored":true,"rawTextAndSelectionPreserved":true,"syntheticCrossDisplayDrag":true,"styleSamplesBeforeDuringAfter":samples,"compositionSamples":composition_samples.into_inner(),"releaseCommitCalls":1,"fixtureSettingsWrites":0,"realMouseCapture":false,"globalCursorRead":false,"highContrastStyleSimulatedAndRestored":true,"compositorVerified":false}))
}}

/// Inspect only our memory DIB and hidden HWND. This does not capture DWM's
/// compositor border/shadow or prove a real mouse gesture on another monitor.
fn frame_regression(window:&OverlayWindow,dib:&Dib,region:HRGN)->Result<serde_json::Value>{unsafe{
    let paint=window.state.paint.borrow();
    if !custom_call_frame(window.state.kind,theme::graphite(),paint.high_contrast){
        return Ok(serde_json::json!({"customGraphiteFrame":false,"highContrastPreserved":paint.high_contrast,"compositorVerified":false}));
    }
    let expected=[(paint.bg.0&255)as u8,((paint.bg.0>>8)&255)as u8,((paint.bg.0>>16)&255)as u8];
    let flat_reader=if !window.state.call_controls.get(){
        for(x,y)in [(18,100),(18,160)]{
            let pixel=dib.pixel_rgb(scale(x,window.state.dpi.get()),scale(y,window.state.dpi.get()));
            if pixel!=Some(expected){return Err(Error::new(E_FAIL,"A raised answer wrapper remains on the flat reader"));}
        }true
    }else{false};
    let mut samples=0usize;let mut max_channel=0u8;
    let mut sample=|x:i32,y:i32|->Result<()>{
        if !PtInRegion(region,x,y).as_bool(){return Ok(());}
        let rgb=dib.pixel_rgb(x,y).ok_or_else(||Error::new(E_FAIL,"Invalid frame sample"))?;
        samples+=1;max_channel=max_channel.max(*rgb.iter().max().unwrap_or(&0));
        if rgb!=expected{return Err(Error::new(E_FAIL,format!("Client perimeter is not the graphite body at ({x},{y}): {rgb:?}")));}
        Ok(())
    };
    // Two physical pixels, including rounded edges. Ignore the backdrop outside
    // the window region; its light colour is not an application-drawn border.
    for y in 0..dib.height{
        let left=(0..dib.width).find(|x|PtInRegion(region,*x,y).as_bool());
        let right=(0..dib.width).rev().find(|x|PtInRegion(region,*x,y).as_bool());
        if let(Some(left),Some(right))=(left,right){for x in [left,left+1,right-1,right]{sample(x,y)?;}}
    }
    for x in 0..dib.width{for y in [0,1,dib.height-2,dib.height-1]{sample(x,y)?;}}
    if samples==0{return Err(Error::new(E_FAIL,"No client perimeter samples"));}
    let style=GetWindowLongPtrW(window.hwnd,GWL_STYLE)as u32;
    let thick_frame=style&WS_THICKFRAME.0!=0;
    let no_standard_border=style&(WS_BORDER.0|WS_DLGFRAME.0|WS_THICKFRAME.0)==0;
    let ex=GetWindowLongPtrW(window.hwnd,GWL_EXSTYLE)as u32;
    let no_ex_edge=ex&(WS_EX_WINDOWEDGE.0|WS_EX_CLIENTEDGE.0|WS_EX_STATICEDGE.0|WS_EX_DLGMODALFRAME.0)==0;
    let mut bounds=RECT::default();GetWindowRect(window.hwnd,&mut bounds)?;
    let mut origin=POINT::default();if !ClientToScreen(window.hwnd,&mut origin).as_bool(){return Err(Error::from_win32());}
    let full_client=origin.x==bounds.left&&origin.y==bounds.top&&dib.width==bounds.right-bounds.left&&dib.height==bounds.bottom-bounds.top;
    let ncpaint=SendMessageW(window.hwnd,WM_NCPAINT,WPARAM(1),LPARAM(0)).0;
    let inactive=SendMessageW(window.hwnd,WM_NCACTIVATE,WPARAM(0),LPARAM(0)).0;
    let active=SendMessageW(window.hwnd,WM_NCACTIVATE,WPARAM(1),LPARAM(0)).0;
    let point=|x:i32,y:i32|LPARAM((u32::from(x as u16)|(u32::from(y as u16)<<16))as isize);
    let drag=SendMessageW(window.hwnd,WM_NCHITTEST,WPARAM(0),point(bounds.left+scale(30,window.state.dpi.get()),bounds.top+scale(25,window.state.dpi.get()))).0;
    let left=SendMessageW(window.hwnd,WM_NCHITTEST,WPARAM(0),point(bounds.left+1,bounds.top+dib.height/2)).0;
    let bottom=SendMessageW(window.hwnd,WM_NCHITTEST,WPARAM(0),point(bounds.left+dib.width/2,bounds.bottom-1)).0;
    let resize=window.state.call_controls.get()||(left==HTLEFT as isize&&bottom==HTBOTTOM as isize);
    if thick_frame||!no_standard_border||!no_ex_edge||!full_client||ncpaint!=0||inactive==0||drag!=HTCAPTION as isize||!resize||IsWindowVisible(window.hwnd).as_bool(){
        return Err(Error::new(E_FAIL,"Hidden custom-frame style, NC, drag or resize regression"));
    }
    Ok(serde_json::json!({"customGraphiteFrame":true,"clientEdgeSamples":samples,"allSampledEdgePixelsEqualBody":true,"brightestEdgeChannel":max_channel,"flatReaderWrapperAbsent":flat_reader,"nativeStyle":style,"nativeExtendedStyle":ex,"nativeSizingStyleRetained":thick_frame,"standardBorderStylesAbsent":no_standard_border,"extendedEdgeStylesAbsent":no_ex_edge,"clientFillsWindowBounds":full_client,"ncPaintHandled":ncpaint==0,"ncActivationNoRepaintPolicyExercised":true,"deactivationAccepted":inactive!=0,"activationMessageResult":active,"captionHitTestRetained":true,"readerResizeHitTestsRetained":resize,"controlsResizeDeliberatelyDisabled":window.state.call_controls.get(),"topLevelShown":false,"compositorVerified":false,"realPointerGestureVerified":false}))
}}

fn normalized_lines(value:&str)->String {value.replace("\r\n","\n").replace('\r',"\n")}

fn transcript_viewport(window:&OverlayWindow)->Result<serde_json::Value>{unsafe{
    if window.state.call_controls.get(){return Ok(serde_json::Value::Null);}
    let reader=window.state.control(CALL_TRANSCRIPT);let mut rect=RECT::default();
    SendMessageW(reader,EM_GETRECT,WPARAM(0),LPARAM((&mut rect as *mut RECT)as isize));
    let count=SendMessageW(reader,EM_GETLINECOUNT,WPARAM(0),LPARAM(0)).0.max(1);
    let native_dpi=GetDpiForWindow(reader).max(1);let advance=scale(25,native_dpi).max(1);
    let mut format=re::CHARFORMAT2W{Base:re::CHARFORMATW{cbSize:std::mem::size_of::<re::CHARFORMAT2W>()as u32,..Default::default()},..Default::default()};
    SendMessageW(reader,re::EM_GETCHARFORMAT,WPARAM(0),LPARAM((&mut format as *mut re::CHARFORMAT2W)as isize));
    let glyph_height=((i64::from(format.Base.yHeight)*i64::from(native_dpi)+1439)/1440)as i32;
    let mut rows=Vec::new();
    for line in count.saturating_sub(2).max(0)..count{
        let index=SendMessageW(reader,EM_LINEINDEX,WPARAM(line as usize),LPARAM(0)).0;
        let mut point=POINT{x:i32::MIN,y:i32::MIN};SendMessageW(reader,EM_POSFROMCHAR,WPARAM((&mut point as *mut POINT)as usize),LPARAM(index));
        if point.y<rect.top||point.y+glyph_height>rect.bottom{return Err(Error::new(E_FAIL,format!("Latest transcript row {line} clipped at y{}, glyph{}, viewport{}..{}",point.y,glyph_height,rect.top,rect.bottom)));}
        rows.push(serde_json::json!({"line":line,"y":point.y,"glyphHeight":glyph_height}));
    }
    if rect.bottom-rect.top<advance*2||(rect.bottom-rect.top)%advance!=0{return Err(Error::new(E_FAIL,"Transcript viewport must fit complete native rows"));}
    Ok(serde_json::json!({"nativeDpi":native_dpi,"formatTop":rect.top,"formatBottom":rect.bottom,"nativeLineAdvance":advance,"lastRows":rows,"lastTwoRowsFullyReadable":true,"wholeLineViewport":true}))
}}

/// Report actual owned child bounds and native text extents, rather than only
/// authored layout numbers. No clipboard or other application's window is read.
fn reader_geometry(window:&OverlayWindow,dc:HDC)->Result<serde_json::Value>{unsafe{
    let state=&window.state;if state.call_controls.get(){return Ok(serde_json::Value::Null);}
    let paint=state.paint.borrow();let mut client=RECT::default();GetClientRect(window.hwnd,&mut client)?;
    let mut children=Vec::new();
    let measure=|font:HFONT,value:&str|->i32{
        let previous=SelectObject(dc,HGDIOBJ(font.0));let mut label:Vec<u16>=value.encode_utf16().collect();let mut bounds=RECT::default();
        DrawTextW(dc,&mut label,&mut bounds,DT_CALCRECT|DT_SINGLELINE);SelectObject(dc,previous);bounds.right-bounds.left
    };
    for(id,role)in [(CALL_STATUS,"status"),(CALL_TRANSCRIPT_LABEL,"transcriptLabel"),(CALL_SUGGESTION_LABEL,"answerLabel"),(CALL_TRANSCRIPT,"transcript"),(CALL_SUGGESTION,"answer"),(CALL_ANSWER_TOGGLE,"questionToggle"),(CALL_REVIEW,"primary"),(STOP,"stop"),(CALL_CONTROLS,"controls"),(CALL_RESIZE,"resize"),(CLOSE,"close")]{
        let child=state.control(id);let visible=GetWindowLongPtrW(child,GWL_STYLE)as u32&WS_VISIBLE.0!=0;
        let mut bounds=RECT::default();GetWindowRect(child,&mut bounds)?;
        let mut points=[POINT{x:bounds.left,y:bounds.top},POINT{x:bounds.right,y:bounds.bottom}];MapWindowPoints(HWND::default(),window.hwnd,&mut points);
        let caption=if matches!(id,CALL_TRANSCRIPT|CALL_SUGGESTION){None}else{text(child,512)};
        let text_width=caption.as_ref().map(|value|measure(control_font(&paint,id,Kind::Call),value));
        let inset=if id==STOP{scale(47,state.dpi.get())}else if matches!(id,CALL_REVIEW|CALL_ANSWER_TOGGLE){scale(24,state.dpi.get())}else{0};
        let available=points[1].x-points[0].x-inset;
        if visible&&matches!(id,CALL_REVIEW|CALL_ANSWER_TOGGLE|STOP|CALL_TRANSCRIPT_LABEL|CALL_SUGGESTION_LABEL|CALL_STATUS)&&text_width.is_some_and(|width|width>available){
            return Err(Error::new(E_FAIL,format!("Native {role} caption is clipped: {}px, available {available}px",text_width.unwrap_or(0))));
        }
        children.push(serde_json::json!({"role":role,"id":id,"left":points[0].x,"top":points[0].y,"right":points[1].x,"bottom":points[1].y,"width":points[1].x-points[0].x,"height":points[1].y-points[0].y,"visible":visible,"enabled":windows::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled(child).as_bool(),"caption":caption,"captionWidthPixels":text_width,"captionAvailablePixels":available}));
    }
    let layout=assist_layout::call_reader_rects(client.right,client.bottom,state.dpi.get()).map_err(|_|Error::new(E_FAIL,"Reader geometry unavailable"))?;
    let available=layout.buttons[1].width()-scale(24,state.dpi.get());let mut primary_captions=Vec::new();
    for caption in ["Configura ascolto","Rispondi","Attendi…","Non pronto","AI spenta"]{
        let width=measure(paint.font,caption);
        if width>available{return Err(Error::new(E_FAIL,format!("Primary caption {caption} needs {width}px, available {available}px")));}
        primary_captions.push(serde_json::json!({"caption":caption,"widthPixels":width,"availablePixels":available}));
    }
    let mut answer_captions=Vec::new();
    for caption in ["Domanda e risposta","Risposta suggerita","Elaborazione…"]{
        let width=measure(paint.label,caption);let available=layout.labels[1].width();
        if width>available{return Err(Error::new(E_FAIL,format!("Answer heading {caption} needs {width}px, available {available}px")));}
        answer_captions.push(serde_json::json!({"caption":caption,"widthPixels":width,"availablePixels":available}));
    }
    let hint=state.review_hotkey.get()==ReviewHotkey::Registered&&layout.buttons[1].left-layout.buttons[2].right>=scale(112,state.dpi.get())
        &&matches!(&*state.content.borrow(),Content::Call(view)if review_action(view,true).is_some());
    Ok(serde_json::json!({"children":children,"primaryCaptionsMeasured":primary_captions,"answerCaptionsMeasured":answer_captions,"quietShortcutVisible":hint,"answerAndTranscriptAligned":layout.editors[0].left==layout.editors[1].left&&layout.editors[0].right==layout.editors[1].right,"separator":[layout.separator.left,layout.separator.top,layout.separator.right,layout.separator.bottom],"questionToggleStyle":"ghost","stopStyle":"ghost","primaryCornerRadiusDip":12,"languageBadgeFill":false,"highContrastCustomFrameSuppressed":!custom_call_frame(Kind::Call,true,true),"syntheticPalettePolicyOnly":true}))
}}

/// Synthetic text only: exercise the native toggle and retain the full response.
fn response_regression(window:&OverlayWindow,view:&CallView,expanded:bool)->Result<serde_json::Value>{unsafe{
    let state=&window.state;
    let expected=answer::suggested_answer(&view.suggestion).ok_or_else(||Error::new(E_FAIL,"Expected split synthetic response"))?;
    let read=||text(state.control(CALL_SUGGESTION),32768).ok_or_else(||Error::new(E_FAIL,"Cannot read synthetic response"));
    if state.answer_expanded.get()||normalized_lines(&read()?)!=normalized_lines(expected){return Err(Error::new(E_FAIL,"Answer was not presented first"));}
    SendMessageW(window.hwnd,WM_COMMAND,WPARAM(CALL_ANSWER_TOGGLE as usize),LPARAM(state.control(CALL_ANSWER_TOGGLE).0 as isize));
    if !state.answer_expanded.get()||normalized_lines(&read()?)!=normalized_lines(&view.suggestion){return Err(Error::new(E_FAIL,"Full original response is not available for native copy"));}
    let reader=state.control(CALL_SUGGESTION);SendMessageW(reader,EM_SETSEL,WPARAM(0),LPARAM(-1));
    let(mut start,mut end)=(0u32,0u32);SendMessageW(reader,EM_GETSEL,WPARAM((&mut start as *mut u32)as usize),LPARAM((&mut end as *mut u32)as isize));
    if start!=0||end==0{return Err(Error::new(E_FAIL,"Full raw response could not be selected"));}
    let selected_end=end;
    let mut refresh=view.clone();refresh.provider.push_str(" · synthetic snapshot");window.call(&refresh);
    let expanded_caption=if view.task_busy||view.review_pending{"Elaborazione…"}else{"Domanda e risposta"};
    if text(state.control(CALL_SUGGESTION_LABEL),128).as_deref()!=Some(expanded_caption)||normalized_lines(&read()?)!=normalized_lines(&view.suggestion){
        return Err(Error::new(E_FAIL,"Expanded heading or full response changed after a snapshot"));
    }
    SendMessageW(reader,EM_GETSEL,WPARAM((&mut start as *mut u32)as usize),LPARAM((&mut end as *mut u32)as isize));
    if start!=0||end!=selected_end{return Err(Error::new(E_FAIL,"Unrelated snapshot lost full raw response selection"));}
    let busy=CallView{task_busy:true,..refresh.clone()};window.call(&busy);
    if text(state.control(CALL_SUGGESTION_LABEL),128).as_deref()!=Some("Elaborazione…"){return Err(Error::new(E_FAIL,"Busy snapshot lost its heading"));}
    window.call(view);
    if text(state.control(CALL_SUGGESTION_LABEL),128).as_deref()!=Some(expanded_caption){return Err(Error::new(E_FAIL,"Expanded heading was not restored"));}
    SendMessageW(window.hwnd,WM_COMMAND,WPARAM(CALL_ANSWER_TOGGLE as usize),LPARAM(state.control(CALL_ANSWER_TOGGLE).0 as isize));
    if normalized_lines(&read()?)!=normalized_lines(expected){return Err(Error::new(E_FAIL,"Question toggle corrupted the suggested answer after full selection"));}
    SendMessageW(reader,EM_GETSEL,WPARAM((&mut start as *mut u32)as usize),LPARAM((&mut end as *mut u32)as isize));
    if start!=end{return Err(Error::new(E_FAIL,"Question toggle retained a stale full-response selection"));}
    window.call(&refresh);
    let collapsed_caption=if view.task_busy||view.review_pending{"Elaborazione…"}else{"Risposta suggerita"};
    if text(state.control(CALL_SUGGESTION_LABEL),128).as_deref()!=Some(collapsed_caption){return Err(Error::new(E_FAIL,"Collapsed heading changed after a snapshot"));}
    window.call(view);
    if expanded{SendMessageW(window.hwnd,WM_COMMAND,WPARAM(CALL_ANSWER_TOGGLE as usize),LPARAM(state.control(CALL_ANSWER_TOGGLE).0 as isize));}
    if !state.queue.actions.borrow().is_empty(){return Err(Error::new(E_FAIL,"Presentation toggle must not enqueue AI or audio actions"));}
    Ok(serde_json::json!({"answerFirstByDefault":true,"fullRawResponseRetained":true,"nativeToggleExercised":true,"fullRawResponseSelectedThenToggleSafe":true,"expandedCaptionRetainedAcrossSnapshot":true,"collapsedCaptionRetainedAcrossSnapshot":true,"busyHeadingPriorityRetained":true,"snapshotRetainsRawSelection":true,"questionExpanded":expanded,"actionsQueued":0,"clipboardReadOrWritten":false}))
}}

/// Exercise UTF-8 validation through the real native submit path, without workers.
fn vocabulary_regression(window:&OverlayWindow,idle:&CallView)->Result<serde_json::Value>{unsafe{
    let state=&window.state;
    let field=state.control(CALL_VOCABULARY);
    set_text(field,&"é".repeat(257));
    SendMessageW(window.hwnd,WM_COMMAND,WPARAM(CONFIRM as usize),LPARAM(state.control(CONFIRM).0 as isize));
    if state.queue.actions.borrow().iter().any(|a|matches!(a,OverlayAction::ConfirmCall{..})){return Err(Error::new(E_FAIL,"Oversize UTF-8 vocabulary was submitted"));}
    state.queue.actions.borrow_mut().clear();
    let exact="é".repeat(256);set_text(field,&exact);
    SendMessageW(window.hwnd,WM_COMMAND,WPARAM(CONFIRM as usize),LPARAM(state.control(CONFIRM).0 as isize));
    if !matches!(state.queue.actions.borrow().front(),Some(OverlayAction::ConfirmCall{vocabulary,..})if vocabulary==&exact){return Err(Error::new(E_FAIL,"Exact 512-byte vocabulary was not preserved"));}
    state.queue.actions.borrow_mut().clear();
    for (busy,pending) in [(true,false),(false,true)]{
        window.call(&CallView{task_busy:busy,review_pending:pending,..idle.clone()});
        if windows::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled(field).as_bool(){return Err(Error::new(E_FAIL,"Vocabulary edit remained enabled during an active task"));}
    }
    window.call(idle);set_text(field,&idle.vocabulary_text);vocabulary_caption(state,&idle.vocabulary_text);
    Ok(serde_json::json!({"maxUtf8Bytes":512,"oversizeRejectedWithoutCapture":true,"exactBoundaryPreserved":true,"busyAndReviewDisableEdit":true,"persisted":false,"audioOrAiStarted":false}))
}}

/// Exercise the real primary WM_COMMAND path and snapshot-driven footer changes.
/// The owned hidden window never starts runtime workers or opens any device.
fn setup_regression(window:&OverlayWindow,idle:&CallView)->Result<serde_json::Value>{unsafe{
    let state=&window.state;
    if state.call_controls.get()||!setup_available(idle)||review_action(idle,true).is_some()
        ||text(state.control(CALL_REVIEW),128).as_deref()!=Some("Configura ascolto")
        ||!windows::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled(state.control(CALL_REVIEW)).as_bool(){
        return Err(Error::new(E_FAIL,"Idle primary is not an enabled setup action"));
    }
    SendMessageW(window.hwnd,WM_COMMAND,WPARAM(CALL_REVIEW as usize),LPARAM(state.control(CALL_REVIEW).0 as isize));
    if !state.call_controls.get()||!state.queue.actions.borrow().is_empty(){return Err(Error::new(E_FAIL,"Setup must open controls without queued actions"));}
    let visible_style=|id|GetWindowLongPtrW(state.control(id),GWL_STYLE)as u32&WS_VISIBLE.0!=0;
    let footer=|active|visible_style(STOP)==active&&[CONFIRM,CONFIRM_AI,DECLINE].into_iter().all(|id|visible_style(id)!=active);
    if !footer(false){return Err(Error::new(E_FAIL,"Idle setup footer is not consent-only"));}
    for (busy,pending) in [(true,false),(false,true)]{
        let next=CallView{task_busy:busy,review_pending:pending,..idle.clone()};window.call(&next);
        if !state.call_controls.get()||!footer(true){return Err(Error::new(E_FAIL,"Busy/review snapshot did not preserve Stop in controls"));}
    }
    let listening=CallView{listening:true,ai_enabled:true,can_review:true,..idle.clone()};window.call(&listening);
    if state.call_controls.get(){return Err(Error::new(E_FAIL,"Actual listening startup must close setup"));}
    SendMessageW(window.hwnd,WM_COMMAND,WPARAM(CALL_CONTROLS as usize),LPARAM(state.control(CALL_CONTROLS).0 as isize));
    if !state.call_controls.get()||!footer(true){return Err(Error::new(E_FAIL,"Listening controls must preserve Stop"));}
    window.call(idle);
    if !state.call_controls.get()||!footer(false)||!state.queue.actions.borrow().is_empty(){return Err(Error::new(E_FAIL,"Idle restoration must not enqueue capture or AI actions"));}
    Ok(serde_json::json!({"idlePrimaryEnabled":true,"actualPrimaryCommandOpenedControls":true,"allActionQueueEntries":0,"confirmCallQueued":false,"reviewQueued":false,"audioOrAiStartQueued":false,"busyAndReviewFooterShowStop":true,"listeningControlsShowStop":true,"actualListeningStartupClosesSetup":true,"idleRestorationShowsConsent":true,"topLevelShown":false}))
}}

unsafe fn font_metadata(dc:HDC,paint:&PaintResources)->serde_json::Value{
    let mut fonts=serde_json::Map::new();
    for(name,font)in [("heading",paint.heading),("question",paint.question),("answer",paint.body),("form",paint.form),("ui",paint.font),("label",paint.label),("status",paint.status),("key",paint.key)]{
        let previous=SelectObject(dc,HGDIOBJ(font.0));let mut face=[0u16;128];let count=GetTextFaceW(dc,Some(&mut face)).max(0)as usize;
        let mut metrics=TEXTMETRICW::default();let _=GetTextMetricsW(dc,&mut metrics);
        let mut logical=LOGFONTW::default();GetObjectW(HGDIOBJ(font.0),std::mem::size_of::<LOGFONTW>()as i32,Some((&mut logical as *mut LOGFONTW).cast()));
        fonts.insert(name.into(),serde_json::json!({"face":String::from_utf16_lossy(&face[..count]).trim_end_matches('\0'),"logicalHeight":logical.lfHeight,"weight":logical.lfWeight,"height":metrics.tmHeight,"ascent":metrics.tmAscent,"descent":metrics.tmDescent,"internalLeading":metrics.tmInternalLeading,"externalLeading":metrics.tmExternalLeading}));SelectObject(dc,previous);
    }serde_json::Value::Object(fonts)
}

#[cfg(test)]mod tests{
    use super::*;
    #[test]fn bitmap_declares_real_rgba_and_top_down_rows(){
        let header=bmp_header(300,320);assert_eq!(header.len(),138);
        let word=|offset|u32::from_le_bytes(header[offset..offset+4].try_into().unwrap());
        assert_eq!(&header[..2],b"BM");assert_eq!(word(2),138+300*320*4);assert_eq!(word(10),138);assert_eq!(word(14),124);
        assert_eq!(word(18),300);assert_eq!(word(22)as i32,-320);assert_eq!(word(30),3);
        assert_eq!([word(54),word(58),word(62),word(66)],[0x00ff0000,0x0000ff00,0x000000ff,0xff000000]);assert_eq!(word(70),0x73524742);
    }
    fn args(values:&[&str])->Vec<OsString>{values.iter().map(OsString::from).collect()}
    #[test]fn render_request_is_explicit_bounded_and_never_opens_the_normal_app(){
        assert!(request(&args(&["--privacy-check"])).unwrap().is_none());
        let r=request(&args(&["--call-render-check","--output-file","C:/fixture.bmp"])).unwrap().unwrap();assert_eq!(r.dpi,96);assert_eq!(r.state,"reference");
        for bad in [vec!["--call-render-check"],vec!["--call-render-check","--output-file","relative.bmp"],vec!["--call-render-check","--output-file","C:/a.bmp","--dpi","0"],vec!["--call-render-check","--output-file","C:/a.bmp","--state","live"],vec!["--call-render-check","--output-file","C:/a.bmp","--output-file","C:/b.bmp"]]{assert!(request(&args(&bad)).is_err());}
        for path in ["//server/share/new.bmp",r"\\server\share\new.bmp",r"\\?\C:\new.bmp",r"\\.\C:\new.bmp","C:/dir/existing.txt:new.bmp","C:/dir:stream/new.bmp"]{assert!(request(&args(&["--call-render-check","--output-file",path])).is_err(),"reject {path} without any IO");}
    }
    #[test]fn fixture_uses_public_static_data_without_any_runtime_or_audio(){
        let reference=fixture("reference").unwrap();assert!(reference.listening&&reference.can_review&&reference.ai_enabled);assert!(reference.transcript.contains("unique_ptr"));
        let busy=fixture("busy").unwrap();assert!(busy.task_busy&&!busy.can_review);
        let small=fixture("small-busy").unwrap();assert!(small.task_busy&&small.review_pending&&!small.can_review&&small.status.len()>100);
        assert!(answer::suggested_answer(&small.suggestion).is_some());
        let idle=fixture("idle").unwrap();assert!(!idle.listening&&idle.transcript.is_empty());
        let setup=fixture("setup").unwrap();assert!(!setup.listening&&!setup.task_busy&&!setup.review_pending&&setup.transcript.is_empty());
        assert!(!fixture("filled-context").unwrap().context_text.is_empty());
        let error=fixture("error").unwrap();assert!(!error.listening&&!error.can_review&&!error.transcript.is_empty());
        let transcription=fixture("transcribe-only").unwrap();assert!(transcription.listening&&!transcription.ai_enabled&&!transcription.can_review&&transcription.suggestion.is_empty());
        let active=fixture("controls-active").unwrap();assert!(active.listening&&!active.task_busy);
        let busy_controls=fixture("controls-busy").unwrap();assert!(!busy_controls.listening&&busy_controls.task_busy&&!busy_controls.can_review);
        assert!(answer::suggested_answer(&fixture("response").unwrap().suggestion).is_some());
        assert_eq!(fixture("response").unwrap(),fixture("response-expanded").unwrap());
        let vocabulary=fixture("vocabulary").unwrap();assert!(valid_vocabulary(&vocabulary.vocabulary_text)&&!vocabulary.vocabulary_text.is_empty()&&!vocabulary.listening);
    }
}
