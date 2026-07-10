use crate::{interval::Interval, ray::Ray, vec3::Point3};

#[derive(Debug, Clone, Copy)]
pub struct Aabb {
    pub minimum: Point3,
    pub maximum: Point3,
}

impl Aabb {
    pub fn new(a: Point3, b: Point3) -> Self {
        Self {
            minimum: a,
            maximum: b,
        }
    }

    pub fn surrounding_box(box0: Self, box1: Self) -> Self {
        let small = Point3::new(
            box0.minimum.x.min(box1.minimum.x),
            box0.minimum.y.min(box1.minimum.y),
            box0.minimum.z.min(box1.minimum.z),
        );
        let big = Point3::new(
            box0.maximum.x.max(box1.maximum.x),
            box0.maximum.y.max(box1.maximum.y),
            box0.maximum.z.max(box1.maximum.z),
        );
        Self::new(small, big)
    }

    pub fn axis_interval(&self, axis: usize) -> Interval {
        match axis {
            0 => Interval::new(self.minimum.x, self.maximum.x),
            1 => Interval::new(self.minimum.y, self.maximum.y),
            _ => Interval::new(self.minimum.z, self.maximum.z),
        }
    }

    pub fn hit(&self, r: &Ray, mut ray_t: Interval) -> bool {
        for axis in 0..3 {
            let ax = self.axis_interval(axis);
            let origin = match axis {
                0 => r.origin.x,
                1 => r.origin.y,
                _ => r.origin.z,
            };
            let direction = match axis {
                0 => r.direction.x,
                1 => r.direction.y,
                _ => r.direction.z,
            };

            if direction.abs() < 1e-12 {
                if origin < ax.min || origin > ax.max {
                    return false;
                }
                continue;
            }

            let inv_d = 1.0 / direction;
            let mut t0 = (ax.min - origin) * inv_d;
            let mut t1 = (ax.max - origin) * inv_d;

            if inv_d < 0.0 {
                std::mem::swap(&mut t0, &mut t1);
            }

            ray_t.min = ray_t.min.max(t0);
            ray_t.max = ray_t.max.min(t1);

            if ray_t.max <= ray_t.min {
                return false;
            }
        }

        true
    }
}
