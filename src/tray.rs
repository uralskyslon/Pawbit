use super::*;
use windows_sys::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
};
pub const CALLBACK: u32 = WM_APP + 20;
pub const CHECK: usize = 100;
pub const TOGGLE: usize = 101;
pub const SETTINGS: usize = 102;
pub const EXIT: usize = 103;
pub const AUTO: usize = 104;
pub const INSTALL: usize = 105;

pub unsafe fn add(hwnd: HWND) -> HICON {
    let pixels = art::render(0, 0);
    let mut mask = [0xffu8; 128];
    let mut xor = [0u32; 1024];
    for y in 0..32usize {
        for x in 0..32usize {
            let c = if (2..30).contains(&x) && (5..27).contains(&y) {
                pixels[((y - 5) * 112 / 22) * art::WIDTH + (x - 2) * 144 / 28]
            } else {
                0
            };
            let row = 31 - y;
            if c != 0 {
                mask[row * 4 + x / 8] &= !(0x80 >> (x % 8));
                xor[row * 32 + x] = c;
            }
        }
    }
    let icon = CreateIcon(
        GetModuleHandleW(null()),
        32,
        32,
        1,
        32,
        mask.as_ptr(),
        xor.as_ptr().cast(),
    );
    if icon.is_null() {
        return icon;
    }
    let mut data: NOTIFYICONDATAW = zeroed();
    data.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    data.hWnd = hwnd;
    data.uID = 1;
    data.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    data.uCallbackMessage = CALLBACK;
    data.hIcon = icon;
    for (dst, src) in data.szTip.iter_mut().zip(wide("Pawbit")) {
        *dst = src;
    }
    Shell_NotifyIconW(NIM_ADD, &data);
    icon
}
pub unsafe fn remove(hwnd: HWND) {
    let mut data: NOTIFYICONDATAW = zeroed();
    data.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    data.hWnd = hwnd;
    data.uID = 1;
    Shell_NotifyIconW(NIM_DELETE, &data);
}
pub unsafe fn menu(hwnd: HWND) -> usize {
    let menu = CreatePopupMenu();
    if menu.is_null() {
        return 0;
    }
    for (id, label) in [
        (TOGGLE, "Показать / скрыть Пуфа"),
        (SETTINGS, "Настройки"),
        (CHECK, "Проверить обновления"),
        (EXIT, "Выход"),
    ] {
        AppendMenuW(menu, MF_STRING, id, wide(label).as_ptr());
    }
    AppendMenuW(
        menu,
        MF_STRING
            | if updater::enabled() {
                MF_CHECKED
            } else {
                MF_UNCHECKED
            },
        AUTO,
        wide("Автопроверка обновлений").as_ptr(),
    );
    AppendMenuW(
        menu,
        MF_STRING
            | if updater::auto_install() {
                MF_CHECKED
            } else {
                MF_UNCHECKED
            },
        INSTALL,
        wide("Автоустановка обновлений").as_ptr(),
    );
    let mut pt: POINT = zeroed();
    GetCursorPos(&mut pt);
    SetForegroundWindow(hwnd);
    let result = TrackPopupMenu(
        menu,
        TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON,
        pt.x,
        pt.y,
        0,
        hwnd,
        null(),
    );
    DestroyMenu(menu);
    result as usize
}
