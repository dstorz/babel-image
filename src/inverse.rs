use super::resolution::{CANON_DIMENSIONS, Dimensions, fit_in_aspect_ratio};
use super::simple_rgb;
use image::imageops::FilterType;
use image::{DynamicImage, ImageReader, Pixel, Rgb};
use std::error::Error;

const CHAR_SPACE: &str = " ,.abcdefghijklmnopqrstuvwxyz";

/// Creates a color map, sorted by pixel value.
fn build_color_map() -> Vec<(char, Rgb<u8>, u32)> {
    let mut color_map: Vec<(char, Rgb<u8>, u32)> = CHAR_SPACE
        .chars()
        .map(|c| {
            let color = simple_rgb(c);
            let value = px_value(&color);
            (c, color, value)
        })
        .collect();

    color_map.sort_by(|a, b| a.2.cmp(&b.2));
    color_map
}

pub fn image_to_text(filepath: &str) -> Result<String, Box<dyn Error>> {
    let mut img = ImageReader::open(filepath)?.decode()?;

    // crop and resize to our target dimensions
    img = center_crop(&mut img);
    img = resize(&mut img);

    // map pixels to chars
    let Some(img) = img.as_rgb8() else {
        return Err("Could not convert image to rgb8".into());
    };

    let text: String = img.pixels().map(pixel_to_char).collect();

    //temp
    println!("{text}");
    use super::write_to_png;
    write_to_png(text.clone(), Some(CANON_DIMENSIONS))?;

    Ok(text)
}

fn px_value(a: &Rgb<u8>) -> u32 {
    let a_colors: Vec<u32> = a.channels().iter().map(|&x| u32::from(x)).collect();
    (a_colors[0] << 16) + (a_colors[1] << 8) + a_colors[2]
}

fn px_dist(a: &Rgb<u8>, b: &Rgb<u8>) -> u32 {
    px_value(a).abs_diff(px_value(b))
}

fn pixel_to_char(px: &Rgb<u8>) -> char {
    // easy optimization: build this a layer up and pass it in
    let color_map = build_color_map();
    let target_value = px_value(&px);

    let mut map = &color_map[..];

    // Binary search to find the closest match
    // (returns via break)
    loop {
        let n = map.len() / 2;
        let (c, _, value) = map[n];
        if target_value == value {
            break c;
        } else if map.len() <= 3 {
            let mut out = c;
            let mut shortest_distance = u32::MAX;
            for (c, _, value) in map {
                let distance = target_value.abs_diff(*value);
                if distance < shortest_distance {
                    shortest_distance = distance;
                    out = *c;
                }
            }
            break out;
        } else if target_value < value {
            map = &map[0..n];
        } else {
            map = &map[n + 1..];
        }
    }
}

fn center_crop(img: &mut DynamicImage) -> DynamicImage {
    let source_dims = Dimensions::new(img.width(), img.height());
    let cropped_dims = fit_in_aspect_ratio(&source_dims, CANON_DIMENSIONS.aspect_ratio());
    let x_offset = (source_dims.width - cropped_dims.width) / 2;
    let y_offset = (source_dims.height - cropped_dims.height) / 2;

    img.crop(x_offset, y_offset, cropped_dims.width, cropped_dims.height)
}

fn resize(img: &mut DynamicImage) -> DynamicImage {
    // resize() preserves the source aspect ratio. resize_exact() does not
    // we are safe to use resize() because we crop to the intended aspect ratio,
    // but resize_exact lets us unit test without setting up a test image that's already
    // in the canon ratio
    img.resize_exact(
        CANON_DIMENSIONS.width,
        CANON_DIMENSIONS.height,
        FilterType::Gaussian,
    )
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn value_of_pixel() {
        let result = px_value(&Rgb([0, 0, 1]));

        assert_eq!(result, 1);
    }

    #[test]
    fn dist_of_same_pixel_is_zero() {
        let result = px_dist(&Rgb([10, 10, 10]), &Rgb([10, 10, 10]));

        assert_eq!(result, 0);
    }

    #[test]
    fn dist_between_pixels() {
        let result = px_dist(&Rgb([0xff, 0xff, 0xff]), &Rgb([0xff, 0xff, 0xfe]));

        assert_eq!(result, 1);
    }

    #[test]
    #[ignore] // takes a few seconds
    fn can_turn_image_into_text() {
        let result = image_to_text("grand_rapids.jpg");

        let result = result.unwrap();

        assert!(result.starts_with('c'));
        assert_eq!(result.chars().count(), 80 * 40);
    }

    #[test]
    fn can_match_pixel_to_nearest_char() {
        let px = Rgb([0xfe, 0xfe, 0xee]);

        let result = pixel_to_char(&px);

        assert_eq!(result, 'z');
    }

    #[test]
    fn center_crop_image() {
        let mut image = ImageReader::open("grand_rapids.jpg")
            .expect("")
            .decode()
            .expect("");

        let result = center_crop(&mut image);

        assert_eq!(result.width(), 750);
        assert_eq!(result.height(), 375);
    }

    #[test]
    fn resize_to_canon() {
        let mut image = ImageReader::open("grand_rapids.jpg")
            .expect("")
            .decode()
            .expect("");

        let result = resize(&mut image);

        assert_eq!(result.width(), 80);
        assert_eq!(result.height(), 40);
    }
}
