# Overview

<!-- Provide a description of your software -->
This software is a Ray Tracer made in Rust, compiled with Cargo.

<!--Describe your purpose for creating this software.-->
The purpose of creating this software is to showcase how Ray Tracer can work in Rust and how they're produced by Vec3 points using vectors and how they can have a better rendering performance by using multiple threads by using `rayon` library.

<!--Provide a link to your YouTube demonstration.  It should be a one minute demo of the software running and a walkthrough of the code.-->

[Software Demo Video](https://youtu.be/SiP4bi_q3sk)

![image](https://github.com/BrianIto/ray_tracer/blob/main/image_compressed.jpg?raw=true)
The generation process is random, but the image will be something similar to this.


# Development Environment

<!--Describe the tools that you used to develop the software-->

This software needs:
- Rust
- Cargo
- Rayon (just run `cargo run` and it will be installed based on the  `cargo.toml` file)

no dependencies are needed right now.

just run it using:

```
cargo run > image.ppm
```

at the end, it will give you the rendered image

<!--Describe the programming language that you used--> 

This is made using [Rust](https://rust-lang.org/)

# Useful Websites

!<-- Make a list of websites that you found helpful in this project -->
* [Rust](https://rust-lang.org/)
* [Ray-tracing in a weekend](https://raytracing.github.io/books/RayTracingInOneWeekend.html)
