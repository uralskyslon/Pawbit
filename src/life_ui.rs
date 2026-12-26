use super::*;
use pawbit::{life, pet::PetKind};
use windows_sys::Win32::UI::Controls::Dialogs::{GetOpenFileNameW,GetSaveFileNameW,OPENFILENAMEW};
use std::os::windows::process::CommandExt;

unsafe fn choose(owner:HWND,save:bool)->Option<PathBuf> {
    let mut buffer=[0u16;32768];
    if save {let name=wide("Pawbit-backup.pawbit"); buffer[..name.len()].copy_from_slice(&name);}
    let filter:Vec<u16>="Pawbit backup (*.pawbit)\0*.pawbit\0All files (*.*)\0*.*\0\0".encode_utf16().collect();
    let ext=wide("pawbit");
    let mut of:OPENFILENAMEW=zeroed();
    of.lStructSize=size_of::<OPENFILENAMEW>() as u32;
    of.hwndOwner=owner; of.lpstrFilter=filter.as_ptr();
    of.lpstrFile=buffer.as_mut_ptr(); of.nMaxFile=buffer.len() as u32;
    of.lpstrDefExt=ext.as_ptr();
    of.Flags=0x00080000|0x00000800|0x00000008|if save {0x2} else {0x1000};
    let ok=if save {GetSaveFileNameW(&mut of)} else {GetOpenFileNameW(&mut of)};
    if ok==0 {return None;}
    let n=buffer.iter().position(|&v|v==0)?;
    Some(PathBuf::from(String::from_utf16_lossy(&buffer[..n])))
}
fn notice(message:&str) {
    with(|a|{a.toast_text=message.into();a.notice=pixel_panel::now()+4;a.reward=None;a.toast_start=Instant::now();});
}
pub unsafe fn backup(owner:HWND,export:bool) {
    let Some(path)=choose(owner,export) else {return;};
    if export {
        let data=with(|a| {
            let ext=format!("U3|{}|{}|{}|{}",a.custom_skin.as_deref().unwrap_or(""),
                a.custom_theme.as_deref().unwrap_or(""),a.custom_hat.as_deref().unwrap_or(""),
                a.atelier_unlocked.iter().cloned().collect::<Vec<_>>().join(","));
            life::backup([&a.game.encode(),&a.collection.encode(),&a.pet.encode(),&a.life.encode(),&ext])
        });
        notice(if data.map(|s|fs::write(path,s).is_ok()).unwrap_or(false) {"Копия сохранена"} else {"Ошибка сохранения"});
    } else {
        let Some(lines)=fs::read_to_string(path).ok().and_then(|s|life::restore(&s)) else {notice("Неверная копия");return;};
        let ext=if lines[4].starts_with("U3|") && lines[4].split('|').count()==5 {lines[4].clone()} else {"U3||||".into()};
        persist();
        let dest=save_path();
        if dest.exists() && fs::copy(&dest,dest.with_extension("before-import.txt")).is_err() {notice("Не удалось сохранить копию");return;}
        let settings=with(|a|format!("{},{},{},{}",a.scale,a.global as u8,a.position.map(|p|p.0).unwrap_or(0),a.position.map(|p|p.1).unwrap_or(0))).unwrap_or_default();
        let data=format!("{}\n{}\n{}\n{}\n{}\n{}\n",lines[0],settings,lines[1],ext,lines[2],lines[3]);
        let tmp=dest.with_extension("import.tmp");
        if fs::write(&tmp,data).and_then(|_|fs::rename(&tmp,&dest)).is_err() {notice("Ошибка импорта");return;}
        let mut loaded=load(); loaded.panel_page=15;
        APP.with(|a| *a.borrow_mut()=Some(loaded));
        notice("Прогресс восстановлен");
    }
}
pub fn species(kind:usize) {
    with(|a|a.pet.set_kind(if kind==1 {PetKind::Tappy} else {PetKind::Puff}));
}
pub fn room_action(index:usize) {
    with(|a| {if index<4 {a.life.room=index;} else if index<8 {a.life.furniture^=1<<(index-4);}});
}
pub fn task(index:usize) {
    with(|a| {let reward=a.life.complete(index,pixel_panel::now()); a.game.clicks=a.game.clicks.saturating_add(reward);});
}
pub unsafe fn remove_task(owner:HWND,index:usize) {
    if windows_sys::Win32::UI::WindowsAndMessaging::MessageBoxW(owner,wide("Удалить задачу?").as_ptr(),wide("Pawbit").as_ptr(),0x24)==6 {
        with(|a|{a.life.remove_task(index);a.panel_offset=0;});
    }
}
pub fn focus(action:usize) {
    with(|a| {
        let now=pixel_panel::now();
        match action {
            0|1=>{a.life.start_focus(if action==0 {25} else {50},now);},
            2=>{let reward=a.life.finish_focus(now); a.game.clicks=a.game.clicks.saturating_add(reward);},
            3=>a.life.cancel_focus(),_=>{}
        }
        a.life.observe(a.game.clicks,&a.pet);
    });
}
pub unsafe fn add_task(owner:HWND) {
    // Use the system text entry dialog for a user-defined title.
    let script="Add-Type -AssemblyName Microsoft.VisualBasic; $s=[Microsoft.VisualBasic.Interaction]::InputBox('Название задачи','Pawbit',''); [Console]::OutputEncoding=[Text.Encoding]::UTF8; [Console]::Write($s)";
    let output=std::process::Command::new("powershell.exe").args(["-NoProfile","-NonInteractive","-Command",script])
        .creation_flags(0x08000000).output();
    if let Ok(o)=output {
        let title=String::from_utf8_lossy(&o.stdout);
        if !title.trim().is_empty() {
            // Choose cadence in the native confirmation dialog.
            let weekly=windows_sys::Win32::UI::WindowsAndMessaging::MessageBoxW(owner,wide("Еженедельная задача? Нет — ежедневная.").as_ptr(),wide("Pawbit").as_ptr(),0x24)==6;
            with(|a|a.life.add_task(&title,weekly,if weekly {200} else {50}));
        }
    }
}
