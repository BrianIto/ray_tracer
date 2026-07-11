mod aabb;
mod bvh;
mod camera;
mod cube;
mod hittable;
mod hittable_list;
mod interval;
mod material;
mod ray;
mod sphere;
mod vec3;

use std::sync::Arc;

use rand::Rng;

use crate::{
    bvh::BvhNode,
    camera::Camera,
    cube::Cube,
    hittable_list::HittableList,
    material::{Dielectric, Lambertian, Metal},
    sphere::Sphere,
    vec3::{Color, Point3, Vec3},
};

fn main() {
    let world = BvhNode::new(random_scene().into_objects());

    let mut cam = Camera::new();
    cam.aspect_ratio = 16.0 / 9.0;
    cam.image_width = 1080;
    cam.samples_per_pixel = 120;
    cam.max_depth = 50;

    cam.vfov = 20.0;
    cam.lookfrom = Point3::new(13.0, 2.0, 3.0);
    cam.lookat = Point3::new(0.0, 0.0, 0.0);
    cam.vup = Vec3::new(0.0, 1.0, 0.0);

    cam.defocus_angle = 0.6;
    cam.focus_dist = 10.0;

    cam.render(&world);
}

fn random_scene() -> HittableList {
    let mut world = HittableList::new();
    let mut rng = rand::thread_rng();

    let ground_material = Arc::new(Lambertian::new(Color::new(0.5, 0.5, 0.5)));
    world.add(Box::new(Sphere::new(
        Point3::new(0.0, -1000.0, 0.0),
        1000.0,
        ground_material,
    )));

    for a in -8..11 {
        for b in -8..11 {
            let choose_mat = rng.r#gen::<f64>();
            let center = Point3::new(
                a as f64 + 0.9 * rng.r#gen::<f64>(),
                0.2,
                b as f64 + 0.9 * rng.r#gen::<f64>(),
            );

            if (center - Point3::new(4.0, 0.2, 0.0)).length() > 0.9 {
                if choose_mat < 0.8 {
                    // Diffuse
                    let albedo = Color::random() * Color::random();
                    let sphere_material = Arc::new(Lambertian::new(albedo));
                    if rng.gen_bool(0.25) {
                        world.add(Box::new(Cube::new(center, 0.35, 0.35, sphere_material)));
                    } else {
                        world.add(Box::new(Sphere::new(center, 0.2, sphere_material)));
                    }
                } else if choose_mat < 0.95 {
                    // Metal
                    let albedo = Color::random_range(0.5, 1.0);
                    let fuzz = rng.gen_range(0.0..0.5);
                    let sphere_material = Arc::new(Metal::new(albedo, fuzz));
                    if rng.gen_bool(0.25) {
                        world.add(Box::new(Cube::new(center, 0.35, 0.35, sphere_material)));
                    } else {
                        world.add(Box::new(Sphere::new(center, 0.2, sphere_material)));
                    }
                } else {
                    // Glass
                    let sphere_material = Arc::new(Dielectric::new(1.5));
                    if rng.gen_bool(0.25) {
                        world.add(Box::new(Cube::new(center, 0.35, 0.35, sphere_material)));
                    } else {
                        world.add(Box::new(Sphere::new(center, 0.2, sphere_material)));
                    }
                }
            }
        }
    }

    let cube_material1 = Arc::new(Lambertian::new(Color::new(0.1, 0.4, 0.8)));
    world.add(Box::new(Cube::new(
        Point3::new(3.0, 0.0, 0.0),
        1.5,
        2.5,
        cube_material1,
    )));

    let cube_material2 = Arc::new(Metal::new(Color::new(0.8, 0.8, 0.9), 0.15));
    world.add(Box::new(Cube::new(
        Point3::new(0.0, 0.0, 0.0),
        1.5,
        2.5,
        cube_material2,
    )));

    let cube_material3 = Arc::new(Dielectric::new(1.5));
    world.add(Box::new(Cube::new(
        Point3::new(6.0, 0.0, 0.0),
        1.5,
        2.5,
        cube_material3,
    )));

    world
}
