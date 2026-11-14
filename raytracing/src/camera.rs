use crate::ray::Ray;
use crate::vec3::{Point3, Color, Vec3};

#[derive(Debug)]
pub struct CameraRig {
    origin: Point3,
    upper_left: Point3,
    horizontal: Vec3,
    vertical: Vec3,
}

impl CameraRig {
   pub fn new(origin: Point3, look_at: Point3, vfog_deg: f64, aspect: f64) -> Self {
    let h = (vfog_deg.to_radians() / 2.0).tan();
    let view_heigth = 2.0*h;
    let view_width = aspect * view_heigth;

    let w = (origin - look_at).normalized();
    let u = Vec3::Y.cross(w).normalized();
    let v = w.cross(u);

    let horizontal = u * view_width;
    let vertical = v * view_heigth;
    let upper_left = origin - horizontal / 2.0 + vertical / 2.0 - w;

    Self { origin, upper_left, horizontal, vertical }
 }

 pub fn ray(&self, u: f64, v: f64) -> Ray {
    let target = self.upper_left + self.horizontal * u - self.vertical * v;
    Ray::new(self.origin, target - self.origin)
 }
}