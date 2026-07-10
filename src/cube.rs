use std::sync::Arc;

use crate::{
    aabb::Aabb,
    hittable::{HitRecord, Hittable},
    interval::Interval,
    material::Material,
    ray::Ray,
    vec3::{Point3, Vec3},
};

pub struct Cube {
    pub min: Point3,
    pub max: Point3,
    pub mat: Arc<dyn Material>,
}

impl Cube {
    pub fn new(center: Point3, width: f64, height: f64, mat: Arc<dyn Material>) -> Self {
        let half_width = width.max(0.0) / 2.0;
        let half_height = height.max(0.0) / 2.0;
        let half = Vec3::new(half_width, half_height, half_width);

        Self {
            min: center - half,
            max: center + half,
            mat,
        }
    }
}

impl Hittable for Cube {
    fn hit(&self, r: &Ray, ray_t: Interval) -> Option<HitRecord> {
        let mut t_enter = ray_t.min;
        let mut t_exit = ray_t.max;
        let mut enter_normal = Vec3::new(0.0, 0.0, 0.0);
        let mut exit_normal = Vec3::new(0.0, 0.0, 0.0);

        let axes = [
            (
                r.origin.x,
                r.direction.x,
                self.min.x,
                self.max.x,
                Vec3::new(-1.0, 0.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            (
                r.origin.y,
                r.direction.y,
                self.min.y,
                self.max.y,
                Vec3::new(0.0, -1.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
            ),
            (
                r.origin.z,
                r.direction.z,
                self.min.z,
                self.max.z,
                Vec3::new(0.0, 0.0, -1.0),
                Vec3::new(0.0, 0.0, 1.0),
            ),
        ];

        for (origin, direction, min, max, min_normal, max_normal) in axes {
            if direction.abs() < 1e-12 {
                if origin < min || origin > max {
                    return None;
                }
                continue;
            }

            let inv_direction = 1.0 / direction;
            let mut t0 = (min - origin) * inv_direction;
            let mut t1 = (max - origin) * inv_direction;
            let mut t0_normal = min_normal;
            let mut t1_normal = max_normal;

            if inv_direction < 0.0 {
                std::mem::swap(&mut t0, &mut t1);
                std::mem::swap(&mut t0_normal, &mut t1_normal);
            }

            if t0 > t_enter {
                t_enter = t0;
                enter_normal = t0_normal;
            }
            if t1 < t_exit {
                t_exit = t1;
                exit_normal = t1_normal;
            }

            if t_exit <= t_enter {
                return None;
            }
        }

        let (t, outward_normal) = if ray_t.surrounds(t_enter) {
            (t_enter, enter_normal)
        } else if ray_t.surrounds(t_exit) {
            (t_exit, exit_normal)
        } else {
            return None;
        };

        Some(HitRecord::new(
            r.at(t),
            outward_normal,
            self.mat.clone(),
            t,
            r,
        ))
    }

    fn bounding_box(&self) -> Aabb {
        Aabb::new(self.min, self.max)
    }
}
