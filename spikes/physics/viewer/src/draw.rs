//! Draws the simulated state with simple shapes. Reads the simulation and never changes it.

use crate::Scene;
use bevy::asset::RenderAssetUsages;
use bevy::camera::ScalingMode;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use sim::RigidBodyHandle;
use sim::simulation::{ARM_HALF_THICKNESS, ARM_LENGTH, WALKER_HEIGHT, WALKER_WIDTH, Walker};

const DISC: u32 = 16;

#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub struct DrawSet;

#[derive(Component)]
struct Droplet(usize);
#[derive(Component)]
struct CrateSprite(usize);
#[derive(Component)]
struct WalkerSprite(usize);
#[derive(Component)]
struct ArmSprite;
#[derive(Component)]
struct Status;

#[derive(Resource)]
struct TerrainImage(Handle<Image>);

pub fn plugin(app: &mut App) {
    app.insert_resource(ClearColor(Color::srgb(0.07, 0.08, 0.12)))
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                draw_terrain,
                draw_liquid,
                draw_crates,
                draw_walkers,
                draw_arm,
                draw_status,
            )
                .in_set(DrawSet),
        );
}

fn image(width: u32, height: u32, pixels: Vec<u8>) -> Image {
    Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

/// A white image whose opacity falls from 1 to 0 over one pixel at the edge of the shape.
fn shape(width: u32, height: u32, inside: impl Fn(Vec2) -> f32) -> Image {
    let pixels = (0..width * height).flat_map(|i| {
        let p = Vec2::new((i % width) as f32 + 0.5, (i / width) as f32 + 0.5);
        [
            255,
            255,
            255,
            ((inside(p) + 0.5).clamp(0.0, 1.0) * 255.0) as u8,
        ]
    });
    image(width, height, pixels.collect())
}

fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>, scene: Res<Scene>) {
    let sim = &scene.sim;
    let (width, height) = (sim.terrain.width as f32, sim.terrain.height as f32);
    let centre = Vec3::new(width / 2.0, height / 2.0, 0.0);
    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin {
                min_width: width,
                min_height: height,
            },
            ..OrthographicProjection::default_2d()
        }),
        Transform::from_translation(centre),
    ));

    let (w, h) = (sim.terrain.width as u32, sim.terrain.height as u32);
    let ground = images.add(image(w, h, vec![0; (w * h * 4) as usize]));
    commands.spawn((
        // The first row of the image is the top, the first row of cells is the bottom.
        Sprite {
            image: ground.clone(),
            flip_y: true,
            ..default()
        },
        Transform::from_translation(centre),
    ));
    commands.insert_resource(TerrainImage(ground));

    let radius = DISC as f32 / 2.0;
    let disc = images.add(shape(DISC, DISC, |p| {
        radius - p.distance(Vec2::splat(radius))
    }));
    for i in 0..sim.liquid.len() {
        commands.spawn((
            Droplet(i),
            Sprite {
                image: disc.clone(),
                color: Color::srgb(0.25, 0.6, 0.95),
                custom_size: Some(Vec2::splat(3.0)),
                ..default()
            },
            Transform::from_xyz(0.0, 0.0, 1.0),
        ));
    }

    const SCALE: f32 = 6.0;
    let (w, h) = (WALKER_WIDTH * SCALE, WALKER_HEIGHT * SCALE);
    let capsule = images.add(shape(w as u32, h as u32, |p| {
        let axis = Vec2::new(w / 2.0, p.y.clamp(w / 2.0, h - w / 2.0));
        w / 2.0 - p.distance(axis)
    }));
    for i in 0..sim.walkers.len() {
        commands.spawn((
            WalkerSprite(i),
            Sprite {
                image: capsule.clone(),
                custom_size: Some(Vec2::new(WALKER_WIDTH, WALKER_HEIGHT)),
                ..default()
            },
            Transform::from_xyz(0.0, 0.0, 3.0),
        ));
    }

    let size = Vec2::new(ARM_LENGTH, 2.0 * ARM_HALF_THICKNESS);
    let wood = Color::srgb(0.85, 0.7, 0.4);
    commands.spawn((
        ArmSprite,
        Sprite::from_color(wood, size),
        Transform::default(),
    ));
    commands.spawn((
        Status,
        Text2d::new(""),
        TextFont::from_font_size(11.0),
        bevy::sprite::Anchor::TOP_LEFT,
        Transform::from_xyz(22.0, height - 10.0, 5.0),
    ));
}

fn draw_terrain(
    mut scene: ResMut<Scene>,
    ground: Res<TerrainImage>,
    mut images: ResMut<Assets<Image>>,
) {
    if !scene.terrain_changed {
        return;
    }
    scene.terrain_changed = false;
    let Some(mut image) = images.get_mut(&ground.0) else {
        return;
    };
    let Some(pixels) = &mut image.data else {
        return;
    };
    for (pixel, cell) in pixels
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .zip(scene.sim.terrain.cells())
    {
        *pixel = if *cell == 0 {
            [0; 4]
        } else {
            [104, 84, 70, 255]
        };
    }
}

fn draw_liquid(scene: Res<Scene>, mut drops: Query<(&Droplet, &mut Transform, &mut Visibility)>) {
    for (drop, mut place, mut visible) in &mut drops {
        match scene.sim.liquid.positions.get(drop.0) {
            Some(p) => {
                place.translation = p.extend(1.0);
                visible.set_if_neq(Visibility::Inherited);
            }
            None => {
                visible.set_if_neq(Visibility::Hidden);
            }
        }
    }
}

fn draw_crates(
    mut commands: Commands,
    scene: Res<Scene>,
    mut sprites: Query<(Entity, &CrateSprite, &mut Transform)>,
) {
    let sim = &scene.sim;
    let mut drawn = 0;
    for (entity, sprite, mut place) in &mut sprites {
        let Some(item) = sim.crates.get(sprite.0) else {
            commands.entity(entity).despawn(); // after a restart
            continue;
        };
        *place = pose(sim, item.body, 2.0);
        drawn += 1;
    }
    for (i, item) in sim.crates.iter().enumerate().skip(drawn) {
        // The darker the crate, the heavier it is.
        let body = &sim.world.bodies[item.body];
        let density = body.mass() / (4.0 * item.half * item.half);
        let light = 1.0 - 0.35 * density.min(2.0);
        let colour = Color::srgb(0.95 * light, 0.6 * light, 0.3 * light);
        commands.spawn((
            CrateSprite(i),
            Sprite::from_color(colour, Vec2::splat(2.0 * item.half)),
            pose(sim, item.body, 2.0),
        ));
    }
}

fn pose(sim: &sim::Simulation, body: RigidBodyHandle, z: f32) -> Transform {
    let pose = sim.world.bodies[body].position();
    Transform::from_translation(pose.translation.extend(z))
        .with_rotation(Quat::from_rotation_z(pose.rotation.angle()))
}

fn draw_walkers(
    scene: Res<Scene>,
    mut sprites: Query<(&WalkerSprite, &mut Transform, &mut Sprite, &mut Visibility)>,
) {
    for (sprite, mut place, mut look, mut visible) in &mut sprites {
        let walker = &scene.sim.walkers[sprite.0];
        let Some(feet) = scene.sim.feet(walker) else {
            visible.set_if_neq(Visibility::Hidden);
            continue;
        };
        visible.set_if_neq(Visibility::Inherited);
        if let Walker::Thrown { body, .. } = walker {
            *place = pose(&scene.sim, *body, 3.0);
            look.color = Color::srgb(1.0, 0.55, 0.65);
        } else {
            let middle = feet + Vec2::new(0.0, WALKER_HEIGHT / 2.0);
            *place = Transform::from_translation(middle.extend(3.0));
            look.color = Color::srgb(0.6, 0.9, 0.55);
        }
    }
}

fn draw_arm(scene: Res<Scene>, mut arm: Single<&mut Transform, With<ArmSprite>>) {
    if let Some(catapult) = &scene.sim.catapult {
        **arm = pose(&scene.sim, catapult.arm, 2.5);
    }
}

fn draw_status(scene: Res<Scene>, mut text: Single<&mut Text2d, With<Status>>) {
    let tick = scene.sim.tick;
    // A new text layout every frame would only add cost.
    if tick.is_multiple_of(15) || scene.is_paused() {
        let state = if scene.is_paused() {
            "paused"
        } else {
            "running"
        };
        let line = format!(
            "tick {tick}  {state}\nSpace: pause   Right: one tick   R: restart   Esc: close"
        );
        if text.0 != line {
            text.0 = line;
        }
    }
}
