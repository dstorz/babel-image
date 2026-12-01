/*
 * Take blurb as arg
 * output an image file generated from the blurb
 *
 * Questions
 * - what are the dimensions of the image?
 * - how long is the blurb?
 * - what is the number space of a character in Libary of Babel?
 * - - characters: a-z, <space> <period> and <comma>
 * - - this is not a contiguous number space
 * - - total of 26 + 3 = 29 possibilities. very small color space
 * - strategy to map characters to colors?
 *
 * # Possible Canvas sizes
 * 41x79 -- only exact fit
 *
 * (adding 1 px)
 * Possible size: 20x162
 * Possible size: 24x135
 * Possible size: 27x120
 * Possible size: 30x108
 * Possible size: 36x90
 * Possible size: 40x81
 * Possible size: 45x72
 * Possible size: 54x60
 */

use image::ImageBuffer;
use std::io::prelude::*;

fn main() {
    debug();
    let args: Vec<String> = std::env::args().collect();

    let config = Config::build(&args);

    if let Err(e) = run(config) {
        println!("Application Error: {e}");
        std::process::exit(1);
    }
}

fn debug() {
    // LATER: I think there's a trait I can use to exclude this code, like #[config(Debug)] or something
    println!("REMOVE THIS BEFORE RELEASE");

    simple_rgb('a');

    let a = 0xab1234;
    dbg!(&a);
    let b = a & 0xff0000;
    dbg!(&b);
    let c = b >> 16;
    dbg!(&c);
}

fn run(config: Config) -> Result<(), Box<dyn std::error::Error>> {
    // struct destructuring, for convenience
    let Config { filename } = config;

    // read in blurb
    let mut blurb = String::new();
    std::fs::File::open(filename)?.read_to_string(&mut blurb)?;

    // maybe: dynamically size based on blurb length?
    const DIM: (u32, u32) = (41, 79);

    // open image file for writing
    let mut image = ImageBuffer::new(DIM.0, DIM.1);

    // for each char
    // -- convert char to pixel color value
    // MAYBE: Seems like a candidate for optimization, joining these two iterators
    let colors: Vec<image::Rgb<u8>> = blurb.trim().chars().map(|c| convert(c)).collect();

    // write pixels to image
    for (x, y, pixel) in image.enumerate_pixels_mut() {
        let index = (y * DIM.0 + x) as usize;
        *pixel = colors[index];
    }

    image.save("output.png")?;

    Ok(())
}

/**
 * Converts a character in the Library of Babel character space
 * to an Rgb pixel.
 *
 * # Examples:
 * ```
 * assert_eq!(image::Rgb<u8>(0, 0, 0)), convert(' '));
 * ```
 */
fn convert(c: char) -> image::Rgb<u8> {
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

fn grayscale(c: char) -> image::Rgb<u8> {
    // for now, just give the byte value
    let t = normalize_char(c);
    let value = flat_lerp(0, 255, t);

    image::Rgb([value as u8, value as u8, value as u8])
}

fn simple_rgb(c: char) -> image::Rgb<u8> {
    let t = normalize_char(c);
    // lerp to a value between 0 and the max of 6 bits
    let value = flat_lerp(0, 0xffffff, t);

    // each color is 2 bits of this value
    let red = ((value & 0xff0000) >> 16) as u8;
    let green = ((value & 0x00ff00) >> 8) as u8;
    let blue = (value & 0x0000ff) as u8;

    println!("RGB: {red} {green} {blue}");

    image::Rgb([red, green, blue])
}

/**
 * Move the `value` from one number range to its proportional location in
 * another number range. The result is a rational number so this function
 * truncates decimals.
 *
 * # Examples:
 * ```
 * let value = 578;
 * let (old_min, old_max) = (550, 1110);
 * let (new_min, new_max) = (0, 255);
 *
 * let result = flat_linear_transformation(value, old_min, old_max, new_min, new_max);
 * assert_eq!(result, 50);
 * ```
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

fn flat_lerp(a: u32, b: u32, t: f32) -> u32 {
    let result = (b - a) as f32 * t;
    result.round() as u32 + a
}

/**
 * Returns the position of c within its character space as a number from 0.0 to 1.0.
 *
 * # Examples:
 * ```
 * assert_eq!(normalize_char(' '), 0.0);
 * assert_eq!(normalize_char('z'), 1.0);
 * assert_eq!(normalize_char('c'), 0.0);
 * ```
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
        _ => value,
    };

    value / MAX_CHAR_RANGE
}

struct Config {
    filename: String,
}

impl Config {
    fn build(args: &Vec<String>) -> Self {
        if args.len() < 2 {
            panic!("Usage: $ babel-image <filename>");
        }

        let filename = String::from(&args[1]);

        Self { filename }
    }
}
