#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
use std::{env, fs, path::PathBuf, process::Command, thread, time::Duration};
#[link(name = "user32")]
extern "system" {
    fn MessageBoxW(hwnd: isize, text: *const u16, title: *const u16, flags: u32) -> i32;
    fn FindWindowW(class: *const u16, title: *const u16) -> isize;
    fn PostMessageW(hwnd: isize, msg: u32, w: usize, l: isize) -> i32;
}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}
fn dialog(s: &str, flags: u32) -> i32 {
    unsafe { MessageBoxW(0, wide(s).as_ptr(), wide("Pawbit").as_ptr(), flags) }
}
fn run() -> Result<(), String> {
    let base = PathBuf::from(env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA недоступен")?);
    let dir = base.join("Programs").join("Pawbit");
    let update = env::args().any(|a| a == "/update");
    let uninstall = env::args().any(|a| a == "/uninstall");
    if !update
        && dialog(
            if uninstall {
                "Удалить Pawbit? Прогресс в Документах сохранится."
            } else {
                "Установить Pawbit для текущего пользователя? Работающий Pawbit будет закрыт."
            },
            0x24,
        ) != 6
    {
        return Ok(());
    }
    unsafe {
        let hwnd = FindWindowW(wide("PawbitDesktopPuff").as_ptr(), std::ptr::null());
        if hwnd != 0 {
            PostMessageW(hwnd, 0x10, 0, 0);
        }
        for _ in 0..50 {
            if FindWindowW(wide("PawbitDesktopPuff").as_ptr(), std::ptr::null()) == 0 {
                break;
            }
            thread::sleep(Duration::from_millis(100));
        }
        if FindWindowW(wide("PawbitDesktopPuff").as_ptr(), std::ptr::null()) != 0 {
            return Err("Закройте Pawbit и повторите установку.".into());
        }
    }
    if uninstall {
        // Only remove the fixed installation directory after this process exits.
        let script = r#"$ErrorActionPreference='Stop'
Wait-Process -Id ([int]$env:PAWBIT_PID) -ErrorAction SilentlyContinue
Remove-Item -LiteralPath $env:PAWBIT_DIR -Recurse -Force
"#;
        let _ = Command::new("reg.exe")
            .args([
                "delete",
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\Pawbit",
                "/f",
            ])
            .status();
        let cleanup = r#"$s=Join-Path ([Environment]::GetFolderPath('Programs')) 'Pawbit.lnk'; Remove-Item -LiteralPath $s -ErrorAction SilentlyContinue
$s=Join-Path ([Environment]::GetFolderPath('Startup')) 'Pawbit.lnk'; Remove-Item -LiteralPath $s -ErrorAction SilentlyContinue
"#;
        Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-WindowStyle",
                "Hidden",
                "-Command",
                &format!("{cleanup}{script}"),
            ])
            .env("PAWBIT_DIR", &dir)
            .env("PAWBIT_PID", std::process::id().to_string())
            .spawn()
            .map_err(|e| e.to_string())?;
        return Ok(());
    }
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    for (name, bytes) in [
        (
            "Pawbit.exe",
            include_bytes!(env!("PAWBIT_PAYLOAD")) as &[u8],
        ),
        (
            "Pawbit-Validate.exe",
            include_bytes!(env!("PAWBIT_VALIDATOR")) as &[u8],
        ),
    ] {
        let path = dir.join(name);
        let mut result = fs::write(&path, bytes);
        for _ in 0..50 {
            if result.is_ok() {
                break;
            }
            thread::sleep(Duration::from_millis(100));
            result = fs::write(&path, bytes);
        }
        result.map_err(|e| e.to_string())?;
    }
    fs::copy(
        env::current_exe().map_err(|e| e.to_string())?,
        dir.join("Uninstall.exe"),
    )
    .map_err(|e| e.to_string())?;
    let shortcut = r#"$ErrorActionPreference='Stop'
$s=(New-Object -ComObject WScript.Shell).CreateShortcut((Join-Path ([Environment]::GetFolderPath('Programs')) 'Pawbit.lnk'))
$s.TargetPath=Join-Path $env:PAWBIT_DIR 'Pawbit.exe'
$s.WorkingDirectory=$env:PAWBIT_DIR
$s.Save()
"#;
    let status = Command::new("powershell.exe")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", shortcut])
        .env("PAWBIT_DIR", &dir)
        .status()
        .map_err(|e| e.to_string())?;
    if !status.success() {
        return Err("Не удалось создать ярлык.".into());
    }
    let uninstall_cmd = format!("\"{}\" /uninstall", dir.join("Uninstall.exe").display());
    for (key, value) in [
        ("DisplayName", "Pawbit"),
        ("UninstallString", uninstall_cmd.as_str()),
        ("DisplayVersion", "0.13.0"),
    ] {
        let _ = Command::new("reg.exe")
            .args([
                "add",
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\Pawbit",
                "/v",
                key,
                "/t",
                "REG_SZ",
                "/d",
                value,
                "/f",
            ])
            .status();
    }
    if update || dialog("Pawbit установлен. Запустить сейчас?", 0x24) == 6
    {
        let _ = Command::new(dir.join("Pawbit.exe")).spawn();
    }
    Ok(())
}
fn main() {
    if env::args().any(|a| a == "/verify") {
        let valid = include_bytes!(env!("PAWBIT_PAYLOAD")).starts_with(b"MZ")
            && include_bytes!(env!("PAWBIT_VALIDATOR")).starts_with(b"MZ");
        std::process::exit(if valid { 0 } else { 1 });
    }
    if let Err(e) = run() {
        dialog(&format!("Ошибка установки: {e}"), 0x10);
    }
}
