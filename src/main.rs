/** Converts a page of a book from the Library of Babel to an image.
 *
 * https://libraryofbabel.info/
 *
 * # Usage:
 * ```
 * $ babel-image <filename>
 * ```
 * where `filename` is a plain text file that is a full page from
 * the Library of Babel verbatim (including any trailing spaces).
 *
 * # Output:
 * Outputs to `output.png`.
 */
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
    use babel_image::resolution::closest_resolution;

    dbg!(closest_resolution(1200, 4.0 / 3.0));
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

fn run(config: Config) -> Result<(), Box<dyn std::error::Error>> {
    // struct destructuring, for convenience
    let Config { filename } = config;

    // read in blurb
    let mut blurb = String::new();
    std::fs::File::open(filename)?.read_to_string(&mut blurb)?;

    babel_image::write_to_png(blurb, None)?;

    Ok(())
}
