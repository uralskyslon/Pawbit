//! Export a contact sheet of the mobile raster collection as PPM.
//! Usage: cargo run --example atelier_preview -- path/to/preview.ppm
use pawbit::{art, atelier};
fn main() -> std::io::Result<()> {
    let path = std::env::args_os().nth(1).expect("output path required");
    let (cols, rows) = (8, 4);
    let (w, h) = (cols * art::WIDTH, rows * art::HEIGHT);
    let mut image = vec![0xff252b35u32; w * h];
    for n in 0..cols * rows {
        let skin = (n * 7) % atelier::SKINS;
        let hat = if n >= 16 {
            Some(atelier::SKINS + (n * 5) % atelier::HATS)
        } else {
            None
        };
        let frame = atelier::frame(Some(skin), hat, 0);
        for y in 0..art::HEIGHT {
            for x in 0..art::WIDTH {
                let c = frame[y * art::WIDTH + x];
                if c != 0 {
                    image[(n / cols * art::HEIGHT + y) * w + n % cols * art::WIDTH + x] = c;
                }
            }
        }
    }
    let mut out = format!("P6\n{w} {h}\n255\n").into_bytes();
    for c in image {
        out.extend_from_slice(&[(c >> 16) as u8, (c >> 8) as u8, c as u8]);
    }
    std::fs::write(path, out)
}
