//! Draws a pet on the GPU and reads her picture back, since each system
//! takes a see-through window's pixels from memory, and a click hits or
//! misses her by them.
//!
//! Nothing here waits for the GPU, which a model may keep busy: a picture is
//! taken once it's ready, and only then is the next one drawn.

use std::sync::{
    Arc,
    mpsc::{Receiver, TryRecvError, sync_channel},
};

use anyhow::{Context as _, Result, bail};
use bytemuck::{Pod, Zeroable};
use fast_image_resize::{FilterType, MulDiv, ResizeAlg, ResizeOptions, Resizer};
use image::RgbaImage;
use koharu_renderer::Gpu;
use kurbo::Rect;
use wgpu::util::DeviceExt as _;

use crate::Pet;

const SHADER: &str = r"
struct Vertex {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
}

@group(0) @binding(0) var page: texture_2d<f32>;
@group(0) @binding(1) var pixels: sampler;

@vertex
fn vertex(
    @location(0) position: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) color: vec4<f32>,
) -> Vertex {
    return Vertex(vec4<f32>(position, 0.0, 1.0), uv, color);
}

@fragment
fn fragment(vertex: Vertex) -> @location(0) vec4<f32> {
    return textureSample(page, pixels, vertex.uv) * vertex.color;
}
";

/// What names everything here to a GPU debugger.
const LABEL: Option<&str> = Some("koharu pet");
/// Blue first, as Windows and X11 take a window's pixels.
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Bgra8Unorm;
const SAMPLES: u32 = 4;

/// A pet's picture, with its places in whole physical pixels.
pub struct Picture {
    /// What a window for her takes up on the desktop. Its size stays while
    /// her scale does.
    pub frame: Rect,
    /// The part of the frame she covers, from its top left. The rest is
    /// clear.
    pub covered: Rect,
    /// The covered part's pixels, premultiplied BGRA, from its top left.
    pub pixels: Vec<u8>,
}

impl Picture {
    /// The bytes of each row she covers, from the top.
    pub fn rows(&self) -> impl Iterator<Item = &[u8]> {
        self.pixels.chunks_exact(self.covered.width() as usize * 4)
    }
}

/// Draws one pet. One that failed may hold what the GPU had no memory for,
/// so another takes its place.
pub struct Painter {
    gpu: Arc<Gpu>,
    sampler: wgpu::Sampler,
    pipeline: wgpu::RenderPipeline,
    /// The atlas's pages, and how many times each was halved.
    pages: Vec<wgpu::BindGroup>,
    halvings: u32,
    /// Room for her triangles, which grows as a clip needs more.
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    target: Option<Target>,
    drawing: Option<Drawing>,
}

/// A picture the GPU draws.
struct Drawing {
    frame: Rect,
    /// The part of the frame it shows.
    covers: Rect,
    readback: wgpu::Buffer,
    ready: Receiver<Result<(), wgpu::BufferAsyncError>>,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Vertex {
    position: [f32; 2],
    uv: [f32; 2],
    color: [f32; 4],
}

/// What a pet is drawn on, from its top left, with room for her frame.
struct Target {
    samples: wgpu::TextureView,
    picture: wgpu::Texture,
    readback: wgpu::Buffer,
}

impl Painter {
    pub fn new(pet: &Pet) -> Result<Self> {
        let gpu = Gpu::get()?;
        let device = &gpu.device;
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: LABEL,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: LABEL,
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: LABEL,
            layout: None,
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vertex"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: size_of::<Vertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![
                        0 => Float32x2, 1 => Float32x2, 2 => Float32x4
                    ],
                })],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState {
                count: SAMPLES,
                ..Default::default()
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fragment"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: FORMAT,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let mut painter = Self {
            vertices: buffer(&gpu, 0, wgpu::BufferUsages::VERTEX),
            indices: buffer(&gpu, 0, wgpu::BufferUsages::INDEX),
            gpu,
            sampler,
            pipeline,
            pages: Vec::new(),
            halvings: halvings(pet)?,
            target: None,
            drawing: None,
        };
        painter.load(pet)?;
        Ok(painter)
    }

    /// Starts drawing `pet` as she is now, unless the last picture is still
    /// on its way.
    pub fn paint(&mut self, pet: &Pet) -> Result<()> {
        if self.gpu.lost() {
            bail!("the GPU device was lost");
        }
        if self.drawing.is_some() || pet.draws.indices.is_empty() {
            return Ok(());
        }
        let gpu = Arc::clone(&self.gpu);
        gpu.catch(|| self.draw(pet))
    }

    fn draw(&mut self, pet: &Pet) -> Result<()> {
        let halvings = halvings(pet)?;
        if self.halvings != halvings {
            self.halvings = halvings;
            self.load(pet)?;
        }
        let (frame, covers) = (pet.frame(), pet.covers());
        let (width, height) = pixels(frame);
        let target = match &mut self.target {
            Some(target)
                if (target.picture.width(), target.picture.height()) == (width, height) =>
            {
                target
            }
            target => target.insert(Target::new(&self.gpu, width, height)),
        };

        let (left, top) = (covers.x0 as f32, covers.y0 as f32);
        let vertices: Vec<_> = pet
            .draws
            .vertices
            .iter()
            .map(|vertex| {
                let [x, y] = vertex.position;
                let [red, green, blue, alpha] = vertex.color;
                Vertex {
                    position: [
                        (x - left) / width as f32 * 2.0 - 1.0,
                        1.0 - (-y - top) / height as f32 * 2.0,
                    ],
                    uv: vertex.uv,
                    color: [red * alpha, green * alpha, blue * alpha, alpha],
                }
            })
            .collect();
        upload(
            &self.gpu,
            &mut self.vertices,
            bytemuck::cast_slice(&vertices),
        );
        upload(
            &self.gpu,
            &mut self.indices,
            bytemuck::cast_slice(&pet.draws.indices),
        );

        let mut encoder = self
            .gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: LABEL });
        {
            let picture = target.picture.create_view(&Default::default());
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: LABEL,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &target.samples,
                    depth_slice: None,
                    resolve_target: Some(&picture),
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Discard,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_vertex_buffer(0, self.vertices.slice(..));
            pass.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint32);
            for draw in &pet.draws.draws {
                let page = draw
                    .page_index
                    .and_then(|page| self.pages.get(page))
                    .with_context(|| format!("no page holds {}", draw.texture_path))?;
                pass.set_bind_group(0, page, &[]);
                let first = draw.first_index as u32;
                pass.draw_indexed(first..first + draw.index_count as u32, 0, 0..1);
            }
        }
        let (width, height) = pixels(covers);
        encoder.copy_texture_to_buffer(
            target.picture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &target.readback,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(width * 4),
                    rows_per_image: None,
                },
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        self.gpu.queue.submit([encoder.finish()]);
        let (sender, ready) = sync_channel(1);
        target
            .readback
            .map_async(wgpu::MapMode::Read, .., move |result| {
                let _ = sender.send(result);
            });
        self.drawing = Some(Drawing {
            frame,
            covers,
            readback: target.readback.clone(),
            ready,
        });
        Ok(())
    }

    /// The picture last started, once the GPU has drawn it.
    pub fn take(&mut self) -> Result<Option<Picture>> {
        let Some(drawing) = &self.drawing else {
            return Ok(None);
        };
        self.gpu
            .device
            .poll(wgpu::PollType::Poll)
            .context("the GPU didn't draw the pet")?;
        match drawing.ready.try_recv() {
            Err(TryRecvError::Empty) => return Ok(None),
            ready => ready
                .context("the GPU closed the pet's picture")?
                .context("the GPU didn't draw the pet")?,
        }
        let (frame, covers) = (drawing.frame, drawing.covers);
        let (width, height) = pixels(covers);
        let row = covers.width() as usize * 4;
        let mut pixels = Vec::with_capacity(row * height as usize);
        let mapped = drawing
            .readback
            .get_mapped_range(..)
            .context("the pet's picture didn't map")?;
        for padded in mapped
            .chunks_exact(width as usize * 4)
            .take(height as usize)
        {
            pixels.extend_from_slice(&padded[..row]);
        }
        drop(mapped);
        drawing.readback.unmap();
        self.drawing = None;
        Ok(Some(Picture {
            frame,
            covered: covers - frame.origin().to_vec2(),
            pixels,
        }))
    }

    /// Uploads the atlas's pages, each halved while that still holds a pixel
    /// or more for each of the screen's, so a small pet takes little memory
    /// and samples no finer than bilinear filtering covers.
    fn load(&mut self, pet: &Pet) -> Result<()> {
        let gpu = &self.gpu;
        let layout = self.pipeline.get_bind_group_layout(0);
        self.pages = pet
            .atlas
            .pages()
            .iter()
            .map(|page| {
                let image = image::open(pet.pages.join(&page.name))
                    .with_context(|| format!("{} doesn't read", page.name))?;
                let image = halve(image.into_rgba8(), self.halvings)?;
                gpu.catch(|| {
                    let texture = gpu.device.create_texture_with_data(
                        &gpu.queue,
                        &wgpu::TextureDescriptor {
                            label: LABEL,
                            size: wgpu::Extent3d {
                                width: image.width(),
                                height: image.height(),
                                depth_or_array_layers: 1,
                            },
                            mip_level_count: 1,
                            sample_count: 1,
                            dimension: wgpu::TextureDimension::D2,
                            format: wgpu::TextureFormat::Rgba8Unorm,
                            usage: wgpu::TextureUsages::TEXTURE_BINDING,
                            view_formats: &[],
                        },
                        wgpu::util::TextureDataOrder::LayerMajor,
                        &image,
                    );
                    let view = texture.create_view(&Default::default());
                    Ok(gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                        label: LABEL,
                        layout: &layout,
                        entries: &[
                            wgpu::BindGroupEntry {
                                binding: 0,
                                resource: wgpu::BindingResource::TextureView(&view),
                            },
                            wgpu::BindGroupEntry {
                                binding: 1,
                                resource: wgpu::BindingResource::Sampler(&self.sampler),
                            },
                        ],
                    }))
                })
            })
            .collect::<Result<_>>()?;
        Ok(())
    }
}

impl Target {
    fn new(gpu: &Gpu, width: u32, height: u32) -> Self {
        let texture = |sample_count, usage| {
            gpu.device.create_texture(&wgpu::TextureDescriptor {
                label: LABEL,
                size: wgpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count,
                dimension: wgpu::TextureDimension::D2,
                format: FORMAT,
                usage,
                view_formats: &[],
            })
        };
        Self {
            samples: texture(SAMPLES, wgpu::TextureUsages::RENDER_ATTACHMENT)
                .create_view(&Default::default()),
            picture: texture(
                1,
                wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            ),
            readback: buffer(
                gpu,
                u64::from(width) * u64::from(height) * 4,
                wgpu::BufferUsages::MAP_READ,
            ),
        }
    }
}

/// A buffer that's copied to.
fn buffer(gpu: &Gpu, size: u64, usage: wgpu::BufferUsages) -> wgpu::Buffer {
    gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: LABEL,
        size,
        usage: usage | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

/// Puts `contents` in `into`, or in a larger one when it's too small.
///
/// wgpu's `create_buffer_init` maps the buffer it makes, and panics when the
/// GPU has no memory for it, as while a model fills the GPU, which closes
/// Koharu.
fn upload(gpu: &Gpu, into: &mut wgpu::Buffer, contents: &[u8]) {
    let size = contents.len() as u64;
    if into.size() < size {
        *into = buffer(gpu, size, into.usage());
    }
    gpu.queue.write_buffer(into, 0, contents);
}

/// The size of a picture that shows `rect`. Its rows are whole 256-byte
/// blocks, as a copy from a texture needs.
fn pixels(rect: Rect) -> (u32, u32) {
    let width = (rect.width() as u32).max(1).next_multiple_of(64);
    (width, (rect.height() as u32).max(1))
}

/// How many times `pet`'s pages halve and still hold a pixel for each of the
/// screen's.
fn halvings(pet: &Pet) -> Result<u32> {
    let page = pet
        .atlas
        .pages()
        .first()
        .context("the pet's atlas has no pages")?;
    // The atlas's pixels to a unit, which its `scale` line gives.
    let packed: f64 = match page.custom_fields.iter().find(|(key, _)| key == "scale") {
        Some((_, scale)) => scale.parse().context("the atlas's scale isn't a number")?,
        None => 1.0,
    };
    Ok((packed / pet.scale).log2().clamp(0.0, 4.0) as u32)
}

/// `image` with premultiplied alpha, halved `times` over.
fn halve(mut image: RgbaImage, times: u32) -> Result<RgbaImage> {
    MulDiv::new().multiply_alpha_inplace(&mut image)?;
    if times == 0 {
        return Ok(image);
    }
    let mut halved = RgbaImage::new(
        (image.width() >> times).max(1),
        (image.height() >> times).max(1),
    );
    Resizer::new().resize(
        &image,
        &mut halved,
        &ResizeOptions::new()
            .resize_alg(ResizeAlg::Convolution(FilterType::Box))
            .use_alpha(false),
    )?;
    Ok(halved)
}
