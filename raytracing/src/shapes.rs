use crate::ray::Ray;
use crate::vec3::{Point3, Vec3};

#[derive(Debug, Clone, Copy)]
pub enum Shape {
    Sphere { radius: f64 },
    Plane { normal : Vec3},
}

#[derive(Debug, Clone, Copy)]
pub struct Hit {
    pub t: f64,
    pub point: Point3,
    pub normal: Vec3,
}

impl Shape {
    pub fn intersect(&self, position: Point3, ray: &Ray, t_min: f64, t_max: f64) -> Option<Hit> {
        match *self {
            Shape::Sphere { radius } => {
                let closest = ray.at(ray.dir.dot(position - ray.origin));
                let distance = (position - closest).length_sq();
                if distance >= radius*radius {
                    return None;
                }
                //solve it
                let oc = ray.origin - position;
                let half_b = ray.dir.dot(oc);
                let delta = half_b*half_b - (oc.length_sq() - radius*radius);//ray.dir is unitary
                if delta < 0.0 {
                    //This should not have happen
                    return None;
                }

                let sqrt_d = delta.sqrt();
                let mut t = -half_b - sqrt_d;
                if t < t_min || t > t_max {
                    t = -half_b + sqrt_d;
                    if t < t_min || t > t_max {
                        return None;
                    }
                }

                let point = ray.at(t);
                let normal = (point - position) / radius;
                Some(Hit { t, point, normal})
            }
            Shape::Plane { normal } => {
                let dotprod = normal.dot(ray.dir);
                if dotprod.abs() < 1e-8 {
                    return None;
                }

                let t = (position - ray.origin).dot(normal) / dotprod;
                if t < t_min || t > t_max {
                    return None;
                }

                let facing = if dotprod < 0.0 { normal } else { -normal };
                Some(Hit { t, point: ray.at(t), normal: facing })
            }
        }
    }
}