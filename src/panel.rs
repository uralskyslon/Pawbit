use super::*;
use windows_sys::core::GUID;
use windows_sys::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER,
    COINIT_APARTMENTTHREADED,
};
fn shortcut() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(PathBuf::from).map(|p| {
        p.join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs")
            .join("Startup")
            .join("Pawbit.lnk")
    })
}
pub(super) fn startup_enabled() -> bool {
    shortcut().map(|p| p.exists()).unwrap_or(false)
}

// Create a per-user Startup shortcut through the Windows Shell Link API.
pub(super) unsafe fn startup_set(enable: bool) -> bool {
    let Some(path) = shortcut() else { return false };
    if !enable {
        return !path.exists() || fs::remove_file(path).is_ok();
    }
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let Ok(exe) = exe.into_os_string().into_string() else {
        return false;
    };
    let Ok(path) = path.into_os_string().into_string() else {
        return false;
    };
    let initialized = CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32) >= 0;
    if !initialized {
        return false;
    }
    let cls = GUID {
        data1: 0x00021401,
        data2: 0,
        data3: 0,
        data4: [0xc0, 0, 0, 0, 0, 0, 0, 0x46],
    };
    let link_id = GUID {
        data1: 0x000214f9,
        ..cls
    };
    let file_id = GUID {
        data1: 0x0000010b,
        ..cls
    };
    unsafe fn slot<T: Copy>(p: *mut c_void, n: usize) -> T {
        let table = *(p as *mut *mut *mut c_void);
        std::mem::transmute_copy(&*table.add(n))
    }
    unsafe fn release(p: *mut c_void) {
        let f: unsafe extern "system" fn(*mut c_void) -> u32 = slot(p, 2);
        f(p);
    }
    let mut link: *mut c_void = null_mut();
    let mut file: *mut c_void = null_mut();
    let mut ok = CoCreateInstance(&cls, null_mut(), CLSCTX_INPROC_SERVER, &link_id, &mut link) >= 0;
    if ok {
        let set_path: unsafe extern "system" fn(*mut c_void, *const u16) -> i32 = slot(link, 20);
        ok = set_path(link, wide(&exe).as_ptr()) >= 0;
        if ok {
            let query: unsafe extern "system" fn(
                *mut c_void,
                *const GUID,
                *mut *mut c_void,
            ) -> i32 = slot(link, 0);
            ok = query(link, &file_id, &mut file) >= 0;
        }
        if ok {
            let save: unsafe extern "system" fn(*mut c_void, *const u16, i32) -> i32 =
                slot(file, 6);
            ok = save(file, wide(&path).as_ptr(), 1) >= 0;
        }
        if !file.is_null() {
            release(file);
        }
        release(link);
    }
    CoUninitialize();
    ok
}
