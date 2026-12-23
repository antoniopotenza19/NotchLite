// Original NotchLite module. SPDX-License-Identifier: Apache-2.0
//! Explicit, bounded text tools. File dialogs are called only by button handlers.
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use windows::core::{w, Interface, PCWSTR};
use windows::Win32::Foundation::HWND;
use windows::Win32::Storage::FileSystem::GetDriveTypeW;
use windows::Win32::System::Com::{CoCreateInstance, CoTaskMemFree, CLSCTX_INPROC_SERVER};
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;

pub const CONTEXT_LIMIT: usize = 2048;
pub const SUMMARY_LIMIT: usize = 16384;
pub const PHRASE_LIMIT: usize = 2500;

pub fn current_result(active: u64, job: u64, result: u64) -> bool { active==job && job==result }


pub fn context(bytes: &[u8]) -> Result<String, String> {
    if bytes.len() > CONTEXT_LIMIT { return Err("The file exceeds 2048 bytes: choose a shorter excerpt.".into()); }
    let bytes = bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(bytes);
    let text = std::str::from_utf8(bytes).map_err(|_| "A UTF-8 TXT or Markdown file is needed.")?;
    if text.chars().any(|c| c.is_control() && !matches!(c, '\r'|'\n'|'\t')) { return Err("The file contains unsupported control characters.".into()); }
    if text.trim().is_empty() { return Err("The file is empty.".into()); }
    Ok(text.into())
}

/// Accept a complete retained buffer; never claim coverage of discarded history.
pub fn summary(text: &str) -> Result<String, String> {
    if text.trim().is_empty() { return Err("There are no sentences to summarize.".into()); }
    if text.len() > SUMMARY_LIMIT { return Err("The kept text exceeds 16 KiB: summary not started.".into()); }
    Ok(text.into())
}

pub fn last_phrase(text: &str) -> Result<String, String> {
    let phrase = text.lines().rev().find(|line| !line.trim().is_empty()).ok_or("No completed sentence to translate.")?;
    if phrase.len() > PHRASE_LIMIT { return Err("The last sentence exceeds 2500 bytes: translation not started.".into()); }
    Ok(phrase.into())
}

fn local_shape(path: &Path) -> bool {
    let mut parts=path.components();
    matches!(parts.next(), Some(Component::Prefix(p)) if matches!(p.kind(), std::path::Prefix::Disk(_)))
        && matches!(parts.next(),Some(Component::RootDir))
        && parts.all(|p| matches!(p,Component::Normal(_)))
}

fn local_path(path: &Path, existing: bool) -> Result<(), String> {
    if !local_shape(path) { return Err("Choose an absolute local path, without network links.".into()); }
    let root: PathBuf=path.components().take(2).collect();
    let root: Vec<u16>=root.as_os_str().encode_wide().chain(Some(0)).collect();
    // DRIVE_FIXED=3, DRIVE_REMOVABLE=2, DRIVE_RAMDISK=6. Reject remote/unknown.
    if !matches!(unsafe { GetDriveTypeW(PCWSTR(root.as_ptr())) },2|3|6) { return Err("Only local drives are allowed.".into()); }
    check_components(path,existing,|part|std::fs::symlink_metadata(part).map(|meta|(meta.file_attributes()&0x400!=0,meta.is_file())))
}

/// Validate each parent before inspecting a child through it. The injected probe
/// makes the ordering and early rejection testable without creating a junction.
fn check_components(path: &Path, existing: bool, mut probe: impl FnMut(&Path)->std::io::Result<(bool,bool)>) -> Result<(),String> {
    for ancestor in path.ancestors().collect::<Vec<_>>().into_iter().rev() {
        match probe(ancestor) {
            Ok((true,_)) => return Err("The path crosses a link or reparse point.".into()),
            Ok((false,false)) if ancestor==path => return Err("Choose a regular file.".into()),
            Ok(_) => {},
            Err(error) if !existing && ancestor==path && error.kind()==std::io::ErrorKind::NotFound => {},
            Err(error) => return Err(format!("Path not available: {error}")),
        }
    }
    Ok(())
}

use std::os::windows::ffi::OsStrExt;
fn choose(owner: HWND, save: bool) -> Result<Option<PathBuf>, String> {
    unsafe {
        let dialog: IFileDialog = if save {
            let d: IFileSaveDialog=CoCreateInstance(&FileSaveDialog,None,CLSCTX_INPROC_SERVER).map_err(|e|e.to_string())?;
            d.cast().map_err(|e|e.to_string())?
        } else {
            let d: IFileOpenDialog=CoCreateInstance(&FileOpenDialog,None,CLSCTX_INPROC_SERVER).map_err(|e|e.to_string())?;
            d.cast().map_err(|e|e.to_string())?
        };
        let flags=FOS_FORCEFILESYSTEM|FOS_PATHMUSTEXIST|FOS_NOCHANGEDIR|FOS_DONTADDTORECENT;
        dialog.SetOptions(flags|if save {FOS_OVERWRITEPROMPT} else {FOS_FILEMUSTEXIST}).map_err(|e|e.to_string())?;
        let filter=COMDLG_FILTERSPEC{pszName:w!("UTF-8 text"),pszSpec:if save {w!("*.txt")}else{w!("*.txt;*.md;*.markdown")}};
        dialog.SetFileTypes(&[filter]).map_err(|e|e.to_string())?;
        if save {dialog.SetDefaultExtension(w!("txt")).map_err(|e|e.to_string())?;}
        if let Err(error)=dialog.Show(owner) {
            if error.code().0 as u32==0x800704c7 {return Ok(None);}
            return Err(error.to_string());
        }
        let raw=dialog.GetResult().and_then(|item|item.GetDisplayName(SIGDN_FILESYSPATH)).map_err(|e|e.to_string())?;
        let value=raw.to_string(); CoTaskMemFree(Some(raw.0.cast()));
        Ok(Some(PathBuf::from(value.map_err(|e|e.to_string())?)))
    }
}

pub fn import(owner: HWND) -> Result<Option<String>, String> {
    let Some(path)=choose(owner,false)? else {return Ok(None)};
    read_context(&path).map(Some)
}

/// Same guarded read as the picker path, usable by headless file fixtures.
pub fn read_context(path: &Path) -> Result<String,String> {
    local_path(path,true)?;
    if !path.extension().and_then(|e|e.to_str()).is_some_and(|e|matches!(e.to_ascii_lowercase().as_str(),"txt"|"md"|"markdown")) {return Err("Choose a TXT or Markdown file.".into());}
    let file=std::fs::OpenOptions::new().read(true).custom_flags(0x00200000).open(&path).map_err(|e|e.to_string())?;
    let meta=file.metadata().map_err(|e|e.to_string())?;
    if !meta.is_file() || meta.file_attributes()&0x400!=0 {return Err("The file must be regular, without links.".into());}
    let mut bytes=Vec::new();file.take((CONTEXT_LIMIT+1) as u64).read_to_end(&mut bytes).map_err(|e|e.to_string())?;
    context(&bytes)
}

pub fn export(owner: HWND, text: &str) -> Result<bool, String> {
    if text.is_empty() || text.len()>131072 {return Err("No text to export, or limit exceeded.".into());}
    let Some(path)=choose(owner,true)? else {return Ok(false)};
    local_path(&path,false)?;
    let mut file=std::fs::OpenOptions::new().write(true).create(true).truncate(false).custom_flags(0x00200000).open(path).map_err(|e|e.to_string())?;
    let meta=file.metadata().map_err(|e|e.to_string())?;
    if !meta.is_file() || meta.file_attributes()&0x400!=0 {return Err("The destination is not a regular file.".into());}
    file.set_len(0).and_then(|_|file.write_all(text.as_bytes())).map_err(|e|e.to_string())?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn parent_reparse_is_rejected_before_child_is_probed() {
        let target=Path::new("C:\\safe\\junction\\must-not-be-read.txt");
        let junction=Path::new("C:\\safe\\junction");
        let mut visited=Vec::new();
        let result=check_components(target,true,|part|{
            visited.push(part.to_path_buf());
            assert_ne!(part,target,"child metadata was requested through a reparse parent");
            Ok((part==junction,false))
        });
        assert!(result.unwrap_err().contains("reparse"));
        assert_eq!(visited.last().unwrap(),junction);
        for pair in visited.windows(2) {assert_eq!(pair[1].parent(),Some(pair[0].as_path()));}
    }
    #[test] fn guarded_local_file_read_checks_content_size_extension_and_regular_file() {
        let stamp=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let root=std::env::temp_dir().join(format!("notchlite-context-{}-{stamp}",std::process::id()));
        std::fs::create_dir(&root).unwrap();
        struct Cleanup(PathBuf);
        impl Drop for Cleanup {fn drop(&mut self) {
            // Only direct fixture children created below; no recursive deletion.
            if let Ok(children)=std::fs::read_dir(&self.0) {for child in children.flatten() {let path=child.path();if path.parent()==Some(self.0.as_path()) {let _=std::fs::remove_file(&path);let _=std::fs::remove_dir(&path);}}}
            let _=std::fs::remove_dir(&self.0);
        }}
        let _cleanup=Cleanup(root.clone());
        for (name,bytes,accepted) in [
            ("notes.MD",b"Context\n[link](https://example.test)".to_vec(),true),
            ("limit.txt",vec![b'a';2048],true),("large.txt",vec![b'a';2049],false),
            ("invalid.txt",vec![0xff],false),("control.txt",b"a\0b".to_vec(),false),
            ("empty.txt",Vec::new(),false),("code.exe",b"context".to_vec(),false)
        ] {
            let path=root.join(name);std::fs::write(&path,&bytes).unwrap();
            let read=read_context(&path);assert_eq!(read.is_ok(),accepted,"{name}: {read:?}");
            if accepted {assert_eq!(read.unwrap().as_bytes(),bytes);}
        }
        let directory=root.join("directory.txt");std::fs::create_dir(&directory).unwrap();assert!(read_context(&directory).is_err());
        assert!(read_context(&root.join("missing.txt")).is_err());
    }
    #[test] fn result_requires_current_job_and_sequence() {
        assert!(current_result(4,4,4));assert!(!current_result(5,4,4));assert!(!current_result(4,4,3));
    }
    #[test] fn context_limits_utf8_and_untrusted_text() {
        assert!(context(&vec![b'a';2048]).is_ok());assert!(context(&vec![b'a';2049]).is_err());
        assert!(context(&[0xff]).is_err());assert!(context(b"bad\0text").is_err());
        assert_eq!(context(b"[link](https://example.test)\n```code```").unwrap(),"[link](https://example.test)\n```code```");
        assert!(context("è".repeat(1025).as_bytes()).is_err());
    }
    #[test] fn complete_summary_no_silent_cut() {
        assert!(summary(&"a".repeat(16384)).is_ok());assert!(summary(&"a".repeat(16385)).is_err());assert!(summary(" ").is_err());
        assert_eq!(last_phrase("prima\nultima\n").unwrap(),"ultima");assert!(last_phrase(&"a".repeat(2501)).is_err());
    }
    #[test] fn network_and_traversal_shapes_rejected_without_io() {
        assert!(local_shape(Path::new("C:\\notes\\a.txt")));
        for p in ["\\\\server\\share\\a.txt","\\\\?\\C:\\a.txt","C:\\notes\\..\\a.txt","relative.txt"] {assert!(!local_shape(Path::new(p)));}
    }
}
