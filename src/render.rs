//! OpenGL drawing of the 3D view (inside an egui paint callback).

use eframe::glow::{self, HasContext};
use glam::{Mat4, Vec3};
use std::sync::Arc;

/// Vertex data for one frame: xyz, normal, rgba (10 floats per vertex).
#[derive(Default)]
pub struct SceneGpu {
    pub version: u64,
    pub opaque: Vec<f32>,
    pub plane: Vec<f32>,
    pub lines: Vec<f32>,
    pub transparent: Vec<f32>,
}

pub fn push_vert(buf: &mut Vec<f32>, p: Vec3, n: Vec3, c: [f32; 4]) {
    buf.extend_from_slice(&[p.x, p.y, p.z, n.x, n.y, n.z, c[0], c[1], c[2], c[3]]);
}

pub struct Renderer {
    program: glow::Program,
    vao: glow::VertexArray,
    vbos: [glow::Buffer; 4],
    counts: [i32; 4],
    version: u64,
}

const VS: &str = r#"
uniform mat4 u_vp;
in vec3 a_pos;
in vec3 a_nrm;
in vec4 a_col;
out vec3 v_n;
out vec4 v_c;
out vec3 v_p;
void main() {
    v_n = a_nrm;
    v_c = a_col;
    v_p = a_pos;
    gl_Position = u_vp * vec4(a_pos, 1.0);
}
"#;

const FS: &str = r#"
precision mediump float;
uniform vec3 u_eye;
uniform float u_lit;
in vec3 v_n;
in vec4 v_c;
in vec3 v_p;
out vec4 o_col;
void main() {
    if (u_lit < 0.5) { o_col = v_c; return; }
    vec3 n = normalize(v_n);
    vec3 v = normalize(u_eye - v_p);
    if (dot(n, v) < 0.0) n = -n;
    vec3 l1 = normalize(vec3(0.35, -0.55, 1.0));
    vec3 l2 = normalize(vec3(-0.6, 0.4, 0.3));
    float d = 0.30 + 0.50 * max(dot(n, l1), 0.0) + 0.18 * max(dot(n, l2), 0.0) + 0.22 * max(dot(n, v), 0.0);
    vec3 h = normalize(l1 + v);
    float s = pow(max(dot(n, h), 0.0), 40.0) * 0.18;
    o_col = vec4(min(v_c.rgb * d + vec3(s), vec3(1.0)), v_c.a);
}
"#;

impl Renderer {
    pub fn new(gl: &glow::Context) -> Option<Renderer> {
        unsafe {
            let is_gles = gl.version().is_embedded;
            let header = if is_gles { "#version 300 es\n" } else { "#version 330 core\n" };
            let program = gl.create_program().ok()?;
            let mut shaders = Vec::new();
            for (ty, src) in [(glow::VERTEX_SHADER, VS), (glow::FRAGMENT_SHADER, FS)] {
                let sh = gl.create_shader(ty).ok()?;
                gl.shader_source(sh, &format!("{header}{src}"));
                gl.compile_shader(sh);
                if !gl.get_shader_compile_status(sh) {
                    eprintln!("shader error: {}", gl.get_shader_info_log(sh));
                    return None;
                }
                gl.attach_shader(program, sh);
                shaders.push(sh);
            }
            gl.bind_attrib_location(program, 0, "a_pos");
            gl.bind_attrib_location(program, 1, "a_nrm");
            gl.bind_attrib_location(program, 2, "a_col");
            gl.link_program(program);
            if !gl.get_program_link_status(program) {
                eprintln!("link error: {}", gl.get_program_info_log(program));
                return None;
            }
            for sh in shaders {
                gl.detach_shader(program, sh);
                gl.delete_shader(sh);
            }
            let vao = gl.create_vertex_array().ok()?;
            let vbos = [
                gl.create_buffer().ok()?,
                gl.create_buffer().ok()?,
                gl.create_buffer().ok()?,
                gl.create_buffer().ok()?,
            ];
            Some(Renderer { program, vao, vbos, counts: [0; 4], version: u64::MAX })
        }
    }

    pub fn paint(&mut self, gl: &glow::Context, scene: &Arc<SceneGpu>, vp: Mat4, eye: Vec3) {
        unsafe {
            if self.version != scene.version {
                self.version = scene.version;
                let datas = [&scene.opaque, &scene.plane, &scene.lines, &scene.transparent];
                for (i, d) in datas.iter().enumerate() {
                    gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.vbos[i]));
                    let bytes: &[u8] = std::slice::from_raw_parts(d.as_ptr() as *const u8, d.len() * 4);
                    gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes, glow::DYNAMIC_DRAW);
                    self.counts[i] = (d.len() / 10) as i32;
                }
            }

            gl.clear_depth_f32(1.0);
            gl.clear(glow::DEPTH_BUFFER_BIT);
            gl.enable(glow::DEPTH_TEST);
            gl.depth_func(glow::LEQUAL);
            gl.disable(glow::CULL_FACE);
            gl.use_program(Some(self.program));
            gl.uniform_matrix_4_f32_slice(
                gl.get_uniform_location(self.program, "u_vp").as_ref(),
                false,
                &vp.to_cols_array(),
            );
            gl.uniform_3_f32(gl.get_uniform_location(self.program, "u_eye").as_ref(), eye.x, eye.y, eye.z);
            let lit_loc = gl.get_uniform_location(self.program, "u_lit");
            gl.bind_vertex_array(Some(self.vao));

            let draw = |idx: usize, mode: u32, lit: bool| {
                if self.counts[idx] == 0 {
                    return;
                }
                gl.uniform_1_f32(lit_loc.as_ref(), if lit { 1.0 } else { 0.0 });
                gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.vbos[idx]));
                let stride = 40;
                gl.enable_vertex_attrib_array(0);
                gl.vertex_attrib_pointer_f32(0, 3, glow::FLOAT, false, stride, 0);
                gl.enable_vertex_attrib_array(1);
                gl.vertex_attrib_pointer_f32(1, 3, glow::FLOAT, false, stride, 12);
                gl.enable_vertex_attrib_array(2);
                gl.vertex_attrib_pointer_f32(2, 4, glow::FLOAT, false, stride, 24);
                gl.draw_arrays(mode, 0, self.counts[idx]);
            };

            gl.disable(glow::BLEND);
            gl.depth_mask(true);
            draw(0, glow::TRIANGLES, true);

            gl.enable(glow::BLEND);
            gl.blend_func_separate(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA, glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
            // Workplane: slightly see-through so parts below it still show.
            gl.enable(glow::POLYGON_OFFSET_FILL);
            gl.polygon_offset(1.0, 1.0);
            draw(1, glow::TRIANGLES, false);
            gl.disable(glow::POLYGON_OFFSET_FILL);
            draw(2, glow::LINES, false);

            // Holes: translucent, drawn last without writing depth.
            gl.depth_mask(false);
            draw(3, glow::TRIANGLES, true);
            gl.depth_mask(true);

            gl.bind_vertex_array(None);
            gl.disable(glow::DEPTH_TEST);
            gl.use_program(None);
        }
    }
}
