//! Original pixel art for Puff. Pixels are premultiplied ARGB.
pub const WIDTH: usize = 144;
pub const HEIGHT: usize = 112;
pub const COUNTER_HEIGHT: usize = 18;

/// Combined input counter for the desktop widget.
pub fn render_counter(total: u64) -> Vec<u32> {
    const GLYPHS: [[u8; 5]; 14] = [
        [7, 5, 5, 5, 7],
        [2, 6, 2, 2, 7],
        [7, 1, 7, 4, 7],
        [7, 1, 7, 1, 7],
        [5, 5, 7, 1, 1],
        [7, 4, 7, 1, 7],
        [7, 4, 7, 5, 7],
        [7, 1, 1, 1, 1],
        [7, 5, 7, 5, 7],
        [7, 5, 7, 1, 7],
        [5, 5, 6, 5, 5],
        [5, 7, 7, 5, 5],
        [6, 5, 6, 5, 6],
        [7, 4, 4, 4, 7],
    ];
    let mut out = vec![0; WIDTH * COUNTER_HEIGHT];
    for y in 1..17 {
        for x in 16..128 {
            out[y * WIDTH + x] = if y == 1 || y == 16 || x == 16 || x == 127 {
                0xff2b444e
            } else {
                0xff385661
            };
        }
    }
    fn compact(n: u64) -> String {
        if n < 10000 {
            n.to_string()
        } else if n < 1_000_000 {
            format!("{}K", n / 1000)
        } else if n < 1_000_000_000 {
            format!("{}M", n / 1_000_000)
        } else {
            format!("{}B", (n / 1_000_000_000).min(9999))
        }
    }
    for (x0, n, color) in [(55, total, 0xffb7c9e8)] {
        let s = compact(n);
        let x0 = x0 - (s.len().saturating_sub(1) * 4).min(24);
        for (i, ch) in s.chars().enumerate() {
            let id = match ch {
                '0'..='9' => ch as usize - '0' as usize,
                'K' => 10,
                'M' => 11,
                'B' => 12,
                'C' => 13,
                _ => continue,
            };
            for (gy, row) in GLYPHS[id].iter().enumerate() {
                for gx in 0..3 {
                    if row & (1 << (2 - gx)) != 0 {
                        for dy in 0..2 {
                            for dx in 0..2 {
                                let x = x0 + i * 8 + gx * 2 + dx;
                                let y = 4 + gy * 2 + dy;
                                if x < WIDTH {
                                    out[y * WIDTH + x] = color;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    out
}
pub const POSES: usize = 8;
pub const SKINS: usize = 4;

type Color = u32;
#[derive(Clone, Copy)]
struct Palette {
    edge: Color,
    shade: Color,
    base: Color,
    light: Color,
    shine: Color,
    cheek: Color,
}
const fn rgb(r: u32, g: u32, b: u32) -> Color {
    0xff000000 | (r << 16) | (g << 8) | b
}
const PALETTES: [Palette; SKINS] = [
    Palette {
        edge: rgb(29, 34, 49),
        shade: rgb(48, 57, 78),
        base: rgb(72, 83, 109),
        light: rgb(103, 119, 148),
        shine: rgb(148, 166, 190),
        cheek: rgb(219, 126, 158),
    },
    Palette {
        edge: rgb(75, 54, 94),
        shade: rgb(149, 108, 190),
        base: rgb(194, 157, 231),
        light: rgb(224, 195, 249),
        shine: rgb(246, 227, 255),
        cheek: rgb(249, 152, 184),
    },
    Palette {
        edge: rgb(92, 59, 48),
        shade: rgb(216, 132, 71),
        base: rgb(250, 177, 92),
        light: rgb(255, 215, 139),
        shine: rgb(255, 239, 189),
        cheek: rgb(242, 125, 121),
    },
    Palette {
        edge: rgb(41, 58, 87),
        shade: rgb(75, 118, 184),
        base: rgb(108, 167, 229),
        light: rgb(161, 208, 248),
        shine: rgb(212, 237, 255),
        cheek: rgb(235, 143, 184),
    },
];

struct Canvas {
    pixels: Vec<Color>,
}
impl Canvas {
    fn new() -> Self {
        Self {
            pixels: vec![0; WIDTH * HEIGHT],
        }
    }
    fn put(&mut self, x: i32, y: i32, c: Color) {
        if x >= 0 && y >= 0 && x < WIDTH as i32 && y < HEIGHT as i32 {
            self.pixels[y as usize * WIDTH + x as usize] = c;
        }
    }
    fn ellipse(&mut self, x: i32, y: i32, w: i32, h: i32, c: Color) {
        let ww = w as i64 * w as i64;
        let hh = h as i64 * h as i64;
        for yy in 0..h {
            for xx in 0..w {
                let dx = (2 * xx + 1 - w) as i64;
                let dy = (2 * yy + 1 - h) as i64;
                if dx * dx * hh + dy * dy * ww <= ww * hh {
                    self.put(x + xx, y + yy, c);
                }
            }
        }
    }
    fn round(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, c: Color) {
        for yy in 0..h {
            for xx in 0..w {
                let dx = if xx < r {
                    r - xx - 1
                } else if xx >= w - r {
                    xx - (w - r)
                } else {
                    0
                };
                let dy = if yy < r {
                    r - yy - 1
                } else if yy >= h - r {
                    yy - (h - r)
                } else {
                    0
                };
                if dx * dx + dy * dy < r * r || (dx == 0 && dy == 0) {
                    self.put(x + xx, y + yy, c);
                }
            }
        }
    }
    fn line(&mut self, x1: i32, y1: i32, x2: i32, y2: i32, width: i32, c: Color) {
        let steps = (x2 - x1).abs().max((y2 - y1).abs()).max(1);
        for i in 0..=steps {
            self.ellipse(
                x1 + (x2 - x1) * i / steps - width / 2,
                y1 + (y2 - y1) * i / steps - width / 2,
                width,
                width,
                c,
            );
        }
    }
    fn paw(&mut self, x: i32, y: i32, p: Palette) {
        self.ellipse(x, y, 34, 24, p.edge);
        self.ellipse(x + 2, y + 2, 30, 20, p.base);
        self.ellipse(x + 5, y + 4, 17, 7, p.light);
        self.ellipse(x + 10, y + 11, 14, 8, p.cheek);
        self.ellipse(x + 5, y + 9, 5, 6, p.cheek);
        self.ellipse(x + 24, y + 9, 5, 6, p.cheek);
    }
}

/// A compact keyboard, drawn once into each cached animation frame.
fn keyboard(c: &mut Canvas, pose: usize) {
    let rim = 0xff252638;
    let shell = 0xff41435d;
    let key = 0xff747994;
    let top = 0xffa0a6bc;
    c.round(11, 86, 122, 25, 6, rim);
    c.round(13, 87, 118, 20, 4, shell);
    for row in 0..3 {
        for col in 0..12 {
            let x = 17 + col * 9 + (row % 2) * 2;
            let y = 89 + row * 5;
            let pressed = (pose == 1 && (2..=4).contains(&col) && row == 1)
                || (pose == 2 && (7..=9).contains(&col) && row == 1);
            c.round(x, y, 7, 4, 2, if pressed { 0xffb58af6 } else { rim });
            c.round(x + 1, y + 1, 5, 2, 1, if pressed { 0xffe6c6ff } else { key });
        }
    }
    c.round(39, 103, 55, 4, 2, rim);
    c.round(41, 103, 51, 2, 1, top);
    c.round(19, 103, 14, 3, 1, key);
    c.round(100, 103, 22, 3, 1, key);
    c.put(126, 100, 0xff8adcc2);
}

/// Original soft-bodied Puffs. Poses 1/2 press opposite halves of the keyboard.
pub fn render(skin: u32, pose: usize) -> Vec<Color> {
    let p = skin_palette(skin);
    let mut c = Canvas::new();
    // A curled fin and four families of head silhouettes.
    c.ellipse(108, 48, 34, 37, p.edge);
    c.ellipse(111, 50, 28, 31, p.shade);
    c.ellipse(115, 51, 21, 21, p.base);
    c.ellipse(120, 55, 10, 10, p.edge);
    c.ellipse(122, 57, 6, 6, p.light);
    match (skin / 4) % 4 {
        0 => {
            for x in [34, 94] {
                c.line(x, 32, x - 5, 15, 11, p.edge);
                c.line(x, 31, x - 5, 16, 7, p.base);
                c.ellipse(x - 11, 9, 12, 12, p.edge);
                c.ellipse(x - 9, 10, 8, 8, p.cheek);
            }
        }
        1 => {
            for (x, flip) in [(31, -1), (102, 1)] {
                c.line(x, 32, x + flip * 9, 16, 11, p.edge);
                c.line(x, 31, x + flip * 9, 17, 7, p.light);
                c.ellipse(x + flip * 9 - 5, 12, 10, 9, p.cheek);
            }
        }
        2 => {
            c.ellipse(47, 13, 42, 24, p.edge);
            c.ellipse(49, 15, 38, 21, p.base);
            c.ellipse(59, 15, 19, 9, p.light);
        }
        _ => {
            for x in [29, 99] {
                c.ellipse(x, 17, 17, 23, p.edge);
                c.ellipse(x + 2, 19, 13, 18, p.base);
                c.ellipse(x + 4, 21, 8, 9, p.cheek);
            }
        }
    }
    // Layered body with a lit crown, a shaded belly and a few clustered pixels.
    c.ellipse(17, 24, 106, 65, p.edge);
    c.ellipse(19, 26, 102, 61, p.shade);
    c.ellipse(20, 25, 99, 55, p.base);
    c.ellipse(28, 28, 36, 12, p.light);
    c.round(34, 30, 15, 3, 2, p.shine);
    c.put(52, 33, p.shine);
    c.ellipse(49, 67, 41, 15, p.light);
    // Eyes and muzzle stay crisp at the widget's native size.
    if pose == 3 {
        c.line(38, 53, 50, 55, 3, p.edge);
        c.line(81, 55, 93, 53, 3, p.edge);
        c.line(64, 61, 69, 63, 2, p.edge);
        c.line(69, 63, 74, 61, 2, p.edge);
    } else {
        for x in [37, 81] {
            if pose == 6 && x == 81 {
                c.line(82, 54, 95, 52, 3, p.edge);
                continue;
            }
            c.ellipse(x - 1, 42, 17, 21, p.shade);
            c.ellipse(x, 43, 15, 19, p.edge);
            c.ellipse(x + 3, 45, 6, 7, 0xfff8fff4);
            c.ellipse(x + 9, 55, 3, 3, p.light);
        }
        c.line(64, 60, 68, 63, 2, p.edge);
        c.line(68, 63, 72, 60, 2, p.edge);
    }
    c.ellipse(27, 61, 12, 7, p.cheek);
    c.ellipse(94, 61, 12, 7, p.cheek);
    // Keep the head within the keyboard width and leave room for accessories.
    let head = c.pixels.clone();
    c.pixels.fill(0);
    for y in 0..82i32 {
        for x in 0..WIDTH as i32 {
            let sx = 72 + (x - 72) * 100 / 90;
            let sy = 80 + (y - 80) * 100 / 90;
            if (0..WIDTH as i32).contains(&sx) && (0..HEIGHT as i32).contains(&sy) {
                c.put(x, y, head[sy as usize * WIDTH + sx as usize]);
            }
        }
    }
    keyboard(&mut c, pose);
    // Arms move with the paws, so the stroke reads as a connected gesture.
    let (left, right) = match pose {
        1 => (88, 76),
        2 => (76, 88),
        4 => (73, 73),
        5 => (89, 89),
        6 => (78, 82),
        7 => (82, 78),
        _ => (82, 82),
    };
    for (x, y) in [(30, left), (80, right)] {
        c.line(x + 7, 72, x + 10, y + 3, 15, p.edge);
        c.line(x + 10, y + 3, x + 15, y + 8, 15, p.edge);
        c.line(x + 7, 72, x + 10, y + 3, 11, p.shade);
        c.line(x + 10, y + 3, x + 15, y + 8, 11, p.shade);
        c.paw(x, y, p);
    }
    if skin >= 4 {
        let pattern = (skin - 4) % 4;
        match pattern {
            0 => {
                for x in [30, 43, 88, 101] {
                    c.ellipse(x, 32, 6, 4, p.light);
                }
            }
            1 => {
                for x in [48, 57, 78, 87] {
                    c.line(x, 30, x + 3, 36, 3, p.shade);
                }
            }
            2 => {
                for x in [31, 94] {
                    c.line(x, 34, x + 4, 30, 2, p.shine);
                    c.line(x + 4, 30, x + 8, 34, 2, p.shine);
                }
            }
            _ => {
                for x in [37, 52, 83, 98] {
                    c.ellipse(x, 31, 4, 5, p.cheek);
                }
            }
        }
    }
    c.pixels
}

fn skin_palette(skin: u32) -> Palette {
    if skin < 4 {
        return PALETTES[skin as usize];
    }
    const COLORS: [(u32, u32, u32); 7] = [
        (112, 75, 135),
        (74, 125, 133),
        (166, 82, 94),
        (110, 128, 72),
        (151, 95, 64),
        (70, 90, 153),
        (142, 76, 122),
    ];
    let (r, g, b) = COLORS[((skin - 4) / 4) as usize % COLORS.len()];
    Palette {
        edge: rgb(r / 3, g / 3, b / 3),
        shade: rgb(r * 3 / 4, g * 3 / 4, b * 3 / 4),
        base: rgb(r, g, b),
        light: rgb((r + 40).min(255), (g + 40).min(255), (b + 40).min(255)),
        shine: rgb((r + 75).min(255), (g + 75).min(255), (b + 75).min(255)),
        cheek: rgb(224, 135, 162),
    }
}

/// Render a data-only SDK skin using the same poses as the built-in character.
pub fn render_custom(base: u32, accent: u32, pattern: u8, pose: usize) -> Vec<u32> {
    let source_id = 4 + (pattern as u32 % 4);
    let p = skin_palette(source_id);
    fn blend(a: u32, b: u32, n: u32, d: u32) -> u32 {
        let mut out = 0xff000000;
        for shift in [0, 8, 16] {
            let x = (a >> shift) & 255;
            let y = (b >> shift) & 255;
            out |= ((x * (d - n) + y * n) / d) << shift;
        }
        out
    }
    let replacements = [
        (p.edge, blend(base, 0xff111522, 3, 4)),
        (p.shade, blend(base, 0xff111522, 1, 3)),
        (p.base, base),
        (p.light, blend(base, 0xffffffff, 1, 4)),
        (p.shine, blend(base, 0xffffffff, 1, 2)),
        (p.cheek, accent),
    ];
    let mut pixels = render(source_id, pose);
    for pixel in &mut pixels {
        if let Some((_, to)) = replacements.iter().find(|(from, _)| from == pixel) {
            *pixel = *to;
        }
    }
    pixels
}

/// Return one of the original raster decorations as a transparent RGBA layer.
pub fn render_decor_asset(id: usize) -> Vec<u32> {
    crate::raster::decoration(id)
}

/// Composite a raster decoration over the character. IDs are one-based; zero means none.
pub fn render_accessorized(skin: u32, pose: usize, accessory: u32) -> Vec<Color> {
    let mut pixels = render(skin, pose);
    if accessory > 0 {
        let overlay = crate::raster::headwear_layer(&render_decor_asset((accessory - 1) as usize));
        for (pixel, item) in pixels.iter_mut().zip(overlay) {
            if item != 0 {
                *pixel = item;
            }
        }
    }
    pixels
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frames_have_transparent_margins_and_differ() {
        for skin in 0..SKINS {
            let idle = render(skin as u32, 0);
            assert_eq!(idle.len(), WIDTH * HEIGHT);
            assert_eq!(idle[0], 0);
            assert_ne!(idle, render(skin as u32, 1));
            assert_ne!(idle, render(skin as u32, 3));
            for pose in [2, 4, 5, 6, 7] {
                assert_ne!(idle, render(skin as u32, pose));
            }
        }
        assert_ne!(render_counter(0), render_counter(123));
    }
}
