//! Download official Linux releases. Package installations use the system package manager.
use pawbit::storage;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::mpsc::{self, Receiver},
    thread,
};

fn managed() -> bool {
    std::env::current_exe()
        .map(|p| p.starts_with("/usr/bin") || p.starts_with("/usr/local/bin"))
        .unwrap_or(true)
}
fn version(s: &str) -> Option<(u32, u32, u32)> {
    let v = s.strip_prefix('v').unwrap_or(s);
    let p: Vec<_> = v
        .split('.')
        .map(str::parse::<u32>)
        .collect::<Result<_, _>>()
        .ok()?;
    if p.len() != 3 {
        return None;
    }
    Some((p[0], p[1], p[2]))
}
fn curl(args: &[&str]) -> Result<Vec<u8>, String> {
    let o = Command::new("curl")
        .args(args)
        .output()
        .map_err(|_| "Не найден curl".to_owned())?;
    if !o.status.success() {
        return Err("Не удалось загрузить обновление".into());
    }
    Ok(o.stdout)
}
fn asset() -> &'static str {
    if managed() {
        "Pawbit-Arch-x86_64.pkg.tar.zst"
    } else {
        "Pawbit-Linux-x86_64"
    }
}
fn folder() -> PathBuf {
    storage::root().join("updates")
}
fn download() -> Result<Option<PathBuf>, String> {
    let latest = curl(&[
        "-fsSL",
        "-o",
        "/dev/null",
        "-w",
        "%{url_effective}",
        "https://github.com/uralskyslon/Pawbit/releases/latest",
    ])?;
    let url = String::from_utf8_lossy(&latest);
    let tag = url.trim_end_matches('/').rsplit('/').next().unwrap_or("");
    let remote = version(tag).ok_or("Не удалось определить версию")?;
    let current = version(env!("CARGO_PKG_VERSION")).ok_or("Неверная версия приложения")?;
    if remote <= current {
        return Ok(None);
    }
    let dir = folder();
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let name = asset();
    let base = format!("https://github.com/uralskyslon/Pawbit/releases/download/{tag}/{name}");
    let checksum = curl(&["-fsSL", &format!("{base}.sha256")])?;
    let expected = std::str::from_utf8(&checksum)
        .ok()
        .and_then(|s| s.split_whitespace().next())
        .filter(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or("Неверная сумма файла")?;
    let temp = dir.join(format!("{name}.part"));
    let path = dir.join(name);
    curl(&["-fsSL", "-o", temp.to_str().ok_or("Неверный путь")?, &base])?;
    let out = Command::new("sha256sum")
        .arg(&temp)
        .output()
        .map_err(|e| e.to_string())?;
    let actual = String::from_utf8_lossy(&out.stdout);
    if !out.status.success()
        || !actual
            .split_whitespace()
            .next()
            .unwrap_or("")
            .eq_ignore_ascii_case(expected)
    {
        let _ = fs::remove_file(temp);
        return Err("Не совпала сумма файла обновления".into());
    }
    fs::rename(&temp, &path).map_err(|e| e.to_string())?;
    Ok(Some(path))
}
pub fn check() -> Receiver<Result<Option<PathBuf>, String>> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(download());
    });
    rx
}
pub fn install() -> Result<(), String> {
    let path = folder().join(asset());
    if !path.is_file() {
        return Err("Сначала скачайте обновление".into());
    }
    if managed() {
        Command::new("pkexec")
            .args(["/usr/bin/pacman", "-U", "--noconfirm"])
            .arg(path)
            .spawn()
            .map_err(|_| "Для установки пакета нужен pkexec".to_owned())?;
        return Ok(());
    }
    install_portable(&path)
}
pub fn install_portable(path: &Path) -> Result<(), String> {
    if managed() {
        return Err("Пакет устанавливается через pacman".into());
    }
    use std::os::unix::fs::PermissionsExt;
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let temp = exe.with_extension("new");
    fs::copy(path, &temp).map_err(|e| e.to_string())?;
    fs::set_permissions(&temp, fs::Permissions::from_mode(0o755)).map_err(|e| e.to_string())?;
    fs::rename(&temp, &exe).map_err(|e| e.to_string())
}
pub fn is_managed() -> bool {
    managed()
}
