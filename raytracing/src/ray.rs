use crate::vec3::{Point3, Vec3};

#[derive(Debug, Clone, Copy)]
pub struct Ray {
    pub origin: Point3,
    pub dir: Vec3,
}

impl Ray {
    pub fn new(origin: Point3, dir: Vec3) -> Self {
        Self {origin, dir: dir.normalized()}
    }

    pub fn at(&self, t: f64) -> Point3 {
        self.origin + t*self.dir
    }
}