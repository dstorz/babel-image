use clap::Parser;
use std::io::prelude::*;

/// Convert text from the Library of Babel to an image
#[derive(Debug, Parser)]
#[command(version, about)]
struct Config {
    /// Text file to create the image from
    filename: String,
    // MAYBE: more options
    // resolution
    // portrait vs landscape
    // url to LoB page/book
    // pick color mapping strategy
    // helper flag that opens the Library
}

fn main() {
    debug();
    let config = Config::parse();

    if let Err(e) = run(config) {
        println!("Application Error: {e}");
        std::process::exit(1);
    }
}

fn debug() {
    use babel_image::resolution::closest_resolution;

    dbg!(closest_resolution(1200, 4.0 / 3.0));
}

fn run(config: Config) -> Result<(), Box<dyn std::error::Error>> {
    // struct destructuring, for convenience
    let Config { filename, .. } = config;

    // read in blurb
    let mut blurb = String::new();
    std::fs::File::open(filename)?.read_to_string(&mut blurb)?;

    babel_image::write_to_png(blurb, None)?;

    Ok(())
}
