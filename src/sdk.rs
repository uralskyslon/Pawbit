//! Data-only collection packs. No executable files are loaded.
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type {
    Skin,
    Theme,
    Hat,
}
#[derive(Clone, Debug)]
pub struct Item {
    pub kind: Type,
    pub id: String,
    pub name: String,
    pub base: u32,
    pub accent: u32,
    pub pattern: u8,
    pub sprite: Option<Vec<Vec<u8>>>,
}
#[derive(Default, Debug)]
pub struct Catalog {
    pub items: Vec<Item>,
    pub errors: Vec<String>,
}

fn color(s: &str) -> Option<u32> {
    let hex = s.strip_prefix('#')?;
    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    Some(0xff000000 | u32::from_str_radix(hex, 16).ok()?)
}
pub fn valid_id(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 48
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"._-".contains(&b))
}
pub fn parse_line(s: &str) -> Result<Item, &'static str> {
    let p: Vec<_> = s.split('|').map(str::trim).collect();
    let kind = match p.first().copied() {
        Some("skin") => Type::Skin,
        Some("theme") => Type::Theme,
        Some("hat") => Type::Hat,
        _ => return Err("expected skin, theme or hat"),
    };
    if (kind == Type::Skin && !(6..=7).contains(&p.len()))
        || (kind == Type::Theme && p.len() != 5)
        || (kind == Type::Hat && !(6..=7).contains(&p.len()))
    {
        return Err("wrong number of fields");
    }
    if !valid_id(p[1]) {
        return Err("invalid id");
    }
    if p[2].is_empty() || p[2].chars().count() > 24 || p[2].chars().any(char::is_control) {
        return Err("invalid name");
    }
    let base = color(p[3]).ok_or("invalid base color")?;
    let accent = color(p[4]).ok_or("invalid accent color")?;
    let pattern = if kind == Type::Hat {
        p[5].parse::<u8>()
            .ok()
            .filter(|n| *n < 16)
            .ok_or("hat pattern must be 0..15")?
    } else if kind == Type::Skin {
        p[5].parse::<u8>()
            .ok()
            .filter(|n| *n < 4)
            .ok_or("pattern must be 0..3")?
    } else {
        0
    };
    if p.len() == 7 && !valid_sprite_name(p[6]) {
        return Err("invalid sprite filename");
    }
    Ok(Item {
        kind,
        id: p[1].into(),
        name: p[2].into(),
        base,
        accent,
        pattern,
        sprite: None,
    })
}
fn valid_sprite_name(s: &str) -> bool {
    s.len() <= 64
        && s.ends_with(".txt")
        && s != "pack.txt"
        && !s.contains("..")
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
}
fn parse_sprite(s: &str) -> Result<Vec<Vec<u8>>, &'static str> {
    let frames: Vec<_> = s
        .trim_start_matches('\u{feff}')
        .trim()
        .split("---")
        .collect();
    if frames.len() != 1 && frames.len() != 8 {
        return Err("sprite needs 1 or 8 frames");
    }
    let mut out = Vec::new();
    for frame in frames {
        let rows: Vec<_> = frame.trim_matches(['\r', '\n']).lines().collect();
        if rows.len() != 28
            || rows
                .iter()
                .any(|r| r.len() != 36 || !r.bytes().all(|b| b".BSLHEA".contains(&b)))
        {
            return Err("sprite must be 36x28 using . B S L H E A");
        }
        out.push(rows.iter().flat_map(|r| r.bytes()).collect());
    }
    Ok(out)
}
pub fn render_item(item: &Item, pose: usize) -> Vec<u32> {
    let Some(frames) = &item.sprite else {
        return crate::art::render_custom(item.base, item.accent, item.pattern, pose);
    };
    let mut out = vec![0; crate::art::WIDTH * crate::art::HEIGHT];
    for y in 0..28 {
        for x in 0..36 {
            let color = match frames[pose % frames.len()][y * 36 + x] {
                b'B' => item.base,
                b'A' => item.accent,
                b'E' => crate::ui::blend(item.base, 0xff111522, 3, 4),
                b'S' => crate::ui::blend(item.base, 0xff111522, 1, 3),
                b'L' => crate::ui::blend(item.base, 0xffffffff, 1, 4),
                b'H' => crate::ui::blend(item.base, 0xffffffff, 1, 2),
                _ => 0,
            };
            for dy in 0..4 {
                for dx in 0..4 {
                    out[(y * 4 + dy) * crate::art::WIDTH + x * 4 + dx] = color;
                }
            }
        }
    }
    out
}
/// Hat layer in character coordinates, shared with the desktop renderer.
pub fn render_hat(item: &Item) -> Vec<u32> {
    if item.sprite.is_some() {
        return render_item(item, 0);
    }
    let mut s = crate::ui::Surface::new(crate::art::WIDTH, crate::art::HEIGHT);
    let edge = crate::ui::blend(item.base, 0xff111522, 3, 4);
    let light = crate::ui::blend(item.base, 0xffffffff, 1, 3);
    let shape = item.pattern % 8;
    s.round(53, 19, 38, 6, 3, edge);
    s.round(55, 19, 34, 4, 2, item.accent);
    match shape {
        0 => {
            s.round(60, 5, 24, 17, 5, edge);
            s.round(62, 6, 20, 14, 4, item.base);
        }
        1 => {
            s.round(62, 1, 20, 21, 3, edge);
            s.round(64, 3, 16, 17, 2, item.base);
        }
        2 => {
            for x in [59, 68, 77] {
                s.round(x, 6, 8, 15, 3, edge);
                s.round(x + 2, 8, 4, 12, 2, item.base);
            }
        }
        3 => {
            for y in 4..21 {
                let w = 3 + (y - 4) * (y - 4) / 9;
                s.rect(72 - w / 2, y, w, 1, if y < 9 { light } else { item.base });
            }
        }
        4 => {
            s.round(58, 9, 28, 12, 5, edge);
            s.round(60, 10, 24, 10, 4, item.base);
            s.round(74, 16, 17, 5, 2, light);
        }
        5 => {
            s.round(60, 4, 24, 18, 8, edge);
            s.round(62, 5, 20, 15, 7, item.base);
            s.round(70, 0, 5, 7, 2, item.accent);
        }
        6 => {
            for x in [59, 67, 75, 81] {
                s.round(x, 5 + (x % 3), 5, 16, 2, edge);
                s.rect(x + 1, 9, 3, 11, item.base);
            }
        }
        _ => {
            s.round(58, 7, 28, 15, 3, edge);
            s.round(60, 9, 24, 11, 3, item.base);
            s.rect(66, 4, 12, 5, light);
        }
    }
    s.rect(62, 17, 20, 3, item.accent);
    if item.pattern >= 8 {
        s.round(69, 13, 6, 6, 2, light);
    }
    s.pixels
}
pub fn scan(root: &Path) -> Catalog {
    let mut c = Catalog::default();
    let entries = match fs::read_dir(root) {
        Ok(e) => e,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return c,
        Err(e) => {
            c.errors.push(format!("{}: {e}", root.display()));
            return c;
        }
    };
    let mut packs: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    packs.sort();
    for pack in packs {
        let file = pack.join("pack.txt");
        let data = match fs::read(&file) {
            Ok(b) if b.len() <= 65536 => match String::from_utf8(b) {
                Ok(s) => s,
                Err(_) => {
                    c.errors.push(format!("{}: invalid UTF-8", file.display()));
                    continue;
                }
            },
            Ok(_) => {
                c.errors.push(format!("{}: file too large", file.display()));
                continue;
            }
            Err(e) => {
                c.errors.push(format!("{}: {e}", file.display()));
                continue;
            }
        };
        for (n, line) in data.trim_start_matches('\u{feff}').lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let result = parse_line(line).and_then(|mut item| {
                if c.items.len() >= 512 {
                    return Err("catalog limit is 512");
                }
                if c.items.iter().any(|i| i.id == item.id) {
                    return Err("duplicate id");
                }
                if let Some(name) = line.split('|').nth(6) {
                    let path = pack.join(name.trim());
                    let canonical_pack =
                        fs::canonicalize(&pack).map_err(|_| "cannot resolve pack")?;
                    let canonical_file =
                        fs::canonicalize(&path).map_err(|_| "sprite file not found")?;
                    if canonical_file.parent() != Some(canonical_pack.as_path()) {
                        return Err("sprite must be inside pack");
                    }
                    let metadata =
                        fs::metadata(&canonical_file).map_err(|_| "cannot read sprite")?;
                    if !metadata.is_file() || metadata.len() > 65536 {
                        return Err("invalid sprite file size");
                    }
                    let sprite =
                        fs::read_to_string(canonical_file).map_err(|_| "sprite must be UTF-8")?;
                    item.sprite = Some(parse_sprite(&sprite)?);
                }
                Ok(item)
            });
            match result {
                Ok(i) => c.items.push(i),
                Err(e) => c.errors.push(format!("{}:{}: {e}", file.display(), n + 1)),
            }
        }
    }
    c
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates_manifest() {
        assert!(parse_line("skin|demo.moon|Луна|#556688|#ff88aa|2").is_ok());
        assert!(parse_line("theme|demo.ice|Лёд|#abcdef|#123456").is_ok());
        assert!(parse_line("hat|demo.hat|Шляпа|#7751b5|#f4b4d2|0|hat.txt").is_ok());
        assert!(parse_line("skin|../bad|Bad|#ffffff|#000000|0").is_err());
        assert!(parse_line("skin|x|Bad|#ffffff|#000000|4").is_err());
        assert!(parse_line("theme|x|Bad|red|#000000").is_err());
        assert!(parse_line("skin|x|Bad|#ffffff|#000000|0|../x.txt").is_err());
        assert!(parse_sprite("invalid").is_err());
        assert!(parse_sprite(&vec!["B".repeat(36); 28].join("\n")).is_ok());
    }
}
