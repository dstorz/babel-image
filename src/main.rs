use clap::{Args, Parser};
use std::io::prelude::*;

/// Convert text from the Library of Babel to an image
#[derive(Debug, Parser)]
#[command(version, about)]
struct Config {
    #[command(flatten)]
    file_path: InputFile,
    // MAYBE: more options
    // resolution
    // portrait vs landscape
    // url to LoB page/book
    // pick color mapping strategy
    // helper flag that opens the Library
}

#[derive(Debug, Args)]
#[group(required = true, multiple = false)]
struct InputFile {
    /// Text file to create an image
    #[arg(short, long)]
    text_file_path: Option<String>,

    /// Image file to convert to text
    #[arg(short, long)]
    image_file_path: Option<String>,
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
    let Config { file_path, .. } = config;

    if let Some(path) = file_path.text_file_path {
        let mut data = String::new();
        std::fs::File::open(path)?.read_to_string(&mut data)?;
        babel_image::write_to_png(
            data,
            babel_image::Resolution::Custom(babel_image::resolution::Dimensions::new(800, 1000)),
        )?;
    } else {
        let path = file_path.image_file_path.unwrap();
        let text = babel_image::image_to_text(&path)?;
        println!("{text}");
    }

    Ok(())
}
