extern crate num;
extern crate image;
extern crate crossbeam;

use num::Complex;
use std::str::FromStr;
use std::io::Write;
use image::ColorType;
use image::png::PNGEncoder;
use std::fs::File;

fn escape_time(c: Complex<f64>, limit: u32) -> Option<u32> {
    let mut z = Complex { re:0.0, im: 0.0};
    for i in 0..limit {
        z = z*z+c;
        if z.norm_sqr() > 4.0 {
            return Some(i);
        }
    }
    None
}

fn analy_pair<T: FromStr>(s: &str, separator: char) -> Option<(T, T)> {
    match s.find(separator) {
        None => None,
        Some(index) => {
            match (T::from_str(&s[..index]), T::from_str(&s[index+1..])) {
                (Ok(l), Ok(r)) => Some((l, r)),
                _ => None
            }
        }
    }
}

fn analy_complex(s: &str) -> Option<Complex<f64>> {
    match analy_pair(s, ',') {
        Some((re, im)) => Some(Complex {re, im}),
        None => None
    }
}

fn pixel_to_point(edges: (usize, usize), pixel: (usize, usize), upper_left: Complex<f64>, lower_right: Complex<f64>) -> Complex<f64> {
    let (width, height) = (lower_right.re - upper_left.re, upper_left.im - lower_right.im);

    Complex {
        re: upper_left.re + pixel.0 as f64 * width / edges.0 as f64,
        im: upper_left.im - pixel.1 as f64 * height / edges.1 as f64
    }

}

fn render(pixels: &mut[u8], edges: (usize, usize), upper_left: Complex<f64>, lower_right: Complex<f64>) {
    assert!(pixels.len() == edges.0 * edges.1);

    for row in 0..edges.1 {
        for col in 0.. edges.0 {
            let point = pixel_to_point(edges, (col, row), upper_left, lower_right);
            pixels[row * edges.0 + col] = match escape_time(point, 255) {
                None => 0,
                Some(count) => 255 - count as u8
            };
        }
    }
}

fn write_image(namefile: &str, pixels: &[u8], edges: (usize, usize)) -> Result<(), std::io::Error> {
    let output = File::create(namefile)?;
    let encoder = PNGEncoder::new(output);
    encoder.encode(&pixels, edges.0 as u32, edges.1 as u32, ColorType::Gray(8))?;
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() != 5 {
        writeln!(std::io::stderr(), "Usage : mandelbrot NAMEFILE PIXELS UPPERLEFT LOWERRIGHT").unwrap();
        writeln!(std::io::stderr(), "Example : {} mandel.png 1000x750 -1.20,0.35 -1.0,0.20", args[0]).unwrap();
        std::process::exit(1);
    }

    let edges = analy_pair(&args[2], 'x').expect("Error dimention analyse");
    let upper_left = analy_complex(&args[3]).expect("Error analyzing upper left point");
    let lower_right = analy_complex(&args[4]).expect("Error analyzing lower right point");

    let mut pixels = vec![0; edges.0 * edges.1];
    //render(&mut pixels, edges, upper_left, lower_right);


    let threads = 8;
    let rows_per_strip = edges.1 / threads + 1;

    {
        let strips: Vec<&mut [u8]> = pixels.chunks_mut(rows_per_strip * edges.0).collect();
        crossbeam::scope(|spawner| {
            for (i, strip) in strips.into_iter().enumerate() {
                let top = rows_per_strip * i;
                let height = strip.len() / edges.0;
                let strip_edges = (edges.0, height);
                let upper_strip = pixel_to_point(edges, (0, top), upper_left, lower_right);
                let lower_strip = pixel_to_point(edges, (edges.0, top + height), upper_left, lower_right);
                
                spawner.spawn(move || {
                    render(strip, strip_edges, upper_strip, lower_strip);
                });
            }
        })
    }

    write_image(&args[1], &pixels, edges).expect("Error writting file PNG");
}