use qrcode::QrCode;
use qrcode::types::Color;
use image::{ImageBuffer, Luma};

pub fn generate_qr(data: &str, path: &str) {
    let code = QrCode::new(data.as_bytes()).unwrap();

    let width = code.width();
    let scale = 10;

    let img_size = width * scale;
    let mut image = ImageBuffer::new(img_size as u32, img_size as u32);

    for x in 0..width {
        for y in 0..width {
            let pixel = if code[(x, y)] == Color::Dark {
                Luma([0u8]) // black
            } else {
                Luma([255u8]) // white
            };

            for dx in 0..scale {
                for dy in 0..scale {
                    image.put_pixel(
                        (x * scale + dx) as u32,
                        (y * scale + dy) as u32,
                        pixel,
                    );
                }
            }
        }
    }

    image.save(path).unwrap();
}