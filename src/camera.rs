use std::{
    fmt::Write as FmtWrite,
    io::{BufWriter, Write, stdout},
};

use crate::hittable::Hittable;
use crate::interval::Interval;
use crate::ray::Ray;
use crate::vec3::{Color, Point3, Vec3};
use rand::Rng;
use rayon::prelude::*;

pub struct Camera {
    pub aspect_ratio: f64,
    pub image_width: usize,
    pub samples_per_pixel: usize,
    pub max_depth: usize,

    pub vfov: f64,
    pub lookfrom: Point3,
    pub lookat: Point3,
    pub vup: Vec3,

    pub defocus_angle: f64,
    pub focus_dist: f64,

    image_height: usize,
    center: Point3,
    pixel00_loc: Point3,
    pixel_delta_u: Vec3,
    pixel_delta_v: Vec3,
    u: Vec3,
    v: Vec3,
    w: Vec3,
    defocus_disk_u: Vec3,
    defocus_disk_v: Vec3,
}

impl Camera {
    pub fn new() -> Self {
        Self {
            aspect_ratio: 1.0,
            image_width: 100,
            samples_per_pixel: 10,
            max_depth: 10,

            vfov: 90.0,
            lookfrom: Point3::new(0.0, 0.0, 0.0),
            lookat: Point3::new(0.0, 0.0, -1.0),
            vup: Vec3::new(0.0, 1.0, 0.0),

            defocus_angle: 0.0,
            focus_dist: 10.0,

            image_height: 0,
            center: Point3::new(0.0, 0.0, 0.0),
            pixel00_loc: Point3::new(0.0, 0.0, 0.0),
            pixel_delta_u: Vec3::new(0.0, 0.0, 0.0),
            pixel_delta_v: Vec3::new(0.0, 0.0, 0.0),
            u: Vec3::new(0.0, 0.0, 0.0),
            v: Vec3::new(0.0, 0.0, 0.0),
            w: Vec3::new(0.0, 0.0, 0.0),
            defocus_disk_u: Vec3::new(0.0, 0.0, 0.0),
            defocus_disk_v: Vec3::new(0.0, 0.0, 0.0),
        }
    }

    pub fn render(&mut self, world: &(impl Hittable + Sync)) {
        self.initialize();

        let mut out = BufWriter::new(stdout().lock());

        writeln!(out, "P3\n{} {}\n255", self.image_width, self.image_height).unwrap();

        eprintln!(
            "Rendering {} x {} image with Rayon on {} worker threads...",
            self.image_width,
            self.image_height,
            rayon::current_num_threads()
        );

        let rows: Vec<String> = (0..self.image_height)
            .into_par_iter()
            .map(|j| {
                eprintln!("Rendering scanline: {}/{}", j + 1, self.image_height);

                let mut row = String::with_capacity(self.image_width * 12);
                let mut rng = rand::thread_rng();

                for i in 0..self.image_width {
                    let mut pixel_color = Color::new(0.0, 0.0, 0.0);

                    // Keep samples for one pixel together. The expensive outer
                    // work is already split across threads by scanline/pixel.
                    for _sample in 0..self.samples_per_pixel {
                        let r = self.get_ray(i, j, &mut rng);
                        pixel_color += ray_color(&r, self.max_depth, world, &mut rng);
                    }

                    let (ir, ig, ib) = color_to_rgb(pixel_color, self.samples_per_pixel);
                    writeln!(&mut row, "{} {} {}", ir, ig, ib).unwrap();
                }

                row
            })
            .collect();

        for row in rows {
            write!(out, "{}", row).unwrap();
        }

        eprintln!("Done.");
    }

    fn pixel_sample_square<R: Rng + ?Sized>(&self, rng: &mut R) -> Vec3 {
        let px = -0.5 + rng.r#gen::<f64>();
        let py = -0.5 + rng.r#gen::<f64>();

        px * self.pixel_delta_u + py * self.pixel_delta_v
    }

    fn initialize(&mut self) {
        self.image_height = (self.image_width as f64 / self.aspect_ratio) as usize;

        if self.image_height < 1 {
            self.image_height = 1;
        }

        self.center = self.lookfrom;

        let theta = degrees_to_radians(self.vfov);
        let h = (theta / 2.0).tan();
        let viewport_height = 2.0 * h * self.focus_dist;
        let viewport_width = viewport_height * (self.image_width as f64 / self.image_height as f64);

        self.w = (self.lookfrom - self.lookat).unit_vector();
        self.u = self.vup.cross(&self.w).unit_vector();
        self.v = self.w.cross(&self.u);

        let viewport_u = viewport_width * self.u;
        let viewport_v = viewport_height * -self.v;

        self.pixel_delta_u = viewport_u / self.image_width as f64;
        self.pixel_delta_v = viewport_v / self.image_height as f64;

        let viewport_upper_left =
            self.center - self.focus_dist * self.w - viewport_u / 2.0 - viewport_v / 2.0;

        self.pixel00_loc = viewport_upper_left + 0.5 * (self.pixel_delta_u + self.pixel_delta_v);

        let defocus_radius = self.focus_dist * degrees_to_radians(self.defocus_angle / 2.0).tan();
        self.defocus_disk_u = self.u * defocus_radius;
        self.defocus_disk_v = self.v * defocus_radius;
    }

    fn get_ray<R: Rng + ?Sized>(&self, i: usize, j: usize, rng: &mut R) -> Ray {
        let pixel_center =
            self.pixel00_loc + (i as f64 * self.pixel_delta_u) + (j as f64 * self.pixel_delta_v);

        let pixel_sample = pixel_center + self.pixel_sample_square(rng);

        let ray_origin = if self.defocus_angle <= 0.0 {
            self.center
        } else {
            self.defocus_disk_sample(rng)
        };
        let ray_direction = pixel_sample - ray_origin;

        Ray::new(ray_origin, ray_direction)
    }

    fn defocus_disk_sample<R: Rng + ?Sized>(&self, rng: &mut R) -> Point3 {
        let p = loop {
            let p = Vec3::new(
                rng.r#gen::<f64>() * 2.0 - 1.0,
                rng.r#gen::<f64>() * 2.0 - 1.0,
                0.0,
            );
            if p.length_squared() < 1.0 {
                break p;
            }
        };
        self.center + p.x * self.defocus_disk_u + p.y * self.defocus_disk_v
    }
}

fn ray_color<R: Rng>(r: &Ray, depth: usize, world: &(impl Hittable + Sync), rng: &mut R) -> Color {
    if depth == 0 {
        return Color::new(0.0, 0.0, 0.0);
    }

    if let Some(rec) = world.hit(r, Interval::new(0.001, f64::INFINITY)) {
        if let Some((attenuation, scattered)) = rec.mat.scatter(r, &rec, rng) {
            return attenuation * ray_color(&scattered, depth - 1, world, rng);
        }
        return Color::new(0.0, 0.0, 0.0);
    }

    let unit_direction = r.direction.unit_vector();
    let a = 0.5 * (unit_direction.y + 1.0);

    (1.0 - a) * Color::new(1.0, 1.0, 1.0) + a * Color::new(0.5, 0.7, 1.0)
}

fn color_to_rgb(pixel_color: Color, samples_per_pixel: usize) -> (i32, i32, i32) {
    let scale = 1.0 / samples_per_pixel as f64;

    let mut r = pixel_color.x * scale;
    let mut g = pixel_color.y * scale;
    let mut b = pixel_color.z * scale;

    r = linear_to_gamma(r);
    g = linear_to_gamma(g);
    b = linear_to_gamma(b);

    let intensity = Interval::new(0.000, 0.999);

    let ir = (256.0 * intensity.clamp(r)) as i32;
    let ig = (256.0 * intensity.clamp(g)) as i32;
    let ib = (256.0 * intensity.clamp(b)) as i32;

    (ir, ig, ib)
}

fn linear_to_gamma(linear_component: f64) -> f64 {
    if linear_component > 0.0 {
        linear_component.sqrt()
    } else {
        0.0
    }
}

fn degrees_to_radians(degrees: f64) -> f64 {
    degrees * std::f64::consts::PI / 180.0
}
