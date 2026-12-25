//! Procedural raster collection for the mobile edition.
use crate::{art, sdk, ui};

pub const SKINS: usize = 256;
pub const HATS: usize = 128;
pub const THEMES: usize = 24;
pub const TOTAL: usize = SKINS + HATS + THEMES;
const FAMILIES: [&str; 16] = [
    "Аврора",
    "Космос",
    "Коралл",
    "Лес",
    "Облако",
    "Янтарь",
    "Лёд",
    "Сакура",
    "Туман",
    "Небула",
    "Мята",
    "Закат",
    "Лава",
    "Море",
    "Слива",
    "Звёзды",
];
const FINISH: [&str; 16] = [
    "бархат",
    "опал",
    "иней",
    "песок",
    "нефрит",
    "перламутр",
    "дым",
    "искры",
    "шёлк",
    "кристалл",
    "мрамор",
    "листья",
    "гранит",
    "волны",
    "медь",
    "свет",
];
const HAT_NAMES: [&str; 8] = [
    "шляпа",
    "цилиндр",
    "корона",
    "колпак",
    "кепка",
    "плод",
    "венец",
    "шлем",
];
const THEME_NAMES: [&str; 3] = ["сумерки", "рассвет", "ночь"];
const COLORS: [u32; 16] = [
    0xff8e72bd, 0xff526ca8, 0xffcd706e, 0xff608c65, 0xff86a4bd, 0xffc18a48, 0xff609db7, 0xffbd789b,
    0xff737b94, 0xff7855a1, 0xff4b9d88, 0xffd17c59, 0xffa75342, 0xff397e94, 0xff885482, 0xff526295,
];

pub fn name(id: usize) -> String {
    if id < SKINS {
        format!("{} · {}", FAMILIES[id / 16], FINISH[id % 16])
    } else if id < SKINS + HATS {
        let n = id - SKINS;
        format!("{} · {}", FAMILIES[n / 8], HAT_NAMES[n % 8])
    } else {
        let n = (id - SKINS - HATS).min(THEMES - 1);
        format!("{} · {}", FAMILIES[n / 3], THEME_NAMES[n % 3])
    }
}
pub fn kind(id: usize) -> usize {
    if id < SKINS {
        0
    } else if id < SKINS + HATS {
        1
    } else {
        2
    }
}
fn base(id: usize) -> u32 {
    let c = COLORS[(id / 16) % COLORS.len()];
    let n = id % 16;
    if n % 2 == 0 {
        ui::blend(c, 0xffe6d3bc, (n / 2) as u32, 24)
    } else {
        ui::blend(c, 0xff292239, (n / 2) as u32, 24)
    }
}
pub fn theme(id: usize) -> u32 {
    let n = (id - SKINS - HATS).min(THEMES - 1);
    ui::blend(
        COLORS[n / 3],
        if n % 3 == 1 { 0xffffd4a3 } else { 0xff272740 },
        (n % 3 + 1) as u32,
        8,
    )
}
pub fn frame(skin: Option<usize>, hat: Option<usize>, pose: usize) -> Vec<u32> {
    let mut pixels = if let Some(id) = skin.filter(|i| *i < SKINS) {
        let b = base(id);
        let accent = ui::blend(COLORS[(id / 16 + 5) % 16], 0xfff7a7bd, 1, 3);
        let mut p = art::render_custom(b, accent, (id % 4) as u8, pose);
        // Shade the fabric locally, keeping the outline, eyes and alpha intact.
        for (i, c) in p.iter_mut().enumerate() {
            if *c != b {
                continue;
            }
            let x = (i % art::WIDTH) as i32;
            let y = (i / art::WIDTH) as i32;
            let grain = ((x * 17 + y * 31 + id as i32 * 13) & 7) as u32;
            let light = ((80 - y).clamp(0, 55) as u32 / 5) + grain / 4;
            let motif = match (id / 4) % 8 {
                0 => (x + y) % 13 == 0,
                1 => (x - y + 144) % 15 == 0,
                2 => x % 12 < 2 && y % 12 < 2,
                3 => (x / 5 + y / 5) % 2 == 0,
                4 => (x + y / 2) % 19 < 2,
                5 => x % 17 == 0 && y % 9 < 3,
                6 => (x / 3 - y / 3 + 50) % 9 == 0,
                _ => (x + y) % 21 < 2,
            };
            *c = ui::blend(
                b,
                0xffffffff,
                (light + if motif { 5 } else { 0 }).min(22),
                100,
            );
        }
        p
    } else {
        art::render(0, pose)
    };
    if let Some(id) = hat {
        for (p, h) in pixels.iter_mut().zip(hat_layer(id)) {
            if h != 0 {
                *p = h;
            }
        }
    }
    pixels
}
pub fn hat_layer(id: usize) -> Vec<u32> {
    if !(SKINS..SKINS + HATS).contains(&id) {
        return vec![0; art::WIDTH * art::HEIGHT];
    }
    let n = id - SKINS;
    let base = COLORS[n / 8];
    let accent = ui::blend(COLORS[(n / 8 + 5) % 16], 0xffffdfaa, 1, 3);
    // Eight individually illustrated raster silhouettes, each with sixteen material palettes.
    crate::raster::hat(n % 8, base, accent)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn collection_is_complete() {
        assert_eq!(TOTAL, 408);
        for id in 0..TOTAL {
            assert!(!name(id).is_empty());
        }
        assert_ne!(frame(Some(1), None, 0), frame(Some(2), None, 0));
        assert_ne!(frame(Some(1), Some(SKINS), 0), frame(Some(1), None, 0));
    }
}
