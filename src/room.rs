//! Shared pixel-art room scenes and Tappy's silhouette.
use crate::{
    art,
    ui::{self, Surface},
};

pub fn tappy(mut pixels: Vec<u32>, pose: usize) -> Vec<u32> {
    if pixels.len() != art::WIDTH * art::HEIGHT {
        return pixels;
    }
    // Replace Puff's ears with a radio antenna and side receivers.
    for y in 0..25 {
        for x in 0..art::WIDTH {
            pixels[y * art::WIDTH + x] = 0;
        }
    }
    let mut s = Surface::new(art::WIDTH, art::HEIGHT);
    s.pixels = pixels;
    let edge = 0xff26304a;
    let shell = 0xff799bc2;
    let light = 0xffb5d6e8;
    let glow = 0xffffc875;
    s.rect(70, 13, 4, 15, edge);
    s.rect(71, 14, 2, 12, shell);
    s.round(67, 7, 10, 9, 4, edge);
    s.round(69, 8, 6, 6, 3, glow);
    for x in [14, 117] {
        s.round(x, 39, 12, 24, 5, edge);
        s.round(x + 2, 41, 8, 20, 3, shell);
        s.rect(x + 3, 45, 5, 3, light);
        s.rect(x + 3, 52, 5, 3, if pose == 6 { glow } else { light });
    }
    s.round(64, 28, 16, 5, 2, edge);
    s.rect(67, 29, 10, 2, glow);
    s.pixels
}

pub const WIDTH: usize = 240;
pub const HEIGHT: usize = 156;
/// Static scene with optional furniture and the active companion.
pub fn render(room: usize, furniture: u8, pet: &[u32]) -> Vec<u32> {
    let palettes = [
        (0xff51476b, 0xff766589, 0xffa78278, 0xff40374e),
        (0xff355c52, 0xff507c65, 0xffa18a69, 0xff29473c),
        (0xff34375f, 0xff535782, 0xff857397, 0xff26284c),
        (0xff73504c, 0xff96695b, 0xffbd926b, 0xff573d3c),
    ];
    let (wall, trim, floor, dark) = palettes[room % 4];
    let mut s = Surface::new(WIDTH, HEIGHT);
    s.rect(0, 0, 240, 106, wall);
    // Wall motifs are painted into the scene at native pixel resolution.
    for y in (8..94).step_by(16) {
        for x in (4..240).step_by(24) {
            let tint = ui::blend(wall, trim, 1, 2);
            match room % 4 {
                1 => {
                    s.rect(x, y + 1, 3, 2, tint);
                    s.rect(x + 2, y, 2, 2, tint);
                }
                2 => {
                    s.rect(x, y + 1, 1, 3, tint);
                    s.rect(x - 1, y + 2, 3, 1, tint);
                }
                3 => {
                    s.rect(x, y, 4, 1, tint);
                    s.rect(x + 1, y + 2, 4, 1, tint);
                }
                _ => {
                    s.rect(x, y, 2, 2, tint);
                }
            }
        }
    }
    for x in (8..240).step_by(18) {
        s.rect(x, 0, 1, 100, ui::blend(wall, trim, 1, 3));
    }
    s.rect(0, 100, 240, 56, floor);
    s.rect(0, 98, 240, 4, dark);
    for y in [111, 128, 148] {
        s.rect(0, y, 240, 1, ui::blend(floor, dark, 1, 4));
    }
    for (x, y) in [
        (25, 102),
        (90, 112),
        (180, 102),
        (45, 129),
        (145, 129),
        (215, 129),
    ] {
        s.rect(x, y, 1, 15, ui::blend(floor, dark, 1, 4));
    }
    // Window and a small framed landscape.
    s.round(84, 9, 72, 48, 5, dark);
    s.rect(88, 13, 64, 40, 0xff94c6d0);
    s.rect(88, 38, 64, 15, 0xff678f82);
    for (x, y, w) in [(90, 36, 13), (102, 33, 12), (126, 35, 14), (139, 32, 12)] {
        s.rect(x, y, w, 4, 0xff779d88);
        s.rect(x + 2, y - 2, w - 4, 2, 0xff779d88);
    }
    s.rect(91, 16, 10, 2, 0xffb6d9db);
    s.rect(98, 18, 8, 1, 0xffb6d9db);
    s.rect(119, 13, 3, 40, trim);
    s.rect(88, 31, 64, 2, trim);
    s.rect(82, 55, 76, 3, dark);
    s.round(13, 17, 28, 23, 3, dark);
    s.rect(16, 20, 22, 17, trim);
    s.rect(19, 29, 15, 5, 0xff91b7a4);
    if furniture & 1 != 0 {
        // shelf and books
        s.rect(8, 67, 48, 4, dark);
        s.rect(12, 56, 6, 11, 0xffd68c86);
        s.rect(20, 53, 5, 14, 0xffd0ad71);
        s.rect(28, 57, 9, 10, 0xff86aab9);
        s.rect(13, 57, 1, 8, 0xffefb4a1);
        s.rect(21, 55, 1, 10, 0xffead29a);
        s.rect(8, 71, 48, 2, dark);
    }
    if furniture & 2 != 0 {
        // potted plant
        s.round(185, 91, 16, 13, 3, 0xffb97861);
        s.rect(192, 75, 2, 18, 0xff759b68);
        s.round(182, 75, 12, 7, 3, 0xff83b37c);
        s.round(193, 71, 11, 8, 3, 0xff9dc48a);
        s.rect(187, 92, 12, 2, 0xffd49a77);
        s.rect(190, 96, 2, 5, 0xffd49a77);
    }
    if furniture & 4 != 0 {
        // lamp
        s.rect(221, 72, 3, 32, dark);
        s.round(211, 65, 23, 12, 4, 0xffedc385);
        s.rect(214, 102, 17, 3, dark);
        s.rect(214, 75, 17, 2, 0xffd7a564);
    }
    if furniture & 8 != 0 {
        s.round(66, 125, 109, 20, 9, trim);
        s.round(70, 124, 101, 15, 7, ui::blend(trim, 0xffffffff, 1, 8));
    }
    for y in 0..art::HEIGHT {
        for x in 0..art::WIDTH {
            let c = pet[y * art::WIDTH + x];
            if c != 0 {
                s.pixels[(y + 35) * WIDTH + x + 48] = c;
            }
        }
    }
    s.pixels
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scene_and_species_differ() {
        let p = art::render(0, 0);
        let t = tappy(p.clone(), 0);
        assert_ne!(p, t);
        assert_ne!(render(0, 0, &t), render(1, 15, &t));
        assert_eq!(render(0, 0, &t).len(), WIDTH * HEIGHT);
    }
}
