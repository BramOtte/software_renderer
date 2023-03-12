use std::{fmt::Debug, ops::{Sub, Add, Mul, AddAssign, Div}, collections::{HashSet, HashMap}, io::{Write, self}};

use winit::dpi::{PhysicalSize};

type Index = u16;

#[derive(Debug, Clone)]
pub struct Mesh {
    vertices: Vec<V3>,
    normals: Vec<V3>,
    faces: Vec<Face>
}
impl Mesh {
    pub fn merge_vertices(&mut self) {
        const EPSILON: f32 = f32::EPSILON; 
        let mut map: HashMap<usize, Vec<usize>> = HashMap::new();
        for (i,  &a) in self.vertices.iter().enumerate() {
            for (j, &b) in self.vertices.iter().enumerate().skip(i) {
                let d = (a - b).size_sq();
                if d.abs() >= EPSILON {continue;}
                print!("{}, ", d);
                let list = map.entry(i).or_insert_with(Vec::new);
                if !list.contains(&i) {
                    list.push(i);
                }
                if !list.contains(&j) {
                    list.push(j);
                }
                let list = map.entry(j).or_insert_with(Vec::new);
                if !list.contains(&i) {
                    list.push(i);
                }
                if !list.contains(&j) {
                    list.push(j);
                }
            }
        }
        println!();
        for value in map.values_mut() {
            value.sort()
        }
        for face in self.faces.iter_mut() {
            for i in face {
                let Some(verts) = map.get(&(*i as usize)) else {
                    continue;
                };
                *i = verts[0] as Index;
            }
        }
    }
    
    pub fn has_normals(&self) -> bool {
        self.normals.len() == self.vertices.len()
    }
}

pub fn generate_normals(vertices: &[V3], faces: &[Face]) -> Vec<V3> {
    let mut normals = vec![V3 {x: 0., y: 0., z: 0.}; vertices.len()];
    for face in faces.iter() {
        let [a, b, c] = face.map(|i|vertices[i as usize]);
        let normal = V3::cross(b - a, c - a).normalized();
        for &i in face {
            normals[i as usize] += normal;
        }
    }
    for normal in normals.iter_mut() {
        *normal = *normal * (1. / normal.size());
    }
    normals
}

impl Mesh {
    pub fn new() -> Self {
        Mesh { vertices: Vec::new(), normals: Vec::new(), faces: Vec::new() }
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
                mesh.vertices.push(V3 { x, y, z });
            }
            "f" => {
                let a: Index = iter.next().unwrap().parse().unwrap();
                let b: Index = iter.next().unwrap().parse().unwrap();
                let c: Index = iter.next().unwrap().parse().unwrap();
                mesh.faces.push([a - 1, b - 1, c - 1]);
            }
            "vn" => {
                let x: f32 = iter.next().unwrap().parse().unwrap();
                let y: f32 = iter.next().unwrap().parse().unwrap();
                let z: f32 = iter.next().unwrap().parse().unwrap();
                mesh.normals.push(V3 { x, y, z });
            }
            _ => {println!("unexpected {}", start)}
        }
    }

    mesh
}

pub fn mesh_to_obj<W: Write>(mesh: &Mesh, target: &mut W) -> io::Result<()> {
    for vertex in mesh.vertices.iter() {
        writeln!(target, "v {} {} {}", vertex.x, vertex.y, vertex.z)?;
    }
    for normal in mesh.normals.iter() {
        writeln!(target, "vn {} {} {}", normal.x, normal.y, normal.z)?;
    }
    writeln!(target)?;
    for face in mesh.faces.iter() {
        writeln!(target, "f {} {} {}", face[0]+1, face[1]+1, face[2]+1)?;
    }
    Ok(())
}


type Face = [Index; 3];

#[derive(Debug, Clone, Copy)]
pub struct V3 {
    pub x: f32,
    pub y: f32,
    pub z: f32
}

impl Sub<V3> for V3 {
    type Output = V3;

    fn sub(self, rhs: V3) -> V3 {
        V3 { x: self.x-rhs.x, y: self.y-rhs.y, z: self.z-rhs.z }
    }
}
impl Add<V3> for V3 {
    type Output = V3;

    fn add(self, rhs: V3) -> V3 {
        V3 { x: self.x+rhs.x, y: self.y+rhs.y, z: self.z+rhs.z }
    }
}
impl AddAssign<V3> for V3 {
    fn add_assign(&mut self, rhs: V3) {
        self.x += rhs.x;
        self.y += rhs.y;
        self.z += rhs.z;
    }
}

impl Mul<f32> for V3 {
    type Output = V3;

    fn mul(self, rhs: f32) -> Self::Output {
        V3 { x: self.x*rhs, y: self.y*rhs, z: self.z*rhs }
    }
}

impl V3 {
    fn perspective(self, width: f32, height: f32) -> V3 {
        V3 {
            x: self.x * height / self.z + width * 0.5,
            y: self.y * height / self.z + height * 0.5,
            z: self.z
        }
    }
    pub fn xy(self) -> V2 {
        V2 { x: self.x, y: self.y }
    }
    pub fn cross(self, other: V3) -> V3 {
        V3 { 
            x: self.y * other.z - self.z * other.y,
            y: self.z * other.x - self.x * other.z,
            z: self.x * other.y - self.y * other.x
        }
    }
    pub fn dot(self, other: V3) -> f32 {
        self.x*other.x + self.y*other.y + self.z+other.z
    }
    pub fn size_sq(self) -> f32 {
        self.dot(self)
    }
    pub fn size(self) -> f32 {
        self.dot(self).sqrt()
    }

    pub fn normalized(self) -> V3 {
        self * (1. / self.size())
    }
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

    pub fn scale_into(&self, target: &mut Self) {
        let scale = target.width.div(self.width).min(target.height / self.height);
        for y in 0..self.height {
            for x in 0..self.width {
                for yo in 0..scale {
                    let ty = y*scale + yo;
                    for xo in 0..scale {
                        let tx = x*scale + xo;
                        target.colors[tx+ty*target.width] = self.colors[x+y*self.width];
                    }
                }
            }
        }
    }
}

#[derive(Debug, Clone)]
struct M4x4([[f32; 4]; 4]);

impl M4x4 {
    pub fn no_translate(&self) -> Self {
        let mut x: M4x4 = self.clone();
        x.0[0][3] = 0.;
        x.0[1][3] = 0.;
        x.0[2][3] = 0.;
        x.0[3][3] = 0.;
        x
    }

    pub fn id() -> Self {
        Self([
            [1., 0., 0., 0.],
            [0., 1., 0., 0.],
            [0., 0., 1., 0.],
            [0., 0., 0., 1.],
        ])
    }
    pub fn scaled(x: f32, y: f32, z: f32) -> Self {
        Self([
            [x , 0., 0., 0.],
            [0., y , 0., 0.],
            [0., 0., z , 0.],
            [0., 0., 0., 1.],
        ])
    }
    pub fn translate(x: f32, y: f32, z: f32) -> Self {
        Self([
            [1., 0., 0., x ],
            [0., 1., 0., y ],
            [0., 0., 1., z ],
            [0., 0., 0., 1.],
        ])
    }
    pub fn rotated_z(angle: f32) -> Self {
        let sin = angle.sin();
        let cos = angle.cos();

        Self([
            [cos , sin, 0., 0.],
            [-sin, cos, 0., 0.],
            [0.  , 0. , 1., 0.],
            [0.  , 0. , 0., 1.],
        ])
    }
    pub fn rotated_x(angle: f32) -> Self {
        let sin = angle.sin();
        let cos = angle.cos();

        Self([
            [1., 0.  , 0. , 0.],
            [0., cos , sin, 0.],
            [0., -sin, cos, 0.],
            [0., 0.  , 0. , 1.],
        ])
    }
    pub fn rotated_y(angle: f32) -> Self {
        let sin = angle.sin();
        let cos = angle.cos();

        Self([
            [cos , 0. , sin, 0.],
            [0.  , 1. , 0. , 0.],
            [-sin, 0. , cos, 0.],
            [0.  , 0. , 0. , 1.],
        ])
    }
}

impl Mul<M4x4> for M4x4 {
    type Output = M4x4;

    fn mul(self, rhs: M4x4) -> Self::Output {
        let mut out = M4x4([[0.;4]; 4]);
        for y in 0..4usize {
            for x in 0..4 {
                for i in 0..4 {
                    out.0[y][x] += self.0[y][i] * rhs.0[i][x];
                }
            }
        }
        out
    }
}

impl Mul<V3> for &M4x4 {
    type Output = V3;

    fn mul(self, rhs: V3) -> Self::Output {
        V3 {
            x: self.0[0][0] * rhs.x + self.0[0][1] * rhs.y + self.0[0][2] * rhs.z + self.0[0][3],
            y: self.0[1][0] * rhs.x + self.0[1][1] * rhs.y + self.0[1][2] * rhs.z + self.0[1][3],
            z: self.0[2][0] * rhs.x + self.0[2][1] * rhs.y + self.0[2][2] * rhs.z + self.0[2][3],
        }
    }
}


fn draw(buffer: &mut FrameBuffer, mesh: &Mesh, directional: V3, matrix: &M4x4) {
    let directional = directional.normalized();
    const AMBIANT: f32 = 40.;
    const DIRECT: f32 = 200.;
    let width = buffer.width as f32;
    let height = buffer.height as f32;

    let mut vertices: Vec<V3> = mesh.vertices.iter()
        .map(|&v| {
            matrix * v
            // let mut v = v;
            // v.z += 7.;
            // v.y *= -1.;
            // v
        })
        .collect();

    let normals = generate_normals(&vertices, &mesh.faces);

    for vertex in vertices.iter_mut() {
        *vertex = vertex.perspective(width, height);
    }

    const EPSILON: f32 = 2.;
    for face in mesh.faces.iter() {
        let [a, b, c] = face.map(|i| vertices[i as usize]);

        let total_area = triangle_area_x2(a.xy(), b.xy(), c.xy());
        for y in (a.y.min(b.y).min(c.y)).max(0f32) as usize ..= (a.y.max(b.y).max(c.y)).min(buffer.height as f32 - 1.) as usize {
            for x in (a.x.min(b.x).min(c.x)).max(0f32) as usize ..= (a.x.max(b.x).max(c.x)).min(buffer.width as f32 - 1.) as usize {
                let p = V2 {x: x as f32, y: y as f32};

                let aa = triangle_area_x2(b.xy(), c.xy(), p);
                let ab = triangle_area_x2(a.xy(), c.xy(), p);
                let ac = triangle_area_x2(a.xy(), b.xy(), p);
                if (aa + ab + ac - total_area).abs() > 1. {continue;}
                let aa = aa / total_area;
                let ab = ab / total_area;
                let ac = ac / total_area;
                
                let z = a.z*aa + b.z*ab + c.z*ac;
                if z < 1. || z >= buffer.depth[x + y*buffer.width] {continue;}
                buffer.depth[x + y*buffer.width] = z;

                let [n1, n2, n3] = face.map(|i| normals[i as usize]);
                let normal = n1*aa + n2*ab + n3*ac;
                let lighting = (AMBIANT + normal.dot(directional).mul(DIRECT / normal.size())).max(0.).min(255.) as u32;

                let r = lighting; // (255. / z) as u32; // (255f32 * aa/total_area).min(255f32) as u32;
                let g = lighting; //(255. / z) as u32; // (255f32 * ab/total_area).min(255f32) as u32;
                let b = lighting; //(255. / z) as u32; // (255f32 * ac/total_area).min(255f32) as u32;

                buffer.colors[x + y*buffer.width] = r << 16 | g << 8 | b << 0;
            }
        }
    }    
}

#[derive(Debug, Clone, Copy)]
pub struct V2 {
    x: f32,
    y: f32,
}


// impl Into<V2> for V3 {
//     fn into(self) -> V2 {
//         V2 { x: self.x, y: self.y }
//     }
// }

pub fn triangle_area_x2(p1: V2, p2: V2, p3: V2) -> f32 {
    (p1.x*(p2.y-p3.y) + p2.x*(p3.y-p1.y) + p3.x*(p1.y-p2.y)).abs()
}

fn main() {
    let mut mesh = parse_obj(&std::fs::read_to_string("pot.obj").unwrap());
    // mesh.merge_vertices();
    // for vertex in mesh.vertices.iter_mut() {
    //     vertex.y = vertex.y * -1. + 1.;
    //     vertex.z += 7.;
    // }
    let mut trans_x = 0.;
    let mut trans_y = 0.;
    let mut trans_z = 7.;
    let mut rot_x = 0.;
    let mut rot_y = 0.;

    println!("Hello, world!");
    
    let size = 256;
    let scale = 4;
    let mut buffer = FrameBuffer::new(size, size);
    
    let mut scaled = FrameBuffer::new(buffer.width*scale, buffer.height*scale);

    println!("done drawing");

    // mesh_to_obj(&mesh, &mut std::fs::File::create("teapot.obj").unwrap()).unwrap();

    use softbuffer::GraphicsContext;
    use winit::event::{Event, WindowEvent};
    use winit::event_loop::{ControlFlow, EventLoop};
    use winit::window::WindowBuilder;
    let event_loop = EventLoop::new();
    let window = WindowBuilder::new().build(&event_loop).unwrap();
    let mut graphics_context = unsafe { GraphicsContext::new(&window, &window) }.unwrap();

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Poll;

        match event {
            Event::RedrawRequested(window_id) if window_id == window.id() => {
                // let (width, height) = {
                //     let size = window.inner_size();
                //     (size.width, size.height)
                // };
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
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                window_id,
            } if window_id == window.id() => {
                *control_flow = ControlFlow::Exit;
            }
            _ => {}
        }

        let wanted_size = PhysicalSize::new(scaled.width as u32, scaled.height as u32);
        if window.inner_size() != wanted_size {
            window.set_inner_size(wanted_size);
        }

        let matrix = M4x4::scaled(1., -1., 1.) 
            * M4x4::translate(trans_x, trans_y, trans_z) 
            * M4x4::rotated_y(rot_y)
            * M4x4::rotated_x(rot_x)
            * M4x4::translate(0., -1., 0.)  
        ;
        buffer.colors.fill(0);
        buffer.depth.fill(f32::INFINITY);
        draw(&mut buffer, &mesh, V3 { x: 0., y: 1., z: 0.2 }, &matrix);
        buffer.scale_into(&mut scaled);

        let pixels = scaled.colors.as_slice();
        graphics_context.set_buffer( pixels, scaled.width as u16, scaled.height as u16);


        rot_y += 0.00069 * 1.5;
        rot_x += 0.000420 * 1.5;
    });
}
