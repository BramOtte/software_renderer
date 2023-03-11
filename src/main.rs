use std::{num::{ParseFloatError, ParseIntError}, fmt::Debug};

use winit::dpi::{LogicalSize, PhysicalSize};

#[derive(Debug, Clone)]
pub struct Mesh {
    vertices: Vec<Vertex>,
    faces: Vec<Face>
}
impl Mesh {
    pub fn new() -> Self {
        Mesh { vertices: Vec::new(), faces: Vec::new() }
    }
}

pub fn parse_obj(text: &str) -> Mesh {
    let mut mesh = Mesh::new();
    for (line_nr, line) in text.lines().enumerate() {
        let mut iter = line.trim().split_whitespace();
        let Some(start) = iter.next() else {continue;};
        match start {
            "v" => {
                let x: f32 = iter.next().unwrap().parse().unwrap();
                let y: f32 = iter.next().unwrap().parse().unwrap();
                let z: f32 = iter.next().unwrap().parse().unwrap();
                mesh.vertices.push(Vertex { x, y, z });
            }
            "f" => {
                let a: u16 = iter.next().unwrap().parse().unwrap();
                let b: u16 = iter.next().unwrap().parse().unwrap();
                let c: u16 = iter.next().unwrap().parse().unwrap();
                mesh.faces.push([a - 1, b - 1, c - 1]);
            }
            _ => {println!("unexpected {}", start)}
        }
    }

    mesh
}


type Face = [u16; 3];

#[derive(Debug, Clone, Copy)]
pub struct Vertex {
    pub x: f32,
    pub y: f32,
    pub z: f32
}

#[derive(Debug, Clone, Copy)]
struct Color {
    r: u8, g: u8, b: u8
}

struct FrameBuffer {
    colors: Vec<u32>,
    depth: Vec<f32>,
    width: usize,
    height: usize,
}


impl FrameBuffer {
    pub fn new(width: usize, height: usize) -> Self {
        Self { colors: vec![0; width*height], depth: vec![f32::INFINITY; width*height], width, height }
    }
}

fn draw(buffer: &mut FrameBuffer, mesh: &Mesh) {
    const EPSILON: f32 = 2.;
    for &[a, b, c] in mesh.faces.iter() {
        let Vertex {x: x1, y: y1, z: z1} = mesh.vertices[a as usize];
        let Vertex {x: x2, y: y2, z: z2} = mesh.vertices[b as usize];
        let Vertex {x: x3, y: y3, z: z3} = mesh.vertices[c as usize];

        let x1 = x1 * buffer.height as f32 / z1 + buffer.width as f32 * 0.5;
        let y1 = y1 * buffer.height as f32 / z1 + buffer.height as f32 * 0.5;

        let x2 = x2 * buffer.height as f32 / z2 + buffer.width as f32 * 0.5;
        let y2 = y2 * buffer.height as f32 / z2 + buffer.height as f32 * 0.5;

        let x3 = x3 * buffer.height as f32 / z3 + buffer.width as f32 * 0.5;
        let y3 = y3 * buffer.height as f32 / z3 + buffer.height as f32 * 0.5;

        let a = V2 {x: x1, y: y1};
        let b = V2 {x: x2, y: y2};
        let c = V2 {x: x3, y: y3};

        let total_area = triangle_area_x2(V2 { x: x1, y: y1 }, V2 { x: x2, y: y2 }, V2 { x: x3, y: y3 });
        for y in (y1.min(y2).min(y3)).max(0f32) as usize ..= (y1.max(y2).max(y3)).min(buffer.height as f32 - 1.) as usize {
            for x in (x1.min(x2).min(x3)).max(0f32) as usize ..= (x1.max(x2).max(x3)).min(buffer.width as f32 - 1.) as usize {
                let p = V2 {x: x as f32, y: y as f32};
                let aa = triangle_area_x2(b, c, p);
                let ab = triangle_area_x2(a, c, p);
                let ac = triangle_area_x2(a, b, p);
                if (aa + ab + ac - total_area).abs() > EPSILON {continue;}
                let z = (z1*aa + z2*ab + z3*ac) / total_area;
                if z < 1. || z >= buffer.depth[x + y*buffer.width] {continue;}

                let r = (255. / z) as u32; // (255f32 * aa/total_area).min(255f32) as u32;
                let g = (255. / z) as u32; // (255f32 * ab/total_area).min(255f32) as u32;
                let b = (255. / z) as u32; // (255f32 * ac/total_area).min(255f32) as u32;

                buffer.colors[x + y*buffer.width] = r << 16 | g << 8 | b << 0;
                buffer.depth[x + y*buffer.width] = z;
            }
        }
    }    
}

#[derive(Debug, Clone, Copy)]
pub struct V2 {
    x: f32,
    y: f32,
}


impl Into<V2> for Vertex {
    fn into(self) -> V2 {
        V2 { x: self.x, y: self.y }
    }
}

pub fn triangle_area_x2(p1: V2, p2: V2, p3: V2) -> f32 {
    (p1.x*(p2.y-p3.y) + p2.x*(p3.y-p1.y) + p3.x*(p1.y-p2.y)).abs()
}

fn main() {
    let mut mesh = parse_obj(&std::fs::read_to_string("pot.obj").unwrap());
    for vertex in mesh.vertices.iter_mut() {
        vertex.y = vertex.y * -1. + 1.;
        vertex.z += 7.;
    }

    println!("Hello, world!");

    let mut buffer = FrameBuffer::new(1024, 1024);
    draw(&mut buffer, &mesh);

    use softbuffer::GraphicsContext;
    use winit::event::{Event, WindowEvent};
    use winit::event_loop::{ControlFlow, EventLoop};
    use winit::window::WindowBuilder;
    let event_loop = EventLoop::new();
    let window = WindowBuilder::new().build(&event_loop).unwrap();
    let mut graphics_context = unsafe { GraphicsContext::new(&window, &window) }.unwrap();

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        window.set_inner_size(PhysicalSize::new(buffer.width as u32, buffer.height as u32));

        match event {
            Event::RedrawRequested(window_id) if window_id == window.id() => {
                let (width, height) = {
                    let size = window.inner_size();
                    (size.width, size.height)
                };
                // let buffer = (0..((width * height) as usize))
                //     .map(|index| {
                //         let y = index / (width as usize);
                //         let x = index % (width as usize);
                //         let red = x % 255;
                //         let green = y % 255;
                //         let blue = (x * y) % 255;

                //         let color = blue | (green << 8) | (red << 16);

                //         color as u32
                //     })
                //     .collect::<Vec<_>>();
                let pixels = buffer.colors.as_slice();
                graphics_context.set_buffer( pixels, width as u16, height as u16);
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
