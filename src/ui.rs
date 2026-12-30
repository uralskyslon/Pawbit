//! Pixel surfaces shared by the widget and the collection panel.
pub struct Surface {
    pub w: usize,
    pub h: usize,
    pub pixels: Vec<u32>,
}
pub const THEME_COLORS: [u32; 12] = [
    0xff8b5cf6, 0xffc084fc, 0xff60a5fa, 0xff5eead4, 0xfff472b6, 0xfffb923c, 0xffa78bfa, 0xff38bdf8,
    0xff4ade80, 0xfffda4af, 0xfffacc15, 0xff818cf8,
];
pub fn blend(a: u32, b: u32, n: u32, d: u32) -> u32 {
    let mut c = 0xff000000;
    for shift in [0, 8, 16] {
        c |= ((((a >> shift) & 255) * (d - n) + ((b >> shift) & 255) * n) / d) << shift;
    }
    c
}
pub fn widget_header(_remaining: [u64; 2], color: u32, notice: bool) -> Vec<u32> {
    let mut s = Surface::new(144, 26);
    if !notice {
        return s.pixels;
    }
    s.round(8, 1, 128, 24, 5, 0xff252b3b);
    s.round(10, 3, 124, 20, 4, blend(color, 0xfff6dfbd, 3, 4));
    s.icon(12, 1, 0, 3);
    s.pixels
}
impl Surface {
    pub fn settings_star(&mut self, x: i32, y: i32) {
        const STAR: [&str; 16] = [
            ".......oo.......", "......o++o......", "......o++o......", ".....o++++o.....",
            "oooooo++++oooooo", ".o++++++++++++o.", "..o++++++++++o..", "...o++++++++o...",
            "...o++++++++o...", "..o++++oo++++o..", "..o++oo..oo++o..", ".o++o......o++o.",
            ".o+o........o+o.", "oo............oo", "................", "................",
        ];
        for (dy, row) in STAR.iter().enumerate() {
            for (dx, c) in row.bytes().enumerate() {
                if c != b'.' { self.rect(x + dx as i32, y + dy as i32, 1, 1,
                    if c == b'o' { 0xff51416f } else { 0xffffce83 }); }
            }
        }
    }
    pub fn skin_preview(&mut self, x: i32, y: i32, id: u32) {
        let pixels = crate::art::render(id, 0);
        for yy in 0..22 {
            for xx in 0..28 {
                let sx = 15 + xx * 4;
                let sy = 8 + yy * 4;
                let c = pixels[sy as usize * crate::art::WIDTH + sx as usize];
                if c != 0 {
                    self.rect(x + xx, y + yy, 1, 1, c);
                }
            }
        }
    }
    pub fn number(&mut self, x: i32, y: i32, s: &str, c: u32) {
        const D: [[u8; 5]; 10] = [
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
        ];
        for (i, ch) in s.chars().enumerate() {
            let rows = if let Some(n) = ch.to_digit(10) {
                D[n as usize]
            } else {
                match ch {
                    ':' => [0, 2, 0, 2, 0],
                    'K' => [5, 5, 6, 5, 5],
                    '!' => [2, 2, 2, 0, 2],
                    _ => [0; 5],
                }
            };
            for (yy, row) in rows.iter().enumerate() {
                for xx in 0..3 {
                    if row & (1 << (2 - xx)) != 0 {
                        self.rect(x + i as i32 * 5 + xx, y + yy as i32, 1, 1, c);
                    }
                }
            }
        }
    }
    pub fn new(w: usize, h: usize) -> Self {
        Self {
            w,
            h,
            pixels: vec![0; w * h],
        }
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        for yy in y.max(0)..(y + h).min(self.h as i32) {
            for xx in x.max(0)..(x + w).min(self.w as i32) {
                self.pixels[yy as usize * self.w + xx as usize] = c;
            }
        }
    }
    pub fn round(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, c: u32) {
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
                if dx * dx + dy * dy < r * r {
                    self.rect(x + xx, y + yy, 1, 1, c);
                }
            }
        }
    }
    pub fn icon(&mut self, x: i32, y: i32, id: usize, kind: usize) {
        let edge = 0xff252b3b;
        const COLORS: [u32; 12] = [
            0xffdc829e, 0xff75b9ac, 0xffc7a466, 0xff909ce3, 0xffdf8a62, 0xff81a1d1, 0xffb18ed0,
            0xff91b66e, 0xffd0a6bc, 0xff6faec7, 0xffc77d75, 0xffb3b9c8,
        ];
        let c = COLORS[id % 12];
        match kind {
            0 => {
                // portrait
                self.round(x + 1, y + 3, 22, 18, 5, edge);
                self.round(x + 3, y + 5, 18, 14, 4, c);
                self.rect(x + 6, y + 1, 5, 6, c);
                self.rect(x + 15, y + 1, 5, 6, c);
                self.rect(x + 7, y + 10, 3, 4, edge);
                self.rect(x + 15, y + 10, 3, 4, edge);
            }
            1 => {
                // eight accessory silhouettes
                match id % 8 {
                    0 => {
                        self.round(x + 1, y + 5, 10, 14, 3, edge);
                        self.round(x + 13, y + 5, 10, 14, 3, edge);
                        self.rect(x + 3, y + 8, 7, 8, c);
                        self.rect(x + 14, y + 8, 7, 8, c);
                        self.rect(x + 10, y + 9, 4, 6, 0xfff1d4a0);
                    }
                    1 => {
                        self.rect(x + 11, y + 8, 3, 15, edge);
                        self.round(x + 2, y + 5, 11, 8, 4, c);
                        self.round(x + 12, y + 1, 10, 9, 4, c);
                    }
                    2 => {
                        self.rect(x + 2, y + 10, 20, 11, edge);
                        self.rect(x + 4, y + 11, 16, 8, c);
                        for k in 0..3 {
                            self.rect(x + 4 + k * 6, y + 5, 4, 8, c);
                        }
                    }
                    3 => {
                        self.round(x + 3, y + 3, 18, 19, 6, edge);
                        self.round(x + 5, y + 5, 14, 15, 5, c);
                    }
                    4 => {
                        self.rect(x + 4, y + 3, 16, 5, edge);
                        self.round(x + 5, y + 7, 14, 15, 4, c);
                        self.rect(x + 8, y + 10, 4, 7, 0xfff4ddad);
                    }
                    5 => {
                        self.round(x + 1, y + 5, 22, 15, 6, edge);
                        self.round(x + 3, y + 7, 18, 11, 5, c);
                        self.rect(x + 11, y + 8, 2, 9, edge);
                    }
                    6 => {
                        self.rect(x + 10, y + 2, 4, 21, c);
                        self.rect(x + 2, y + 8, 20, 7, edge);
                        self.rect(x + 4, y + 9, 16, 4, c);
                    }
                    _ => {
                        self.round(x + 5, y + 2, 14, 17, 6, edge);
                        self.round(x + 7, y + 4, 10, 12, 4, c);
                        self.rect(x + 10, y + 16, 4, 7, c);
                    }
                }
            }
            2 => {
                self.round(x + 1, y + 2, 22, 20, 3, edge);
                self.round(x + 3, y + 4, 18, 16, 2, c);
                self.rect(x + 4, y + 7, 16, 3, edge);
                self.rect(x + 7, y + 12, 4, 5, 0xffe6d3ac);
            }
            _ => {
                // chest
                self.round(x + 1, y + 5, 22, 17, 4, edge);
                self.round(x + 3, y + 7, 18, 13, 3, 0xffa66c49);
                self.rect(x + 3, y + 11, 18, 3, 0xffe2b875);
                self.rect(x + 10, y + 11, 4, 6, 0xfff3d590);
            }
        }
        // Distinct small inlays across variants.
        if kind != 3 {
            self.rect(x + 5 + (id / 12 % 3) as i32 * 4, y + 17, 2, 2, 0xfff2d2a4);
        }
        if kind == 1 && id >= 8 {
            let jewel = if id < 16 { 0xfff0d399 } else { 0xffc7b1ef };
            self.rect(x + 2 + (id % 4) as i32 * 4, y + 2, 3, 2, jewel);
            self.rect(x + 19, y + 18, 3, 3, jewel);
        }
    }
}
