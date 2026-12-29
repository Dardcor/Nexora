use egui::{Color32, ColorImage};

const WIDTH: usize = 720;
const HEIGHT: usize = 405;

fn mix(a: [u8; 3], b: [u8; 3], amount: f32) -> Color32 {
    let channel = |index: usize| {
        (f32::from(a[index]) + (f32::from(b[index]) - f32::from(a[index])) * amount)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    Color32::from_rgb(channel(0), channel(1), channel(2))
}

fn noise(x: usize, y: usize) -> u32 {
    let mut value = (x as u32).wrapping_mul(0x9e3779b9) ^ (y as u32).wrapping_mul(0x85ebca6b);
    value ^= value >> 16;
    value = value.wrapping_mul(0x7feb352d);
    value ^ (value >> 15)
}

pub fn dusk() -> ColorImage {
    let ridges: [Vec<f32>; 4] = std::array::from_fn(|layer| {
        (0..WIDTH)
            .map(|x| {
                let x = x as f32 / WIDTH as f32;
                let wave = |frequency: f32, phase: f32| (x * frequency + phase).sin();
                match layer {
                    0 => 0.55 + 0.035 * wave(14.0, 1.0) + 0.018 * wave(35.0, 2.0),
                    1 => {
                        let peak = (1.0 - ((x - 0.75) / 0.20).abs()).max(0.0);
                        0.70 - 0.29 * peak.powf(1.4)
                            + 0.016 * wave(37.0, 0.0)
                            + 0.008 * wave(91.0, 1.0)
                    }
                    2 => 0.76 + 0.036 * wave(12.0, 0.0) + 0.018 * wave(29.0, 3.0),
                    _ => 0.89 + 0.025 * wave(19.0, 2.0) + 0.012 * wave(53.0, 0.0),
                }
            })
            .collect()
    });
    let colors = [[83, 65, 111], [48, 40, 83], [29, 32, 61], [18, 24, 43]];
    let mut pixels = vec![Color32::BLACK; WIDTH * HEIGHT];
    for y in 0..HEIGHT {
        let fy = y as f32 / HEIGHT as f32;
        for (x, _) in ridges[0].iter().enumerate() {
            let fx = x as f32 / WIDTH as f32;
            let sky = if fy < 0.48 {
                mix([20, 25, 59], [169, 74, 103], fy / 0.48)
            } else {
                mix(
                    [169, 74, 103],
                    [249, 149, 88],
                    ((fy - 0.48) / 0.28).min(1.0),
                )
            };
            let dx = (fx - 0.75) * 1.78;
            let dy = fy - 0.40;
            let distance = (dx * dx + dy * dy).sqrt();
            let mut color = if distance < 0.038 {
                Color32::from_rgb(255, 193, 126)
            } else if distance < 0.17 {
                let glow = (1.0 - distance / 0.17) * 0.65;
                let [r, g, b, _] = sky.to_array();
                mix([r, g, b], [255, 166, 100], glow)
            } else {
                sky
            };
            if fy < 0.35 && noise(x, y).is_multiple_of(2100) {
                color = Color32::from_rgb(221, 205, 226);
            }
            for layer in 0..4 {
                if fy >= ridges[layer][x] {
                    let shade = ((fy - ridges[layer][x]) * 1.7).min(1.0);
                    let [r, g, b] = colors[layer];
                    color = mix([r, g, b], [r / 2, g / 2, b / 2], shade);
                }
            }
            pixels[y * WIDTH + x] = color;
        }
    }
    ColorImage::new([WIDTH, HEIGHT], pixels)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn landscape_is_deterministic_and_full_size() {
        let image = dusk();
        assert_eq!(image.resolution(), [WIDTH, HEIGHT]);
        assert_eq!(image.pixels().len(), WIDTH * HEIGHT);
        assert_ne!(image.pixels()[0], image.pixels()[WIDTH * (HEIGHT - 1)]);
        assert_eq!(image.pixels(), dusk().pixels());
    }
}
