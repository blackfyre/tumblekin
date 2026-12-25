//! Shows one picture of palette numbers on the screen, in the colours of the moment.
//!
//! The colours are a texture of 256 pixels of their own. Colour cycling uploads only that one.

use bevy::asset::{RenderAssetUsages, embedded_asset, embedded_path};
use bevy::camera::{
    CameraOutputMode, CompositingSpace, RenderTarget, visibility::NoFrustumCulling,
};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, CachedPipelineState, Extent3d, PipelineCache, PipelineDescriptor,
    TextureDimension, TextureFormat,
};
use bevy::render::view::{ExtractedWindow, prepare_windows};
use bevy::render::{Render, RenderApp, RenderSystems};
use bevy::shader::ShaderRef;
use bevy::sprite_render::{Material2d, Material2dPlugin};
use bevy::window::PrimaryWindow;
use palette::Colour;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// Largest number of screen pixels for each art pixel, along one side.
pub const MAX_ZOOM: u32 = 6;
/// Longest time without a window. A driver that never gets ready must not hide the game.
const COVERED: Duration = Duration::from_secs(10);

pub fn plugin(app: &mut App) {
    embedded_asset!(app, "screen.wesl");
    app.add_plugins(Material2dPlugin::<Paper>::default())
        .add_systems(
            PostUpdate,
            present.run_if(resource_exists::<Frame>.and_then(resource_exists::<Screen>)),
        );
    let ready = Ready::default();
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        render
            .insert_resource(ready.clone())
            .add_systems(Render, hold_back.before(prepare_windows))
            .add_systems(Render, look.in_set(RenderSystems::Cleanup));
    }
    app.insert_resource(ready)
        .insert_resource(Opened(Instant::now()))
        .add_systems(PostUpdate, uncover);
}

// ── The first picture ───────────────────────────────────────────────────
//
// Bevy shows a window as soon as it can, but it prepares the shader beside that, and until then a
// picture has only the background colour. So the camera draws without showing anything until the
// shader is ready. The window gets its first picture then, and it is a whole one.

/// Whether the graphics card can draw the picture. The two halves of Bevy share it.
#[derive(Resource, Clone, Default)]
struct Ready(Arc<AtomicBool>);

#[derive(Resource)]
struct Opened(Instant);

/// Stops the empty picture that Bevy shows to make a window appear on Wayland.
fn hold_back(ready: Res<Ready>, mut windows: Query<&mut ExtractedWindow>) {
    for mut window in &mut windows {
        if !ready.0.load(Ordering::Relaxed) {
            window.needs_initial_present = false;
        }
    }
}

/// The picture is the only thing with a mesh.
fn look(ready: Res<Ready>, pipelines: Res<PipelineCache>) {
    if ready.0.load(Ordering::Relaxed) {
        return;
    }
    let drawn = pipelines.pipelines().any(|pipeline| {
        let mesh = match &pipeline.descriptor {
            PipelineDescriptor::RenderPipelineDescriptor(of) => {
                of.label.as_deref() == Some("opaque_mesh2d_pipeline")
            }
            _ => false,
        };
        mesh && matches!(pipeline.state, CachedPipelineState::Ok(_))
    });
    if drawn {
        ready.0.store(true, Ordering::Relaxed);
    }
}

/// Shows what the camera draws, and the window with it.
fn uncover(
    ready: Res<Ready>,
    opened: Res<Opened>,
    mut cameras: Query<&mut Camera>,
    mut window: Query<&mut Window, With<PrimaryWindow>>,
) {
    if !ready.0.load(Ordering::Relaxed) && opened.0.elapsed() < COVERED {
        return;
    }
    for mut camera in &mut cameras {
        if matches!(camera.output_mode, CameraOutputMode::Skip) {
            camera.output_mode = CameraOutputMode::default();
            camera.clear_color = ClearColorConfig::Default;
        }
    }
    for mut window in &mut window {
        if !window.visible {
            window.visible = true;
        }
    }
}

#[derive(AsBindGroup, Asset, Clone, TypePath)]
struct Paper {
    /// Only the first value is used. A uniform needs 16 bytes on some devices.
    #[uniform(0)]
    zoom: UVec4,
    #[texture(1, sample_type = "u_int")]
    numbers: Handle<Image>,
    #[texture(2, filterable = false)]
    colours: Handle<Image>,
}

impl Material2d for Paper {
    fn fragment_shader() -> ShaderRef {
        let path = embedded_path!("screen.wesl");
        ShaderRef::Path(bevy::asset::AssetPath::from_path_buf(path).with_source("embedded"))
    }
}

/// The picture on the screen.
#[derive(Resource)]
pub struct Screen {
    paper: Handle<Paper>,
    numbers: Handle<Image>,
    colours: Handle<Image>,
    shown: Vec<Colour>,
}

impl Screen {
    /// Creates a camera that shows nothing but the picture. On a window it begins when the first
    /// picture is ready.
    pub fn new(world: &mut World, target: RenderTarget) -> Self {
        let mut images = world.resource_mut::<Assets<Image>>();
        let numbers = images.add(numbers(1, 1, vec![0]));
        let colours = images.add(texture(
            256,
            1,
            vec![0; 256 * 4],
            TextureFormat::Rgba8UnormSrgb,
        ));
        let paper = world.resource_mut::<Assets<Paper>>().add(Paper {
            zoom: UVec4::ONE,
            numbers: numbers.clone(),
            colours: colours.clone(),
        });
        // Larger than any screen. The shader only looks at the place of the pixel.
        let sheet = Rectangle::new(1e5, 1e5);
        let sheet = world.resource_mut::<Assets<Mesh>>().add(sheet);
        world.spawn((
            Mesh2d(sheet),
            MeshMaterial2d(paper.clone()),
            NoFrustumCulling,
        ));
        let mut camera = Camera::default();
        if matches!(target, RenderTarget::Window(_)) {
            camera.output_mode = CameraOutputMode::Skip;
            // Only without a colour does Bevy draw for a camera that shows nothing.
            camera.clear_color = ClearColorConfig::None;
        }
        world.spawn((
            Camera2d,
            camera,
            target,
            Msaa::Off,
            Tonemapping::None,
            CompositingSpace::Linear,
        ));
        Self {
            paper,
            numbers,
            colours,
            shown: vec![],
        }
    }

    /// Shows a picture. Each art pixel covers `zoom` × `zoom` screen pixels.
    fn show(
        &mut self,
        images: &mut Assets<Image>,
        papers: &mut Assets<Paper>,
        picture: &draw::Image,
        colours: Vec<Colour>,
        zoom: u32,
    ) {
        let size = Extent3d {
            width: picture.w as u32,
            height: picture.h as u32,
            ..default()
        };
        let mut resized = false;
        if let Some(mut image) = images.get_mut(&self.numbers) {
            resized = image.texture_descriptor.size != size;
            if resized {
                *image = numbers(size.width, size.height, picture.px.clone());
            } else if let Some(data) = &mut image.data {
                data.copy_from_slice(&picture.px);
            }
        }
        if self.shown != colours {
            if let Some(mut image) = images.get_mut(&self.colours) {
                image.data = Some(
                    colours
                        .iter()
                        .flat_map(|[r, g, b]| [*r, *g, *b, 255])
                        .collect(),
                );
            }
            self.shown = colours;
        }
        // A new texture needs a new binding, and any change of the material makes one.
        if (resized || papers.get(&self.paper).is_some_and(|p| p.zoom.x != zoom))
            && let Some(mut paper) = papers.get_mut(&self.paper)
        {
            paper.zoom = UVec4::splat(zoom);
        }
    }
}

/// What a frame shows. Fill it in `Update`.
#[derive(Resource)]
pub struct Frame {
    pub picture: draw::Image,
    pub colours: Vec<Colour>,
    pub zoom: u32,
}

/// Hands the current frame to the graphics card.
fn present(
    frame: Res<Frame>,
    mut screen: ResMut<Screen>,
    mut images: ResMut<Assets<Image>>,
    mut papers: ResMut<Assets<Paper>>,
) {
    let Frame {
        picture,
        colours,
        zoom,
    } = &*frame;
    screen.show(&mut images, &mut papers, picture, colours.clone(), *zoom);
}

fn numbers(width: u32, height: u32, data: Vec<u8>) -> Image {
    texture(width, height, data, TextureFormat::R8Uint)
}

fn texture(width: u32, height: u32, data: Vec<u8>, format: TextureFormat) -> Image {
    let size = Extent3d {
        width,
        height,
        ..default()
    };
    Image::new(
        size,
        TextureDimension::D2,
        data,
        format,
        RenderAssetUsages::default(),
    )
}
