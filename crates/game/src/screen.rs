//! Shows one picture of palette numbers on the screen, in the colours of the moment.
//!
//! The colours are a texture of 256 pixels of their own. Colour cycling uploads only that one.

use bevy::asset::{RenderAssetUsages, embedded_asset, embedded_path};
use bevy::camera::{CompositingSpace, RenderTarget, visibility::NoFrustumCulling};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, Extent3d, TextureDimension, TextureFormat};
use bevy::shader::ShaderRef;
use bevy::sprite_render::{Material2d, Material2dPlugin};
use palette::Colour;

/// Largest number of screen pixels for each art pixel, along one side.
pub const MAX_ZOOM: u32 = 6;

pub fn plugin(app: &mut App) {
    embedded_asset!(app, "screen.wesl");
    app.add_plugins(Material2dPlugin::<Paper>::default())
        .add_systems(
            PostUpdate,
            present.run_if(resource_exists::<Frame>.and_then(resource_exists::<Screen>)),
        );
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
    /// Creates a camera that shows nothing but the picture.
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
        world.spawn((
            Camera2d,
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
