// The website where the original image to ASCII code was found at is below
// https://dev.to/abhishek2010devsingh/ascii-art-code-in-rust-48hn#:~:text=Full%20code,%7B%20for%20x%20in%200..
// I only take credit for implementing the camera and color
// I tried to comment as much as I could so this is understandable to someone new!
use clap::Parser;
use colored::Colorize;
use nokhwa::pixel_format::RgbFormat;
use nokhwa::utils::{CameraIndex, RequestedFormat, RequestedFormatType};
use nokhwa::Camera;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct ImageValue{
    // Scale factor for ASCII art (Default is 7)
    #[arg(short, long, default_value_t = 7)]
    scale: u32,
}

fn get_str_ascii(intent: u8) -> &'static str {
    // We divide the intent by 32 in order to guarentee it can fit in out 8 index limit
    // 256 / 32 = 8
    let index: u8 = intent / 32;
    let ascii: [&str; 8] = [" ", ".", ",", "-", "~", "+", "=", "@"];
    // Returns the ASCII character
    return ascii[index as usize];
}

fn get_image(scale: u32, camera: &mut Camera){
    // Getting the Frame and Resolution
    let img  = camera.frame().unwrap();
    let res = img.resolution();
   
    // Decoding the image into rgb
    let decoded = img.decode_image::<RgbFormat>().unwrap();
    let rgb_data = decoded.as_raw();
   
    // The entire frame will eventually go here, this is so we only have to make one print!() call
    let mut full_text = String::with_capacity((res.width() * res.height()) as usize);
    // We iterate by the scale in order to skip pixels we don't need
    for y in (0..res.height()).step_by((scale * 2) as usize){
        for x in (0..res.width()).step_by(scale as usize){
            
            // Sets the point at which our vector should be at based on the width and height
            let i = ((y as usize * res.width() as usize) + x as usize) * 3;
            
            // Gets a grayscale intesity value from the three RGB values present
            let mut intent: u8 = rgb_data[i] / 3 + rgb_data[i + 1] / 3 + rgb_data[i + 2] / 3;
            // Checks if the pixel is transparent and sets the intensity to 0 if true
            if rgb_data[i + 3] == 0{
                intent = 0;
            }
            
            // Prints the ASCII charecter based on the given intentsity value
            // .truecolor takes the RGB values and prints out colored text
            // Using one big string so we only have to print it once
            full_text.push_str(
            &get_str_ascii(intent)
                .truecolor(rgb_data[i], rgb_data[i + 1], rgb_data[i + 2])
                .to_string()
            );
        }
        // Pushes a newline once a column is fully done drawing
        full_text.push('\n');
    }
    print!("{full_text}");
}
fn main() {
    // Setting up the camera
    let index = CameraIndex::Index(0);
    let format = RequestedFormat::new::<RgbFormat>(RequestedFormatType::AbsoluteHighestFrameRate);
    let mut camera = Camera::new(index, format).unwrap();
    camera.open_stream().unwrap();
    let value = ImageValue::parse();    
    loop{
        // Resets the cursor to the top
        print!("\x1B[H");
        get_image(value.scale, &mut camera);
    }
}