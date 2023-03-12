use std::{time::{Duration, Instant}, ptr::slice_from_raw_parts, io::Write};

use rpi_led_panel::{RGBMatrix, RGBMatrixConfig};

use software_renderer::{parse_obj, FrameBuffer, draw, M4x4, V3};

use embedded_graphics::{
    image::{Image, ImageRawBE},
    pixelcolor::Rgb888,
    prelude::*,
    Drawable,
};

pub fn main() {
    let mesh = {
        let mut teapot = parse_obj(include_str!("../teapot.obj"));
        teapot.merge_vertices();
        teapot
    };

    let mut trans_x = 1.;
    let mut trans_y = 0.;
    let mut trans_z = 6.;
    let mut rot_x = 0.;
    let mut rot_y = 0.;
    
    let directional = V3 { x: 0., y: 1., z: 0.2 };

    let mut buffer = FrameBuffer::new(320, 64);

    let mut config: RGBMatrixConfig = argh::from_env();
    config.gpio_mapping = "adafruit_hat_pwm".to_owned();
    config.rows = 64;
    config.cols = 64 * 5;
    config.refresh_rate = 200;
    config.pwm_bits = 8;
    config.slowdown = Some(2);

    let rows = config.rows;
    let cols = config.cols;

    let (main_to_matrix_sender, main_to_matrix_reciever) = std::sync::mpsc::sync_channel(0);
    let (matrix_to_main_sender, matrix_to_main_reciever) = std::sync::mpsc::sync_channel(0);
    let hande = std::thread::spawn(move || {
        let mut matrix_buffer = buffer.clone();
        let (mut led_matrix, mut canvas) = RGBMatrix::new(config, 0).expect("Matrix initialization failed");
        loop {
            let mut buffer = main_to_matrix_reciever.recv();
            let old_buffer = std::mem::replace(&mut matrix_buffer, buffer);
            matrix_to_main_sender.send(old_buffer);

            for y in 0..64 {
                for x in 0..320 {
                    let pixel = buffer.colors[x + y * buffer.width];
                    canvas.set_pixel(x, y, (pixel >> 16) as u8, (pixel >> 8) as u8, (pixel >> 0) as u8);
                    // let a = buffer.colors[(y*2) * buffer.width + (x*2)];
                    // let b = buffer.colors[(y*2) * buffer.width + (x*2+1)];
                    // let c = buffer.colors[(y*2+1) * buffer.width + (x*2)];
                    // let d = buffer.colors[(y*2+1) * buffer.width + (x*2+1)];
                    // canvas.set_pixel(x, y,
                    //     (((((a >> 16) & 255) + ((b >> 16) & 255) + ((c >> 16) & 255) + ((d >> 16) & 255))) >> 2) as u8,
                    //     (((((a >> 8 ) & 255) + ((b >> 8) & 255) + ((c >> 8) & 255) + ((d >> 8) & 255))) >> 2) as u8,
                    //     (((((a >> 0 ) & 255) + ((b >> 0) & 255) + ((c >> 0) & 255) + ((d >> 0) & 255))) >> 2) as u8,
                    // )
                }
            }
        }
    });




    for frame in 0.. {
        let t_start = Instant::now();
        let transform = M4x4::scaled(1., -1., 1.) 
            * M4x4::translate(trans_x, trans_y, trans_z) 
            * M4x4::rotated_y(rot_y)
            * M4x4::rotated_x(rot_x)
            * M4x4::translate(0., -1., 0.);

        buffer.colors.fill(0);
        buffer.depth.fill(f32::INFINITY);
        draw(&mut buffer, &mesh, directional, &transform);
        let t_drawn = Instant::now();

        
        for y in 0..64 {
            for x in 0..320 {
                let pixel = buffer.colors[x + y * buffer.width];
                canvas.set_pixel(x, y, (pixel >> 16) as u8, (pixel >> 8) as u8, (pixel >> 0) as u8);
                // let a = buffer.colors[(y*2) * buffer.width + (x*2)];
                // let b = buffer.colors[(y*2) * buffer.width + (x*2+1)];
                // let c = buffer.colors[(y*2+1) * buffer.width + (x*2)];
                // let d = buffer.colors[(y*2+1) * buffer.width + (x*2+1)];
                // canvas.set_pixel(x, y,
                //     (((((a >> 16) & 255) + ((b >> 16) & 255) + ((c >> 16) & 255) + ((d >> 16) & 255))) >> 2) as u8,
                //     (((((a >> 8 ) & 255) + ((b >> 8) & 255) + ((c >> 8) & 255) + ((d >> 8) & 255))) >> 2) as u8,
                //     (((((a >> 0 ) & 255) + ((b >> 0) & 255) + ((c >> 0) & 255) + ((d >> 0) & 255))) >> 2) as u8,
                // )
            }
        }
        let t_scaled = Instant::now();

        canvas = led_matrix.update_on_vsync(canvas);
        let t_shown = Instant::now();

        if frame & 63 == 0 {
            print!("\r                 \rdraw: {:?}, scale: {:?}, show: {:?}",
                t_drawn - t_start,
                t_scaled - t_drawn,
                t_shown - t_scaled
            );
            std::io::stdout().flush().unwrap()
        }
        // std::thread::sleep(Duration::from_millis(16));

        let speed = 3.;
        rot_y += 0.0069 * speed as f32;
        rot_x += 0.00420 * speed as f32;
    }
    
    hande.join().unwrap();
}
