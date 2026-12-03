use super::resolution::CANON_DIMENSIONS;
use super::simple_rgb;
use image::{Pixel, Rgb};

const CHAR_SPACE: &str = " ,.abcdefghijklmnopqrstuvwxyz";

/// Creates a color map, sorted by pixel value.
fn build_color_map() -> Vec<(char, Rgb<u8>, u32)> {
    let mut color_map: Vec<(char, Rgb<u8>, u32)> = CHAR_SPACE
        .chars()
        .map(|c| {
            let color = simple_rgb(c);
            let value = px_value(color);
            (c, color, value)
        })
        .collect();

    color_map.sort_by(|a, b| a.2.cmp(&b.2));
    color_map
}

// const OUTPUT_DIMENSIONS: Dimensions;

pub fn image_to_text(filepath: &str) -> String {
    unimplemented!()
    // read image
    // fit to aspect ratio
    // resize to output resolution
}

fn px_value(a: Rgb<u8>) -> u32 {
    let a_colors: Vec<u32> = a.channels().iter().map(|&x| u32::from(x)).collect();
    (a_colors[0] << 16) + (a_colors[1] << 8) + a_colors[2]
}

fn px_dist(a: Rgb<u8>, b: Rgb<u8>) -> u32 {
    px_value(a).abs_diff(px_value(b))
}

fn pixel_to_char(px: Rgb<u8>) -> char {
    unimplemented!()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn value_of_pixel() {
        let result = px_value(Rgb([0, 0, 1]));

        assert_eq!(result, 1);
    }

    #[test]
    fn dist_of_same_pixel_is_zero() {
        let result = px_dist(Rgb([10, 10, 10]), Rgb([10, 10, 10]));

        assert_eq!(result, 0);
    }

    #[test]
    fn dist_between_pixels() {
        let result = px_dist(Rgb([0xff, 0xff, 0xff]), Rgb([0xff, 0xff, 0xfe]));

        assert_eq!(result, 1);
    }
}
