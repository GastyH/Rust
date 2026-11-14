mod vec3;
mod ray;
mod camera;
mod shapes;

use image::{Rgb, RgbImage};

use camera::CameraRig;
use ray::Ray;
use vec3::{Color, Vec3, Point3};

use crate::shapes::Shape;

fn sky(ray: &Ray) -> Color {
    let t = 0.5 * (ray.dir.y + 1.0);
    Vec3::ONE * (1.0 - t) + Vec3::new(0.5, 0.7, 1.0) * t
}

fn to_rgb(c: Color) -> Rgb<u8> {
    let f = |v: f64| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    Rgb([f(c.x), f(c.y), f(c.z)])
}

fn main() {
    let (width, height) = (4000, 2025);

    let camera = CameraRig::new(
        Vec3::new(0.0, 1.6, 6.0),
        Vec3::new(0.0, 0.8, 0.0),
        45.0,
        width as f64 / height as f64
    );

    let objects: Vec<(Point3, Shape)> = vec![
        (Vec3::new(0.0, 1.0, 0.0), Shape::Sphere { radius: 1.0 }),
        (Vec3::ZERO, Shape::Plane { normal: Vec3::Y}),
    ];

    let img = RgbImage::from_fn(width, height, |x, y| {
        let u = x as f64 / (width - 1) as f64;
        let v = y as f64 / (height - 1) as f64;
        let ray = camera.ray(u, v);

        let mut nearest = None;
        let mut t_max = f64::INFINITY;
        for (position, shape) in &objects {
            if let Some(hit) = shape.intersect(*position, &ray, 1e-4, t_max) {
                t_max = hit.t;
                nearest = Some(hit);
            }
        }

        match nearest {
            Some(hit) => to_rgb((hit.normal + Vec3::ONE) * 0.5),
            None => to_rgb(sky(&ray)),
        }
    });

    img.save("output.png").expect("Could not write output.png");
    print!("Done");
}
