use software_renderer::{parse_obj, FrameBuffer, draw, M4x4, V3};

use std::{fmt::Debug, ops::{Sub, Add, Mul, AddAssign, Div}, collections::{HashSet, HashMap}, io::{Write, self}, time::{Instant, Duration}};

use winit::dpi::{PhysicalSize};


fn main() {
    let mut mesh = parse_obj(&std::fs::read_to_string("pot.obj").unwrap());
    mesh.merge_vertices();
    // mesh_to_obj(&mesh, &mut std::fs::File::create("teapot.obj").unwrap()).unwrap();
    // for vertex in mesh.vertices.iter_mut() {
    //     vertex.y = vertex.y * -1. + 1.;
    //     vertex.z += 7.;
    // }
    let mut trans_x = 0.;
    let mut trans_y = 0.;
    let mut trans_z = 7.;
    let mut rot_x = 0.;
    let mut rot_y = 0.;

    
    let size = 128;
    let scale = 8;
    let mut buffer = FrameBuffer::new(size, size);
    let mut scaled = FrameBuffer::new(buffer.width*scale, buffer.height*scale);



    use softbuffer::GraphicsContext;
    use winit::event::{Event, WindowEvent};
    use winit::event_loop::{ControlFlow, EventLoop};
    use winit::window::WindowBuilder;
    let event_loop = EventLoop::new();
    let window = WindowBuilder::new().build(&event_loop).unwrap();
    let mut graphics_context = unsafe { GraphicsContext::new(&window, &window) }.unwrap();
    
    let mut frame = 0;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::WaitUntil(Instant::now() + Duration::from_nanos(1e9 as u64 / 60));

        match event {
            Event::RedrawRequested(window_id) if window_id == window.id() => {
                
            },
            Event::MainEventsCleared => {
                // Application update code.
    
                // Queue a RedrawRequested event.
                //
                // You only need to call this if you've determined that you need to redraw, in
                // applications which do not always need to. Applications that redraw continuously
                // can just render here instead.
                // window.request_redraw();
                let wanted_size = PhysicalSize::new(scaled.width as u32, scaled.height as u32);
                if window.inner_size() != wanted_size {
                    window.set_inner_size(wanted_size);
                }

                let start = Instant::now();
                let matrix = M4x4::scaled(1., -1., 1.) 
                    * M4x4::translate(trans_x, trans_y, trans_z) 
                    * M4x4::rotated_y(rot_y)
                    * M4x4::rotated_x(rot_x)
                    * M4x4::translate(0., -1., 0.)  
                ;
                buffer.colors.fill(0);
                buffer.depth.fill(f32::INFINITY);
                draw(&mut buffer, &mesh, V3 { x: 0., y: 1., z: 0.2 }, &matrix);
                let end = Instant::now();

                buffer.scale_into(&mut scaled);

                let pixels = scaled.colors.as_slice();
                graphics_context.set_buffer( pixels, scaled.width as u16, scaled.height as u16);

                let speed = 3.;
                rot_y += 0.0069 * speed as f32;
                rot_x += 0.00420 * speed as f32;
                frame += 1;
                if frame % 60 == 0 {
                    println!("{:?}", end.duration_since(start));
                }
            },
            Event::Resumed => {
                
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                window_id,
            } if window_id == window.id() => {
                *control_flow = ControlFlow::Exit;
            }
            _ => {}
        }

    });
}