#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
#[cfg(target_os = "windows")]
mod desktop {
    use pawbit::{
        art,
        collection::{Collection, Kind},
        game::Game,
        life::Life,
        mood::{Mood, ACTIVITY_WINDOW},
        pet::{Interaction, PetState},
        sdk::{self, Catalog, Type as PackType},
    };
    use std::{
        cell::RefCell,
        ffi::c_void,
        fs,
        mem::{size_of, zeroed},
        path::PathBuf,
        ptr::{null, null_mut},
        sync::atomic::{AtomicIsize, Ordering},
        time::Instant,
    };
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture};
    use windows_sys::Win32::{
        Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM},
        Graphics::Gdi::*,
        System::LibraryLoader::GetModuleHandleW,
        UI::{Input::*, WindowsAndMessaging::*},
    };

    const ANIM: usize = 1;
    const SAVE: usize = 2;
    const SLEEP: usize = 3;
    const HEADER: usize = 8;
    const TIME: usize = 9;
    const CLASS: &str = "PawbitDesktopPuff";
    static GLOBAL_HWND: AtomicIsize = AtomicIsize::new(0);
    static KEYBOARD_HOOK: AtomicIsize = AtomicIsize::new(0);
    static MOUSE_HOOK: AtomicIsize = AtomicIsize::new(0);

    struct Drag {
        cursor: POINT,
        origin: RECT,
        moved: bool,
    }
    struct App {
        game: Game,
        pet: PetState,
        life: Life,
        scale: i32,
        global: bool,
        frames: Vec<Vec<u32>>,
        pose: usize,
        next_right: bool,
        last: Instant,
        time_mark: Instant,
        recent_taps: Vec<Instant>,
        drag: Option<Drag>,
        save_path: PathBuf,
        position: Option<(i32, i32)>,
        dirty: bool,
        save_pending: bool,
        save_error: bool,
        collection: Collection,
        panel_page: usize,
        panel_offset: usize,
        notice: u64,
        reward: Option<(Kind, usize)>,
        held_keys: [bool; 256],
        held_mouse: [bool; 5],
        catalog: Catalog,
        custom_skin: Option<String>,
        custom_theme: Option<String>,
        custom_hat: Option<String>,
        atelier_unlocked: std::collections::HashSet<String>,
        ready_mask: u8,
        toast_text: String,
        toast_start: Instant,
    }
    mod panel {
        include!("../panel.rs");
    }
    mod pixel_panel {
        include!("../pixel_panel.rs");
    }
    mod tray {
        include!("../tray.rs");
    }
    mod updater {
        include!("../updater.rs");
    }
    mod life_ui {
        include!("../life_ui.rs");
    }
    thread_local! { static APP: RefCell<Option<App>> = const { RefCell::new(None) }; }
    fn with<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
        APP.with(|a| a.borrow_mut().as_mut().map(f))
    }
    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }
    fn frames(skin: u32, accessory: u32) -> Vec<Vec<u32>> {
        (0..art::POSES)
            .map(|p| art::render_accessorized(skin, p, accessory))
            .collect()
    }
    fn custom_frames(item: &sdk::Item) -> Vec<Vec<u32>> {
        (0..art::POSES).map(|p| sdk::render_item(item, p)).collect()
    }
    impl App {
        fn theme_accent(&self) -> u32 {
            self.custom_theme
                .as_ref()
                .and_then(|id| {
                    self.catalog
                        .items
                        .iter()
                        .find(|i| i.kind == PackType::Theme && &i.id == id)
                })
                .map(|i| i.accent)
                .unwrap_or(0xffe6bc7e)
        }
        fn theme_color(&self) -> u32 {
            self.custom_theme
                .as_ref()
                .and_then(|id| {
                    self.catalog
                        .items
                        .iter()
                        .find(|i| i.kind == PackType::Theme && &i.id == id)
                })
                .map(|i| i.base)
                .unwrap_or(pawbit::ui::THEME_COLORS[self.collection.theme as usize % 12])
        }
        fn select_custom(&mut self, index: usize) {
            let Some(item) = self.catalog.items.get(index).cloned() else {
                return;
            };
            if item.id.starts_with("atelier.") && !self.atelier_unlocked.contains(&item.id) {
                return;
            }
            match item.kind {
                PackType::Skin => {
                    self.custom_skin = Some(item.id.clone());
                    self.frames = custom_frames(&item);
                }
                PackType::Theme => {
                    self.custom_theme = Some(item.id);
                }
                PackType::Hat => {
                    self.custom_hat = Some(item.id);
                    self.collection.equipped_decor = 0;
                }
            }
        }
        fn open_atelier(&mut self, rare: bool, now: u64) -> bool {
            let cost = if rare { 5000 } else { 2000 };
            if self.collection.available(self.game.clicks) < cost
                || self.collection.next(rare) > now
            {
                return false;
            }
            let mut candidates: Vec<_> = self
                .catalog
                .items
                .iter()
                .filter(|i| i.id.starts_with("atelier.") && !self.atelier_unlocked.contains(&i.id))
                .collect();
            let builtin_remaining = (8..32).any(|i| !self.collection.owns(Kind::Skin, i))
                || (0..24).any(|i| !self.collection.owns(Kind::Decor, i))
                || (1..12).any(|i| !self.collection.owns(Kind::Theme, i));
            if candidates.is_empty() || (builtin_remaining && self.collection.sequence % 2 == 1) {
                return false;
            }
            let index = (now ^ self.game.clicks.rotate_left(13) ^ self.collection.sequence)
                as usize
                % candidates.len();
            let item = candidates.swap_remove(index);
            self.atelier_unlocked.insert(item.id.clone());
            self.toast_text = item.name.clone();
            self.reward = None;
            self.notice = 0;
            self.toast_start = Instant::now();
            self.collection.spent += cost;
            if rare {
                self.collection.rare_next = now + 1800;
            } else {
                self.collection.next_chest = now + 1800;
            }
            self.collection.sequence += 1;
            true
        }
    }
    fn save_path() -> PathBuf {
        pawbit::storage::root().join("save.txt")
    }
    fn load() -> App {
        let path = save_path();
        let data = fs::read_to_string(&path).unwrap_or_default();
        let mut lines = data.lines();
        let mut game = lines.next().and_then(Game::decode).unwrap_or_default();
        let old_settings = lines.next().unwrap_or("");
        let settings_file = fs::read_to_string(path.with_file_name("settings.txt")).ok();
        let settings: Vec<&str> = settings_file
            .as_deref()
            .unwrap_or(old_settings)
            .trim()
            .split(',')
            .collect();
        let scale = settings
            .first()
            .and_then(|v| v.parse::<i32>().ok())
            .filter(|v| (1..=4).contains(v))
            .filter(|_| settings_file.is_some())
            .unwrap_or(1);
        let global = settings.get(1).map(|v| *v == "1").unwrap_or(true);
        let position = settings
            .get(2)
            .and_then(|v| v.parse::<i32>().ok())
            .zip(settings.get(3).and_then(|v| v.parse::<i32>().ok()));
        let mut collection = lines
            .next()
            .and_then(Collection::decode)
            .unwrap_or_default();
        collection.skins |= game.unlocked;
        if game.accessory > 0 && collection.equipped_decor == 0 {
            collection.decor |= 1 << (game.accessory - 1);
            collection.equipped_decor = game.accessory as u8;
        }
        collection.decor |= game.accessories;
        game.accessory = 0;
        let art = frames(game.skin, 0);
        let catalog = sdk::scan(&pawbit::storage::collections());
        let custom: Vec<&str> = lines.next().unwrap_or("").split('|').collect();
        let mut pet = lines.next().and_then(PetState::decode).unwrap_or_default();
        pet.advance(pixel_panel::now());
        let mut life = lines.next().and_then(Life::decode).unwrap_or_default();
        life.init(pixel_panel::now());
        let mut app = App {
            game,
            pet,
            life,
            scale,
            global,
            frames: art,
            pose: 0,
            next_right: false,
            last: Instant::now(),
            time_mark: Instant::now(),
            recent_taps: Vec::new(),
            drag: None,
            save_path: path,
            position,
            dirty: false,
            save_pending: false,
            save_error: false,
            collection,
            panel_page: 0,
            panel_offset: 0,
            notice: 0,
            reward: None,
            held_keys: [false; 256],
            held_mouse: [false; 5],
            catalog,
            custom_skin: None,
            custom_theme: None,
            custom_hat: None,
            atelier_unlocked: std::collections::HashSet::new(),
            ready_mask: 0,
            toast_text: String::new(),
            toast_start: Instant::now(),
        };
        if custom.len() == 5 && custom[0] == "U3" {
            app.atelier_unlocked = custom[4]
                .split(',')
                .filter(|s| sdk::valid_id(s) && s.starts_with("atelier."))
                .map(str::to_owned)
                .collect();
        }
        if (custom.len() == 3 && custom[0] == "U1")
            || (custom.len() == 4 && custom[0] == "U2")
            || (custom.len() == 5 && custom[0] == "U3")
        {
            for (id, kind) in [
                (custom[1], PackType::Skin),
                (custom[2], PackType::Theme),
                (custom.get(3).copied().unwrap_or(""), PackType::Hat),
            ] {
                if let Some(i) = app
                    .catalog
                    .items
                    .iter()
                    .position(|v| v.id == id && v.kind == kind)
                {
                    app.select_custom(i);
                }
            }
        }
        app
    }
    fn persist() {
        let data = with(|a| {
            let seconds = a.time_mark.elapsed().as_secs();
            a.life.active_seconds = a.life.active_seconds.saturating_add(seconds);
            a.time_mark += std::time::Duration::from_secs(seconds);
            a.save_pending = false;
            (
                a.save_path.clone(),
                format!(
                    "{}\n{},{},{},{}\n{}\nU3|{}|{}|{}|{}\n{}\n{}\n",
                    a.game.encode(),
                    a.scale,
                    if a.global { 1 } else { 0 },
                    a.position.map(|p| p.0).unwrap_or(0),
                    a.position.map(|p| p.1).unwrap_or(0),
                    a.collection.encode(),
                    a.custom_skin.as_deref().unwrap_or(""),
                    a.custom_theme.as_deref().unwrap_or(""),
                    a.custom_hat.as_deref().unwrap_or(""),
                    a.atelier_unlocked
                        .iter()
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(","),
                    a.pet.encode(),
                    a.life.encode()
                ),
            )
        });
        if let Some((path, data)) = data {
            let result = (|| -> std::io::Result<()> {
                if let Some(parent) = path.parent() {
                    fs::create_dir_all(parent)?;
                }
                let tmp = path.with_extension("tmp");
                fs::write(&tmp, &data)?;
                fs::rename(tmp, &path)?;
                let settings = data.lines().nth(1).unwrap_or("");
                let settings_path = path.with_file_name("settings.txt");
                let settings_tmp = path.with_file_name("settings.tmp");
                fs::write(&settings_tmp, settings)?;
                fs::rename(settings_tmp, settings_path)
            })();
            with(|a| {
                a.save_error = result.is_err();
                a.dirty = result.is_err();
            });
        }
    }
    unsafe fn schedule_save(hwnd: HWND) {
        let start = with(|a| {
            a.dirty = true;
            if a.save_pending {
                false
            } else {
                a.save_pending = true;
                true
            }
        })
        .unwrap_or(false);
        if start {
            SetTimer(hwnd, SAVE, 2000, None);
        }
    }
    unsafe fn refresh_chests(hwnd: HWND) {
        let now = pixel_panel::now();
        let active = with(|a| {
            let available = a.collection.available(a.game.clicks);
            let mask = ((available >= 2000 && a.collection.next(false) <= now) as u8)
                | (((available >= 5000 && a.collection.next(true) <= now) as u8) << 1);
            let fresh = mask & !a.ready_mask;
            a.ready_mask = mask;
            if fresh != 0 && a.notice <= now {
                a.notice = now + 4;
                a.toast_start = Instant::now();
                a.reward = None;
                a.toast_text = if fresh & 2 != 0 {
                    "Редкий сундук готов".into()
                } else {
                    "Сундук готов".into()
                };
            }
            a.notice > now || a.collection.next(false) > now || a.collection.next(true) > now
        })
        .unwrap_or(false);
        let animating =
            with(|a| a.notice > now && a.toast_start.elapsed().as_millis() < 500).unwrap_or(false);
        if active {
            let delay = with(|a| {
                [a.notice, a.collection.next(false), a.collection.next(true)]
                    .into_iter()
                    .filter(|t| *t > now)
                    .map(|t| t.saturating_sub(now).saturating_mul(1000))
                    .min()
                    .unwrap_or(1000)
                    .min(u32::MAX as u64) as u32
            })
            .unwrap_or(1000);
            SetTimer(hwnd, HEADER, if animating { 125 } else { delay }, None);
        } else {
            KillTimer(hwnd, HEADER);
        }
    }
    unsafe fn draw(hwnd: HWND) -> bool {
        let frame = with(|a| {
            (
                a.scale,
                a.frames[a.pose].clone(),
                a.collection.available(a.game.clicks),
                [a.collection.next(false), a.collection.next(true)],
                a.theme_color(),
                a.notice,
                a.collection.equipped_decor,
                a.toast_text.clone(),
            )
        });
        let Some((scale, mut pixels, total, next, theme, notice, decor, toast)) = frame else {
            return false;
        };
        if with(|a| a.pet.kind == pawbit::pet::PetKind::Tappy).unwrap_or(false) {
            let pose = with(|a| a.pose).unwrap_or(0);
            pixels = pawbit::room::tappy(pixels, pose);
        }
        let now = pixel_panel::now();
        let remaining = [next[0].saturating_sub(now), next[1].saturating_sub(now)];
        let header = pawbit::ui::widget_header(remaining, theme, notice > now);
        // Keep the reward hidden during the roll; reveal it only in the result panel.
        if decor > 0 {
            // Accessories are head-worn items, not full-body overlays.
            // Draw the 24px catalog icon at 2/3 size and anchor it above Puff's tuft.
            let mut source = pawbit::ui::Surface::new(24, 24);
            source.icon(0, 0, decor as usize - 1, 1);
            let (left, top, size) = (64usize, 1usize, 16usize);
            for y in 0..size {
                for x in 0..size {
                    let color = source.pixels[(y * 24 / size) * 24 + x * 24 / size];
                    if color != 0 {
                        let target = (top + y) * art::WIDTH + left + x;
                        if target < pixels.len() {
                            pixels[target] = color;
                        }
                    }
                }
            }
        }
        if let Some(hat) = with(|a| {
            a.custom_hat
                .as_ref()
                .and_then(|id| {
                    a.catalog
                        .items
                        .iter()
                        .find(|i| &i.id == id && i.kind == PackType::Hat)
                })
                .map(sdk::render_hat)
        })
        .flatten()
        {
            for (p, overlay) in pixels.iter_mut().zip(hat) {
                if overlay != 0 {
                    *p = overlay;
                }
            }
        }
        let w = art::WIDTH * scale as usize;
        let h = (art::HEIGHT + art::COUNTER_HEIGHT + 26) * scale as usize;
        let mut counter = art::render_counter(total);
        for p in &mut counter {
            if *p == 0xff385661 {
                *p = theme;
            } else if *p == 0xff2b444e {
                *p = 0xff252b3b;
            }
        }
        let dc = CreateCompatibleDC(null_mut());
        if dc.is_null() {
            return false;
        }
        let mut info: BITMAPINFO = zeroed();
        info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = w as i32;
        info.bmiHeader.biHeight = -(h as i32);
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        info.bmiHeader.biCompression = BI_RGB;
        let mut bits: *mut c_void = null_mut();
        let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        if bitmap.is_null() || bits.is_null() {
            if !bitmap.is_null() {
                DeleteObject(bitmap);
            }
            DeleteDC(dc);
            return false;
        }
        let dst = std::slice::from_raw_parts_mut(bits as *mut u32, w * h);
        for y in 0..h {
            for x in 0..w {
                let sy = y / scale as usize;
                let sx = x / scale as usize;
                dst[y * w + x] = if sy < 26 {
                    header[sy * art::WIDTH + sx]
                } else if sy < 26 + art::HEIGHT {
                    pixels[(sy - 26) * art::WIDTH + sx]
                } else {
                    let cy = sy - 26 - art::HEIGHT;
                    if sx >= 128 && (2..16).contains(&cy) {
                        if cy == 2 || cy == 15 || sx == 128 || sx == 143 {
                            0xff252b3b
                        } else if (6..=11).contains(&cy)
                            && (132..140).contains(&sx)
                            && (cy == 6 || cy == 9 || cy == 11)
                        {
                            0xfff1deba
                        } else {
                            theme
                        }
                    } else {
                        counter[cy * art::WIDTH + sx]
                    }
                };
            }
        }
        let old = SelectObject(dc, bitmap);
        if notice > now && !toast.is_empty() {
            let font = CreateFontW(
                -10 * scale,
                0,
                0,
                0,
                FW_MEDIUM as i32,
                0,
                0,
                0,
                DEFAULT_CHARSET as u32,
                OUT_DEFAULT_PRECIS as u32,
                CLIP_DEFAULT_PRECIS as u32,
                NONANTIALIASED_QUALITY as u32,
                DEFAULT_PITCH as u32,
                wide("Segoe UI").as_ptr(),
            );
            let oldfont = if !font.is_null() {
                SelectObject(dc, font)
            } else {
                null_mut()
            };
            SetBkMode(dc, TRANSPARENT as i32);
            SetTextColor(dc, 0x00312b39);
            let label = wide(&toast.chars().take(19).collect::<String>());
            let slide =
                with(|a| 3u128.saturating_sub(a.toast_start.elapsed().as_millis() / 125) as i32)
                    .unwrap_or(0);
            TextOutW(
                dc,
                (38 + slide) * scale,
                6 * scale,
                label.as_ptr(),
                (label.len() - 1) as i32,
            );
            GdiFlush();
            for y in 0..26 * scale as usize {
                for x in 0..w {
                    if header[(y / scale as usize) * art::WIDTH + x / scale as usize] != 0 {
                        dst[y * w + x] |= 0xff000000;
                    }
                }
            }
            if !font.is_null() {
                SelectObject(dc, oldfont);
                DeleteObject(font);
            }
        }
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        let size = SIZE {
            cx: w as i32,
            cy: h as i32,
        };
        let src = POINT { x: 0, y: 0 };
        let ok = UpdateLayeredWindow(
            hwnd,
            null_mut(),
            null(),
            &size,
            dc,
            &src,
            0,
            &blend,
            ULW_ALPHA,
        ) != 0;
        SelectObject(dc, old);
        DeleteObject(bitmap);
        DeleteDC(dc);
        ok
    }
    unsafe fn tap(hwnd: HWND) {
        let waking = with(|a| {
            a.game.tap();
            a.pet.advance(pixel_panel::now());
            a.pet.interact(Interaction::Pet);
            a.life.observe(a.game.clicks, &a.pet);
            let now = Instant::now();
            a.recent_taps
                .retain(|tap| now.duration_since(*tap) <= ACTIVITY_WINDOW);
            a.recent_taps.push(now);
            let waking = a.pose == 3;
            // Alternate paws on successive input events, including keyboard events.
            a.next_right = !a.next_right;
            a.pose = if a.next_right { 1 } else { 2 };
            a.last = now;
            waking
        })
        .unwrap_or(false);
        refresh_chests(hwnd);
        draw(hwnd);
        SetTimer(hwnd, ANIM, 30, None);
        if waking {
            SetTimer(hwnd, SLEEP, 30000, None);
        }
        schedule_save(hwnd);
    }
    unsafe extern "system" fn keyboard_hook(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
        if code >= 0 {
            let msg = w as u32;
            if matches!(msg, WM_KEYDOWN | WM_SYSKEYDOWN | WM_KEYUP | WM_SYSKEYUP) {
                let info = &*(l as *const KBDLLHOOKSTRUCT);
                let key = info.vkCode as usize;
                if key < 256 {
                    let down = matches!(msg, WM_KEYDOWN | WM_SYSKEYDOWN);
                    let mut pressed = false;
                    with(|a| {
                        pressed = down && !a.held_keys[key];
                        a.held_keys[key] = down;
                    });
                    if pressed {
                        let hwnd = GLOBAL_HWND.load(Ordering::Relaxed) as HWND;
                        if !hwnd.is_null() && with(|a| a.global).unwrap_or(false) {
                            tap(hwnd);
                        }
                    }
                }
            }
        }
        CallNextHookEx(KEYBOARD_HOOK.load(Ordering::Relaxed) as HHOOK, code, w, l)
    }
    unsafe extern "system" fn mouse_hook(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
        if code >= 0 {
            let msg = w as u32;
            let info = &*(l as *const MSLLHOOKSTRUCT);
            let button = match msg {
                WM_LBUTTONDOWN | WM_LBUTTONUP => Some(0),
                WM_RBUTTONDOWN | WM_RBUTTONUP => Some(1),
                WM_MBUTTONDOWN | WM_MBUTTONUP => Some(2),
                WM_XBUTTONDOWN | WM_XBUTTONUP => {
                    Some(if (info.mouseData >> 16) as u16 == XBUTTON1 {
                        3
                    } else {
                        4
                    })
                }
                _ => None,
            };
            if let Some(index) = button {
                let down = matches!(
                    msg,
                    WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN | WM_XBUTTONDOWN
                );
                let mut pressed = false;
                with(|a| {
                    pressed = down && !a.held_mouse[index];
                    a.held_mouse[index] = down;
                });
                if pressed {
                    let hwnd = GLOBAL_HWND.load(Ordering::Relaxed) as HWND;
                    if !hwnd.is_null() && with(|a| a.global).unwrap_or(false) {
                        tap(hwnd);
                    }
                }
            }
        }
        CallNextHookEx(MOUSE_HOOK.load(Ordering::Relaxed) as HHOOK, code, w, l)
    }
    /// Low-level hooks receive every global input event, including clicks shorter than a polling interval.
    unsafe fn register_input(hwnd: HWND, enable: bool) -> bool {
        if enable {
            GLOBAL_HWND.store(hwnd as isize, Ordering::Relaxed);
            let module = GetModuleHandleW(null());
            let keyboard = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_hook), module, 0);
            if keyboard.is_null() {
                GLOBAL_HWND.store(0, Ordering::Relaxed);
                return false;
            }
            KEYBOARD_HOOK.store(keyboard as isize, Ordering::Relaxed);
            let mouse = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_hook), module, 0);
            if mouse.is_null() {
                UnhookWindowsHookEx(keyboard);
                KEYBOARD_HOOK.store(0, Ordering::Relaxed);
                GLOBAL_HWND.store(0, Ordering::Relaxed);
                return false;
            }
            MOUSE_HOOK.store(mouse as isize, Ordering::Relaxed);
            true
        } else {
            let keyboard = KEYBOARD_HOOK.swap(0, Ordering::Relaxed) as HHOOK;
            let mouse = MOUSE_HOOK.swap(0, Ordering::Relaxed) as HHOOK;
            if !keyboard.is_null() {
                UnhookWindowsHookEx(keyboard);
            }
            if !mouse.is_null() {
                UnhookWindowsHookEx(mouse);
            }
            GLOBAL_HWND.store(0, Ordering::Relaxed);
            with(|a| {
                a.held_keys.fill(false);
                a.held_mouse.fill(false);
            });
            true
        }
    }
    unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        match msg {
            tray::CALLBACK => {
                match l as u32 {
                    WM_LBUTTONUP => {
                        if IsWindowVisible(hwnd) != 0 {
                            ShowWindow(hwnd, SW_HIDE);
                        } else {
                            ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                        }
                    }
                    WM_RBUTTONUP => match tray::menu(hwnd) {
                        tray::TOGGLE => {
                            if IsWindowVisible(hwnd) != 0 {
                                ShowWindow(hwnd, SW_HIDE);
                            } else {
                                ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                            }
                        }
                        tray::SETTINGS => {
                            ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                            pixel_panel::open(hwnd, 5);
                        }
                        tray::CHECK => updater::check(true),
                        tray::AUTO => updater::toggle(),
                        tray::INSTALL => updater::toggle_install(),
                        tray::EXIT => {
                            DestroyWindow(hwnd);
                        }
                        _ => {}
                    },
                    _ => {}
                }
                0
            }
            WM_LBUTTONDOWN => {
                let scale = with(|a| a.scale).unwrap_or(2);
                let x = (l as u16 as i16 as i32) / scale;
                let y = ((l >> 16) as u16 as i16 as i32) / scale;
                if y < 26 {
                    pixel_panel::open(hwnd, 4);
                    return 0;
                }
                if y >= 26 + art::HEIGHT as i32 && x >= 128 {
                    pixel_panel::toggle(hwnd);
                    return 0;
                }
                let mut cursor: POINT = zeroed();
                let mut rect: RECT = zeroed();
                GetCursorPos(&mut cursor);
                GetWindowRect(hwnd, &mut rect);
                with(|a| {
                    a.drag = Some(Drag {
                        cursor,
                        origin: rect,
                        moved: false,
                    })
                });
                SetCapture(hwnd);
                0
            }
            WM_MOUSEMOVE => {
                if !with(|a| a.drag.is_some()).unwrap_or(false) {
                    return 0;
                }
                let mut pt: POINT = zeroed();
                GetCursorPos(&mut pt);
                let pos = with(|a| {
                    let d = a.drag.as_mut()?;
                    let dx = pt.x - d.cursor.x;
                    let dy = pt.y - d.cursor.y;
                    if dx.abs() >= 4 || dy.abs() >= 4 {
                        d.moved = true;
                    }
                    if d.moved {
                        Some((d.origin.left + dx, d.origin.top + dy))
                    } else {
                        None
                    }
                })
                .flatten();
                if let Some((x, y)) = pos {
                    SetWindowPos(
                        hwnd,
                        null_mut(),
                        x,
                        y,
                        0,
                        0,
                        SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                    );
                    pixel_panel::reposition(hwnd);
                }
                0
            }
            WM_LBUTTONUP => {
                let drag = with(|a| a.drag.take()).flatten();
                ReleaseCapture();
                if let Some(d) = drag {
                    if d.moved {
                        let mut rect: RECT = zeroed();
                        GetWindowRect(hwnd, &mut rect);
                        with(|a| a.position = Some((rect.left, rect.top)));
                        schedule_save(hwnd);
                    } else if !with(|a| a.global).unwrap_or(true) {
                        tap(hwnd);
                    }
                }
                0
            }
            WM_CAPTURECHANGED => {
                with(|a| {
                    a.drag = None;
                });
                0
            }
            WM_RBUTTONUP => {
                if !with(|a| a.global).unwrap_or(true) {
                    tap(hwnd);
                }
                pixel_panel::toggle(hwnd);
                0
            }
            WM_KEYDOWN | WM_SYSKEYDOWN if !with(|a| a.global).unwrap_or(true) => {
                if l & (1 << 30) == 0 {
                    tap(hwnd);
                }
                0
            }
            WM_TIMER => {
                match w {
                    HEADER => {
                        refresh_chests(hwnd);
                        draw(hwnd);
                    }
                    ANIM => {
                        let finish = with(|a| {
                            let elapsed = a.last.elapsed().as_millis();
                            if elapsed >= 110 { a.pose = 0; }
                            else if elapsed >= 50 { a.pose = 7; }
                            a.pose == 0
                        })
                        .unwrap_or(true);
                        if finish {
                            KillTimer(hwnd, ANIM);
                        } else {
                            SetTimer(hwnd, ANIM, 30, None);
                        }
                        draw(hwnd);
                    }
                    SAVE => {
                        KillTimer(hwnd, SAVE);
                        persist();
                    }
                    TIME => persist(),
                    SLEEP => {
                        KillTimer(hwnd, SLEEP);
                        let remaining =
                            with(|a| 30000u128.saturating_sub(a.last.elapsed().as_millis()))
                                .unwrap_or(0);
                        if remaining > 0 {
                            SetTimer(hwnd, SLEEP, remaining as u32, None);
                        } else {
                            with(|a| a.pose = 3);
                            draw(hwnd);
                        }
                    }
                    _ => {}
                }
                0
            }
            WM_CLOSE => {
                DestroyWindow(hwnd);
                0
            }
            WM_DESTROY => {
                tray::remove(hwnd);
                KillTimer(hwnd, ANIM);
                KillTimer(hwnd, SAVE);
                KillTimer(hwnd, SLEEP);
                KillTimer(hwnd, HEADER);
                KillTimer(hwnd, TIME);
                if with(|a| a.global).unwrap_or(false) {
                    register_input(hwnd, false);
                }
                persist();
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(hwnd, msg, w, l),
        }
    }
    #[test]
    #[ignore = "requires an interactive Windows desktop"]
    fn layered_window_smoke() {
        unsafe {
            let class = wide("PawbitLayeredSmokeTest");
            let instance = GetModuleHandleW(null());
            let mut wc: WNDCLASSEXW = zeroed();
            wc.cbSize = size_of::<WNDCLASSEXW>() as u32;
            wc.lpfnWndProc = Some(DefWindowProcW);
            wc.hInstance = instance;
            wc.lpszClassName = class.as_ptr();
            assert_ne!(RegisterClassExW(&wc), 0);
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED,
                class.as_ptr(),
                class.as_ptr(),
                WS_POPUP,
                10,
                10,
                288,
                224,
                null_mut(),
                null_mut(),
                instance,
                null(),
            );
            assert!(!hwnd.is_null());
            APP.with(|a| *a.borrow_mut() = Some(load()));
            let rendered = draw(hwnd);
            let panel_ok = pixel_panel::smoke(hwnd);
            DestroyWindow(hwnd);
            UnregisterClassW(class.as_ptr(), instance);
            APP.with(|a| *a.borrow_mut() = None);
            assert!(rendered, "UpdateLayeredWindow failed");
            assert!(panel_ok, "Control panel creation failed");
        }
    }

    #[test]
    #[ignore = "opens a temporary visual preview on an interactive desktop"]
    fn visual_preview() {
        use std::{thread, time::Duration};
        unsafe {
            let class = wide("PawbitVisualPreview");
            let instance = GetModuleHandleW(null());
            let mut wc: WNDCLASSEXW = zeroed();
            wc.cbSize = size_of::<WNDCLASSEXW>() as u32;
            wc.lpfnWndProc = Some(DefWindowProcW);
            wc.hInstance = instance;
            wc.lpszClassName = class.as_ptr();
            assert_ne!(RegisterClassExW(&wc), 0);
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_NOACTIVATE,
                class.as_ptr(),
                class.as_ptr(),
                WS_POPUP,
                GetSystemMetrics(SM_CXSCREEN) / 2 - 180,
                GetSystemMetrics(SM_CYSCREEN) / 2 - 90,
                144,
                156,
                null_mut(),
                null_mut(),
                instance,
                null(),
            );
            assert!(!hwnd.is_null());
            APP.with(|a| *a.borrow_mut() = Some(load()));
            with(|a| {
                a.scale = 1;
                a.pose = 0;
                a.game = Game::default();
                a.game.clicks = 7200;
                a.collection = Collection::default();
                a.custom_skin = None;
                a.custom_hat = None;
                a.custom_theme = None;
                a.frames = frames(0, 0);
            });
            assert!(draw(hwnd));
            ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            pixel_panel::open(hwnd, 1);
            let seconds = if std::env::var_os("PAWBIT_PREVIEW_DUMP").is_some() {
                1
            } else {
                30
            };
            let end = Instant::now() + Duration::from_secs(seconds);
            let mut msg: MSG = zeroed();
            while Instant::now() < end {
                while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                thread::sleep(Duration::from_millis(20));
            }
            pixel_panel::toggle(hwnd);
            DestroyWindow(hwnd);
            UnregisterClassW(class.as_ptr(), instance);
            APP.with(|a| *a.borrow_mut() = None);
        }
    }

    #[test]
    #[ignore = "timed benchmark, requires a Windows desktop"]
    fn energy_benchmark() {
        use std::{thread, time::Duration};
        use windows_sys::Win32::Foundation::FILETIME;
        use windows_sys::Win32::System::ProcessStatus::{
            GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS,
        };
        use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};
        unsafe fn cpu_ticks() -> u64 {
            let (mut c, mut e, mut k, mut u): (FILETIME, FILETIME, FILETIME, FILETIME) = zeroed();
            assert_ne!(
                GetProcessTimes(GetCurrentProcess(), &mut c, &mut e, &mut k, &mut u),
                0
            );
            let ticks = |f: FILETIME| ((f.dwHighDateTime as u64) << 32) | f.dwLowDateTime as u64;
            ticks(k) + ticks(u)
        }
        unsafe {
            let class = wide("PawbitEnergyBenchmark");
            let instance = GetModuleHandleW(null());
            let mut wc: WNDCLASSEXW = zeroed();
            wc.cbSize = size_of::<WNDCLASSEXW>() as u32;
            wc.lpfnWndProc = Some(DefWindowProcW);
            wc.hInstance = instance;
            wc.lpszClassName = class.as_ptr();
            assert_ne!(RegisterClassExW(&wc), 0);
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED,
                class.as_ptr(),
                class.as_ptr(),
                WS_POPUP,
                10,
                10,
                288,
                224,
                null_mut(),
                null_mut(),
                instance,
                null(),
            );
            assert!(!hwnd.is_null());
            APP.with(|a| *a.borrow_mut() = Some(load()));
            assert!(draw(hwnd));
            let mut memory: PROCESS_MEMORY_COUNTERS = zeroed();
            memory.cb = size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
            assert_ne!(
                GetProcessMemoryInfo(GetCurrentProcess(), &mut memory, memory.cb),
                0
            );
            let start = Instant::now();
            let cpu = cpu_ticks();
            thread::sleep(Duration::from_secs(10));
            let idle_cpu = (cpu_ticks() - cpu) as f64 / 10000.0;
            println!(
                "idle: wall_ms={:.1} cpu_ms={:.2} working_set_mib={:.2}",
                start.elapsed().as_secs_f64() * 1000.0,
                idle_cpu,
                memory.WorkingSetSize as f64 / 1048576.0
            );
            let start = Instant::now();
            let cpu = cpu_ticks();
            for i in 0..100 {
                with(|a| {
                    a.game.tap();
                    a.pose = 1 + i % 2;
                });
                assert!(draw(hwnd));
                thread::sleep(Duration::from_millis(100));
            }
            let active_cpu = (cpu_ticks() - cpu) as f64 / 10000.0;
            println!(
                "active_10fps: wall_ms={:.1} cpu_ms={:.2} frames=100",
                start.elapsed().as_secs_f64() * 1000.0,
                active_cpu
            );
            DestroyWindow(hwnd);
            UnregisterClassW(class.as_ptr(), instance);
            APP.with(|a| *a.borrow_mut() = None);
        }
    }

    pub fn run() {
        unsafe {
            SetProcessDPIAware();
            let class = wide(CLASS);
            let title = wide("Pawbit");
            if !FindWindowW(class.as_ptr(), null()).is_null() {
                MessageBoxW(
                    null_mut(),
                    wide("Pawbit уже запущен.").as_ptr(),
                    title.as_ptr(),
                    MB_OK | MB_ICONINFORMATION,
                );
                return;
            }
            let instance = GetModuleHandleW(null());
            let mut wc: WNDCLASSEXW = zeroed();
            wc.cbSize = size_of::<WNDCLASSEXW>() as u32;
            wc.lpfnWndProc = Some(wndproc);
            wc.hInstance = instance;
            wc.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
            wc.lpszClassName = class.as_ptr();
            if RegisterClassExW(&wc) == 0 {
                return;
            }
            pawbit::storage::prepare();
            let app = load();
            let first_run = !app.save_path.exists();
            let scale = app.scale;
            let width = art::WIDTH as i32 * scale;
            let height = (26 + art::HEIGHT + art::COUNTER_HEIGHT) as i32 * scale;
            let default = (
                (GetSystemMetrics(SM_CXSCREEN) - width - 32).max(0),
                (GetSystemMetrics(SM_CYSCREEN) - height - 80).max(0),
            );
            let (x, y) = app.position.unwrap_or(default);
            APP.with(|a| *a.borrow_mut() = Some(app));
            with(|a| a.position = Some((x, y)));
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
                class.as_ptr(),
                title.as_ptr(),
                WS_POPUP,
                x,
                y,
                width,
                height,
                null_mut(),
                null_mut(),
                instance,
                null(),
            );
            if hwnd.is_null() {
                return;
            }
            let tray_icon = tray::add(hwnd);
            if first_run {
                let answer = MessageBoxW(hwnd, wide("Пуф может реагировать на нажатия клавиш и кнопок мыши во всех приложениях.\n\nPawbit считает только общее число нажатий. Коды клавиш, текст и координаты не сохраняются. Режим можно изменить в меню правой кнопки мыши.\n\nВключить общий ввод?").as_ptr(),
                    title.as_ptr(), MB_YESNO | MB_ICONINFORMATION);
                with(|a| a.global = answer == IDYES);
                persist();
            }
            let global = with(|a| a.global).unwrap_or(false);
            if global && !register_input(hwnd, true) {
                with(|a| a.global = false);
                persist();
                MessageBoxW(
                    hwnd,
                    wide("Общий ввод недоступен. Пуф будет реагировать на нажатия в своём окне.")
                        .as_ptr(),
                    title.as_ptr(),
                    MB_OK | MB_ICONWARNING,
                );
            }
            refresh_chests(hwnd);
            draw(hwnd);
            ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            updater::check(false);
            SetTimer(hwnd, SLEEP, 30000, None);
            SetTimer(hwnd, TIME, 60000, None);
            let mut msg: MSG = zeroed();
            loop {
                let result = GetMessageW(&mut msg, null_mut(), 0, 0);
                if result <= 0 {
                    break;
                }
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            if !tray_icon.is_null() {
                DestroyIcon(tray_icon);
            }
        }
    }
}
#[cfg(target_os = "windows")]
fn main() {
    desktop::run();
}
#[cfg(not(target_os = "windows"))]
fn main() {
    eprintln!("Pawbit desktop currently requires Windows 10 or 11.");
}
