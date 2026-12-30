//! Per-user files. Windows resolves the actual Documents known folder.
use std::path::PathBuf;

pub fn root() -> PathBuf {
    #[cfg(target_os = "linux")]
    {
        return std::env::var_os("XDG_DATA_HOME").map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .unwrap_or_else(|| std::env::var_os("HOME").map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from(".")).join(".local/share"))
            .join("pawbit");
    }
    #[cfg(windows)]
    {
        use std::{ffi::OsString, os::windows::ffi::OsStringExt, ptr::null_mut};
        use windows_sys::Win32::{
            System::Com::CoTaskMemFree,
            UI::Shell::{FOLDERID_Documents, SHGetKnownFolderPath},
        };
        unsafe {
            let mut p = null_mut();
            if SHGetKnownFolderPath(&FOLDERID_Documents, 0, null_mut(), &mut p) >= 0 && !p.is_null()
            {
                let mut len = 0;
                while *p.add(len) != 0 {
                    len += 1;
                }
                let path = PathBuf::from(OsString::from_wide(std::slice::from_raw_parts(p, len)));
                CoTaskMemFree(p.cast());
                return path.join("Pawbit");
            }
        }
    }
    #[cfg(not(target_os = "linux"))]
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Documents")
        .join("Pawbit")
}

pub fn collections() -> PathBuf {
    root().join("collections")
}

#[cfg(any(windows, target_os = "linux"))]
pub fn prepare() {
    use std::fs;
    let root = root();
    let packs = root.join("collections");
    let _ = fs::create_dir_all(&packs);
    let guide = packs.join("README.txt");
    if !guide.exists() {
        let _ = fs::write(guide, include_str!("../collections/README.txt"));
    }
    // Import the previous release without replacing existing user files.
    if let Some(old) = std::env::var_os("LOCALAPPDATA").map(PathBuf::from) {
        let old = old.join("Pawbit").join("save.txt");
        if old.is_file() && !root.join("save.txt").exists() {
            let _ = fs::copy(old, root.join("save.txt"));
        }
    }
    if let Some(old) = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.join("collections")))
    {
        if let Ok(entries) = fs::read_dir(old) {
            for entry in entries.flatten().filter(|e| e.path().is_dir()) {
                let dest = packs.join(entry.file_name());
                if dest.exists() {
                    continue;
                }
                if fs::create_dir_all(&dest).is_err() {
                    continue;
                }
                if let Ok(files) = fs::read_dir(entry.path()) {
                    for file in files.flatten() {
                        let path = file.path();
                        if path.is_file()
                            && path.extension().and_then(|x| x.to_str()) == Some("txt")
                        {
                            let _ = fs::copy(&path, dest.join(file.file_name()));
                        }
                    }
                }
            }
        }
    }
    let bonus = packs.join("pawbit-extras");
    if !bonus.exists() && fs::create_dir_all(&bonus).is_ok() {
        let _ = fs::write(
            bonus.join("pack.txt"),
            include_str!("../collections/pawbit-extras/pack.txt"),
        );
    }
    let atelier = packs.join("atelier");
    if !atelier.exists() && fs::create_dir_all(&atelier).is_ok() {
        let _ = fs::write(
            atelier.join("pack.txt"),
            include_str!("../collections/atelier/pack.txt"),
        );
    }
    for (name, files) in crate::bundled::PACKS {
        let dest = packs.join(name);
        if !dest.exists() && fs::create_dir_all(&dest).is_ok() {
            for (file, contents) in *files {
                let _ = fs::write(dest.join(file), contents);
            }
        }
    }
}
