use super::resolution::Dimensions;
use super::simple_rgb;
use image::{Pixel, Rgb};

const CHAR_SPACE: &str = " ,.abcdefghijklmnopqrstuvwxyz";

fn build_color_map() -> Vec<(char, Rgb<u8>)> {
    CHAR_SPACE.chars().map(|c| (c, simple_rgb(c))).collect()
}

// const COLOR_MAP: Vec<> = CHAR_SPACE.chars().map(|c| {
//     (c, )
// });
// const OUTPUT_DIMENSIONS: Dimensions;

pub fn image_to_text(filepath: &str) -> String {
    unimplemented!()
    // read image
    // fit to aspect ratio
    // resize to output resolution
}

fn px_dist(a: Rgb<u8>, b: Rgb<u8>) -> u32 {
    let a_colors: Vec<u32> = a.channels().iter().map(|&x| u32::from(x)).collect();
    let a_value = (a_colors[0] << 16) + (a_colors[1] << 8) + a_colors[2];
    dbg!(&a_value);

    let b_colors: Vec<u32> = b.channels().iter().map(|&x| u32::from(x)).collect();
    let b_value = (b_colors[0] << 16) + (b_colors[1] << 8) + b_colors[2];
    dbg!(&b_value);

    a_value.abs_diff(b_value)
}

fn pixel_to_char(px: Rgb<u8>) -> char {
    unimplemented!()
}

#[cfg(test)]
mod test {
    use super::*;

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
