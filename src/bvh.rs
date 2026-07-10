use std::cmp::Ordering;

use crate::{
    aabb::Aabb,
    hittable::{HitRecord, Hittable},
    interval::Interval,
    ray::Ray,
};

pub struct BvhNode {
    left: Box<dyn Hittable>,
    right: Option<Box<dyn Hittable>>,
    bbox: Aabb,
}

impl BvhNode {
    pub fn new(mut objects: Vec<Box<dyn Hittable>>) -> Self {
        assert!(!objects.is_empty(), "BVH requires at least one object");
        Self::build(&mut objects)
    }

    fn build(objects: &mut [Box<dyn Hittable>]) -> Self {
        let bbox = objects
            .iter()
            .map(|object| object.bounding_box())
            .reduce(Aabb::surrounding_box)
            .unwrap();

        let axis = longest_axis(&bbox);
        objects.sort_unstable_by(|a, b| box_compare(a.as_ref(), b.as_ref(), axis));

        match objects.len() {
            1 => {
                let left = std::mem::replace(&mut objects[0], empty_box());
                Self {
                    left,
                    right: None,
                    bbox,
                }
            }
            2 => {
                let left = std::mem::replace(&mut objects[0], empty_box());
                let right = std::mem::replace(&mut objects[1], empty_box());
                Self {
                    left,
                    right: Some(right),
                    bbox,
                }
            }
            _ => {
                let mid = objects.len() / 2;
                let left = Box::new(Self::build(&mut objects[..mid]));
                let right = Box::new(Self::build(&mut objects[mid..]));
                Self {
                    left,
                    right: Some(right),
                    bbox,
                }
            }
        }
    }
}

impl Hittable for BvhNode {
    fn hit(&self, r: &Ray, ray_t: Interval) -> Option<HitRecord> {
        if !self.bbox.hit(r, ray_t) {
            return None;
        }

        let hit_left = self.left.hit(r, ray_t);
        let closest = hit_left.as_ref().map_or(ray_t.max, |rec| rec.t);

        let hit_right = self
            .right
            .as_ref()
            .and_then(|right| right.hit(r, Interval::new(ray_t.min, closest)));

        hit_right.or(hit_left)
    }

    fn bounding_box(&self) -> Aabb {
        self.bbox
    }
}

fn longest_axis(bbox: &Aabb) -> usize {
    let x = bbox.maximum.x - bbox.minimum.x;
    let y = bbox.maximum.y - bbox.minimum.y;
    let z = bbox.maximum.z - bbox.minimum.z;

    if x > y && x > z {
        0
    } else if y > z {
        1
    } else {
        2
    }
}

fn box_compare(a: &dyn Hittable, b: &dyn Hittable, axis: usize) -> Ordering {
    a.bounding_box()
        .axis_interval(axis)
        .min
        .partial_cmp(&b.bounding_box().axis_interval(axis).min)
        .unwrap_or(Ordering::Equal)
}

struct Empty;

impl Hittable for Empty {
    fn hit(&self, _r: &Ray, _ray_t: Interval) -> Option<HitRecord> {
        None
    }

    fn bounding_box(&self) -> Aabb {
        Aabb::new(
            crate::vec3::Point3::new(0.0, 0.0, 0.0),
            crate::vec3::Point3::new(0.0, 0.0, 0.0),
        )
    }
}

fn empty_box() -> Box<dyn Hittable> {
    Box::new(Empty)
}
