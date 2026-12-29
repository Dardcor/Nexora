use base64::{engine::general_purpose::STANDARD, Engine};
use egui::ColorImage;
use png::{BitDepth, ColorType, Decoder, Limits, Transformations};

pub fn decode(data: &str) -> Option<ColorImage> {
    if data.len() > 350_000 {
        return None;
    }
    let bytes = STANDARD
        .decode(data.strip_prefix("data:image/png;base64,")?)
        .ok()?;
    decode_png(&bytes)
}

pub fn decode_png(bytes: &[u8]) -> Option<ColorImage> {
    decode_bounded_png(bytes, 256, 256, 1_048_576)
}

pub fn decode_ntp_png(bytes: &[u8]) -> Option<ColorImage> {
    decode_bounded_png(bytes, 3840, 2160, 36_000_000)
}

fn decode_bounded_png(
    bytes: &[u8],
    max_width: u32,
    max_height: u32,
    max_bytes: usize,
) -> Option<ColorImage> {
    let mut decoder = Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_limits(Limits { bytes: max_bytes });
    decoder.set_transformations(Transformations::EXPAND | Transformations::STRIP_16);
    let mut reader = decoder.read_info().ok()?;
    let info = reader.info();
    if info.width == 0 || info.height == 0 || info.width > max_width || info.height > max_height {
        return None;
    }
    let mut buffer = vec![0; reader.output_buffer_size()?];
    let frame = reader.next_frame(&mut buffer).ok()?;
    if frame.bit_depth != BitDepth::Eight {
        return None;
    }
    let pixels = &buffer[..frame.buffer_size()];
    let rgba = match frame.color_type {
        ColorType::Rgba => pixels.to_vec(),
        ColorType::Rgb => pixels
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[1], p[2], 255])
            .collect(),
        ColorType::Grayscale => pixels.iter().flat_map(|&v| [v, v, v, 255]).collect(),
        ColorType::GrayscaleAlpha => pixels
            .as_chunks::<2>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[0], p[0], p[1]])
            .collect(),
        ColorType::Indexed => return None,
    };
    let size = [frame.width as usize, frame.height as usize];
    (rgba.len() == size[0] * size[1] * 4).then(|| ColorImage::from_rgba_unmultiplied(size, &rgba))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_bounded_png_images() {
        let image = format!(
            "data:image/png;base64,{}",
            STANDARD.encode(include_bytes!("../assets/icon-256.png"))
        );
        assert_eq!(decode(&image).unwrap().resolution(), [256, 256]);
        let oversized = format!(
            "data:image/png;base64,{}",
            STANDARD.encode(include_bytes!("../assets/icon-512.png"))
        );
        assert!(decode(&oversized).is_none());
        assert!(decode("data:image/png;base64,invalid").is_none());
        assert!(decode("https://example.org/favicon.png").is_none());
    }
}
