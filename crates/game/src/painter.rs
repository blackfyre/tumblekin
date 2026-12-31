//! Draws the level as one picture of palette numbers.
//!
//! The picture has one byte for each art pixel. The colours come later, in the shader, so colour
//! cycling changes no pixel here. Positions in the art grow downwards, those of the simulation
//! upwards. Nothing here changes the simulation.

use crate::library::{Asset, Library, Place, SCALE, Sprite};
use draw::{AIR, BACK_ROW, BRIDGE, Canvas, DIGGABLE, Grid, Image, Particle, SOLID, dither};
use sim::{
    BrokenCrate, Facing, Material, SURVIVABLE_FALL, Simulation, State, TICKS_PER_SECOND, Vector,
    Walker,
};
use std::f32::consts::TAU;

/// Cells around a change whose edges can look different. The strips reach 8 cells.
const EDGE: i32 = 9;
/// The catapult's base stands on the ground, this far below the hinge of the arm.
const HINGE_HEIGHT: f32 = 8.0;
/// Half the width and height of the hole that a walker's body makes in liquid, in art pixels.
/// The body is 6 cells wide and 10 high, and the drops at its sides keep a distance.
const HOLE: [i32; 2] = [5 * SCALE, 5 * SCALE];
/// Art pixels between a body and the drops below it.
const CLEARANCE: i32 = 3;
/// A turning body is drawn at one of this many angles.
const ANGLES: f32 = 32.0;

/// The picture of a walker that is no longer in the simulation.
#[derive(Clone, Debug, PartialEq)]
pub struct Ghost {
    pub asset: &'static str,
    /// The pivot, as a position in the level.
    pub at: Vector,
    pub mirror: bool,
    /// Tick at which it started.
    pub since: u32,
    /// Ticks for which it fades out after its last frame.
    pub fade: u32,
}

/// Ticks for which the pieces of a broken crate fly, and those after which they fade.
pub const PIECES: u32 = 45;
const PIECES_WHOLE: u32 = 20;

/// A crate that has just broken.
#[derive(Clone, Debug)]
pub struct Pieces {
    pub of: BrokenCrate,
    /// Tick at which it broke.
    pub since: u32,
}

/// What the picture shows.
pub struct View<'a> {
    pub sim: &'a Simulation,
    /// Differs between two runs of a level, whose ticks can be equal.
    pub run: u32,
    /// The art pixel of the level in the left top corner.
    pub camera: [i32; 2],
    pub scenery: &'a [Place],
    /// For each piece of scenery, whether the ground that carried it is gone.
    pub fallen: &'a [bool],
    pub ghosts: &'a [Ghost],
    pub pieces: &'a [Pieces],
    /// The walker that is chosen or under the pointer. It is drawn in full light.
    pub lit: Option<u32>,
}

/// What the part of the picture that rarely changes depends on.
#[derive(Clone, PartialEq)]
struct Still {
    camera: [i32; 2],
    size: [usize; 2],
    ground: u32,
    winding: usize,
    fallen: Vec<bool>,
}

pub struct Painter {
    grid: Grid,
    /// The simulation's cells that `grid` and `ground` show.
    cells: Vec<Material>,
    /// The ground of the whole level.
    ground: Image,
    /// Rises when the ground changes.
    changes: u32,
    /// Background, ground and everything between them, for `still_for`.
    still: Image,
    still_for: Option<Still>,
    canvas: Canvas,
    /// Pixels of the level that crates cover.
    crates: Image,
    crate_areas: Vec<[i32; 4]>,
    /// Pixels of the level where a walker's body or the catapult's arm keeps liquid away.
    bodies: Image,
    body_areas: Vec<[i32; 4]>,
    /// The liquid's pixels in the level, for a run, tick and state of the ground.
    liquid: Vec<(u16, u16, u8)>,
    liquid_for: Option<(u32, u32, u32)>,
}

impl Painter {
    /// `sim` must be at the start of its level, because grown edges are those of the start.
    pub fn new(library: &Library, sim: &Simulation) -> Self {
        let terrain = sim.terrain();
        let (w, h) = (terrain.width(), terrain.height());
        let mut grid = Grid::new(w, h);
        for (i, cell) in terrain.cells().iter().enumerate() {
            grid.start[flipped(i, w, h)] = number(*cell);
        }
        grid.now.clone_from(&grid.start);
        grid.safe_fall = SURVIVABLE_FALL;
        grid.settle(library.ground.look.hollow);
        let size = [w, h].map(|v| (v * SCALE) as usize);
        let mut ground = Image::new(size[0], size[1]);
        library.ground.paint(&mut ground, &grid, 0, 0);
        Self {
            grid,
            cells: terrain.cells().to_vec(),
            ground,
            changes: 0,
            still: Image::new(0, 0),
            still_for: None,
            canvas: Canvas::new(size[0], size[1]),
            crates: Image::new(size[0], size[1]),
            crate_areas: vec![],
            bodies: Image::new(size[0], size[1]),
            body_areas: vec![],
            liquid: vec![],
            liquid_for: None,
        }
    }

    /// The holes in which a fall is deadly, as the picture shows them.
    #[cfg(test)]
    pub fn holes(&self) -> &[draw::Hole] {
        self.grid.holes()
    }

    /// Fills the picture with the level.
    pub fn paint(&mut self, to: &mut Image, library: &Library, view: &View) {
        self.update_ground(library, view.sim);
        self.update_mist(library, view.sim);
        self.draw_still(to, library, view);
        self.draw_liquid(to, library, view);
        let sim = view.sim;
        let pen = &mut Pen {
            to,
            camera: view.camera,
            height: sim.terrain().height(),
        };
        for item in sim.crates() {
            let (art, pose) = (crate_art(library, item.density), sim.crate_pose(item));
            let (at, angle) = (pose.translation, pose.rotation.angle());
            pen.turned(&art.frames[0], at, angle, false, 0.0);
        }
        if let Some(catapult) = sim.catapult() {
            let raised = sim.catapult_angle();
            let arm: &[&str] = if catapult.is_open() {
                &["catapult.side", "catapult.arm-open"]
            } else {
                &["catapult.arm"]
            };
            for name in arm.iter().chain(&["catapult.sling", "catapult.hinge"]) {
                pen.sprite(arm_frame(library, name, raised), catapult.pivot(), false);
            }
        }
        for row in [Row::Back, Row::Front, Row::Work, Row::Lit] {
            for walker in sim.walkers() {
                if Row::of(walker, view.lit) == row {
                    draw_walker(pen, library, sim, walker, row);
                }
            }
        }
        for ghost in view.ghosts {
            let art = library.sprite(ghost.asset);
            let age = sim.tick().saturating_sub(ghost.since);
            let frame = &art.frames[once(art, age)];
            let faded = age.saturating_sub(length(art)) as f32 / ghost.fade.max(1) as f32;
            pen.faded(frame, ghost.at, ghost.mirror, faded);
        }
        for pieces in view.pieces {
            draw_pieces(pen, library, pieces, sim.tick());
        }
        draw_scenery(pen, library, view, |p| p.front);
    }

    /// Repaints the ground around cells that have changed.
    fn update_ground(&mut self, library: &Library, sim: &Simulation) {
        let cells = sim.terrain().cells();
        if cells == self.cells {
            return;
        }
        let (w, h) = (self.grid.w, self.grid.h);
        // One area for each block of the level, so that two distant changes stay small.
        const BLOCK: i32 = 64;
        let across = w.div_ceil_to(BLOCK);
        let mut areas: Vec<Option<[i32; 4]>> = vec![None; (across * h.div_ceil_to(BLOCK)) as usize];
        for (i, (cell, old)) in cells.iter().zip(&mut self.cells).enumerate() {
            if cell == old {
                continue;
            }
            *old = *cell;
            let at = flipped(i, w, h);
            self.grid.now[at] = number(*cell);
            let (x, y) = (at as i32 % w, at as i32 / w);
            let area = &mut areas[(y / BLOCK * across + x / BLOCK) as usize];
            let [x0, y0, x1, y1] = area.unwrap_or([x, y, x, y]);
            *area = Some([x0.min(x), y0.min(y), x1.max(x), y1.max(y)]);
        }
        let dropped = self.grid.find_drops();
        for [x0, y0, x1, y1] in areas.into_iter().flatten() {
            let to = [(x1 + EDGE + 1).min(w), (y1 + EDGE + 1).min(h)];
            self.repaint(library, [(x0 - EDGE).max(0), (y0 - EDGE).max(0)], to);
        }
        // A hole looks different up to its rim once a fall into it is deadly, or no longer is.
        for x in dropped {
            self.repaint(library, [x, 0], [x + 1, h]);
        }
        self.changes += 1;
    }

    /// Takes the mist away where liquid covers the floor of a deadly hole, and brings it back.
    fn update_mist(&mut self, library: &Library, sim: &Simulation) {
        if self.grid.holes().is_empty() {
            return;
        }
        let h = self.grid.h;
        let rows = f32::from(library.ground.look.mist);
        let changed = self.grid.flood(|hole| {
            let columns = hole.columns.start as f32..hole.columns.end as f32;
            let floor = (h - hole.base) as f32;
            let drops = sim.liquid().positions().iter();
            let count = drops
                .filter(|at| columns.contains(&at.x) && (floor..floor + rows).contains(&at.y))
                .count();
            // Two layers of drops, which are 2 cells wide. Splashes do not switch it back.
            let layers = if hole.wet { 1 } else { 2 };
            2 * count >= layers * hole.columns.len()
        });
        for x in &changed {
            self.repaint(library, [*x, 0], [x + 1, h]);
        }
        self.changes += u32::from(!changed.is_empty());
    }

    /// Repaints the ground of an area, from one cell up to another.
    fn repaint(&mut self, library: &Library, from: [i32; 2], to: [i32; 2]) {
        for y in from[1] * SCALE..to[1] * SCALE {
            for x in from[0] * SCALE..to[0] * SCALE {
                let (n, _) = library.ground.pixel(&self.grid, x, y);
                self.ground.set(x, y, n);
            }
        }
    }

    /// Background, scenery behind the ground, the devices and the ground.
    fn draw_still(&mut self, to: &mut Image, library: &Library, view: &View) {
        let winding = library.sprite("catapult.winding");
        let tension = view.sim.catapult().map_or(0.0, |c| c.tension());
        let key = Still {
            camera: view.camera,
            size: [to.w, to.h],
            ground: self.changes,
            winding: driven(winding, 0.0, tension),
            fallen: view.fallen.to_vec(),
        };
        if self.still_for.as_ref() != Some(&key) {
            if [self.still.w, self.still.h] != key.size {
                self.still = Image::new(to.w, to.h);
            }
            draw_layers(&mut self.still, library, view.camera);
            let pen = &mut Pen {
                to: &mut self.still,
                camera: view.camera,
                height: self.grid.h,
            };
            draw_scenery(pen, library, view, |p| !p.front && !p.tied);
            if let Some(hatch) = view.sim.hatch() {
                // A walker that has just come in has its feet 10 cells below the door.
                let at = hatch + Vector::new(0.0, 10.0);
                pen.sprite(&library.sprite("portal.hatch").frames[0], at, false);
            }
            if let Some(exit) = view.sim.exit() {
                pen.sprite(&library.sprite("portal.exit").frames[0], exit, false);
            }
            if let Some(catapult) = view.sim.catapult() {
                let foot = catapult.pivot() - Vector::new(0.0, HINGE_HEIGHT);
                pen.sprite(&library.sprite("catapult.base").frames[0], foot, false);
                pen.sprite(&winding.frames[key.winding], foot, false);
            }
            draw_scenery(pen, library, view, |p| p.tied);
            let [x, y] = view.camera;
            self.still.draw(&self.ground, -x, -y);
            self.still_for = Some(key);
        }
        to.px.copy_from_slice(&self.still.px);
    }

    fn draw_liquid(&mut self, to: &mut Image, library: &Library, view: &View) {
        let sim = view.sim;
        let key = (view.run, sim.tick(), self.changes);
        if self.liquid_for != Some(key) {
            self.liquid_for = Some(key);
            self.find_liquid(library, sim);
        }
        let [left, top] = view.camera;
        for &(x, y, n) in &self.liquid {
            to.set(i32::from(x) - left, i32::from(y) - top, n);
        }
    }

    /// The liquid of the whole level, because its depth counts from a surface that can lie
    /// outside the view.
    fn find_liquid(&mut self, library: &Library, sim: &Simulation) {
        for [x, y, w, h] in self.crate_areas.drain(..) {
            self.crates.fill(x, y, w, h, 0);
        }
        let height = self.grid.h;
        for item in sim.crates() {
            let (art, pose) = (crate_art(library, item.density), sim.crate_pose(item));
            let (at, angle) = (pose.translation, pose.rotation.angle());
            let mut pen = Pen {
                to: &mut self.crates,
                camera: [0, 0],
                height,
            };
            self.crate_areas
                .push(pen.turned(&art.frames[0], at, angle, false, 0.0));
        }
        self.find_bodies(library, sim);
        let (positions, velocities) = (sim.liquid().positions(), sim.liquid().velocities());
        let drops: Vec<Particle> = positions
            .iter()
            .zip(velocities)
            .map(|(at, velocity)| Particle {
                x: at.x,
                y: height as f32 - at.y,
                speed: velocity.length() / TICKS_PER_SECOND as f32,
            })
            .collect();
        let (grid, crates, bodies) = (&self.grid, &self.crates, &self.bodies);
        let blocked = |x: i32, y: i32| {
            grid.now(x.div_euclid(SCALE), y.div_euclid(SCALE)) != AIR || crates.get(x, y) != 0
        };
        let body = |x: i32, y: i32| bodies.get(x, y) != 0;
        self.liquid.clear();
        let mut found = std::mem::take(&mut self.liquid);
        library
            .liquid
            .paint(&mut self.canvas, &drops, blocked, body, |x, y, n| {
                found.push((x as u16, y as u16, n));
            });
        self.liquid = found;
    }

    /// Marks the walkers' bodies and the catapult's arm. The hole that they make in liquid is
    /// not air, so the liquid below them has no surface there.
    fn find_bodies(&mut self, library: &Library, sim: &Simulation) {
        for [x, y, w, h] in self.body_areas.drain(..) {
            self.bodies.fill(x, y, w, h, 0);
        }
        let pen = Pen {
            to: &mut self.bodies,
            camera: [0, 0],
            height: self.grid.h,
        };
        for walker in sim.walkers() {
            if matches!(walker.state, State::Body { .. }) {
                let [x, y] = pen.place(sim.walker_pose(walker).translation);
                let [across, down] = HOLE;
                let area = [x - across, y - down, 2 * across, 2 * down + CLEARANCE];
                pen.to.fill(area[0], area[1], area[2], area[3], 1);
                self.body_areas.push(area);
            }
        }
        if let Some(catapult) = sim.catapult() {
            let [x, y] = pen.place(catapult.pivot());
            // The hole reaches a little beyond the arm's end, below the hinge.
            let arm = if catapult.is_open() {
                "catapult.arm-open"
            } else {
                "catapult.arm"
            };
            for name in [arm, "catapult.hinge"] {
                let frame = arm_frame(library, name, sim.catapult_angle());
                let (left, top) = (x - frame.pivot[0], y - frame.pivot[1]);
                pen.to.draw(&frame.art, left, top);
                pen.to.draw(&frame.art, left, top + CLEARANCE);
                let (w, h) = (frame.art.w as i32, frame.art.h as i32);
                self.body_areas.push([left, top, w, h + CLEARANCE]);
            }
        }
    }
}

trait DivCeil {
    fn div_ceil_to(self, by: i32) -> i32;
}

impl DivCeil for i32 {
    fn div_ceil_to(self, by: i32) -> i32 {
        (self + by - 1) / by
    }
}

/// The place of a cell in rows that start at the top.
fn flipped(i: usize, w: i32, h: i32) -> usize {
    let (w, h) = (w as usize, h as usize);
    (h - 1 - i / w) * w + i % w
}

fn number(cell: Material) -> u8 {
    match cell {
        Material::Empty => AIR,
        Material::Earth => DIGGABLE,
        Material::Rock => SOLID,
        Material::Bridge => BRIDGE,
    }
}

/// Puts sprites at places of the level.
pub struct Pen<'a> {
    pub to: &'a mut Image,
    pub camera: [i32; 2],
    /// Height of the level in cells.
    pub height: i32,
}

impl Pen<'_> {
    /// The art pixel of a position in the level.
    pub fn place(&self, at: Vector) -> [i32; 2] {
        let x = (at.x * SCALE as f32).round() as i32;
        let y = ((self.height as f32 - at.y) * SCALE as f32).round() as i32;
        [x - self.camera[0], y - self.camera[1]]
    }

    pub fn sprite(&mut self, sprite: &Sprite, at: Vector, mirror: bool) {
        let [x, y] = self.place(at);
        let pivot = sprite.pivot;
        if mirror {
            self.faded(sprite, at, true, 0.0);
        } else {
            self.to.draw(&sprite.art, x - pivot[0], y - pivot[1]);
        }
    }

    /// Leaves out a share of the pixels, in an even pattern.
    fn faded(&mut self, sprite: &Sprite, at: Vector, mirror: bool, share: f32) {
        let [x, y] = self.place(at);
        let (art, pivot) = (&sprite.art, sprite.pivot);
        for (i, n) in art.px.iter().enumerate().filter(|(_, n)| **n != 0) {
            let (column, row) = ((i % art.w) as i32, (i / art.w) as i32);
            // The pivot lies between two pixels, so a mirrored sprite turns about it.
            let across = if mirror {
                pivot[0] - 1 - column
            } else {
                column - pivot[0]
            };
            let (x, y) = (x + across, y + row - pivot[1]);
            if dither(x, y) > share {
                self.to.set(x, y, *n);
            }
        }
    }

    /// Turns the sprite about its pivot, anticlockwise, and leaves out a share of the pixels.
    /// Returns the area that it can cover.
    fn turned(
        &mut self,
        sprite: &Sprite,
        at: Vector,
        angle: f32,
        mirror: bool,
        share: f32,
    ) -> [i32; 4] {
        let [x, y] = self.place(at);
        let (art, pivot) = (&sprite.art, sprite.pivot);
        let angle = (angle / TAU * ANGLES).round() / ANGLES * TAU;
        let (sin, cos) = angle.sin_cos();
        let far = |pivot: i32, len: usize| pivot.abs().max(len as i32 - pivot) as f32;
        let reach = far(pivot[0], art.w).hypot(far(pivot[1], art.h)).ceil() as i32;
        for j in -reach..reach {
            for i in -reach..reach {
                let (dx, dy) = (i as f32 + 0.5, j as f32 + 0.5);
                let across = cos * dx - sin * dy;
                let across = if mirror { -across } else { across };
                let down = sin * dx + cos * dy;
                let column = across.floor() as i32 + pivot[0];
                let n = art.get(column, down.floor() as i32 + pivot[1]);
                if n != 0 && (share == 0.0 || dither(x + i, y + j) > share) {
                    self.to.set(x + i, y + j, n);
                }
            }
        }
        [x - reach, y - reach, 2 * reach, 2 * reach]
    }
}

fn draw_layers(to: &mut Image, library: &Library, camera: [i32; 2]) {
    to.px.fill(0);
    for (i, layer) in library.layers.iter().enumerate() {
        let shift = [0, 1].map(|i| (camera[i] as f32 * layer.parallax[i]).round() as i32);
        to.draw(&layer.art, -shift[0], -shift[1]);
        if i == 0 {
            // A view that is wider or higher than the farthest layer shows more of its border.
            let end = |v: usize, shift: i32| (v as i32 - shift).max(1) as usize;
            let (w, h) = (end(layer.art.w, shift[0]), end(layer.art.h, shift[1]));
            for row in to.px.chunks_mut(to.w).filter(|_| w < to.w) {
                let last = row[w - 1];
                row[w..].fill(last);
            }
            for y in h..to.h {
                to.px.copy_within((h - 1) * to.w..h * to.w, y * to.w);
            }
        }
    }
}

fn draw_scenery(pen: &mut Pen, library: &Library, view: &View, wanted: fn(&Place) -> bool) {
    let height = pen.height as f32;
    for (place, fallen) in view.scenery.iter().zip(view.fallen) {
        if wanted(place) && !fallen {
            let at = Vector::new(place.at[0], height - place.at[1]);
            let art = &library.sprite(&place.asset).frames;
            pen.sprite(&art[place.frame.min(art.len() - 1)], at, place.mirror);
        }
    }
}

fn crate_art(library: &Library, density: f32) -> &Asset {
    library.sprite(if density < 1.0 {
        "body.crate-light"
    } else {
        "body.crate-heavy"
    })
}

/// The four quarters of a crate's own picture, which fly apart, turn and fade.
fn draw_pieces(pen: &mut Pen, library: &Library, pieces: &Pieces, tick: u32) {
    let whole = &crate_art(library, pieces.of.density).frames[0];
    let age = tick.saturating_sub(pieces.since);
    let faded = age.saturating_sub(PIECES_WHOLE) as f32 / (PIECES - PIECES_WHOLE) as f32;
    let (w, h) = (whole.art.w / 2, whole.art.h / 2);
    let t = age as f32;
    for (column, row) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
        let corner = [(column * w) as i32, (row * h) as i32];
        let piece = Sprite {
            art: whole.art.crop(corner[0], corner[1], w, h),
            pivot: [w as i32 / 2, h as i32 / 2],
        };
        let side = if column == 0 { -1.0 } else { 1.0 };
        let up = if row == 0 { 1.0 } else { -1.0 };
        let half = SCALE as f32 * 2.0;
        let start = Vector::new(side * w as f32, up * h as f32) / half;
        // Cells for each tick, and the simulation's gravity.
        let flight = Vector::new(
            side * (0.45 + 0.1 * row as f32) * t,
            (0.95 - 0.25 * row as f32) * t - 0.0218 * t * t,
        );
        let at = pieces.of.pose.transform_point(start) + flight;
        let angle = pieces.of.pose.rotation.angle() - side * 0.12 * t;
        pen.turned(&piece, at, angle, false, faded);
    }
}

/// A part of the arm. The open arm has only the first frames of the closed one, because it opens
/// while it is level and only water lifts it a little.
fn arm_frame<'a>(library: &'a Library, name: &str, raised: f32) -> &'a Sprite {
    let art = library.sprite(name);
    let steps = match name {
        "catapult.arm-open" => library.sprite("catapult.arm"),
        _ => art,
    };
    &art.frames[driven(steps, raised, 0.0).min(art.frames.len() - 1)]
}

/// The frame that a value of the simulation picks.
fn driven(art: &Asset, angle: f32, tension: f32) -> usize {
    match art.value.as_deref() {
        Some("catapult-angle") => art.at_value(angle),
        Some("catapult-tension") => art.at_value(tension),
        _ => 0,
    }
}

/// Ticks that all frames last together.
pub fn length(art: &Asset) -> u32 {
    art.ticks * art.frames.len() as u32
}

fn looped(art: &Asset, age: u32) -> usize {
    (age / art.ticks) as usize % art.frames.len()
}

fn once(art: &Asset, age: u32) -> usize {
    ((age / art.ticks) as usize).min(art.frames.len() - 1)
}

/// The rows of the crowd, in the order in which they are drawn. The simulation does not know them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    /// Every second walker, for as long as it is in the level: darker, and behind the others.
    Back,
    Front,
    /// Walkers at work, so that the player sees who has an order.
    Work,
    /// The walker under the pointer or chosen, which nobody covers.
    Lit,
}

impl Row {
    pub fn of(walker: &Walker, lit: Option<u32>) -> Self {
        let works = matches!(
            walker.state,
            State::Dig { .. } | State::Bridge { .. } | State::Block | State::Tunnel { .. }
        );
        if lit == Some(walker.id) {
            Self::Lit
        } else if works {
            Self::Work
        } else if walker.id % 2 == 1 {
            Self::Back
        } else {
            Self::Front
        }
    }
}

/// The same picture in the darker numbers of the back row.
fn darker(sprite: &Sprite) -> Sprite {
    let mut art = sprite.art.clone();
    for n in &mut art.px {
        if let Some((_, dark)) = BACK_ROW.iter().find(|(light, _)| light == n) {
            *n = *dark;
        }
    }
    Sprite {
        art,
        pivot: sprite.pivot,
    }
}

/// So many ticks under liquid without a break show nothing yet: a walker that bobs goes under for
/// up to 36 ticks at a time and is in no danger. The boss chose 0.7 seconds (decision 142). Only
/// the picture waits: the simulation counts from the first tick.
const DROWN_SHOWS: u32 = 40;

const SOFT_LANDING: &str = "walker.soft-landing";
const TUNNEL: &str = "walker.tunnel";

/// The walker as the picture shows it: a body that water reaches is afloat. In the simulation
/// `afloat` asks whether enough water carries it in this tick, which comes and goes while it bobs.
// Measured: as a part of `draw_walker` it made every picture up to 0.2 ms slower.
#[inline(never)]
fn as_shown(sim: &Simulation, walker: &Walker) -> Walker {
    let mut walker = walker.clone();
    if let State::Body { afloat, .. } = &mut walker.state {
        *afloat = *afloat || walker.under > 0 || sim.liquid_reaches(walker.feet);
    }
    walker
}

fn draw_walker(pen: &mut Pen, library: &Library, sim: &Simulation, walker: &Walker, row: Row) {
    let walker = &as_shown(sim, walker);
    let age = sim.tick().saturating_sub(walker.since);
    let mirror = walker.facing == Facing::Left;
    let pose = sim.walker_pose(walker);
    let (name, age) = match walker.state {
        _ if walker.aid_is_open() => (SOFT_LANDING, age),
        State::Walk => ("walker.walk", age),
        State::Stand => ("walker.stand", age),
        State::Fall { .. } => ("walker.fall", age),
        State::Recover { .. } => ("walker.recover", age),
        State::Dig { .. } => ("walker.dig", age),
        // Until it reaches the ground, it walks.
        State::Tunnel { floor: None, .. } => ("walker.walk", age),
        // Not every set of walkers has this picture yet.
        State::Tunnel { .. } if library.optional(TUNNEL).is_none() => ("walker.dig", age),
        State::Tunnel { .. } => (TUNNEL, age),
        State::Bridge { worked, .. } => ("walker.bridge", worked),
        State::Block => ("walker.block", age),
        State::Body { .. } if walker.is_tired() => ("walker.tired", walker.tired),
        State::Body { .. } if walker.under >= DROWN_SHOWS => ("walker.drown", walker.under),
        State::Body { .. } if walker.climbs() => ("walker.climb", age),
        State::Body { .. } if walker.swims() => ("walker.swim", age),
        State::Body { afloat: true, .. } => ("walker.float", age),
        State::Body { .. } => ("walker.thrown", age),
    };
    let art = library.sprite(name);
    let frame = match walker.state {
        State::Recover { .. } => once(art, age),
        _ => looped(art, age),
    };
    let dark;
    let frame = if row == Row::Back {
        dark = darker(&art.frames[frame]);
        &dark
    } else {
        &art.frames[frame]
    };
    match walker.state {
        State::Body { .. } if name == "walker.thrown" => {
            pen.turned(frame, pose.translation, pose.rotation.angle(), mirror, 0.0);
        }
        State::Body { .. } if name == "walker.climb" || walker.aid_is_open() => {
            pen.sprite(frame, walker.feet, mirror);
        }
        // In water a walker stays upright, whatever its body does.
        State::Body { .. } => pen.sprite(frame, pose.translation, mirror),
        _ => pen.sprite(frame, walker.feet, mirror),
    }
}
