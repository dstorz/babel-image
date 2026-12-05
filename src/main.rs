use clap::{Args, Parser};
use std::io::prelude::*;

/// Convert text from the Library of Babel to an image
#[derive(Debug, Parser)]
#[command(version, about)]
struct Config {
    #[command(flatten)]
    file_path: InputFile,

    #[command(flatten)]
    resolution: Option<OutputResolution>,
    // MAYBE: more options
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

#[derive(Debug, Args)]
#[group(required = false, multiple = false)]
struct OutputResolution {
    #[arg(short, long, help = "Give aspect ratio in the format `W:H`")]
    fit: Option<String>,

    #[arg(short, long, help = "Give dimensions in the format `WxH`")]
    size: Option<String>,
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
    let Config {
        file_path,
        resolution,
        ..
    } = config;

    let resolution = if let Some(choice) = resolution {
        let res;
        if let Some(aspect_ratio) = choice.fit {
            let aspect_ratio: Vec<f32> = aspect_ratio
                .split(':')
                .map(|c| {
                    c.parse::<f32>()
                        .expect("Give aspect ratio in the format `W:H` where W and H are numbers")
                })
                .collect();
            let aspect_ratio = aspect_ratio[0] / aspect_ratio[1];
            res = babel_image::Resolution::Fit(aspect_ratio)
        } else {
            let dims = choice.size.unwrap();
            let dims: Vec<u32> = dims
                .split("x")
                .map(|c| {
                    c.parse::<u32>()
                        .expect("Give dimensions in the format `WxH` where W and H are numbers")
                })
                .collect();
            let dims = babel_image::resolution::Dimensions::new(dims[0], dims[1]);
            res = babel_image::Resolution::Custom(dims);
        }
        res
    } else {
        babel_image::Resolution::Default
    };

    if let Some(path) = file_path.text_file_path {
        let mut data = String::new();
        std::fs::File::open(path)?.read_to_string(&mut data)?;
        babel_image::write_to_png(data, resolution)?;
    } else {
        let path = file_path.image_file_path.unwrap();
        let text = babel_image::image_to_text(&path)?;
        println!("{text}");
    }

    Ok(())
}
