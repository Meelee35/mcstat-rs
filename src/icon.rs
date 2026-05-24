use crate::logger::fatal;
use base64::{Engine, engine::general_purpose};
use image::{ImageReader, imageops::FilterType};
use std::io::Cursor;

pub fn render(data: &str, size: u8) {
    let img_bytes = extract_bytes(data);
    if let Err(ex) = draw(&img_bytes, size.into()) {
        fatal("Error rendering image", Some(ex.to_string()))
    }
}

fn extract_bytes(data: &str) -> Vec<u8> {
    let payload = data.split_once(',').map_or(data, |(_, after)| after);
    general_purpose::STANDARD.decode(payload).unwrap()
}

fn block(r: u8, g: u8, b: u8) -> String {
    format!("\x1b[48;2;{r};{g};{b}m ")
}

fn draw(img_bytes: &[u8], size: u32) -> anyhow::Result<()> {
    let img = ImageReader::new(Cursor::new(img_bytes))
        .with_guessed_format()?
        .decode()?
        .into_rgba8();
    let img = image::imageops::resize(&img, size, size, FilterType::Nearest);

    for y in 0..size {
        let mut line = String::new();
        for x in 0..size {
            let [r, g, b, a] = img.get_pixel(x, y).0;

            let pixel = if a < 128 {
                "\x1b[0m ".to_owned()
            } else {
                block(r, g, b)
            };

            line += &pixel.repeat(2);
        }
        println!("{line}\x1b[0m");
    }
    println!();

    Ok(())
}
