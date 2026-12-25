use std::{fs, os::windows::process::CommandExt, process::Command};
fn encoded_script() -> String {
    let bytes: Vec<u8> = include_str!("update-check.ps1")
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect();
    let alphabet = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for b in bytes.chunks(3) {
        let n = ((b[0] as u32) << 16)
            | ((b.get(1).copied().unwrap_or(0) as u32) << 8)
            | b.get(2).copied().unwrap_or(0) as u32;
        out.push(alphabet[((n >> 18) & 63) as usize] as char);
        out.push(alphabet[((n >> 12) & 63) as usize] as char);
        out.push(if b.len() > 1 {
            alphabet[((n >> 6) & 63) as usize] as char
        } else {
            '='
        });
        out.push(if b.len() > 2 {
            alphabet[(n & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}
fn enabled_file() -> std::path::PathBuf {
    pawbit::storage::root().join("updates-enabled.txt")
}
pub fn enabled() -> bool {
    fs::read_to_string(enabled_file())
        .map(|s| s.trim() != "0")
        .unwrap_or(true)
}
pub fn toggle() {
    let path = enabled_file();
    if let Some(p) = path.parent() {
        let _ = fs::create_dir_all(p);
    }
    let _ = fs::write(path, if enabled() { "0" } else { "1" });
}
pub fn auto_install() -> bool {
    fs::read_to_string(pawbit::storage::root().join("auto-install.txt"))
        .map(|s| s.trim() == "1")
        .unwrap_or(false)
}
pub fn toggle_install() {
    let path = pawbit::storage::root().join("auto-install.txt");
    if let Some(p) = path.parent() {
        let _ = fs::create_dir_all(p);
    }
    let _ = fs::write(path, if auto_install() { "0" } else { "1" });
}
pub fn check(manual: bool) {
    let stamp = pawbit::storage::root().join("last-update-check.txt");
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    if !manual {
        if !enabled() {
            return;
        }
        if fs::read_to_string(&stamp)
            .ok()
            .and_then(|s| s.trim().parse::<u64>().ok())
            .map(|t| now >= t && now - t < 86400)
            .unwrap_or(false)
        {
            return;
        }
    }
    let mut cmd = Command::new("powershell.exe");
    cmd.args([
        "-NoProfile",
        "-NonInteractive",
        "-WindowStyle",
        "Hidden",
        "-EncodedCommand",
        &encoded_script(),
    ])
    .env("PAWBIT_VERSION", env!("CARGO_PKG_VERSION"))
    .env("PAWBIT_MANUAL", if manual { "1" } else { "0" })
    .env(
        "PAWBIT_AUTO_INSTALL",
        if auto_install() && !manual { "1" } else { "0" },
    )
    .creation_flags(0x08000000);
    if let Ok(exe) = std::env::current_exe() {
        cmd.env("PAWBIT_EXE_PATH", exe);
    }
    if cmd.spawn().is_ok() && !manual {
        let _ = fs::write(stamp, now.to_string());
    }
}
