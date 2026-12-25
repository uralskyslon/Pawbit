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

/// Pose 0 rests, 1 and 2 tap alternate paws, 3 sleeps.
pub fn render(skin: u32, pose: usize) -> Vec<Color> {
    let p = skin_palette(skin);
    let mut c = Canvas::new();
    // Little curled tail, behind the body.
    c.ellipse(111, 53, 30, 35, p.edge);
    c.ellipse(114, 56, 24, 29, p.shade);
    c.ellipse(119, 57, 17, 17, p.base);
    c.ellipse(123, 61, 8, 8, p.edge);
    c.ellipse(125, 63, 4, 4, p.light);
    // Square ears and their inset centers.
    for x in [25, 91] {
        c.round(x, 10, 28, 29, 7, p.edge);
        c.round(x + 2, 12, 24, 25, 5, p.base);
        c.round(x + 6, 16, 16, 14, 4, p.cheek);
    }
    // A soft, slightly uneven cloud silhouette.
    c.round(17, 25, 106, 65, 20, p.edge);
    c.round(19, 27, 102, 61, 18, p.shade);
    c.round(20, 27, 99, 55, 17, p.base);
    c.ellipse(28, 28, 34, 13, p.light);
    c.ellipse(33, 30, 18, 5, p.shine);
    // Tuft between the ears.
    c.line(68, 27, 64, 20, 5, p.edge);
    c.line(70, 27, 75, 20, 5, p.edge);
    c.line(68, 27, 65, 21, 2, p.light);
    c.line(71, 27, 75, 21, 2, p.light);
    // Eyes, cheeks and a tiny mouth.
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
            c.ellipse(x, 43, 16, 20, p.edge);
            c.ellipse(x + 3, 45, 6, 7, 0xfff8fff4);
            c.ellipse(x + 9, 55, 3, 3, p.light);
        }
        c.line(64, 60, 68, 63, 2, p.edge);
        c.line(68, 63, 72, 60, 2, p.edge);
    }
    c.ellipse(27, 61, 12, 7, p.cheek);
    c.ellipse(94, 61, 12, 7, p.cheek);
    // Both paws move during each beat.
    let (left, right) = match pose {
        1 => (68, 88),
        2 => (88, 68),
        4 => (67, 67),
        5 => (88, 88),
        6 => (72, 78),
        7 => (78, 72),
        _ => (83, 83),
    };
    c.paw(24, left, p);
    c.paw(76, right, p);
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

/// Render an optional bow, sprout or crown over the base character.
pub fn render_accessorized(skin: u32, pose: usize, accessory: u32) -> Vec<Color> {
    let mut c = Canvas {
        pixels: render(skin, pose),
    };
    let edge = rgb(43, 68, 78);
    match accessory {
        1 => {
            let pink = rgb(243, 135, 164);
            let light = rgb(255, 190, 207);
            for x in [54, 72] {
                c.round(x, 15, 17, 15, 5, edge);
                c.round(x + 2, 17, 13, 11, 3, pink);
                c.ellipse(x + 3, 18, 7, 4, light);
            }
            c.ellipse(65, 17, 10, 11, edge);
            c.ellipse(67, 19, 6, 7, light);
        }
        2 => {
            let green = rgb(82, 171, 105);
            let light = rgb(154, 222, 125);
            c.line(70, 24, 70, 10, 5, edge);
            c.line(70, 24, 70, 10, 2, green);
            c.ellipse(54, 5, 17, 12, edge);
            c.ellipse(56, 7, 13, 8, green);
            c.ellipse(70, 2, 17, 12, edge);
            c.ellipse(72, 4, 13, 8, light);
        }
        3 => {
            let gold = rgb(249, 183, 70);
            let light = rgb(255, 224, 123);
            c.round(56, 14, 29, 13, 3, edge);
            c.round(58, 16, 25, 9, 2, gold);
            for (x, y) in [(58, 7), (69, 4), (80, 7)] {
                c.line(x, y, x + if x < 70 { 4 } else { -4 }, 18, 5, edge);
                c.line(x, y + 1, x + if x < 70 { 4 } else { -4 }, 18, 2, gold);
                c.ellipse(x - 2, y - 2, 5, 5, edge);
                c.ellipse(x - 1, y - 1, 3, 3, light);
            }
            c.ellipse(68, 18, 5, 5, light);
        }
        _ => {}
    }
    c.pixels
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
