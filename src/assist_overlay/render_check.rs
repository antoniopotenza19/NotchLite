// Original NotchLite module. SPDX-License-Identifier: Apache-2.0
//! Render a synthetic, never-shown native fixture into memory. No screen read.
use super::*;
use std::ffi::OsString;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Component,Path,PathBuf,Prefix};
use windows::Win32::UI::HiDpi::{SetThreadDpiAwarenessContext,DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,DPI_AWARENESS_CONTEXT};

thread_local!{static ACTIVE:Cell<bool>=const{Cell::new(false)};}
pub(super) fn active()->bool{ACTIVE.with(Cell::get)}
struct FixtureScope{dpi:DPI_AWARENESS_CONTEXT}
impl FixtureScope{
    fn new()->Self{
        ACTIVE.with(|flag|flag.set(true));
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
            "--state" if state.is_none()=>state=Some(value.to_str().filter(|v|matches!(*v,"reference"|"idle"|"busy"|"controls"|"details"|"selection")).ok_or("Use reference, idle, busy, controls, details or selection")?.to_string()),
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
    fn bmp(&self)->Vec<u8>{unsafe{
        let bytes=(self.width as usize)*(self.height as usize)*4;let mut result=Vec::with_capacity(54+bytes);
        result.extend_from_slice(b"BM");result.extend_from_slice(&(54+bytes as u32).to_le_bytes());result.extend_from_slice(&[0;4]);result.extend_from_slice(&54u32.to_le_bytes());
        result.extend_from_slice(&40u32.to_le_bytes());result.extend_from_slice(&self.width.to_le_bytes());result.extend_from_slice(&(-self.height).to_le_bytes());result.extend_from_slice(&1u16.to_le_bytes());result.extend_from_slice(&32u16.to_le_bytes());result.extend_from_slice(&0u32.to_le_bytes());result.extend_from_slice(&(bytes as u32).to_le_bytes());result.extend_from_slice(&[0;16]);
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
    if state!="idle"&&state!="controls"&&state!="details"{
        view.listening=true;view.ai_enabled=true;view.can_review=true;
        view.transcript=source["question"].as_str().ok_or("Fixture question missing")?.into();
        view.suggestion=source["answer"].as_str().ok_or("Fixture answer missing")?.into();
    }
    if state=="busy"{view.task_busy=true;view.can_review=false;}
    if state=="controls"||state=="details"{
        view.status="Pronto · uscita sintetica selezionata".into();view.scope="Solo l’audio riprodotto dall’uscita scelta. Il microfono resta escluso; l’ascolto parte dopo la conferma.".into();
        view.provider="Diagnostica sintetica pubblica: nessun dispositivo è stato aperto. Esempio errore: campioni audio non disponibili. Verificare che l’uscita selezionata corrisponda a quella della call.\nTrascrizione locale · suggerimenti su richiesta · nessun invio eseguito.".into();
    }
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
        let controls=matches!(request.state.as_str(),"controls"|"details");
        let size=assist_layout::call_display_size(SizeDip::COMPACT,controls);
        let(width,height)=(scale(size.width,request.dpi),scale(size.height,request.dpi));
        let queue=Rc::new(ActionQueue{actions:RefCell::new(VecDeque::new()),wake:Cell::new(HWND::default())});
        let work=ScreenRect{left:-30000,top:-30000,right:-20000,bottom:-20000};
        let resize=Rc::new(CallResizeState::new(SizeDip::COMPACT,work));
        let window=OverlayWindow::create(Kind::Call,work,queue,Some(resize))?;
        window.state.call_controls.set(controls);window.state.call_details.set(request.state=="details");
        window.position(ScreenRect{left:work.left,top:work.top,right:work.left+width,bottom:work.top+height},request.dpi)?;
        window.call(&view);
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
            let dib=Dib::new(width,height)?;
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
                let _=RestoreDC(dib.dc,saved);printed.push(*id);
            }
            let _=GdiFlush();
            if IsWindowVisible(window.hwnd).as_bool(){return Err(Error::new(E_FAIL,"Fixture became visible"));}
            let fonts=font_metadata(dib.dc,&window.state.paint.borrow());
            let readers=serde_json::json!({"question":native_rich::describe(window.state.control(CALL_TRANSCRIPT)),"answer":native_rich::describe(window.state.control(CALL_SUGGESTION))});
            let target=window.state.control(CALL_TARGET);let selected=SendMessageW(target,CB_GETCURSEL,WPARAM(0),LPARAM(0)).0;
            let metadata=serde_json::json!({"syntheticFixtureOnly":true,"state":request.state,"requestedDpi":request.dpi,"nativeWindowDpi":GetDpiForWindow(window.hwnd),"width":width,"height":height,"topLevelShown":false,"desktopCaptured":false,"otherWindowsRead":false,"sameProductionPaintAndControls":true,"hiddenTopLevelCreated":true,"nativeControlIdsPrinted":printed,"sourceComboSelectedIndex":selected,"sourceComboItems":view.candidates.iter().map(|v|v.label.clone()).collect::<Vec<_>>(),"resolvedFonts":fonts,"nativeReaders":readers,"nativeReaderRegression":regression,"capturePolicyDisabled":false,"hotkeyRegistered":false,"referenceHotkeyHintSynthetic":request.state=="reference","audioCapture":false,"microphoneOpened":false,"sttInvoked":false,"aiInvoked":false,"appSettingsReadOrWritten":false,"nativeOsPreferencesRead":true,"dwmShadowRendered":false,"note":"Production painter and WM_PRINT native children into an owned memory DIB; not a screenshot or real-call interaction check. Native text/leading scales with nativeWindowDpi; requested DPI alone only verifies layout geometry. Hidden combo WM_PRINT may omit its closed caption; inspect selected index/items in metadata."});
            let mut metadata=metadata;
            metadata["nativeSourceIdentityRegression"]=source_identity.clone().unwrap_or(serde_json::Value::Null);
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

unsafe fn font_metadata(dc:HDC,paint:&PaintResources)->serde_json::Value{
    let mut fonts=serde_json::Map::new();
    for(name,font)in [("heading",paint.heading),("question",paint.question),("answer",paint.body),("label",paint.label),("status",paint.status),("key",paint.key)]{
        let previous=SelectObject(dc,HGDIOBJ(font.0));let mut face=[0u16;128];let count=GetTextFaceW(dc,Some(&mut face)).max(0)as usize;
        let mut metrics=TEXTMETRICW::default();let _=GetTextMetricsW(dc,&mut metrics);
        let mut logical=LOGFONTW::default();GetObjectW(HGDIOBJ(font.0),std::mem::size_of::<LOGFONTW>()as i32,Some((&mut logical as *mut LOGFONTW).cast()));
        fonts.insert(name.into(),serde_json::json!({"face":String::from_utf16_lossy(&face[..count]).trim_end_matches('\0'),"logicalHeight":logical.lfHeight,"weight":logical.lfWeight,"height":metrics.tmHeight,"ascent":metrics.tmAscent,"descent":metrics.tmDescent,"internalLeading":metrics.tmInternalLeading,"externalLeading":metrics.tmExternalLeading}));SelectObject(dc,previous);
    }serde_json::Value::Object(fonts)
}

#[cfg(test)]mod tests{
    use super::*;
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
        let idle=fixture("idle").unwrap();assert!(!idle.listening&&idle.transcript.is_empty());
    }
}
