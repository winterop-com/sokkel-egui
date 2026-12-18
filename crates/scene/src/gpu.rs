//! The scene on the GPU: drawn through egui's paint callbacks on the wgpu device egui draws with.
//!
//! Each canvas draws its scene into a picture of its own (four samples, with a depth buffer) in
//! `prepare`, before egui's pass, and `paint` lays the resolved picture over the canvas's rect in
//! egui's pass. egui's pass has no depth buffer, so the scene brings its own; and a canvas whose
//! picture has not changed since the frame before is not drawn again, only shown.

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

use egui_wgpu::wgpu;
use egui_wgpu::wgpu::util::DeviceExt as _;
use glam::{Mat3, Mat4, Vec3};

use crate::geometry::{self, Triangles, Vertex};

const SAMPLES: u32 = 4;
const COLOR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

/// Makes the scene's pipelines on `render_state`'s device and keeps them in its renderer.
pub(crate) fn install(render_state: &egui_wgpu::RenderState) {
    let resources = Resources::new(&render_state.device, render_state.target_format);
    render_state.renderer.write().callback_resources.insert(resources);
}

/// The primitive kinds every scene shares, uploaded once.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Primitive {
    Box,
    Sphere,
    Cylinder,
    Cone,
    Plane,
    Torus,
}

impl Primitive {
    pub const ALL: [Primitive; 6] = [
        Primitive::Box,
        Primitive::Sphere,
        Primitive::Cylinder,
        Primitive::Cone,
        Primitive::Plane,
        Primitive::Torus,
    ];

    pub fn triangles(self) -> Triangles {
        match self {
            Primitive::Box => geometry::box_shape(),
            Primitive::Sphere => geometry::sphere(),
            Primitive::Cylinder => geometry::cylinder(),
            Primitive::Cone => geometry::cone(),
            Primitive::Plane => geometry::plane(),
            Primitive::Torus => geometry::torus(),
        }
    }
}

/// What one draw draws: a primitive, or an app's mesh known by the hash of its triangles.
#[derive(Clone, Debug)]
pub(crate) enum MeshRef {
    Primitive(Primitive),
    Mesh { key: u64, triangles: Arc<Triangles> },
}

/// One mesh drawn once: its model matrix, the matrix its normals turn by, and its linear color.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct Instance {
    model: [[f32; 4]; 4],
    normal: [[f32; 4]; 3],
    color: [f32; 4],
}

impl Instance {
    pub fn new(model: Mat4, color: [f32; 4]) -> Self {
        let n = Mat3::from_mat4(model).inverse().transpose();
        let column = |v: Vec3| [v.x, v.y, v.z, 0.0];
        Self {
            model: model.to_cols_array_2d(),
            normal: [column(n.x_axis), column(n.y_axis), column(n.z_axis)],
            color,
        }
    }
}

/// One corner of a line, its color linear with straight alpha.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct LineVertex {
    pub position: [f32; 3],
    pub color: [f32; 4],
}

/// The frame's camera, lights and fog, as the shaders read them.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct Uniforms {
    pub view_proj: [[f32; 4]; 4],
    pub view: [[f32; 4]; 4],
    pub sun: [f32; 4],
    pub sky: [f32; 4],
    pub ground: [f32; 4],
    pub fog_color: [f32; 4],
    pub fog: [f32; 4],
    /// Where the camera stands, for the sun's highlight.
    pub eye: [f32; 4],
}

/// Everything one canvas draws in a frame.
#[derive(Clone, Debug)]
pub(crate) struct Picture {
    pub uniforms: Uniforms,
    /// The ground behind everything, linear.
    pub clear: [f32; 4],
    pub meshes: Vec<(MeshRef, Instance)>,
    /// Lines drawn over the meshes, tested against their depth: the grid and the outline.
    pub lines: Vec<LineVertex>,
}

impl Picture {
    fn key(&self, size: [u32; 2]) -> u64 {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        size.hash(&mut hasher);
        bytemuck::bytes_of(&self.uniforms).hash(&mut hasher);
        bytemuck::cast_slice::<f32, u8>(&self.clear).hash(&mut hasher);
        for (mesh, instance) in &self.meshes {
            match mesh {
                MeshRef::Primitive(primitive) => primitive.hash(&mut hasher),
                MeshRef::Mesh { key, .. } => key.hash(&mut hasher),
            }
            bytemuck::bytes_of(instance).hash(&mut hasher);
        }
        bytemuck::cast_slice::<LineVertex, u8>(&self.lines).hash(&mut hasher);
        hasher.finish()
    }
}

/// The paint callback of one canvas in one frame.
pub(crate) struct SceneCallback {
    /// The canvas, so each keeps its own picture.
    pub canvas: egui::Id,
    /// The canvas's size in pixels.
    pub size: [u32; 2],
    pub picture: Arc<Picture>,
}

struct Target {
    size: [u32; 2],
    drawn: Option<u64>,
    color: wgpu::TextureView,
    depth: wgpu::TextureView,
    resolved: wgpu::TextureView,
    blit: wgpu::BindGroup,
    uniforms: wgpu::Buffer,
    frame: wgpu::BindGroup,
    instances: Option<(wgpu::Buffer, u64)>,
    lines: Option<(wgpu::Buffer, u64)>,
    /// The frame this canvas was last drawn in, so a canvas gone for a while lets its picture go.
    seen: u64,
}

pub(crate) struct Resources {
    mesh_pipeline: wgpu::RenderPipeline,
    line_pipeline: wgpu::RenderPipeline,
    blit_pipeline: wgpu::RenderPipeline,
    frame_layout: wgpu::BindGroupLayout,
    blit_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    primitives: wgpu::Buffer,
    ranges: HashMap<Primitive, std::ops::Range<u32>>,
    meshes: HashMap<u64, (wgpu::Buffer, u32)>,
    targets: HashMap<egui::Id, Target>,
    frame: u64,
}

impl Resources {
    fn new(device: &wgpu::Device, target_format: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("scene shaders"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders.wgsl").into()),
        });
        let frame_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("scene frame"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let blit_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("scene picture"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let scene_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("scene"),
            bind_group_layouts: &[Some(&frame_layout)],
            immediate_size: 0,
        });
        let blit_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("scene blit"),
            bind_group_layouts: &[Some(&blit_layout)],
            immediate_size: 0,
        });
        let depth = |write: bool| wgpu::DepthStencilState {
            format: DEPTH,
            depth_write_enabled: Some(write),
            depth_compare: Some(wgpu::CompareFunction::LessEqual),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        };
        let multisample = wgpu::MultisampleState {
            count: SAMPLES,
            ..Default::default()
        };
        let mesh_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("scene meshes"),
            layout: Some(&scene_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("mesh_vs"),
                compilation_options: Default::default(),
                buffers: &[
                    Some(wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<Vertex>() as u64,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3],
                    }),
                    Some(wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<Instance>() as u64,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes: &wgpu::vertex_attr_array![
                            2 => Float32x4, 3 => Float32x4, 4 => Float32x4, 5 => Float32x4,
                            6 => Float32x4, 7 => Float32x4, 8 => Float32x4, 9 => Float32x4
                        ],
                    }),
                ],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("mesh_fs"),
                compilation_options: Default::default(),
                targets: &[Some(COLOR.into())],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: Some(wgpu::Face::Back),
                ..Default::default()
            },
            depth_stencil: Some(depth(true)),
            multisample,
            multiview_mask: None,
            cache: None,
        });
        let line_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("scene lines"),
            layout: Some(&scene_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("line_vs"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<LineVertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x4],
                })],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("line_fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: COLOR,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::LineList,
                ..Default::default()
            },
            depth_stencil: Some(depth(false)),
            multisample,
            multiview_mask: None,
            cache: None,
        });
        let blit_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("scene blit"),
            layout: Some(&blit_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("blit_vs"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some(if target_format.is_srgb() {
                    "blit_fs_linear"
                } else {
                    "blit_fs_gamma"
                }),
                compilation_options: Default::default(),
                targets: &[Some(target_format.into())],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("scene picture"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let mut vertices = Vec::new();
        let mut ranges = HashMap::new();
        for primitive in Primitive::ALL {
            let start = vertices.len() as u32;
            vertices.extend(primitive.triangles().vertices);
            ranges.insert(primitive, start..vertices.len() as u32);
        }
        let primitives = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("scene primitives"),
            contents: bytemuck::cast_slice(&vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });
        Self {
            mesh_pipeline,
            line_pipeline,
            blit_pipeline,
            frame_layout,
            blit_layout,
            sampler,
            primitives,
            ranges,
            meshes: HashMap::new(),
            targets: HashMap::new(),
            frame: 0,
        }
    }
}

/// What a canvas's picture is drawn with, made again when its size changes.
struct Layouts<'a> {
    frame: &'a wgpu::BindGroupLayout,
    blit: &'a wgpu::BindGroupLayout,
    sampler: &'a wgpu::Sampler,
}

fn target<'t>(
    targets: &'t mut HashMap<egui::Id, Target>,
    layouts: Layouts<'_>,
    device: &wgpu::Device,
    canvas: egui::Id,
    size: [u32; 2],
    frame: u64,
) -> &'t mut Target {
    {
        let stale = targets.get(&canvas).is_none_or(|target| target.size != size);
        if stale {
            let extent = wgpu::Extent3d {
                width: size[0],
                height: size[1],
                depth_or_array_layers: 1,
            };
            let texture = |label, samples, format, usage| {
                device
                    .create_texture(&wgpu::TextureDescriptor {
                        label: Some(label),
                        size: extent,
                        mip_level_count: 1,
                        sample_count: samples,
                        dimension: wgpu::TextureDimension::D2,
                        format,
                        usage,
                        view_formats: &[],
                    })
                    .create_view(&wgpu::TextureViewDescriptor::default())
            };
            let color = texture("scene color", SAMPLES, COLOR, wgpu::TextureUsages::RENDER_ATTACHMENT);
            let depth = texture("scene depth", SAMPLES, DEPTH, wgpu::TextureUsages::RENDER_ATTACHMENT);
            let resolved = texture(
                "scene picture",
                1,
                COLOR,
                wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            );
            let blit = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("scene picture"),
                layout: layouts.blit,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&resolved),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(layouts.sampler),
                    },
                ],
            });
            let (uniforms, frame_group) = match targets.remove(&canvas) {
                Some(old) => (old.uniforms, old.frame),
                None => {
                    let uniforms = device.create_buffer(&wgpu::BufferDescriptor {
                        label: Some("scene frame"),
                        size: std::mem::size_of::<Uniforms>() as u64,
                        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                        mapped_at_creation: false,
                    });
                    let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                        label: Some("scene frame"),
                        layout: layouts.frame,
                        entries: &[wgpu::BindGroupEntry {
                            binding: 0,
                            resource: uniforms.as_entire_binding(),
                        }],
                    });
                    (uniforms, group)
                }
            };
            targets.insert(
                canvas,
                Target {
                    size,
                    drawn: None,
                    color,
                    depth,
                    resolved,
                    blit,
                    uniforms,
                    frame: frame_group,
                    instances: None,
                    lines: None,
                    seen: frame,
                },
            );
        }
    }
    let target = targets.get_mut(&canvas).expect("made above");
    target.seen = frame;
    target
}

/// A buffer at least `bytes` long for `usage`, kept while it is long enough.
fn ensure(
    device: &wgpu::Device,
    slot: &mut Option<(wgpu::Buffer, u64)>,
    bytes: u64,
    usage: wgpu::BufferUsages,
    label: &str,
) {
    if slot.as_ref().is_none_or(|(_, size)| *size < bytes) {
        let size = bytes.next_power_of_two().max(256);
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size,
            usage: usage | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        *slot = Some((buffer, size));
    }
}

impl egui_wgpu::CallbackTrait for SceneCallback {
    fn prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        _screen: &egui_wgpu::ScreenDescriptor,
        _egui_encoder: &mut wgpu::CommandEncoder,
        resources: &mut egui_wgpu::CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        let Some(resources) = resources.get_mut::<Resources>() else {
            return Vec::new();
        };
        if self.size[0] == 0 || self.size[1] == 0 {
            return Vec::new();
        }
        resources.frame += 1;
        // a canvas not drawn for a while (its page left) lets its picture go
        let frame = resources.frame;
        resources.targets.retain(|_, target| frame - target.seen < 600);
        for (mesh, _) in &self.picture.meshes {
            if let MeshRef::Mesh { key, triangles } = mesh
                && !resources.meshes.contains_key(key)
                && !triangles.vertices.is_empty()
            {
                let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("scene mesh"),
                    contents: bytemuck::cast_slice(&triangles.vertices),
                    usage: wgpu::BufferUsages::VERTEX,
                });
                resources.meshes.insert(*key, (buffer, triangles.vertices.len() as u32));
            }
        }
        let key = self.picture.key(self.size);
        let picture = &self.picture;
        let Resources {
            mesh_pipeline,
            line_pipeline,
            frame_layout,
            blit_layout,
            sampler,
            primitives,
            ranges,
            meshes,
            targets,
            ..
        } = resources;
        let layouts = Layouts {
            frame: frame_layout,
            blit: blit_layout,
            sampler,
        };
        let target = target(targets, layouts, device, self.canvas, self.size, frame);
        if target.drawn == Some(key) {
            return Vec::new();
        }
        target.drawn = Some(key);
        queue.write_buffer(&target.uniforms, 0, bytemuck::bytes_of(&picture.uniforms));
        let instances: Vec<Instance> = picture.meshes.iter().map(|(_, instance)| *instance).collect();
        let instance_bytes = std::mem::size_of_val(instances.as_slice()) as u64;
        if instance_bytes > 0 {
            ensure(
                device,
                &mut target.instances,
                instance_bytes,
                wgpu::BufferUsages::VERTEX,
                "scene instances",
            );
            queue.write_buffer(
                &target.instances.as_ref().expect("made").0,
                0,
                bytemuck::cast_slice(&instances),
            );
        }
        let line_bytes = std::mem::size_of_val(picture.lines.as_slice()) as u64;
        if line_bytes > 0 {
            ensure(
                device,
                &mut target.lines,
                line_bytes,
                wgpu::BufferUsages::VERTEX,
                "scene lines",
            );
            queue.write_buffer(
                &target.lines.as_ref().expect("made").0,
                0,
                bytemuck::cast_slice(&picture.lines),
            );
        }
        let [r, g, b, a] = picture.clear.map(f64::from);
        // The scene's commands are submitted here, on their own: egui's encoder is let go unsubmitted
        // in a frame that has no surface to present to (an eframe window's first frame, often), and
        // a picture drawn once is not drawn again until it changes.
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("scene") });
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("scene"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &target.color,
                resolve_target: Some(&target.resolved),
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color { r, g, b, a }),
                    store: wgpu::StoreOp::Discard,
                },
                depth_slice: None,
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &target.depth,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Discard,
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        pass.set_bind_group(0, &target.frame, &[]);
        if let Some((buffer, _)) = target.instances.as_ref().filter(|_| instance_bytes > 0) {
            pass.set_pipeline(mesh_pipeline);
            pass.set_vertex_buffer(1, buffer.slice(..));
            for (index, (mesh, _)) in picture.meshes.iter().enumerate() {
                let index = index as u32;
                match mesh {
                    MeshRef::Primitive(primitive) => {
                        pass.set_vertex_buffer(0, primitives.slice(..));
                        pass.draw(ranges[primitive].clone(), index..index + 1);
                    }
                    MeshRef::Mesh { key, .. } => {
                        if let Some((buffer, count)) = meshes.get(key) {
                            pass.set_vertex_buffer(0, buffer.slice(..));
                            pass.draw(0..*count, index..index + 1);
                        }
                    }
                }
            }
        }
        if let Some((buffer, _)) = target.lines.as_ref().filter(|_| line_bytes > 0) {
            pass.set_pipeline(line_pipeline);
            pass.set_vertex_buffer(0, buffer.slice(..));
            pass.draw(0..picture.lines.len() as u32, 0..1);
        }
        drop(pass);
        queue.submit([encoder.finish()]);
        Vec::new()
    }

    fn paint(
        &self,
        _info: egui::PaintCallbackInfo,
        render_pass: &mut wgpu::RenderPass<'static>,
        resources: &egui_wgpu::CallbackResources,
    ) {
        let Some(resources) = resources.get::<Resources>() else {
            return;
        };
        let Some(target) = resources.targets.get(&self.canvas) else {
            return;
        };
        render_pass.set_pipeline(&resources.blit_pipeline);
        render_pass.set_bind_group(0, &target.blit, &[]);
        render_pass.draw(0..3, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::Harness;
    use egui_kittest::wgpu::{WgpuTestRenderer, create_render_state, default_wgpu_setup};

    /// A box through a sphere, under a camera looking down at both: the depth buffer decides which
    /// covers which, so the picture shows the sphere's cap above the box and the box's corners past it.
    /// A box through a sphere, under a camera looking down at both: the depth buffer decides which
    /// covers which, so the picture shows the sphere's cap above the box and the box's corners past it.
    fn proof_picture(aspect: f32) -> Picture {
        let view = glam::camera::rh::view::look_at_mat4(Vec3::new(2.5, 2.0, 3.0), Vec3::ZERO, Vec3::Y);
        let projection = glam::camera::rh::proj::directx::perspective(42f32.to_radians(), aspect, 0.1, 1000.0);
        let srgb = |c: egui::Color32| {
            let rgba = egui::Rgba::from(c);
            [rgba.r(), rgba.g(), rgba.b(), 1.0]
        };
        let ground = srgb(egui::Color32::from_rgb(0xf4, 0xf6, 0xf8));
        Picture {
            uniforms: Uniforms {
                view_proj: (projection * view).to_cols_array_2d(),
                view: view.to_cols_array_2d(),
                sun: Vec3::new(-8.0, 14.0, 6.0).normalize().extend(2.2).to_array(),
                sky: [1.0, 1.0, 1.0, 1.6],
                ground: srgb(egui::Color32::from_rgb(0x44, 0x55, 0x66)),
                fog_color: ground,
                fog: [40.0, 90.0, 0.0, 0.0],
                eye: [2.5, 2.0, 3.0, 1.0],
            },
            clear: ground,
            meshes: vec![
                (
                    MeshRef::Primitive(Primitive::Box),
                    Instance::new(
                        Mat4::from_scale(Vec3::splat(1.2)),
                        srgb(egui::Color32::from_rgb(70, 130, 180)),
                    ),
                ),
                (
                    MeshRef::Primitive(Primitive::Sphere),
                    Instance::new(
                        Mat4::from_translation(Vec3::new(0.0, 0.3, 0.0)) * Mat4::from_scale(Vec3::splat(1.5)),
                        srgb(egui::Color32::from_rgb(178, 34, 34)),
                    ),
                ),
            ],
            lines: vec![
                LineVertex {
                    position: [-2.0, 0.0, 0.0],
                    color: [1.0, 0.0, 0.0, 1.0],
                },
                LineVertex {
                    position: [2.0, 0.0, 0.0],
                    color: [1.0, 0.0, 0.0, 1.0],
                },
            ],
        }
    }

    #[test]
    fn a_depth_tested_scene_draws_under_kittest() {
        let state = create_render_state(default_wgpu_setup(), egui_wgpu::RendererOptions::PREDICTABLE);
        install(&state);
        let mut harness = Harness::builder()
            .with_size([320.0, 240.0])
            .renderer(WgpuTestRenderer::from_render_state(state))
            .build_ui(|ui| {
                let rect = ui.max_rect();
                let ppp = ui.ctx().pixels_per_point();
                let size = [
                    (rect.width() * ppp).round() as u32,
                    (rect.height() * ppp).round() as u32,
                ];
                ui.painter().add(egui_wgpu::Callback::new_paint_callback(
                    rect,
                    SceneCallback {
                        canvas: egui::Id::unique("proof"),
                        size,
                        picture: Arc::new(proof_picture(rect.width() / rect.height())),
                    },
                ));
            });
        harness.run();
        harness.snapshot("gpu_depth_proof");
    }
}
