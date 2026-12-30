//! GTK desktop companion for Linux. X11 input is counted as edges only.
#![cfg_attr(not(target_os = "linux"), allow(dead_code))]
#[cfg(not(target_os = "linux"))]
fn main() {}
#[cfg(target_os = "linux")]
fn main() {
    unsafe {
        linux::run();
    }
}

#[cfg(target_os = "linux")]
#[path = "../linux_update.rs"]
mod linux_update;
#[cfg(target_os = "linux")]
mod linux {
    use pawbit::{
        art,
        collection::{Collection, Kind},
        game::Game,
        life::Life,
        pet::{Interaction, PetKind, PetState},
        sdk::{self, Type},
        storage,
        ui::Surface,
    };
    use std::{
        cell::RefCell,
        collections::HashSet,
        ffi::{c_void, CString},
        fs,
        ptr::{null, null_mut},
        rc::Rc,
        time::{Duration, Instant, SystemTime, UNIX_EPOCH},
    };

    type P = *mut c_void;
    type I = i32;
    type U = u32;
    #[link(name = "gtk-3")]
    extern "C" {
        fn gtk_init_check(a: P, b: P) -> I;
        fn gtk_window_new(t: I) -> P;
        fn gtk_window_set_title(w: P, t: *const i8);
        fn gtk_window_set_decorated(w: P, v: I);
        fn gtk_window_set_keep_above(w: P, v: I);
        fn gtk_window_set_resizable(w: P, v: I);
        fn gtk_window_set_skip_taskbar_hint(w: P, v: I);
        fn gtk_window_get_size(w: P, x: *mut I, y: *mut I);
        fn gtk_window_set_position(w: P, p: I);
        fn gtk_window_move(w: P, x: I, y: I);
        fn gtk_window_get_position(w: P, x: *mut I, y: *mut I);
        fn gtk_window_begin_move_drag(w: P, b: I, x: I, y: I, t: U);
        fn gtk_widget_set_app_paintable(w: P, v: I);
        fn gtk_widget_get_screen(w: P) -> P;
        fn gtk_widget_set_visual(w: P, v: P);
        fn gtk_widget_get_allocated_width(w: P) -> I;
        fn gtk_widget_get_allocated_height(w: P) -> I;
        fn gtk_widget_set_size_request(w: P, x: I, y: I);
        fn gtk_widget_show_all(w: P);
        fn gtk_widget_hide(w: P);
        fn gtk_widget_destroy(w: P);
        fn gtk_widget_queue_draw(w: P);
        fn gtk_widget_add_events(w: P, e: I);
        fn gtk_widget_get_style_context(w: P) -> P;
        fn gtk_style_context_add_class(c: P, n: *const i8);
        fn gtk_container_add(c: P, w: P);
        fn gtk_bin_get_child(w: P) -> P;
        fn gtk_box_new(o: I, s: I) -> P;
        fn gtk_box_pack_start(b: P, w: P, e: I, f: I, p: U);
        fn gtk_label_new(t: *const i8) -> P;
        fn gtk_label_set_xalign(w: P, x: f32);
        fn gtk_button_new_with_label(t: *const i8) -> P;
        fn gtk_button_new() -> P;
        fn gtk_drawing_area_new() -> P;
        fn gtk_image_new_from_pixbuf(p: P) -> P;
        fn gtk_scrolled_window_new(a: P, b: P) -> P;
        fn gtk_scrolled_window_set_policy(w: P, h: I, v: I);
        fn gtk_dialog_new() -> P;
        fn gtk_dialog_get_content_area(w: P) -> P;
        fn gtk_dialog_add_button(w: P, t: *const i8, r: I) -> P;
        fn gtk_dialog_run(w: P) -> I;
        fn gtk_entry_new() -> P;
        fn gtk_entry_get_text(w: P) -> *const i8;
        fn gtk_window_set_transient_for(w: P, p: P);
        fn gtk_window_set_modal(w: P, v: I);
        fn gtk_css_provider_new() -> P;
        fn gtk_css_provider_load_from_data(p: P, s: *const i8, n: isize, e: P) -> I;
        fn gtk_style_context_add_provider_for_screen(s: P, p: P, priority: U);
        fn gtk_status_icon_new_from_icon_name(s: *const i8) -> P;
        fn gtk_status_icon_set_visible(s: P, v: I);
        fn gtk_status_icon_set_tooltip_text(s: P, t: *const i8);
        fn gtk_main();
        fn gtk_main_quit();
    }
    #[link(name = "gdk-3")]
    extern "C" {
        fn gdk_screen_get_rgba_visual(s: P) -> P;
        fn gdk_event_get_button(e: P, b: *mut U) -> I;
        fn gdk_event_get_coords(e: P, x: *mut f64, y: *mut f64) -> I;
        fn gdk_event_get_root_coords(e: P, x: *mut f64, y: *mut f64) -> I;
        fn gdk_event_get_time(e: P) -> U;
        fn gdk_screen_get_width(s: P) -> I;
        fn gdk_screen_get_height(s: P) -> I;
    }
    #[link(name = "gdk_pixbuf-2.0")]
    extern "C" {
        fn gdk_pixbuf_new(c: I, a: I, b: I, w: I, h: I) -> P;
        fn gdk_pixbuf_get_pixels(p: P) -> *mut u8;
        fn gdk_pixbuf_get_rowstride(p: P) -> I;
    }
    #[link(name = "gobject-2.0")]
    extern "C" {
        fn g_signal_connect_data(
            o: P,
            s: *const i8,
            cb: Option<unsafe extern "C" fn()>,
            d: P,
            destroy: Option<unsafe extern "C" fn(P, P)>,
            flags: U,
        ) -> usize;
        fn g_object_unref(o: P);
    }
    #[link(name = "glib-2.0")]
    extern "C" {
        fn g_timeout_add(ms: U, f: Option<unsafe extern "C" fn(P) -> I>, d: P) -> U;
    }
    #[link(name = "cairo")]
    extern "C" {
        fn cairo_save(c: P);
        fn cairo_restore(c: P);
        fn cairo_scale(c: P, x: f64, y: f64);
        fn cairo_set_operator(c: P, o: I);
        fn cairo_set_source_rgba(c: P, r: f64, g: f64, b: f64, a: f64);
        fn cairo_paint(c: P);
        fn cairo_set_source_surface(c: P, s: P, x: f64, y: f64);
        fn cairo_image_surface_create_for_data(d: *mut u8, f: I, w: I, h: I, stride: I) -> P;
        fn cairo_surface_destroy(s: P);
    }
    #[link(name = "X11")]
    extern "C" {
        fn XOpenDisplay(s: *const i8) -> P;
        fn XDefaultRootWindow(d: P) -> usize;
        fn XQueryKeymap(d: P, k: *mut i8) -> I;
        fn XQueryPointer(
            d: P,
            w: usize,
            r: *mut usize,
            c: *mut usize,
            rx: *mut I,
            ry: *mut I,
            x: *mut I,
            y: *mut I,
            m: *mut U,
        ) -> I;
        fn XCloseDisplay(d: P) -> I;
    }
    fn cs(s: &str) -> CString {
        CString::new(s.replace('\0', " ")).unwrap()
    }
    unsafe fn signal(
        o: P,
        name: &str,
        cb: *const (),
        data: P,
        drop: Option<unsafe extern "C" fn(P, P)>,
    ) {
        g_signal_connect_data(
            o,
            cs(name).as_ptr(),
            Some(std::mem::transmute(cb)),
            data,
            drop,
            0,
        );
    }
    unsafe fn class(w: P, n: &str) {
        gtk_style_context_add_class(gtk_widget_get_style_context(w), cs(n).as_ptr());
    }
    unsafe fn label(s: &str, cl: &str) -> P {
        let w = gtk_label_new(cs(s).as_ptr());
        gtk_label_set_xalign(w, 0.0);
        if !cl.is_empty() {
            class(w, cl);
        }
        w
    }
    unsafe fn pack(b: P, w: P, expand: bool) {
        gtk_box_pack_start(b, w, expand as I, expand as I, 0);
    }
    unsafe fn box_new(vertical: bool, spacing: I) -> P {
        gtk_box_new(vertical as I, spacing)
    }
    type Callback = Rc<dyn Fn()>;
    unsafe extern "C" fn clicked(_: P, d: P) {
        let f = (*(d as *const Callback)).clone();
        f();
    }
    unsafe extern "C" fn drop_cb(d: P, _: P) {
        drop(Box::from_raw(d as *mut Callback));
    }
    unsafe fn connect_button(w: P, f: impl Fn() + 'static) {
        let d = Box::into_raw(Box::new(Rc::new(f) as Callback)) as P;
        signal(w, "clicked", clicked as *const (), d, Some(drop_cb));
    }
    unsafe fn button(s: &str, f: impl Fn() + 'static) -> P {
        let w = gtk_button_new_with_label(cs(s).as_ptr());
        connect_button(w, f);
        w
    }
    unsafe fn image(pixels: &[u32], w: usize, h: usize) -> P {
        let p = gdk_pixbuf_new(0, 1, 8, w as I, h as I);
        if p.is_null() {
            return label("", "");
        }
        let data = gdk_pixbuf_get_pixels(p);
        let stride = gdk_pixbuf_get_rowstride(p) as usize;
        for y in 0..h {
            for x in 0..w {
                let v = pixels[y * w + x];
                let q = data.add(y * stride + x * 4);
                *q = (v >> 16) as u8;
                *q.add(1) = (v >> 8) as u8;
                *q.add(2) = v as u8;
                *q.add(3) = (v >> 24) as u8;
            }
        }
        let img = gtk_image_new_from_pixbuf(p);
        g_object_unref(p);
        img
    }
    fn now() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
    }
    struct App {
        win: P,
        area: P,
        menu: P,
        css: P,
        display: P,
        root: usize,
        game: Game,
        coll: Collection,
        pet: PetState,
        life: Life,
        catalog: sdk::Catalog,
        unlocked: HashSet<String>,
        skin: Option<String>,
        hat: Option<String>,
        theme: Option<String>,
        page: usize,
        offset: usize,
        pose: usize,
        side: bool,
        last: Instant,
        mark: Instant,
        keys: [u8; 32],
        mouse: U,
        scale: I,
        global: bool,
        message: String,
        auto_update: bool,
        update: Option<std::sync::mpsc::Receiver<Result<Option<std::path::PathBuf>, String>>>,
    }
    thread_local! { static APP:RefCell<Option<App>>=const {RefCell::new(None)}; }
    fn with<R>(f: impl FnOnce(&mut App) -> R) -> R {
        APP.with(|a| f(a.borrow_mut().as_mut().unwrap()))
    }
    impl App {
        fn pixels(&self) -> Vec<u32> {
            let mut p = self
                .skin
                .as_ref()
                .and_then(|id| self.catalog.items.iter().find(|i| &i.id == id))
                .map(|i| sdk::render_item(i, self.pose))
                .unwrap_or_else(|| art::render(self.game.skin, self.pose));
            if self.pet.kind == PetKind::Tappy {
                p = pawbit::room::tappy(p, self.pose);
            }
            let hat = self
                .hat
                .as_ref()
                .and_then(|id| self.catalog.items.iter().find(|i| &i.id == id))
                .map(sdk::render_hat)
                .or_else(|| {
                    if self.coll.equipped_decor > 0 {
                        Some(art::render_decor_asset(
                            self.coll.equipped_decor as usize - 1,
                        ))
                    } else {
                        None
                    }
                });
            if let Some(h) = hat {
                for (a, b) in p.iter_mut().zip(h) {
                    if b != 0 {
                        *a = b;
                    }
                }
            }
            p
        }
        fn tap(&mut self, n: u64) {
            self.game.clicks = self.game.clicks.saturating_add(n);
            self.pet.advance(now());
            self.pet.interact(Interaction::Pet);
            self.life.observe(self.game.clicks, &self.pet);
            self.side = if n % 2 == 1 { !self.side } else { self.side };
            self.pose = if self.side { 1 } else { 2 };
            self.last = Instant::now();
        }
        fn save(&mut self) {
            let seconds = self.mark.elapsed().as_secs();
            self.life.active_seconds = self.life.active_seconds.saturating_add(seconds);
            self.mark += Duration::from_secs(seconds);
            let ids = self.unlocked.iter().cloned().collect::<Vec<_>>().join(",");
            let data = format!(
                "{}\n{}\n{}\n{}\nU3|{}|{}|{}|{}\n",
                self.game.encode(),
                self.coll.encode(),
                self.pet.encode(),
                self.life.encode(),
                self.skin.as_deref().unwrap_or(""),
                self.theme.as_deref().unwrap_or(""),
                self.hat.as_deref().unwrap_or(""),
                ids
            );
            let _ = fs::create_dir_all(storage::root());
            let _ = fs::write(storage::root().join("save.txt"), data);
            let _ = fs::write(
                storage::root().join("desktop-settings.txt"),
                format!("{},{}", self.scale, self.global as u8),
            );
        }
    }
    unsafe extern "C" fn draw(_: P, cr: P, _: P) -> I {
        let (mut pixels, count, scale) = with(|a| (a.pixels(), a.game.clicks, a.scale));
        pixels.extend(art::render_counter(count));
        cairo_save(cr);
        cairo_set_operator(cr, 1);
        cairo_set_source_rgba(cr, 0., 0., 0., 0.);
        cairo_paint(cr);
        cairo_set_operator(cr, 2);
        cairo_scale(cr, scale as f64, scale as f64);
        let surf = cairo_image_surface_create_for_data(
            pixels.as_mut_ptr() as *mut u8,
            0,
            144,
            130,
            144 * 4,
        );
        cairo_set_source_surface(cr, surf, 0., 0.);
        cairo_paint(cr);
        cairo_surface_destroy(surf);
        // The compact menu button sits beside the counter.
        cairo_set_source_rgba(cr, 0.58, 0.45, 0.95, 1.);
        // Draw the button from a small raster surface.
        let mut b = vec![0xff7059b8u32; 14 * 14];
        for y in [4usize, 7, 10] {
            for x in 3..11 {
                b[y * 14 + x] = 0xfff0e9ff;
            }
        }
        let surf = cairo_image_surface_create_for_data(b.as_mut_ptr() as *mut u8, 0, 14, 14, 56);
        cairo_set_source_surface(cr, surf, 129., 114.);
        cairo_paint(cr);
        cairo_surface_destroy(surf);
        cairo_restore(cr);
        0
    }
    unsafe extern "C" fn press(_: P, e: P, _: P) -> I {
        let (mut b, mut x, mut y) = (0, 0., 0.);
        gdk_event_get_button(e, &mut b);
        gdk_event_get_coords(e, &mut x, &mut y);
        let scale = with(|a| a.scale) as f64;
        if b == 3 || y >= 112. * scale {
            toggle_menu();
            return 1;
        }
        if b == 1 {
            let local = with(|a| a.display.is_null() || !a.global);
            if local {
                with(|a| a.tap(1));
                gtk_widget_queue_draw(with(|a| a.area));
            }
            let (mut rx, mut ry) = (0., 0.);
            gdk_event_get_root_coords(e, &mut rx, &mut ry);
            gtk_window_begin_move_drag(with(|a| a.win), 1, rx as I, ry as I, gdk_event_get_time(e));
        }
        1
    }
    unsafe extern "C" fn close_menu(w: P, _: P, _: P) -> I {
        gtk_widget_hide(w);
        1
    }
    unsafe extern "C" fn tray_click(_: P, _: P) {
        toggle_menu();
    }
    unsafe fn toggle_menu() {
        let menu = with(|a| a.menu);
        // Visibility is tracked explicitly by the menu's mapping state.
        extern "C" {
            fn gtk_widget_get_visible(w: P) -> I;
        }
        if gtk_widget_get_visible(menu) != 0 {
            gtk_widget_hide(menu);
        } else {
            rebuild();
            gtk_widget_show_all(menu);
            let win = with(|a| a.win);
            let (mut x, mut y, mut w, mut h) = (0, 0, 0, 0);
            gtk_window_get_position(win, &mut x, &mut y);
            gtk_window_get_size(menu, &mut w, &mut h);
            let screen = gtk_widget_get_screen(win);
            let sw = gdk_screen_get_width(screen);
            let sh = gdk_screen_get_height(screen);
            let pw = 144 * with(|a| a.scale);
            let right = x + pw + 8;
            let left = x - w - 8;
            let px = if right + w <= sw { right } else { left };
            gtk_window_move(
                menu,
                px.clamp(0, (sw - w).max(0)),
                (y + 130 * with(|a| a.scale) - h).clamp(0, (sh - h).max(0)),
            );
        }
    }
    fn change(page: usize, offset: usize) {
        with(|a| {
            a.page = page;
            a.offset = offset;
        });
        unsafe {
            rebuild();
        }
    }
    fn mutate(f: impl FnOnce(&mut App)) {
        with(|a| {
            f(a);
            a.save();
        });
        unsafe {
            gtk_widget_queue_draw(with(|a| a.area));
            rebuild();
        }
    }
    unsafe fn add_task(weekly: bool) {
        let dialog = gtk_dialog_new();
        gtk_window_set_title(dialog, cs("Новое задание").as_ptr());
        gtk_window_set_transient_for(dialog, with(|a| a.menu));
        gtk_window_set_modal(dialog, 1);
        let entry = gtk_entry_new();
        gtk_container_add(gtk_dialog_get_content_area(dialog), entry);
        gtk_dialog_add_button(dialog, cs("Отмена").as_ptr(), -6);
        gtk_dialog_add_button(dialog, cs("Добавить").as_ptr(), -3);
        gtk_widget_show_all(dialog);
        let response = gtk_dialog_run(dialog);
        let title = if response == -3 {
            std::ffi::CStr::from_ptr(gtk_entry_get_text(entry))
                .to_string_lossy()
                .into_owned()
        } else {
            String::new()
        };
        gtk_widget_destroy(dialog);
        if !title.is_empty() {
            mutate(|a| {
                a.life
                    .add_task(&title, weekly, if weekly { 200 } else { 50 });
            });
        }
    }
    const NAMES: [&str; 8] = [
        "Магазин",
        "Скины",
        "Декор",
        "Темы",
        "Паки",
        "Кейсы",
        "Жизнь",
        "Настройки",
    ];
    unsafe fn card(parent: P, title: &str, pixels: Option<Vec<u32>>, f: impl Fn() + 'static) {
        let w = gtk_button_new();
        class(w, "card");
        let col = box_new(false, 10);
        if let Some(p) = pixels {
            pack(col, image(&p, art::WIDTH, art::HEIGHT), false);
        }
        pack(col, label(title, ""), true);
        gtk_container_add(w, col);
        connect_button(w, f);
        pack(parent, w, false);
    }
    unsafe fn rebuild() {
        let menu = with(|a| a.menu);
        let old = gtk_bin_get_child(menu);
        if !old.is_null() {
            gtk_widget_destroy(old);
        }
        let accent = with(|a| {
            a.theme
                .as_ref()
                .and_then(|id| a.catalog.items.iter().find(|i| &i.id == id))
                .map(|i| i.base)
                .unwrap_or(pawbit::ui::THEME_COLORS[a.coll.theme as usize % 12])
        });
        let style=format!("window {{ background: #191625; color: #eee9ff; }} .pet-window, .pet-window drawingarea {{ background-color: transparent; }} .shell {{ padding: 10px; }} .side {{ background: #29233d; padding: 8px; border-radius: 12px; }} .content {{ padding: 8px; }} button {{ background: #302943; color: #eee9ff; border: 0; border-radius: 7px; padding: 7px; }} button:hover, button.selected {{ background: #{:06x}; }} .heading {{ font-size: 19px; font-weight: bold; color: #f0eaff; padding: 5px; }} .name {{ color: #ff9aab; }} .count {{ color: #91e6ad; }} .card {{ background: #252036; }}",accent&0xffffff);
        gtk_css_provider_load_from_data(with(|a| a.css), cs(&style).as_ptr(), -1, null_mut());
        let (page, offset, name, clicks) =
            with(|a| (a.page, a.offset, a.pet.kind.display_name(), a.game.clicks));
        let row = box_new(false, 12);
        class(row, "shell");
        gtk_container_add(menu, row);
        let side = box_new(true, 4);
        class(side, "side");
        gtk_widget_set_size_request(side, 146, -1);
        pack(row, side, false);
        pack(side, label("Pawbit", "heading"), false);
        for (i, n) in NAMES.iter().enumerate() {
            let w = gtk_button_new();
            if page == i {
                class(w, "selected");
            }
            let line = box_new(false, 8);
            let mut ico = Surface::new(26, 24);
            if i == 7 {
                ico.settings_star(3, 1);
            } else {
                ico.icon(1, 1, i, 3);
            }
            pack(line, image(&ico.pixels, 26, 24), false);
            pack(line, label(n, ""), true);
            gtk_container_add(w, line);
            connect_button(w, move || change(i, 0));
            pack(side, w, false);
        }
        pack(side, label(name, "name"), false);
        pack(side, label(&format!("{clicks}"), "count"), false);
        let right = box_new(true, 8);
        class(right, "content");
        gtk_widget_set_size_request(right, 360, 360);
        pack(row, right, true);
        let header = box_new(false, 8);
        pack(header, label(NAMES[page], "heading"), true);
        let close = button("×", move || gtk_widget_hide(menu));
        pack(header, close, false);
        pack(right, header, false);
        let scroll = gtk_scrolled_window_new(null_mut(), null_mut());
        gtk_scrolled_window_set_policy(scroll, 2, 1);
        pack(right, scroll, true);
        let list = box_new(true, 6);
        gtk_container_add(scroll, list);
        match page {
            0 | 1 | 2 | 3 => {
                let kind = match page {
                    0 | 1 => Kind::Skin,
                    2 => Kind::Decor,
                    _ => Kind::Theme,
                };
                let total = match page {
                    0 => 8,
                    1 => 32,
                    2 => 24,
                    _ => 12,
                };
                for id in offset..(offset + 5).min(total) {
                    let owned = with(|a| a.coll.owns(kind, id));
                    let title = format!(
                        "{} · {}",
                        match kind {
                            Kind::Skin => format!("Скин {}", id + 1),
                            Kind::Decor => format!("Декор {}", id + 1),
                            Kind::Theme => format!("Тема {}", id + 1),
                        },
                        if owned {
                            "Открыт".into()
                        } else if page == 0 {
                            format!("{} кликов", id * 100)
                        } else {
                            "Закрыт".into()
                        }
                    );
                    let pixels = match kind {
                        Kind::Skin => Some(art::render(id as u32, 0)),
                        Kind::Decor => Some(art::render_decor_asset(id)),
                        Kind::Theme => None,
                    };
                    card(list, &title, pixels, move || {
                        mutate(|a| match kind {
                            Kind::Skin => {
                                if a.coll.buy_skin(&mut a.game, id) {
                                    a.skin = None;
                                }
                            }
                            _ => {
                                a.coll.equip(kind, id);
                                if kind == Kind::Decor {
                                    a.hat = None;
                                }
                            }
                        })
                    });
                }
                if offset > 0 {
                    pack(
                        list,
                        button("‹", move || change(page, offset.saturating_sub(5))),
                        false,
                    );
                }
                if offset + 5 < total {
                    pack(
                        list,
                        button("Далее ›", move || change(page, offset + 5)),
                        false,
                    );
                }
            }
            4 => {
                let entries = with(|a| {
                    a.catalog
                        .items
                        .iter()
                        .enumerate()
                        .skip(offset)
                        .take(5)
                        .map(|(i, v)| (i, v.clone(), a.unlocked.contains(&v.id)))
                        .collect::<Vec<_>>()
                });
                for (_, item, unlocked) in entries {
                    let locked = item.id.starts_with("atelier.") && !unlocked;
                    let pix = match item.kind {
                        Type::Skin => Some(sdk::render_item(&item, 0)),
                        Type::Hat => Some(sdk::render_hat(&item)),
                        Type::Theme => None,
                    };
                    let id = item.id.clone();
                    let kind = item.kind;
                    card(
                        list,
                        &format!("{}{}", item.name, if locked { " · Кейс" } else { "" }),
                        pix,
                        move || {
                            if !locked {
                                mutate(|a| match kind {
                                    Type::Skin => a.skin = Some(id.clone()),
                                    Type::Hat => a.hat = Some(id.clone()),
                                    Type::Theme => a.theme = Some(id.clone()),
                                });
                            }
                        },
                    );
                }
                let total = with(|a| a.catalog.items.len());
                if offset > 0 {
                    pack(
                        list,
                        button("‹", move || change(4, offset.saturating_sub(5))),
                        false,
                    );
                }
                if offset + 5 < total {
                    pack(
                        list,
                        button("Далее ›", move || change(4, offset + 5)),
                        false,
                    );
                }
                pack(
                    list,
                    button("Проверить паки", || {
                        mutate(|a| {
                            a.catalog = sdk::scan(&storage::collections());
                            a.message = format!("Ошибок: {}", a.catalog.errors.len());
                        })
                    }),
                    false,
                );
            }
            5 => {
                for rare in [false, true] {
                    let cost = if rare { 5000 } else { 2000 };
                    let wait = with(|a| a.coll.next(rare).saturating_sub(now()));
                    let title = if wait > 0 {
                        format!("{} · {} с", cost, wait)
                    } else {
                        format!(
                            "{} · {} кликов",
                            if rare {
                                "Редкий кейс"
                            } else {
                                "Кейс"
                            },
                            cost
                        )
                    };
                    pack(
                        list,
                        button(&title, move || {
                            mutate(|a| {
                                let cost = if rare { 5000 } else { 2000 };
                                let t = now();
                                if a.coll.available(a.game.clicks) < cost || a.coll.next(rare) > t {
                                    a.message = "Недостаточно кликов или кейс ещё закрыт".into();
                                    return;
                                }
                                let pool = a
                                    .catalog
                                    .items
                                    .iter()
                                    .filter(|i| {
                                        i.id.starts_with("atelier.") && !a.unlocked.contains(&i.id)
                                    })
                                    .collect::<Vec<_>>();
                                if !pool.is_empty() && a.coll.sequence % 2 == 0 {
                                    let item =
                                        pool[((t ^ a.game.clicks.rotate_left(13) ^ a.coll.sequence)
                                            as usize)
                                            % pool.len()];
                                    a.message = item.name.clone();
                                    a.unlocked.insert(item.id.clone());
                                    a.coll.spent += cost;
                                    if rare {
                                        a.coll.rare_next = t + 1800;
                                    } else {
                                        a.coll.next_chest = t + 1800;
                                    }
                                    a.coll.sequence += 1;
                                } else if let Some((k, id)) = a.coll.open(a.game.clicks, t, rare) {
                                    a.message = format!("{:?} · {}", k, id + 1);
                                }
                            })
                        }),
                        false,
                    );
                }
                pack(list, label(&with(|a| a.message.clone()), "count"), false);
            }
            6 => {
                let (hours, bond, sessions, room) = with(|a| {
                    (
                        (a.life.active_seconds + a.mark.elapsed().as_secs()) as f64 / 3600.,
                        a.pet.bond,
                        a.life.sessions,
                        a.life.room,
                    )
                });
                pack(
                    list,
                    label(&format!("В Pawbit · {hours:.1} ч"), "count"),
                    false,
                );
                pack(
                    list,
                    label(&format!("Привязанность {bond} · сессии {sessions}"), ""),
                    false,
                );
                let scene =
                    with(|a| pawbit::room::render(a.life.room, a.life.furniture, &a.pixels()));
                pack(list, image(&scene, 240, 156), false);
                pack(
                    list,
                    button(
                        &format!("Комната · {}", pawbit::life::ROOMS[room]),
                        || mutate(|a| a.life.room = (a.life.room + 1) % 4),
                    ),
                    false,
                );
                for i in 0..4 {
                    pack(
                        list,
                        button(pawbit::life::FURNITURE[i], move || {
                            mutate(|a| a.life.furniture ^= 1 << i)
                        }),
                        false,
                    );
                }
                let tasks = with(|a| {
                    a.life
                        .tasks
                        .iter()
                        .map(|t| t.title.clone())
                        .collect::<Vec<_>>()
                });
                for (i, t) in tasks.iter().enumerate() {
                    pack(
                        list,
                        button(t, move || {
                            mutate(|a| {
                                let n = a.life.complete(i, now());
                                a.game.clicks += n;
                            })
                        }),
                        false,
                    );
                }
                pack(
                    list,
                    button("+ Ежедневное задание", || add_task(false)),
                    false,
                );
                pack(
                    list,
                    button("+ Еженедельное задание", || {
                        add_task(true)
                    }),
                    false,
                );
                for min in [25, 50] {
                    pack(
                        list,
                        button(&format!("Фокус {min} мин"), move || {
                            mutate(|a| {
                                a.life.start_focus(min, now());
                            })
                        }),
                        false,
                    );
                }
                pack(
                    list,
                    button("Завершить фокус", || {
                        mutate(|a| {
                            let n = a.life.finish_focus(now());
                            a.game.clicks += n;
                        })
                    }),
                    false,
                );
                pack(
                    list,
                    button("Отменить фокус", || {
                        mutate(|a| a.life.cancel_focus())
                    }),
                    false,
                );
                pack(
                    list,
                    button("Пуф / Таппи", || {
                        mutate(|a| {
                            a.pet.kind = if a.pet.kind == PetKind::Puff {
                                PetKind::Tappy
                            } else {
                                PetKind::Puff
                            }
                        })
                    }),
                    false,
                );
                for (n, it) in [
                    ("Погладить", Interaction::Pet),
                    ("Покормить", Interaction::Feed),
                    ("Поиграть", Interaction::Play),
                    ("Отдых", Interaction::Rest),
                ] {
                    pack(
                        list,
                        button(n, move || mutate(|a| a.pet.interact(it))),
                        false,
                    );
                }
            }
            _ => {
                pack(list, label("⚙  Настройки", "heading"), false);
                pack(
                    list,
                    button("Размер × 1 / 2 / 3", || {
                        mutate(|a| {
                            a.scale = a.scale % 3 + 1;
                            gtk_widget_set_size_request(a.area, 144 * a.scale, 130 * a.scale);
                        })
                    }),
                    false,
                );
                let global = with(|a| a.global);
                pack(
                    list,
                    button(
                        if global {
                            "Общий ввод · включён"
                        } else {
                            "Общий ввод · выключен"
                        },
                        || {
                            mutate(|a| {
                                a.global = !a.global;
                                a.keys = [0; 32];
                                a.mouse = 0;
                            })
                        },
                    ),
                    false,
                );
                pack(
                    list,
                    button("Автозапуск", || {
                        let p = autostart();
                        if p.exists() {
                            let _ = fs::remove_file(p);
                        } else if let Some(dir) = p.parent() {
                            let _ = fs::create_dir_all(dir);
                            if let Ok(exe) = std::env::current_exe() {
                                let _=fs::write(p,format!("[Desktop Entry]\nType=Application\nName=Pawbit\nExec=\"{}\"\n",exe.display()));
                            }
                        }
                    }),
                    false,
                );
                let automatic = with(|a| a.auto_update);
                pack(
                    list,
                    button(
                        if automatic {
                            "Автообновления · включены"
                        } else {
                            "Автообновления · выключены"
                        },
                        || {
                            mutate(|a| {
                                a.auto_update = !a.auto_update;
                                let _ = fs::write(
                                    storage::root().join("updates-enabled.txt"),
                                    if a.auto_update { "1" } else { "0" },
                                );
                            })
                        },
                    ),
                    false,
                );
                pack(
                    list,
                    button("Проверить обновления", || check_update()),
                    false,
                );
                pack(
                    list,
                    button(
                        "Установить скачанное обновление",
                        || {
                            if let Err(e) = crate::linux_update::install() {
                                with(|a| a.message = e);
                            }
                        },
                    ),
                    false,
                );
                pack(
                    list,
                    button(
                        "Открыть страницу обновлений",
                        || {
                            let _ = std::process::Command::new("xdg-open")
                                .arg("https://github.com/uralskyslon/Pawbit/releases/latest")
                                .spawn();
                        },
                    ),
                    false,
                );
                pack(list, label(&with(|a| a.message.clone()), "count"), false);
                pack(
                    list,
                    button("Экспорт резервной копии", || {
                        mutate(|a| {
                            let data = pawbit::life::backup([
                                &a.game.encode(),
                                &a.coll.encode(),
                                &a.pet.encode(),
                                &a.life.encode(),
                                "",
                            ]);
                            let _ = fs::write(storage::root().join("backup.pawbit"), data);
                        })
                    }),
                    false,
                );
                pack(
                    list,
                    button("Восстановить backup.pawbit", || {
                        mutate(|a| {
                            if let Some(v) =
                                fs::read_to_string(storage::root().join("backup.pawbit"))
                                    .ok()
                                    .and_then(|s| pawbit::life::restore(&s))
                            {
                                a.game = Game::decode(&v[0]).unwrap();
                                a.coll = Collection::decode(&v[1]).unwrap();
                                a.pet = PetState::decode(&v[2]).unwrap();
                                a.life = Life::decode(&v[3]).unwrap();
                            }
                        })
                    }),
                    false,
                );
                pack(
                    list,
                    button("Выход", || {
                        with(|a| a.save());
                        gtk_main_quit();
                    }),
                    false,
                );
                if with(|a| a.display.is_null()) {
                    pack(
                        list,
                        label("Wayland: счётчик работает в окне Пуфа.", ""),
                        false,
                    );
                }
            }
        }
        gtk_widget_show_all(row);
    }
    fn autostart() -> std::path::PathBuf {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| {
                std::path::PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
                    .join(".config")
            })
            .join("autostart/pawbit.desktop")
    }
    unsafe extern "C" fn tick(_: P) -> I {
        let update = with(|a| a.update.as_ref().and_then(|r| r.try_recv().ok()));
        if let Some(result) = update {
            let message = match result {
                Ok(Some(path)) => {
                    if with(|a| a.auto_update) && !crate::linux_update::is_managed() {
                        match crate::linux_update::install_portable(&path) {
           Ok(())=>"Обновление установлено. Новая версия запустится при следующем запуске.".into(),
           Err(e)=>e,
         }
                    } else {
                        "Обновление скачано. Установите его в настройках.".into()
                    }
                }
                Ok(None) => "Установлена актуальная версия".into(),
                Err(e) => e,
            };
            with(|a| {
                a.update = None;
                a.message = message;
            });
            if with(|a| a.page == 7) {
                rebuild();
            }
        }
        let (display, root, global) = with(|a| (a.display, a.root, a.global));
        let mut keys = [0i8; 32];
        let mut mask = 0u32;
        if !display.is_null() && global {
            XQueryKeymap(display, keys.as_mut_ptr());
            let (mut r, mut c, mut rx, mut ry, mut x, mut y) = (0, 0, 0, 0, 0, 0);
            XQueryPointer(
                display, root, &mut r, &mut c, &mut rx, &mut ry, &mut x, &mut y, &mut mask,
            );
        }
        let redraw = with(|a| {
            let mut n = 0u64;
            for i in 0..32 {
                let k = keys[i] as u8;
                n += (k & !a.keys[i]).count_ones() as u64;
                a.keys[i] = k;
            }
            n += ((mask & !a.mouse & 0x1f00).count_ones()) as u64;
            a.mouse = mask;
            let before = a.pose;
            if n > 0 {
                a.tap(n);
            } else {
                let ms = a.last.elapsed().as_millis();
                a.pose = if ms > 30000 {
                    3
                } else if ms >= 110 {
                    0
                } else if ms >= 50 {
                    7
                } else {
                    a.pose
                };
            }
            before != a.pose || n > 0
        });
        if redraw {
            gtk_widget_queue_draw(with(|a| a.area));
        }
        1
    }
    unsafe extern "C" fn save_tick(_: P) -> I {
        with(|a| a.save());
        1
    }
    fn check_update() {
        with(|a| {
            if a.update.is_none() {
                a.message = "Проверяем обновления…".into();
                a.update = Some(crate::linux_update::check());
            }
        });
    }
    pub unsafe fn run() {
        if gtk_init_check(null_mut(), null_mut()) == 0 {
            eprintln!("Не удалось открыть графическую сессию");
            return;
        }
        storage::prepare();
        let data = fs::read_to_string(storage::root().join("save.txt")).unwrap_or_default();
        let mut lines = data.lines();
        let game = lines.next().and_then(Game::decode).unwrap_or_default();
        let coll = lines
            .next()
            .and_then(Collection::decode)
            .unwrap_or_default();
        let mut pet = lines.next().and_then(PetState::decode).unwrap_or_default();
        pet.advance(now());
        let mut life = lines.next().and_then(Life::decode).unwrap_or_default();
        life.init(now());
        let ids: Vec<_> = lines.next().unwrap_or("").split('|').collect();
        let get = |i: usize| ids.get(i).filter(|s| !s.is_empty()).map(|s| s.to_string());
        let unlocked = ids
            .get(4)
            .unwrap_or(&"")
            .split(',')
            .filter(|s| sdk::valid_id(s))
            .map(str::to_owned)
            .collect();
        let win = gtk_window_new(0);
        gtk_window_set_title(win, cs("Pawbit").as_ptr());
        class(win, "pet-window");
        gtk_window_set_decorated(win, 0);
        gtk_window_set_keep_above(win, 1);
        gtk_window_set_skip_taskbar_hint(win, 1);
        gtk_window_set_resizable(win, 0);
        gtk_window_set_position(win, 1);
        gtk_widget_set_app_paintable(win, 1);
        let screen = gtk_widget_get_screen(win);
        let visual = gdk_screen_get_rgba_visual(screen);
        if !visual.is_null() {
            gtk_widget_set_visual(win, visual);
        }
        let settings =
            fs::read_to_string(storage::root().join("desktop-settings.txt")).unwrap_or_default();
        let mut settings = settings.trim().split(',');
        let scale = settings
            .next()
            .and_then(|s| s.parse::<I>().ok())
            .filter(|n| (1..=3).contains(n))
            .unwrap_or(2);
        let global = settings.next().map(|s| s != "0").unwrap_or(true);
        let area = gtk_drawing_area_new();
        gtk_widget_set_size_request(area, 144 * scale, 130 * scale);
        gtk_widget_add_events(area, 1 << 8);
        gtk_container_add(win, area);
        signal(area, "draw", draw as *const (), null_mut(), None);
        signal(
            area,
            "button-press-event",
            press as *const (),
            null_mut(),
            None,
        );
        let menu = gtk_window_new(0);
        gtk_window_set_title(menu, cs("Pawbit · меню").as_ptr());
        gtk_window_set_decorated(menu, 0);
        gtk_window_set_resizable(menu, 0);
        gtk_window_set_keep_above(menu, 1);
        signal(
            menu,
            "delete-event",
            close_menu as *const (),
            null_mut(),
            None,
        );
        let css = gtk_css_provider_new();
        gtk_style_context_add_provider_for_screen(screen, css, 600);
        let tray = gtk_status_icon_new_from_icon_name(cs("applications-games").as_ptr());
        gtk_status_icon_set_tooltip_text(tray, cs("Pawbit").as_ptr());
        gtk_status_icon_set_visible(tray, 1);
        signal(tray, "activate", tray_click as *const (), null_mut(), None);
        let display = if std::env::var_os("WAYLAND_DISPLAY").is_none() {
            XOpenDisplay(null())
        } else {
            null_mut()
        };
        let root = if display.is_null() {
            0
        } else {
            XDefaultRootWindow(display)
        };
        let auto_update = fs::read_to_string(storage::root().join("updates-enabled.txt"))
            .map(|s| s.trim() != "0")
            .unwrap_or(true);
        APP.with(|a| {
            *a.borrow_mut() = Some(App {
                win,
                area,
                menu,
                css,
                display,
                root,
                game,
                coll,
                pet,
                life,
                catalog: sdk::scan(&storage::collections()),
                unlocked,
                skin: get(1),
                theme: get(2),
                hat: get(3),
                page: 0,
                offset: 0,
                pose: 0,
                side: false,
                last: Instant::now(),
                mark: Instant::now(),
                keys: [0; 32],
                mouse: 0,
                scale,
                global,
                message: String::new(),
                auto_update,
                update: None,
            })
        });
        if auto_update {
            check_update();
        }
        signal(win, "destroy", quit as *const (), null_mut(), None);
        gtk_widget_show_all(win);
        g_timeout_add(40, Some(tick), null_mut());
        g_timeout_add(60000, Some(save_tick), null_mut());
        gtk_main();
        with(|a| a.save());
        if !display.is_null() {
            XCloseDisplay(display);
        }
        g_object_unref(tray);
        g_object_unref(css);
    }
    unsafe extern "C" fn quit(_: P, _: P) {
        gtk_main_quit();
    }
}
