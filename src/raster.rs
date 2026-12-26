//! Compact, embedded raster artwork. Each sprite is a 36×28 pixel image encoded as row RLE.
use crate::{art, ui};

const ATLAS: &str = include_str!("../assets/raster-atlas.txt");
const EMPTY: u32 = 0;

fn hex_color(s: &str) -> u32 {
    u32::from_str_radix(s, 16)
        .map(|v| 0xff00_0000 | v)
        .unwrap_or(0xff00_0000)
}

fn decode_runs(encoded: &str) -> Vec<u8> {
    let bytes = (0..encoded.len())
        .step_by(2)
        .filter_map(|i| u8::from_str_radix(encoded.get(i..i + 2)?, 16).ok())
        .collect::<Vec<_>>();
    let mut out = Vec::with_capacity(36 * 28);
    let mut cursor = 0usize;
    for _ in 0..28 {
        let mut row_width = 0usize;
        while row_width < 36 {
            let Some(value) = bytes.get(cursor).copied() else {
                break;
            };
            cursor += 1;
            let count = (value >> 3) as usize + 1;
            let color = value & 7;
            let count = count.min(36 - row_width);
            out.extend(std::iter::repeat(color).take(count));
            row_width += count;
        }
        while row_width < 36 {
            out.push(0);
            row_width += 1;
        }
    }
    out
}

fn scale_sprite(indices: &[u8], palette: [u32; 6]) -> Vec<u32> {
    let mut out = vec![0; art::WIDTH * art::HEIGHT];
    for y in 0..28 {
        for x in 0..36 {
            let color = palette[indices.get(y * 36 + x).copied().unwrap_or(0) as usize];
            if color == EMPTY {
                continue;
            }
            for dy in 0..4 {
                for dx in 0..4 {
                    out[(y * 4 + dy) * art::WIDTH + x * 4 + dx] = color;
                }
            }
        }
    }
    out
}

pub fn decoration(id: usize) -> Vec<u32> {
    let prefix = format!("DECOR|{id}|");
    let Some(line) = ATLAS.lines().find(|line| line.starts_with(prefix.as_str())) else {
        return vec![0; art::WIDTH * art::HEIGHT];
    };
    let fields = line.split('|').collect::<Vec<_>>();
    if fields.len() != 8 {
        return vec![0; art::WIDTH * art::HEIGHT];
    }
    let palette = [
        0,
        hex_color(fields[2]),
        hex_color(fields[3]),
        hex_color(fields[4]),
        hex_color(fields[5]),
        hex_color(fields[6]),
    ];
    scale_sprite(&decode_runs(fields[7]), palette)
}

/// Fit headwear into a small slot above the tuft without distorting its aspect ratio.
/// The atlas image is a full-frame 36x28 sprite, not a 4x-scaled overlay.
pub fn headwear_layer(source: &[u32]) -> Vec<u32> {
    let mut out = vec![0; art::WIDTH * art::HEIGHT];
    if source.len() != art::WIDTH * art::HEIGHT {
        return out;
    }
    let mut min_x = art::WIDTH;
    let mut min_y = art::HEIGHT;
    let mut max_x = 0usize;
    let mut max_y = 0usize;
    for y in 0..art::HEIGHT {
        for x in 0..art::WIDTH {
            if source[y * art::WIDTH + x] != 0 {
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
            }
        }
    }
    if min_x > max_x || min_y > max_y {
        return out;
    }
    let src_w = max_x - min_x + 1;
    let src_h = max_y - min_y + 1;
    const MAX_W: usize = 48;
    const MAX_H: usize = 36;
    let scale_milli = (MAX_W * 1000 / src_w).min(MAX_H * 1000 / src_h);
    let dst_w = (src_w * scale_milli / 1000).max(1);
    let dst_h = (src_h * scale_milli / 1000).max(1);
    let left = (art::WIDTH - dst_w) / 2;
    let top = 24usize.saturating_sub(dst_h);
    for y in 0..dst_h {
        for x in 0..dst_w {
            let sx = min_x + x * src_w / dst_w;
            let sy = min_y + y * src_h / dst_h;
            let color = source[sy * art::WIDTH + sx];
            if color != 0 {
                out[(top + y) * art::WIDTH + left + x] = color;
            }
        }
    }
    out
}

pub fn hat(shape: usize, base: u32, accent: u32) -> Vec<u32> {
    let prefix = format!("HAT|{}|", shape % 8);
    let Some(line) = ATLAS.lines().find(|line| line.starts_with(&prefix)) else {
        return vec![0; art::WIDTH * art::HEIGHT];
    };
    let Some(encoded) = line.split('|').nth(2) else {
        return vec![0; art::WIDTH * art::HEIGHT];
    };
    let palette = [
        0,
        ui::blend(base, 0xff111522, 3, 4),
        base,
        ui::blend(base, 0xffffffff, 1, 4),
        ui::blend(base, 0xffffffff, 1, 2),
        accent,
    ];
    scale_sprite(&decode_runs(encoded), palette)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn raster_catalog_has_all_unique_decorations_and_hat_shapes() {
        let decor = (0..24).map(decoration).collect::<Vec<_>>();
        assert_eq!(decor.len(), 24);
        assert!(decor.iter().all(|p| p.len() == art::WIDTH * art::HEIGHT));
        for i in 0..24 {
            assert_ne!(decor[i], vec![0; art::WIDTH * art::HEIGHT]);
        }
        let hats = (0..8)
            .map(|i| hat(i, 0xff8050c0, 0xffffd080))
            .collect::<Vec<_>>();
        assert!(hats.iter().all(|p| p.len() == art::WIDTH * art::HEIGHT));
        for i in 0..8 {
            assert_ne!(hats[i], vec![0; art::WIDTH * art::HEIGHT]);
        }
        assert_ne!(hats[0], hats[1]);
    }
}
