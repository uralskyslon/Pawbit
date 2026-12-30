use super::*;
use pawbit::ui::{blend, Surface};
use std::time::{SystemTime, UNIX_EPOCH};

const CLASS_NAME: &str = "PawbitPixelPanel";
const W: i32 = 280;
const H: i32 = 250;
const VIEW_W: i32 = 408;
const SIDEBAR: i32 = 120;
const NAV: [usize; 8] = [0, 1, 2, 3, 6, 4, 10, 5];
const NAV_NAMES: [&str; 8] = ["Магазин", "Скины", "Декор", "Темы", "Паки", "Кейсы", "Жизнь", "Настройки"];
const SCALE: i32 = 2;
const REFRESH: usize = 31;
const EDGE: u32 = 0xff51416f;
const SKIN_LABELS: [&str; 32] = [
    "Графит",
    "Лаванда",
    "Мёд",
    "Лазурь",
    "Сумерки",
    "Туман",
    "Рубин",
    "Лес",
    "Аметист",
    "Океан",
    "Коралл",
    "Мох",
    "Пыльца",
    "Кобальт",
    "Орхидея",
    "Слива",
    "Нефрит",
    "Лагуна",
    "Гранат",
    "Олива",
    "Карамель",
    "Сапфир",
    "Ирис",
    "Ягода",
    "Сиринь",
    "Бирюза",
    "Роза",
    "Шалфей",
    "Янтарь",
    "Ночь",
    "Вереск",
    "Вишня",
];
const DECOR_LABELS: [&str; 24] = [
    "Бант",
    "Росток",
    "Корона",
    "Камень",
    "Фонарь",
    "Медальон",
    "Молоточек",
    "Перо",
    "Розетка",
    "Клевер",
    "Диадема",
    "Опал",
    "Маяк",
    "Камея",
    "Киянка",
    "Перо льда",
    "Шляпа",
    "Побег",
    "Венец",
    "Рубин",
    "Светляк",
    "Амулет",
    "Молот луны",
    "Перо зари",
];
const THEME_LABELS: [&str; 12] = [
    "Коралл",
    "Роза",
    "Лагуна",
    "Корица",
    "Ночь",
    "Лес",
    "Гранат",
    "Лёд",
    "Песок",
    "Ирис",
    "Мята",
    "Слива",
];
const TABS: [&str; 9] = [
    "Магазин",
    "Скины",
    "Декор",
    "Темы",
    "Сундуки",
    "Настройки",
    "Паки",
    "Мои скины",
    "Жизнь",
];
#[derive(Clone, Copy)]
enum OwnedSkin {
    Builtin(usize),
    Custom(usize),
}
fn owned_skin_entries(a: &App) -> Vec<OwnedSkin> {
    let mut entries: Vec<_> = (0..pawbit::collection::SKINS)
        .filter(|id| a.collection.owns(Kind::Skin, *id))
        .map(OwnedSkin::Builtin)
        .collect();
    for (index, item) in a.catalog.items.iter().enumerate() {
        if item.kind == PackType::Skin
            && (!item.id.starts_with("atelier.") || a.atelier_unlocked.contains(&item.id))
        {
            entries.push(OwnedSkin::Custom(index));
        }
    }
    entries
}
pub fn reward_name(kind: Kind, id: usize) -> &'static str {
    match kind {
        Kind::Skin => SKIN_LABELS[id],
        Kind::Decor => DECOR_LABELS[id],
        Kind::Theme => THEME_LABELS[id],
    }
}
fn rarity_meta(seed: usize) -> (&'static str, u32, &'static str) {
    match seed % 20 {
        0..=7 => ("Обычная", 0xff8e9aa8, "Домашний уют"),
        8..=12 => ("Необычная", 0xff65b99a, "Лесные друзья"),
        13..=16 => ("Редкая", 0xff6d9ee8, "Звёздный сад"),
        17..=18 => ("Эпическая", 0xffbd83e8, "Сладкие мечты"),
        _ => ("Легендарная", 0xffffc66d, "Сказочная ночь"),
    }
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
fn handle() -> HWND {
    unsafe { FindWindowW(wide(CLASS_NAME).as_ptr(), null()) }
}
fn text(s: &mut Vec<(i32, i32, String)>, x: i32, y: i32, v: impl Into<String>) {
    s.push((x, y, v.into()));
}
const TAB_SHORT: [&str; 9] = ["Маг", "Скин", "Дек", "Тем", "Кейс", "Опц", "Пак", "Мои", "Жизнь"];

fn tab_icon(s: &mut Surface, x: i32, y: i32, tab: usize, active: bool) {
    let ink = 0xffe9e2f5;
    let tint = if active { 0xffffd18a } else { 0xffb7a9d2 };
    match tab {
        0 => { // shop awning
            s.rect(x + 2, y + 1, 12, 3, tint);
            s.rect(x + 1, y + 4, 14, 2, ink);
            s.rect(x + 3, y + 6, 10, 6, tint);
            s.rect(x + 5, y + 7, 2, 5, 0xff51416f);
            s.rect(x + 10, y + 7, 2, 5, 0xff51416f);
        }
        1 => { // pet face
            s.rect(x + 2, y + 2, 4, 4, tint);
            s.rect(x + 10, y + 2, 4, 4, tint);
            s.round(x + 3, y + 4, 10, 9, 3, ink);
            s.rect(x + 6, y + 7, 1, 2, 0xff51416f);
            s.rect(x + 10, y + 7, 1, 2, 0xff51416f);
        }
        2 => { // crown / decor
            s.rect(x + 2, y + 8, 12, 4, tint);
            s.rect(x + 3, y + 5, 2, 4, ink);
            s.rect(x + 7, y + 2, 2, 7, ink);
            s.rect(x + 11, y + 5, 2, 4, ink);
        }
        3 => { // palette
            s.round(x + 2, y + 2, 12, 10, 4, tint);
            s.rect(x + 5, y + 4, 2, 2, 0xff51416f);
            s.rect(x + 9, y + 4, 2, 2, 0xff51416f);
            s.rect(x + 6, y + 8, 2, 2, 0xff51416f);
        }
        4 => { // chest
            s.rect(x + 2, y + 5, 12, 7, tint);
            s.rect(x + 1, y + 3, 14, 3, ink);
            s.rect(x + 7, y + 6, 2, 4, 0xff51416f);
        }
        5 => { // settings sliders
            s.rect(x + 2, y + 3, 12, 2, ink);
            s.rect(x + 2, y + 7, 12, 2, ink);
            s.rect(x + 2, y + 11, 12, 2, ink);
            s.rect(x + 5, y + 2, 3, 4, tint);
            s.rect(x + 9, y + 6, 3, 4, tint);
            s.rect(x + 4, y + 10, 3, 4, tint);
        }
        6 => { // pack / folder
            s.rect(x + 2, y + 4, 12, 9, tint);
            s.rect(x + 3, y + 2, 5, 3, ink);
            s.rect(x + 7, y + 7, 2, 4, 0xff51416f);
        }
        _ => { // owned collection / star
            s.rect(x + 7, y + 1, 2, 5, tint);
            s.rect(x + 3, y + 5, 10, 2, tint);
            s.rect(x + 4, y + 7, 3, 5, ink);
            s.rect(x + 9, y + 7, 3, 5, ink);
        }
    }
}

fn compact(n: u64) -> String {
    for (unit, suffix) in [(1_000_000_000u64, "B"), (1_000_000, "M"), (1_000, "K")] {
        if n >= unit {
            return format!("{}{}", n / unit, suffix);
        }
    }
    n.to_string()
}

unsafe fn paint(hwnd: HWND) {
    let Some((g, c, page, offset, notice, reward, global, scale)) = with(|a| {
        (
            a.game.clone(),
            a.collection.clone(),
            a.panel_page,
            a.panel_offset,
            a.notice,
            a.reward,
            a.global,
            a.scale,
        )
    }) else {
        return;
    };
    // Fixed dark-violet application chrome; collectible themes stay on the pet itself.
    let theme = 0xff191625;
    let accent = 0xff9b78ff;
    let pale = 0xff2a253b;
    let mut s = Surface::new(W as usize, H as usize);
    let mut labels = Vec::new();
    s.round(0, 0, W, H, 9, EDGE);
    s.round(2, 2, W - 4, H - 4, 7, theme);
    s.round(6, 29, W - 12, H - 35, 5, pale);
    s.rect(7, 53, W - 14, H - 60, theme);
    text(
        &mut labels,
        10,
        7,
        match page {
            8 => "PAWBIT · Проверка".into(),
            9 => "PAWBIT · Открытие сундука".into(),
            10 => "Pawbit · Жизнь".into(),
            11 => "Pawbit · Комната".into(),
            12 => "Pawbit · Задания".into(),
            13 => "Pawbit · Фокус".into(),
            14 => "Pawbit · История".into(),
            15 => "Pawbit · Резервная копия".into(),
            16 => "Pawbit · Компаньон".into(),
            17 => "Pawbit · Мебель".into(),
            _ => format!("Pawbit · {}", TABS[page.min(7)]),
        },
    );
    text(&mut labels, 258, 7, "×");
    s.round(250, 4, 22, 21, 4, EDGE);
    for (i, _t) in TABS.iter().enumerate() {
        let x = 8 + i as i32 * 29;
        s.round(
            x,
            30,
            28,
            24,
            4,
            if page == i {
                blend(theme, 0xffffffff, 1, 3)
            } else {
                pale
            },
        );
        tab_icon(&mut s, x + 6, 31, i, page == i || (i==8 && page>=10));
        text(&mut labels, x + 3, 44, TAB_SHORT[i]);
    }
    let available = c.available(g.clicks);
    text(
        &mut labels,
        12,
        56,
        format!(
            "Баланс {}",
            compact(available)
        ),
    );
    let mood = with(|a| {
        let now = Instant::now();
        a.recent_taps
            .retain(|tap| now.duration_since(*tap) <= ACTIVITY_WINDOW);
        Mood::from_activity(a.last.elapsed(), a.recent_taps.len()).label()
    })
    .unwrap_or("Довольный");
    text(&mut labels, 150, 56, format!("Пуф: {}", mood));
    match page {
        0..=3 => {
            let count = match page {
                0 => 7,
                1 => 32,
                2 => 24,
                _ => 12,
            };
            for slot in 0..6 {
                let id = offset + slot + if page == 0 { 1 } else { 0 };
                if id >= count + if page == 0 { 1 } else { 0 } {
                    break;
                }
                let x = 12 + (slot % 2) as i32 * 130;
                let y = 75 + (slot / 2) as i32 * 46;
                let kind = match page {
                    0 | 1 => Kind::Skin,
                    2 => Kind::Decor,
                    _ => Kind::Theme,
                };
                let owned = c.owns(kind, id);
                let equipped = match kind {
                    Kind::Skin => g.skin as usize == id,
                    Kind::Decor => c.equipped_decor as usize == id + 1,
                    Kind::Theme => c.theme as usize == id,
                };
                s.round(
                    x,
                    y,
                    126,
                    41,
                    5,
                    if equipped {
                        blend(theme, accent, 1, 3)
                    } else {
                        pale
                    },
                );
                if page <= 1 {
                    s.skin_preview(x + 3, y + 9, id as u32);
                } else if page == 2 {
                    let pixels = art::render_decor_asset(id);
                    for yy in 0..22 {
                        for xx in 0..28 {
                            let col = pixels[(8 + yy * 4) * art::WIDTH + 15 + xx * 4];
                            if col != 0 { s.rect(x + 3 + xx as i32, y + 8 + yy as i32, 1, 1, col); }
                        }
                    }
                } else {
                    s.icon(x + 4, y + 8, id, 2);
                }
                let name = match page {
                    0 | 1 => SKIN_LABELS[id],
                    2 => DECOR_LABELS[id],
                    _ => THEME_LABELS[id],
                };
                text(
                    &mut labels,
                    x + 34,
                    y + 3,
                    name.chars().take(10).collect::<String>(),
                );
                let status = if equipped {
                    "Выбрано".into()
                } else if owned {
                    "Есть".into()
                } else if page == 0 {
                    format!("{} кликов", id * 100)
                } else {
                    "Сундук".into()
                };
                let (_rarity, rarity_color, _collection) = rarity_meta(id + page * 3);
                s.round(x + 34, y + 34, 4, 4, 2, rarity_color);
                text(&mut labels, x + 34, y + 21, status.chars().take(10).collect::<String>());
            }
            if count > 6 {
                s.round(10, 218, 40, 22, 4, pale);
                s.round(230, 218, 40, 22, 4, pale);
                text(&mut labels, 24, 220, "‹");
                text(&mut labels, 244, 220, "›");
                text(
                    &mut labels,
                    115,
                    220,
                    format!("{}/{}", offset / 6 + 1, (count + 5) / 6),
                );
            } else {
                text(&mut labels, 12, 222, "Выбери предмет");
            }
        }
        4 => {
            for (i, cost) in [2000, 5000].iter().enumerate() {
                let x = 12 + i as i32 * 130;
                s.round(x, 78, 124, 112, 5, EDGE);
                s.round(x + 2, 80, 120, 108, 4, theme);
                s.icon(x + 48, 84, i, 3);
                text(
                    &mut labels,
                    x + 12,
                    112,
                    if i == 0 {
                        "Обычный"
                    } else {
                        "Редкий"
                    },
                );
                text(&mut labels, x + 12, 130, format!("{} кликов", cost));
                text(
                    &mut labels,
                    x + 12,
                    153,
                    if c.next(i == 1) > now() {
                        let remaining = c.next(i == 1).saturating_sub(now());
                        format!("{:02}:{:02}", remaining / 60, remaining % 60)
                    } else if available >= *cost {
                        "Открыть".into()
                    } else {
                        "Недостаточно".into()
                    },
                );
            }
            text(
                &mut labels,
                12,
                202,
                "Сундук выдаёт новый предмет из коллекции.",
            );
        }
        5 => {
            for (i, t) in [
                format!("Общий ввод  {}", if global { "ВКЛ" } else { "ВЫКЛ" }),
                format!(
                    "Автозапуск  {}",
                    if panel::startup_enabled() {
                        "ВКЛ"
                    } else {
                        "ВЫКЛ"
                    }
                ),
                format!("Размер  {}×", scale),
                "Открыть папку коллекций".into(),
                "Выход".into(),
            ]
            .iter()
            .enumerate()
            {
                let y = 76 + i as i32 * 31;
                s.round(14, y, 250, 27, 4, pale);
                text(&mut labels, 24, y + 5, t.clone());
            }
        }
        6 => {
            let items = with(|a| a.catalog.items.clone()).unwrap_or_default();
            for (slot, item) in items.iter().skip(offset).take(6).enumerate() {
                let x = 12 + (slot % 2) as i32 * 130;
                let y = 75 + (slot / 2) as i32 * 46;
                let selected = with(|a| {
                    a.custom_skin.as_ref() == Some(&item.id)
                        || a.custom_hat.as_ref() == Some(&item.id)
                        || a.custom_theme.as_ref() == Some(&item.id)
                })
                .unwrap_or(false);
                let locked = with(|a| {
                    item.id.starts_with("atelier.") && !a.atelier_unlocked.contains(&item.id)
                })
                .unwrap_or(false);
                s.round(
                    x,
                    y,
                    126,
                    41,
                    5,
                    if selected {
                        blend(theme, accent, 1, 3)
                    } else {
                        pale
                    },
                );
                if item.kind == PackType::Skin {
                    let pixels = pawbit::sdk::render_item(item, 0);
                    for yy in 0..22 {
                        for xx in 0..28 {
                            let col = pixels[(8 + yy * 4) * art::WIDTH + 15 + xx * 4];
                            if col != 0 {
                                s.rect(x + 3 + xx as i32, y + 9 + yy as i32, 1, 1, col);
                            }
                        }
                    }
                } else if item.kind == PackType::Hat {
                    let pixels = pawbit::sdk::render_hat(item);
                    for yy in 0..22 {
                        for xx in 0..28 {
                            let col = pixels[yy * 4 * art::WIDTH + 15 + xx * 4];
                            if col != 0 {
                                s.rect(x + 3 + xx as i32, y + 5 + yy as i32, 1, 1, col);
                            }
                        }
                    }
                } else {
                    s.round(x + 5, y + 9, 23, 21, 4, item.base);
                    s.rect(x + 8, y + 24, 17, 3, item.accent);
                }
                text(
                    &mut labels,
                    x + 34,
                    y + 3,
                    item.name.chars().take(12).collect::<String>(),
                );
                let seed = item.id.bytes().fold(0usize, |acc, byte| acc.wrapping_mul(31).wrapping_add(byte as usize));
                let (rarity, rarity_color, collection) = rarity_meta(seed);
                s.round(x + 34, y + 34, 4, 4, 2, rarity_color);
                text(&mut labels, x + 41, y + 21, format!("{} · {}", rarity, collection.chars().take(8).collect::<String>()));
                if locked { text(&mut labels, x + 34, y + 3, "Сундук"); }
            }
            if items.is_empty() {
                text(&mut labels, 16, 85, "Паки не найдены");
            }
            let errors = with(|a| a.catalog.errors.len()).unwrap_or(0);
            text(
                &mut labels,
                12,
                222,
                format!(
                    "‹   {}/{}   ›   Проверить · {}",
                    offset / 6 + 1,
                    (items.len().max(1) + 5) / 6,
                    errors
                ),
            );
            s.round(8, 218, 40, 22, 4, pale);
            s.round(232, 218, 38, 22, 4, pale);
        }
        7 => {
            let entries = with(|a| owned_skin_entries(a)).unwrap_or_default();
            for (slot, entry) in entries.iter().skip(offset).take(6).enumerate() {
                let x = 12 + (slot % 2) as i32 * 130;
                let y = 75 + (slot / 2) as i32 * 46;
                let (name, selected, pixels, builtin) = with(|a| match *entry {
                    OwnedSkin::Builtin(id) => (
                        SKIN_LABELS[id].to_string(),
                        a.custom_skin.is_none() && g.skin as usize == id,
                        None,
                        Some(id),
                    ),
                    OwnedSkin::Custom(index) => a
                        .catalog
                        .items
                        .get(index)
                        .map(|item| (
                            item.name.clone(),
                            a.custom_skin.as_ref() == Some(&item.id),
                            Some(pawbit::sdk::render_item(item, 0)),
                            None,
                        ))
                        .unwrap_or_else(|| (String::new(), false, None, None)),
                }).unwrap_or_else(|| (String::new(), false, None, None));
                s.round(
                    x,
                    y,
                    126,
                    41,
                    5,
                    if selected {
                        blend(theme, accent, 1, 3)
                    } else {
                        pale
                    },
                );
                if let Some(id) = builtin {
                    s.skin_preview(x + 3, y + 9, id as u32);
                } else if let Some(pixels) = pixels {
                    for yy in 0..22 {
                        for xx in 0..28 {
                            let col = pixels[(8 + yy * 4) * art::WIDTH + 15 + xx * 4];
                            if col != 0 {
                                s.rect(x + 3 + xx as i32, y + 9 + yy as i32, 1, 1, col);
                            }
                        }
                    }
                }
                text(&mut labels, x + 34, y + 3, name.chars().take(12).collect::<String>());
                text(&mut labels, x + 34, y + 21, if selected { "Выбрано" } else { "Открыт" });
            }
            if entries.is_empty() {
                text(&mut labels, 16, 91, "Пока нет открытых скинов");
                text(&mut labels, 16, 112, "Открой скин в магазине или сундуке");
            }
            s.round(10, 218, 40, 22, 4, pale);
            s.round(230, 218, 40, 22, 4, pale);
            text(&mut labels, 24, 220, "‹");
            text(&mut labels, 244, 220, "›");
            text(
                &mut labels,
                104,
                220,
                if entries.is_empty() {
                    "0 скинов".into()
                } else {
                    format!("{}/{} · {} шт.", offset / 6 + 1, (entries.len() + 5) / 6, entries.len())
                },
            );
        }
        9 => {
            let elapsed = with(|a| a.toast_start.elapsed()).unwrap_or_default();
            let phase = elapsed.as_millis() as usize;
            s.round(18, 72, 244, 132, 8, EDGE);
            s.round(20, 74, 240, 128, 7, blend(theme, 0xff241d35, 1, 2));
            text(&mut labels, 30, 84, "КЕЙС · КОЛЛЕКЦИЯ PAWBIT");
            for i in 0..5 {
                let x = 28 + i as i32 * 45;
                let pulse = ((phase / 90 + i * 3) % 4) as u32;
                let shade = [0xff777b8f, 0xff58a89a, 0xff568bd5, 0xffb16bd4][pulse as usize];
                s.round(x, 112, 38, 45, 5, shade);
                s.skin_preview(x + 7, 120, ((phase / 110 + i * 7) % 32) as u32);
            }
            s.rect(136, 105, 2, 60, 0xffffe5a6);
            s.rect(134, 105, 6, 2, 0xffffe5a6);
            s.rect(134, 163, 6, 2, 0xffffe5a6);
            if elapsed.as_millis() < 2200 {
                text(&mut labels, 56, 178, "Ищем сюрприз для Пуфа…");
            } else {
                s.round(95, 106, 90, 72, 7, 0xfff0d2f3);
                if let Some((kind, id)) = reward {
                    if kind == Kind::Skin { s.skin_preview(124, 119, id as u32); }
                    else { s.icon(126, 124, id, 3); }
                    text(&mut labels, 90, 184, reward_name(kind, id));
                } else {
                    text(&mut labels, 100, 138, "✦");
                    let title = with(|a| a.toast_text.clone()).unwrap_or_else(|| "Сюрприз!".into());
                    text(&mut labels, 82, 184, title.chars().take(18).collect::<String>());
                }
                text(&mut labels, 88, 218, "Нажми, чтобы продолжить");
            }
        }
        10..=17 => {
            use pawbit::life::{ROOMS,FURNITURE};
            let rows:Vec<String>=with(|a|match page {
                10=>vec!["Комната".into(),"Задания".into(),"Фокус".into(),"История".into(),"Резервная копия".into(),"Компаньон".into()],
                11=>Vec::new(),
                12=>a.life.tasks.iter().skip(offset).take(5).map(|t|format!("{} · +{} · {}",t.title,t.reward,
                    if t.completed_period==Some(pawbit::life::Life::period(now(),t.weekly)) {"Готово"} else {"Выполнить"})).collect(),
                13=>vec![if a.life.focus_end==0 {"25 минут".into()} else {format!("Осталось {} с",a.life.focus_end.saturating_sub(now()))},
                    if a.life.focus_end==0 {"50 минут".into()} else {"Завершить".into()},
                    "Отменить сессию".into(),format!("Сессий: {}",a.life.sessions)],
                14=>vec![a.pet.kind.display_name().into(),format!("Знакомство: {} UTC",a.life.first_seen),
                    format!("В Pawbit: {:.1} ч",(a.life.active_seconds + a.time_mark.elapsed().as_secs()) as f64 / 3600.0),
                    format!("Привязанность: {} · опыт: {}",a.pet.bond,a.pet.experience),
                    format!("Вехи: {}/6",a.life.milestones.count_ones()),format!("Клики за всё время: {}",a.game.clicks)],
                15=>vec!["Экспортировать в файл".into(),"Импортировать из файла".into(),"Импорт заменит прогресс".into()],
                16=>vec![format!("Пуф {}",if a.pet.kind==pawbit::pet::PetKind::Puff {"✓"} else {""}),
                    format!("Таппи {}",if a.pet.kind==pawbit::pet::PetKind::Tappy {"✓"} else {""}),
                    "Погладить".into(),"Покормить".into(),"Поиграть".into(),"Отдых".into()],
                17=>FURNITURE.iter().enumerate().map(|(i,n)|format!("{} · {}",n,
                    if a.life.furniture&(1<<i)!=0 {"В комнате"} else {"Убрано"})).collect(),
                _=>Vec::new(),
            }).unwrap_or_default();
            if page==11 {
                if let Some(scene)=with(|a| {
                    let p=if a.pet.kind==pawbit::pet::PetKind::Tappy {pawbit::room::tappy(a.frames[a.pose].clone(),a.pose)} else {a.frames[a.pose].clone()};
                    pawbit::room::render(a.life.room,a.life.furniture,&p)
                }) {
                    for y in 0..156 {for x in 0..240 {s.rect(20+x as i32,65+y as i32,1,1,scene[y*240+x]);}}
                }
                let room=with(|a|a.life.room).unwrap_or(0);
                text(&mut labels,12,225,format!("{} ›",ROOMS[room]));
                text(&mut labels,185,225,"Мебель ›");
            } else {
                for (i,row) in rows.iter().enumerate() {
                    s.round(12,75+i as i32*26,256,24,4,pale);
                    text(&mut labels,18,78+i as i32*26,row.chars().take(38).collect::<String>());
                }
            }
            if page==12 {
                text(&mut labels,12,222,"‹ / › страницы");
                text(&mut labels,187,222,"+ Задача");
            } else {text(&mut labels,12,232,if page==17 {"‹ Комната"} else {"‹ Жизнь"});}
        }
        8 => {
            let errors = with(|a| a.catalog.errors.clone()).unwrap_or_default();
            if errors.is_empty() {
                text(&mut labels, 12, 78, "Ошибок нет");
            }
            for (i, e) in errors.iter().skip(offset).take(7).enumerate() {
                let short = e
                    .chars()
                    .rev()
                    .take(42)
                    .collect::<String>()
                    .chars()
                    .rev()
                    .collect::<String>();
                text(&mut labels, 12, 76 + i as i32 * 20, short);
            }
            text(&mut labels, 12, 222, "‹ Пакеты");
            text(&mut labels, 218, 222, "Далее ›");
        }
        _ => {}
    }
    // Text is drawn into the same 32-bit surface. Preserve the transparent rounded corners.
    let mut view = Surface::new(VIEW_W as usize, H as usize);
    view.round(0, 0, VIEW_W, H, 9, EDGE);
    view.round(2, 2, VIEW_W - 4, H - 4, 7, theme);
    view.round(5, 5, 110, H - 10, 6, pale);
    view.round(SIDEBAR, 5, W - 3, H - 10, 6, theme);
    for y in 53..H as usize {
        for x in 0..W as usize {
            let col = s.pixels[y * W as usize + x];
            if col != 0 { view.rect(SIDEBAR + x as i32, y as i32, 1, 1, col); }
        }
    }
    labels.retain(|(_, y, _)| *y >= 70);
    for (x, _, _) in &mut labels { *x += SIDEBAR; }
    text(&mut labels, 13, 9, "Pawbit");
    for (i, &dest) in NAV.iter().enumerate() {
        let y = 31 + i as i32 * 23;
        let selected = page == dest || (dest == 10 && (11..=17).contains(&page));
        view.round(9, y, 102, 21, 4, if selected { 0xff51416f } else { pale });
        if dest == 5 { view.settings_star(15, y + 3); }
        else { tab_icon(&mut view, 14, y + 3, if dest == 10 { 8 } else { dest }, selected); }
        text(&mut labels, 34, y + 3, NAV_NAMES[i]);
    }
    let name = with(|a| a.pet.kind.display_name()).unwrap_or("Пуф");
    text(&mut labels, 13, 216, name);
    text(&mut labels, 13, 231, compact(g.clicks));
    text(&mut labels, SIDEBAR + 10, 8, match page {
        0..=7 => TABS[page].to_string(), 8 => "Проверка пакетов".into(),
        9 => "Открытие кейса".into(), 10..=17 => "Жизнь".into(), _ => "Pawbit".into(),
    });
    view.round(VIEW_W - 26, 6, 20, 20, 5, EDGE);
    text(&mut labels, VIEW_W - 21, 7, "×");
    view.rect(SIDEBAR + 8, 29, W - 20, 1, EDGE);
    let s = view;
    let w = (VIEW_W * SCALE) as usize;
    let h = (H * SCALE) as usize;
    let dc = CreateCompatibleDC(null_mut());
    if dc.is_null() {
        return;
    }
    let mut bi: BITMAPINFO = zeroed();
    bi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
    bi.bmiHeader.biWidth = w as i32;
    bi.bmiHeader.biHeight = -(h as i32);
    bi.bmiHeader.biPlanes = 1;
    bi.bmiHeader.biBitCount = 32;
    bi.bmiHeader.biCompression = BI_RGB;
    let mut bits: *mut c_void = null_mut();
    let bmp = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
    if bmp.is_null() || bits.is_null() {
        if !bmp.is_null() {
            DeleteObject(bmp);
        }
        DeleteDC(dc);
        return;
    }
    let dst = std::slice::from_raw_parts_mut(bits as *mut u32, w * h);
    for y in 0..h {
        for x in 0..w {
            dst[y * w + x] = s.pixels[(y / SCALE as usize) * VIEW_W as usize + x / SCALE as usize];
        }
    }
    let old = SelectObject(dc, bmp);
    let font = CreateFontW(
        -14,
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
        ANTIALIASED_QUALITY as u32,
        DEFAULT_PITCH as u32,
        wide("Segoe UI").as_ptr(),
    );
    let oldfont = if !font.is_null() {
        SelectObject(dc, font)
    } else {
        null_mut()
    };
    SetBkMode(dc, TRANSPARENT as i32);
    for (x, y, t) in labels {
        SetTextColor(dc, if x == 13 && y == 216 { 0x008d8dff } else if x == 13 && y == 231 { 0x009de4a4 } else { 0x00f2edff });
        let t = wide(&t);
        TextOutW(dc, x * SCALE, y * SCALE, t.as_ptr(), (t.len() - 1) as i32);
    }
    GdiFlush();
    for y in 0..h {
        for x in 0..w {
            if s.pixels[(y / SCALE as usize) * VIEW_W as usize + x / SCALE as usize] != 0 {
                dst[y * w + x] |= 0xff000000;
            }
        }
    }
    #[cfg(test)]
    if let Ok(path) = std::env::var("PAWBIT_PREVIEW_DUMP") {
        use std::io::Write;
        if let Ok(mut file) = fs::File::create(path) {
            let mut header = Vec::new();
            header.extend_from_slice(b"BM");
            header.extend_from_slice(&(54 + w * h * 4).to_le_bytes()[..4]);
            header.extend_from_slice(&[0; 4]);
            header.extend_from_slice(&54u32.to_le_bytes());
            header.extend_from_slice(&40u32.to_le_bytes());
            header.extend_from_slice(&(w as i32).to_le_bytes());
            header.extend_from_slice(&(-(h as i32)).to_le_bytes());
            header.extend_from_slice(&1u16.to_le_bytes());
            header.extend_from_slice(&32u16.to_le_bytes());
            header.extend_from_slice(&[0; 24]);
            let _ = file.write_all(&header);
            let bytes = std::slice::from_raw_parts(dst.as_ptr().cast::<u8>(), w * h * 4);
            let _ = file.write_all(bytes);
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
    UpdateLayeredWindow(
        hwnd,
        null_mut(),
        null(),
        &size,
        dc,
        &src,
        0,
        &blend,
        ULW_ALPHA,
    );
    if !font.is_null() {
        SelectObject(dc, oldfont);
        DeleteObject(font);
    }
    SelectObject(dc, old);
    DeleteObject(bmp);
    DeleteDC(dc);
}

unsafe fn action(hwnd: HWND, x: i32, y: i32) {
    if x < SIDEBAR {
        if (31..215).contains(&y) {
            let index = ((y - 31) / 23) as usize;
            if index < NAV.len() {
                with(|a| { a.panel_page = NAV[index]; a.panel_offset = 0; });
                paint(hwnd); sync_refresh(hwnd);
            }
        }
        return;
    }
    if y < 28 && x >= VIEW_W - 30 { DestroyWindow(hwnd); return; }
    if y < 53 { return; }
    let x = x - SIDEBAR;
    let owner = GetWindow(hwnd, GW_OWNER);
    if y < 27 && x >= 248 {
        DestroyWindow(hwnd);
        return;
    }
    if (30..55).contains(&y) && (8..269).contains(&x) {
        with(|a| {
            a.panel_page = if x>=240 {10} else {(((x - 8) / 29) as usize).min(7)};
            a.panel_offset = 0;
        });
    } else {
        let (page, offset) = with(|a| (a.panel_page, a.panel_offset)).unwrap_or((0, 0));
        if page==10 && (75..231).contains(&y) {
            let dest=11+((y-75)/26) as usize;
            if dest<=16 {with(|a|a.panel_page=dest);}
        } else if page==17 && y>=230 {
            with(|a|a.panel_page=11);
        } else if (11..=16).contains(&page) && y>=230 && x<100 && page!=11 {
            with(|a|{a.panel_page=10;a.panel_offset=0;});
        } else if page==11 && y>=222 {
            if x>=180 {with(|a|a.panel_page=17);} else {with(|a|a.life.room=(a.life.room+1)%4);}
        } else if page==17 && (75..179).contains(&y) {
            life_ui::room_action(4+((y-75)/26) as usize);
        } else if page==12 && y>=218 {
            if x>=180 {life_ui::add_task(owner);}
            else {with(|a|a.panel_offset=if a.panel_offset==0 && a.life.tasks.len()>5 {5} else if a.panel_offset==5 && a.life.tasks.len()>10 {10} else {0});}
        } else if page==12 && (75..205).contains(&y) {
            let index=offset+((y-75)/26) as usize;
            if x>=238 {life_ui::remove_task(owner,index);} else {life_ui::task(index);}
        } else if page==13 && (75..153).contains(&y) {
            let row=((y-75)/26) as usize;
            let active=with(|a|a.life.focus_end!=0).unwrap_or(false);
            life_ui::focus(match (active,row) {(false,0)=>0,(false,1)=>1,(true,1)=>2,(true,2)=>3,_=>99});
        } else if page==15 && (75..127).contains(&y) {
            life_ui::backup(owner,y<101);
        } else if page==16 && (75..231).contains(&y) {
            let row=((y-75)/26) as usize;
            if row<2 {life_ui::species(row);} else if row<6 {
                with(|a|{let action=match row {2=>pawbit::pet::Interaction::Pet,3=>pawbit::pet::Interaction::Feed,4=>pawbit::pet::Interaction::Play,_=>pawbit::pet::Interaction::Rest};a.pet.interact(action);});
            }
        } else if page <= 3 && (75..213).contains(&y) && (12..268).contains(&x) {
            let slot = ((y - 75) / 46 * 2 + (x - 12) / 130) as usize;
            let id = offset + slot + if page == 0 { 1 } else { 0 };
            with(|a| {
                match page {
                    0 if id < 8 => {
                        if a.collection.buy_skin(&mut a.game, id) {
                            a.custom_skin = None;
                        }
                    }
                    1 if id < 32 => {
                        if a.collection.buy_skin(&mut a.game, id) {
                            a.custom_skin = None;
                        }
                    }
                    2 if id < 24 => {
                        if a.collection.equip(Kind::Decor, id) {
                            a.custom_hat = None;
                        }
                    }
                    3 if id < 12 => {
                        if a.collection.equip(Kind::Theme, id) {
                            a.custom_theme = None;
                        }
                    }
                    _ => {}
                }
                if a.custom_skin.is_none() {
                    a.frames = frames(a.game.skin, a.collection.equipped_decor as u32);
                }
            });
        } else if page <= 3 && y >= 216 {
            let count = match page {
                1 => 32,
                2 => 24,
                3 => 12,
                _ => 7,
            };
            with(|a| {
                if x < 55 {
                    a.panel_offset = offset.saturating_sub(6);
                } else if x > 225 && offset + 6 < count {
                    a.panel_offset = offset + 6;
                }
            });
        } else if page == 4 && (78..190).contains(&y) && x >= 12 {
            let rare = x >= 142;
            with(|a| {
                if a.open_atelier(rare, now()) {
                    a.panel_page = 9;
                    return;
                }
                if let Some(reward) = a.collection.open(a.game.clicks, now(), rare) {
                    a.reward = Some(reward);
                    a.notice = 0;
                    a.toast_start = Instant::now();
                    a.toast_text = reward_name(reward.0, reward.1).into();
                    a.panel_page = 9;
                }
            });
            refresh_chests(owner);
        } else if page == 9 {
            with(|a| { a.panel_page = 4; a.panel_offset = 0; });
        } else if page == 7 && (75..213).contains(&y) && (12..268).contains(&x) {
            let id = offset + ((y - 75) / 46 * 2 + (x - 12) / 130) as usize;
            with(|a| {
                let entries = owned_skin_entries(a);
                if let Some(entry) = entries.get(id).copied() {
                    match entry {
                        OwnedSkin::Builtin(skin) => {
                            if a.collection.buy_skin(&mut a.game, skin) {
                                a.custom_skin = None;
                                a.frames = frames(a.game.skin, a.collection.equipped_decor as u32);
                            }
                        }
                        OwnedSkin::Custom(index) => a.select_custom(index),
                    }
                }
            });
        } else if page == 8 && y >= 216 {
            let count = with(|a| owned_skin_entries(a).len()).unwrap_or(0);
            with(|a| {
                if x < 55 {
                    a.panel_offset = offset.saturating_sub(6);
                } else if x > 225 && offset + 6 < count {
                    a.panel_offset = offset + 6;
                }
            });
        } else if page == 6 && (75..213).contains(&y) && (12..268).contains(&x) {
            let id = offset + ((y - 75) / 46 * 2 + (x - 12) / 130) as usize;
            with(|a| a.select_custom(id));
        } else if page == 6 && y >= 216 {
            with(|a| {
                if x < 55 {
                    a.panel_offset = offset.saturating_sub(6);
                } else if x > 225 && offset + 6 < a.catalog.items.len() {
                    a.panel_offset = offset + 6;
                } else if (55..225).contains(&x) {
                    a.catalog = pawbit::sdk::scan(&pawbit::storage::collections());
                    a.panel_page = 8;
                    a.panel_offset = 0;
                }
            });
        } else if page == 7 && y >= 216 {
            with(|a| {
                if x < 200 {
                    a.panel_page = 6;
                    a.panel_offset = 0;
                } else if offset + 7 < a.catalog.errors.len() {
                    a.panel_offset = offset + 7;
                } else {
                    a.panel_page = 6;
                    a.panel_offset = 0;
                }
            });
        } else if page == 5 && (76..231).contains(&y) {
            match (y - 76) / 31 {
                0 => {
                    let enable = !global_state();
                    if register_input(owner, enable) {
                        with(|a| a.global = enable);
                    }
                }
                1 => {
                    let enable = !panel::startup_enabled();
                    if !panel::startup_set(enable) {
                        with(|a| {
                            a.notice = now() + 4;
                            a.toast_start = Instant::now();
                            a.reward = None;
                            a.toast_text = "Ошибка автозапуска".into();
                        });
                        refresh_chests(owner);
                    }
                }
                2 => {
                    with(|a| a.scale = a.scale % 3 + 1);
                }
                3 => {
                    let path = pawbit::storage::collections();
                    let _ = fs::create_dir_all(&path);
                    windows_sys::Win32::UI::Shell::ShellExecuteW(
                        owner,
                        wide("open").as_ptr(),
                        wide(&path.to_string_lossy()).as_ptr(),
                        null(),
                        null(),
                        SW_SHOWNORMAL,
                    );
                }
                4 => {
                    DestroyWindow(hwnd);
                    DestroyWindow(owner);
                    return;
                }
                _ => {}
            }
        }
    }
    draw(owner);
    reposition(owner);
    schedule_save(owner);
    paint(hwnd);
    sync_refresh(hwnd);
}
unsafe fn sync_refresh(hwnd: HWND) {
    let ticking = with(|a| {
        (a.panel_page == 4 && (a.collection.next(false) > now() || a.collection.next(true) > now()))
            || (a.panel_page == 9 && a.toast_start.elapsed().as_millis() < 2200)
            || (a.panel_page == 13 && a.life.focus_end > now())
    })
    .unwrap_or(false);
    if ticking {
        SetTimer(hwnd, REFRESH, if with(|a| a.panel_page == 9).unwrap_or(false) { 70 } else { 1000 }, None);
    } else {
        KillTimer(hwnd, REFRESH);
    }
}
fn global_state() -> bool {
    with(|a| a.global).unwrap_or(false)
}
unsafe extern "system" fn proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_LBUTTONUP => {
            action(
                hwnd,
                (l as u16 as i16 as i32) / SCALE,
                (((l >> 16) as u16 as i16) as i32) / SCALE,
            );
            0
        }
        WM_TIMER if w == REFRESH => {
            paint(hwnd);
            sync_refresh(hwnd);
            0
        }
        WM_DESTROY => {
            KillTimer(hwnd, REFRESH);
            0
        }
        _ => DefWindowProcW(hwnd, msg, w, l),
    }
}
pub unsafe fn open(owner: HWND, page: usize) {
    let existing = handle();
    with(|a| {
        a.panel_page = page.min(17);
        a.panel_offset = 0;
    });
    if !existing.is_null() {
        paint(existing);
        sync_refresh(existing);
        ShowWindow(existing, SW_SHOWNOACTIVATE);
        return;
    }
    let class = wide(CLASS_NAME);
    let instance = GetModuleHandleW(null());
    let mut wc: WNDCLASSEXW = zeroed();
    wc.cbSize = size_of::<WNDCLASSEXW>() as u32;
    wc.lpfnWndProc = Some(proc);
    wc.hInstance = instance;
    wc.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
    wc.lpszClassName = class.as_ptr();
    RegisterClassExW(&wc);
    let (x, y) = placement(owner);
    let hwnd = CreateWindowExW(
        WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
        class.as_ptr(),
        wide("Pawbit").as_ptr(),
        WS_POPUP,
        x,
        y,
        VIEW_W * SCALE,
        H * SCALE,
        owner,
        null_mut(),
        instance,
        null(),
    );
    if !hwnd.is_null() {
        paint(hwnd);
        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        sync_refresh(hwnd);
    }
}
unsafe fn placement(owner: HWND) -> (i32, i32) {
    let mut r: RECT = zeroed();
    GetWindowRect(owner, &mut r);
    let monitor = MonitorFromWindow(owner, MONITOR_DEFAULTTONEAREST);
    let mut info: MONITORINFO = zeroed();
    info.cbSize = size_of::<MONITORINFO>() as u32;
    let bounds = if GetMonitorInfoW(monitor, &mut info) != 0 {
        info.rcWork
    } else {
        RECT {
            left: 0,
            top: 0,
            right: GetSystemMetrics(SM_CXSCREEN),
            bottom: GetSystemMetrics(SM_CYSCREEN),
        }
    };
    let (w, h) = (VIEW_W * SCALE, H * SCALE);
    let right = r.right + 8;
    let left = r.left - w - 8;
    let x = if right + w <= bounds.right {
        right
    } else if left >= bounds.left {
        left
    } else if bounds.right - r.right >= r.left - bounds.left {
        right
    } else {
        left
    };
    (
        x.clamp(bounds.left, (bounds.right - w).max(bounds.left)),
        (r.bottom - h).clamp(bounds.top, (bounds.bottom - h).max(bounds.top)),
    )
}
pub unsafe fn reposition(owner: HWND) {
    let hwnd = handle();
    if hwnd.is_null() {
        return;
    }
    let (x, y) = placement(owner);
    SetWindowPos(
        hwnd,
        null_mut(),
        x,
        y,
        0,
        0,
        SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
    );
}
pub unsafe fn toggle(owner: HWND) {
    let hwnd = handle();
    if hwnd.is_null() {
        open(owner, 1);
    } else {
        DestroyWindow(hwnd);
    }
}
#[cfg(test)]
pub unsafe fn smoke(owner: HWND) -> bool {
    open(owner, 4);
    let hwnd = handle();
    let ok = !hwnd.is_null();
    if ok {
        DestroyWindow(hwnd);
    }
    ok
}
