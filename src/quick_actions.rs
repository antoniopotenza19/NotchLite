// Original NotchLite module. SPDX-License-Identifier: Apache-2.0
//! Explicit native destinations only. No shell command, repository execution,
//! background task, capture or AI is started by this palette.
use std::path::{Component, Path, PathBuf, Prefix};
use std::os::windows::ffi::OsStrExt;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::Storage::FileSystem::GetDriveTypeW;
use windows::Win32::System::Com::{CoCreateInstance, CoTaskMemFree, CLSCTX_INPROC_SERVER};
use windows::Win32::System::SystemServices::{SFGAO_FOLDER, SFGAO_FILESYSTEM};
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

const FILE: &str = "quick-actions.txt";
const CODING: &str = "coding_folder";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action { Call, Coding, Focus, ChooseCoding }

impl Action {
    pub fn requires_idle_audio(self) -> bool { matches!(self, Self::Coding | Self::ChooseCoding) }
    pub fn command(command: u32) -> Option<Self> {
        match command { 1 => Some(Self::Call), 2 => Some(Self::Coding),
            3 => Some(Self::Focus), 4 => Some(Self::ChooseCoding), _ => None }
    }
}

pub fn palette_key(vk: u16, ctrl: bool, shift: bool) -> bool {
    vk == 0x4b && ctrl && !shift // Window-local Ctrl+K, outside text editors.
}

pub fn menu(owner: HWND, point: POINT) -> Result<Option<Action>, String> {
    unsafe {
        let menu = CreatePopupMenu().map_err(|e| e.to_string())?;
        let result = (|| {
            AppendMenuW(menu, MF_STRING, 1, w!("&Call — apri assistente"))?;
            AppendMenuW(menu, MF_STRING, 2, w!("C&oding — apri progetto"))?;
            AppendMenuW(menu, MF_STRING, 3, w!("&Focus — apri modulo"))?;
            AppendMenuW(menu, MF_SEPARATOR, 0, None)?;
            AppendMenuW(menu, MF_STRING, 4, w!("Cambia cartella Coding…"))?;
            let _ = SetForegroundWindow(owner);
            Ok(Action::command(TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON,
                point.x, point.y, 0, owner, None).0 as u32))
        })();
        let _ = DestroyMenu(menu);
        result.map_err(|e: windows::core::Error| e.to_string())
    }
}

fn local_shape(path: &Path) -> bool {
    let Some(text) = path.to_str() else { return false };
    if text.len() > 32760 || text.chars().any(char::is_control) { return false; }
    let mut parts = path.components();
    matches!(parts.next(), Some(Component::Prefix(p)) if matches!(p.kind(), Prefix::Disk(_)))
        && matches!(parts.next(), Some(Component::RootDir))
        && parts.all(|part| matches!(part, Component::Normal(value) if !value.to_string_lossy().contains(':')))
}

fn validate_folder(path: &Path) -> Result<(), String> {
    if !local_shape(path) { return Err("Scegli una cartella locale assoluta, senza percorsi di rete.".into()); }
    let root: PathBuf = path.components().take(2).collect();
    let root: Vec<u16> = root.as_os_str().encode_wide().chain(Some(0)).collect();
    if !matches!(unsafe { GetDriveTypeW(PCWSTR(root.as_ptr())) }, 2 | 3 | 6) {
        return Err("La cartella Coding deve essere su un disco locale.".into());
    }
    // Existing shared validation checks parents before following their children.
    crate::call_coach::validate_local_path(path)
        .map_err(|_| "La cartella Coding non è disponibile o attraversa un collegamento.".to_string())?;
    if !std::fs::symlink_metadata(path).map_err(|_| "Cartella Coding non disponibile: usa ⋯ per cambiarla.")?.is_dir() {
        return Err("Scegli una cartella, non un file o un programma.".into());
    }
    Ok(())
}

fn choose_folder(owner: HWND, initial: Option<&Path>) -> Result<Option<PathBuf>, String> {
    unsafe {
        let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)
            .map_err(|e| e.to_string())?;
        dialog.SetOptions(FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST
            | FOS_NOCHANGEDIR | FOS_DONTADDTORECENT).map_err(|e| e.to_string())?;
        dialog.SetTitle(w!("Scegli il progetto Coding da aprire")).map_err(|e| e.to_string())?;
        if let Some(path) = initial.filter(|path| validate_folder(path).is_ok()) {
            let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
            if let Ok(item) = SHCreateItemFromParsingName::<_, _, IShellItem>(PCWSTR(wide.as_ptr()), None) {
                let _ = dialog.SetFolder(&item);
            }
        }
        if let Err(error) = dialog.Show(owner) {
            if error.code().0 as u32 == 0x800704c7 { return Ok(None); }
            return Err(error.to_string());
        }
        let raw = dialog.GetResult().and_then(|item| item.GetDisplayName(SIGDN_FILESYSPATH))
            .map_err(|e| e.to_string())?;
        let value = raw.to_string();
        CoTaskMemFree(Some(raw.0.cast()));
        let path = PathBuf::from(value.map_err(|e| e.to_string())?);
        validate_folder(&path)?;
        Ok(Some(path))
    }
}

/// The folder chooser and opening happen only after a deliberate user action.
/// A separate file retains just the selected path; no global settings reload.
pub fn open_coding(owner: HWND, change: bool) -> Result<(), String> {
    let mut settings = match crate::store::try_read_kv(FILE) {
        Ok(settings) => settings,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Default::default(),
        Err(_) => return Err("Impossibile leggere la cartella Coding salvata.".into()),
    };
    let saved = settings.get(CODING).map(PathBuf::from);
    let path = if change || saved.is_none() {
        let Some(path) = choose_folder(owner, saved.as_deref())? else { return Ok(()) };
        // The path has been validated as UTF-8 by local_shape, including newlines.
        settings.clear();
        settings.insert(CODING.into(), path.to_str().ok_or("Nome cartella non supportato.")?.into());
        crate::store::write_kv(FILE, &settings).map_err(|_| "Impossibile ricordare la cartella Coding.")?;
        path
    } else { saved.unwrap() };
    validate_folder(&path)?;
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    unsafe {
        // Bind a filesystem folder and open its PIDL with Explorer, rather than
        // ShellExecute(path), which could execute a substituted file association.
        let item: IShellItem = SHCreateItemFromParsingName(PCWSTR(wide.as_ptr()), None)
            .map_err(|e| e.to_string())?;
        let required = SFGAO_FOLDER | SFGAO_FILESYSTEM;
        if item.GetAttributes(required).map_err(|e| e.to_string())? != required {
            return Err("Il progetto selezionato non è una cartella locale.".into());
        }
        let pidl = SHGetIDListFromObject(&item).map_err(|e| e.to_string())?;
        let result = SHOpenFolderAndSelectItems(pidl, None, 0);
        CoTaskMemFree(Some(pidl.cast()));
        result.map_err(|e| format!("Impossibile aprire la cartella Coding: {e}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands_are_a_closed_list_and_keyboard_access_is_window_local() {
        assert!(Action::Coding.requires_idle_audio()&&Action::ChooseCoding.requires_idle_audio());
        assert!(!Action::Call.requires_idle_audio()&&!Action::Focus.requires_idle_audio());
        assert_eq!((1..=4).filter_map(Action::command).collect::<Vec<_>>(),
            [Action::Call, Action::Coding, Action::Focus, Action::ChooseCoding]);
        for id in [0, 5, u32::MAX] { assert_eq!(Action::command(id), None); }
        assert!(palette_key(0x4b, true, false));
        assert!(!palette_key(0x4b, false, false));
        assert!(!palette_key(0x4b, true, true));
        assert!(!palette_key(0x09, true, false));
    }

    #[test]
    fn coding_paths_reject_network_devices_injection_and_traversal() {
        for path in ["relative", r"C:relative", r"\project", r"\\server\share", r"\\?\C:\project",
            r"C:\project\..\other", r"C:\project:stream", "C:\\project\nsetting=1"] {
            assert!(!local_shape(Path::new(path)), "{path}");
        }
        assert!(local_shape(Path::new(r"C:\Users\Ada\C++ project")));
        assert!(validate_folder(Path::new("relative")).is_err());
    }

    #[test]
    fn coding_destination_must_be_an_existing_directory() {
        let root = std::env::temp_dir().join(format!("notchlite-coding-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let file = root.join("program.exe");
        std::fs::write(&file, b"not executable").unwrap();
        assert!(validate_folder(&root).is_ok());
        assert!(validate_folder(&file).is_err());
        assert!(validate_folder(&root.join("missing")).is_err());
        std::fs::remove_file(file).unwrap();
        std::fs::remove_dir(root).unwrap();
    }
}
