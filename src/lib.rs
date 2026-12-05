use image::{ImageBuffer, Rgb};
use std::error::Error;

pub mod inverse;
pub mod resolution;

pub use inverse::image_to_text;

const COLOR_FALLBACK: Rgb<u8> = Rgb([0_u8, 0_u8, 0_u8]);
const NORMALIZED_CHAR_FALLBACK: f32 = 0.0;

// TODO: I can't shake the feeling I'm using "Resolution" wrong all over this app. Resolution is like how many pixels fit into a given physical size (ie. a monitor screen)
#[derive(Debug)]
pub enum Resolution {
    /// Page
    Default,
    /// 80 x 40, 1:1 with a page
    Page,
    /// Picks a resolution that most closely matches the given aspect ratio
    Fit(f32),
    /// Feed in whatever
    Custom(resolution::Dimensions),
}

pub fn write_to_png(blurb: String, res: Resolution) -> Result<(), Box<dyn Error>> {
    // NOTE: A mismatched resolution will truncate or fill extra pixels with black.
    let resolution::Dimensions { width, height } = match res {
        Resolution::Page | Resolution::Default => resolution::CANON_DIMENSIONS,
        Resolution::Fit(aspect_ratio) => resolution::closest_resolution(
            blurb.trim().replace('\n', "").chars().count() as u32,
            aspect_ratio,
        ),
        Resolution::Custom(dims) => dims,
    };

    let mut image = ImageBuffer::new(width, height);

    // MAYBE: Seems like a candidate for optimization, joining these two iterators
    let colors: Vec<Rgb<u8>> = chars_to_colors(blurb);

    // write pixels to image
    for (x, y, pixel) in image.enumerate_pixels_mut() {
        let index = (y * width + x) as usize;
        let color = colors.get(index).unwrap_or(&COLOR_FALLBACK);
        *pixel = *color;
    }

    image.save("output.png")?;

    Ok(())
}

fn chars_to_colors(text: String) -> Vec<Rgb<u8>> {
    text.trim()
        .replace('\n', "")
        .chars()
        .map(|c| convert(c))
        .collect()
}

/**
 * Converts a character in the Library of Babel character space
 * to an Rgb pixel.
 *
 */
fn convert(c: char) -> Rgb<u8> {
    /*
     * What strategy are we gonna use to convert characters to colors?
     *
     * All chars in space are equally distributed
     * Linear set of values from 0-(size of charspace-1)
     *
     * MAYBE: Expand function to accept a color mapping function
     */

    // grayscale(c)
    simple_rgb(c)
}

fn grayscale(c: char) -> Rgb<u8> {
    // for now, just give the byte value
    let t = normalize_char(c);
    let value = flat_lerp(0, 255, t) as u8;

    Rgb([value, value, value])
}

fn simple_rgb(c: char) -> Rgb<u8> {
    let t = normalize_char(c);
    // lerp to a value between 0 and the max of 6 bits
    let value = flat_lerp(0, 0xffffff, t);

    // each color is 2 bits of this value
    let red = ((value & 0xff0000) >> 16) as u8;
    let green = ((value & 0x00ff00) >> 8) as u8;
    let blue = (value & 0x0000ff) as u8;

    Rgb([red, green, blue])
}

/**
 * Move the `value` from one number range to its proportional location in
 * another number range. The result is a rational number so this function
 * truncates decimals.
 */
fn flat_linear_transformation(
    value: u32,
    old_min: u32,
    old_max: u32,
    new_min: u32,
    new_max: u32,
) -> u32 {
    // LATER: There's so much casting in this function. Is there a more idiomatic way to do this?
    let proportion = (value - old_min) as f32 / (old_max - old_min) as f32;
    let result = proportion * (new_max - new_min) as f32 + new_min as f32;
    result.round() as u32
}

/**
 * Linear interpolation that always returns a whole number.
 */
fn flat_lerp(a: u32, b: u32, t: f32) -> u32 {
    let result = (b - a) as f32 * t;
    result.round() as u32 + a
}

/**
 * Returns the position of c within its character space as a number from 0.0 to 1.0.
 */
fn normalize_char(c: char) -> f32 {
    // Char space is a-z and .,<space>
    // <space> = 32
    // , = 44
    // . = 46
    // a-z = 97-122
    const MAX_CHAR_RANGE: f32 = 28.0;
    let mut value = u32::from(c) as f32;
    // bring 'a' to 3, which pushes punctuation into negative
    value -= 94.0;
    value = match value {
        -62.0 => 0.0,
        -50.0 => 1.0,
        -48.0 => 2.0,
        3.0..=28.0 => value,
        // safety fallback; disallowed characters just become black
        _ => NORMALIZED_CHAR_FALLBACK,
    };

    value / MAX_CHAR_RANGE
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn space_is_black() {
        let result = convert(' ');
        assert_eq!(result, Rgb([0_u8, 0_u8, 0_u8]));
    }

    #[test]
    fn normalized_chars() {
        assert_eq!(normalize_char(' '), 0.0);
        assert_eq!(normalize_char('z'), 1.0);
        assert_eq!(normalize_char('c'), 0.17857143);
    }

    #[test]
    fn flat_lerps() {
        assert_eq!(flat_lerp(0, 10, 1.0), 10);
        assert_eq!(flat_lerp(0, 10, 0.0), 0);
        assert_eq!(flat_lerp(0, 10, 0.45), 5);
    }

    #[test]
    fn flat_linear_transformations() {
        let value = 578;
        let (old_min, old_max) = (550, 1110);
        let (new_min, new_max) = (0, 255);

        let result = flat_linear_transformation(value, old_min, old_max, new_min, new_max);
        assert_eq!(result, 13);
    }

    #[test]
    fn out_of_range_char_normalizes_to_default() {
        // capital letters are not in the char space
        let result = normalize_char('H');

        assert_eq!(result, NORMALIZED_CHAR_FALLBACK);
    }

    #[test]
    fn removes_inner_newlines() {
        let input = String::from("abcd\nefgh\nijkl\n");

        let result = chars_to_colors(input);

        assert_eq!(result.len(), 12);
    }
}
