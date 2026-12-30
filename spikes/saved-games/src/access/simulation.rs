//! The whole state, out of the simulation and back into it.

use super::*;
use crate::replay::Recording;
use crate::save::{Bits, Exact, FORMAT, Lasting, Motion, SavedCrate, pair, vector};

impl Simulation {
    pub fn lasting(&self, level: &str, waiting: &[Action]) -> Lasting {
        let mut ground: Vec<(u8, u32)> = vec![];
        for cell in self.terrain.cells() {
            match ground.last_mut() {
                Some((kind, count)) if *kind == *cell as u8 => *count += 1,
                _ => ground.push((*cell as u8, 1)),
            }
        }
        let bodies = &self.world.bodies;
        let liquid = self.liquid.positions().iter().zip(self.liquid.velocities());
        Lasting {
            format: FORMAT,
            level: level.into(),
            seed: self.seed,
            width: self.terrain.width() as usize,
            height: self.terrain.height() as usize,
            ground,
            hatch: self.hatch.map(pair),
            exit: self.exit.map(pair),
            tick: self.tick,
            spawned: self.spawned,
            rescued: self.rescued,
            lost: self.lost,
            drained: self.liquid.drained(),
            liquid: liquid.map(|(p, v)| (pair(*p), pair(*v))).collect(),
            crates: self
                .crates
                .iter()
                .map(|item| SavedCrate {
                    size: Bits(item.half * 2.0),
                    density: Bits(item.density),
                    motion: Motion::of(&bodies[item.body]),
                })
                .collect(),
            walkers: self.walkers.iter().map(|w| w.saved(bodies)).collect(),
            catapult: self.catapult.as_ref().map(|c| c.saved(&self.world)),
            waiting: Recording::write_waiting(waiting),
        }
    }

    /// Builds a level with the ground and the liquid of the file, and puts everything else in.
    pub fn from_lasting(saved: &Lasting, threads: usize) -> Result<(Self, Vec<Action>), String> {
        if saved.width * saved.height > 1024 * 512
            || saved.liquid.len() > MAX_PARTICLES
            || saved.crates.len() > MAX_CRATES
            || saved.walkers.len() > MAX_WALKERS
        {
            return Err("more than a level can hold".into());
        }
        let mut level = Level::empty("saved", saved.width, saved.height);
        let mut at = 0;
        for &(kind, count) in &saved.ground {
            let material = match kind {
                0 => Material::Empty,
                1 => Material::Earth,
                2 => Material::Rock,
                3 => Material::Bridge,
                _ => return Err(format!("unknown ground {kind}")),
            };
            let end = at + count as usize;
            if end > saved.width * saved.height {
                return Err("too much ground".into());
            }
            while at < end {
                let (x, y) = (at % saved.width, at / saved.width);
                let columns = x..(x + end - at).min(saved.width);
                at += columns.len();
                level.ground.push((columns, y..y + 1, material));
            }
        }
        if at != saved.width * saved.height {
            return Err("too little ground".into());
        }
        level.hatch = saved.hatch.map(vector);
        level.exit = saved.exit.map(vector);
        level.liquid = saved.liquid.iter().map(|(p, _)| vector(*p)).collect();
        level.catapult = saved.catapult.as_ref().map(|c| c.pivot);

        let mut sim = Self::new(&level, saved.seed, threads);
        sim.tick = saved.tick;
        sim.spawned = saved.spawned;
        sim.rescued = saved.rescued;
        sim.lost = saved.lost;
        let velocities = saved.liquid.iter().map(|(_, v)| vector(*v)).collect();
        sim.liquid.set_state(velocities, saved.drained);
        for item in &saved.crates {
            sim.add_crate(vector(item.motion.middle), item.size.0, item.density.0);
            let body = sim.crates[sim.crates.len() - 1].body;
            item.motion.give_to(&mut sim.world.bodies[body]);
        }
        if let (Some(catapult), Some(saved)) = (&mut sim.catapult, &saved.catapult) {
            catapult.restore(saved, &mut sim.world);
        }
        for walker in &saved.walkers {
            sim.restore_walker(walker);
        }
        sim.cover();
        Ok((sim, Recording::read_waiting(&saved.waiting)?))
    }

    /// The covered cells follow from the bodies. `update_occupancy` would also advance the catapult.
    fn cover(&mut self) {
        self.occupancy.clear();
        for item in &self.crates {
            let pose = self.world.bodies[item.body].position();
            let half = Vector::splat(item.half);
            self.occupancy.add_box(pose, half, Cover::Crate);
        }
        if let Some(catapult) = &self.catapult {
            catapult.cover(&self.world, &mut self.occupancy);
        }
    }

    pub fn exact(&self) -> Exact<&PhysicsWorld> {
        let body = |walker: &Walker| match walker.state {
            State::Body { body, .. } => Some(body),
            _ => None,
        };
        Exact {
            hash: self.hash(),
            world: &self.world,
            ground: self.terrain.handles().clone(),
            crates: self.crates.iter().map(|item| item.body).collect(),
            walkers: self.walkers.iter().map(body).collect(),
            catapult: self.catapult.as_ref().map(Catapult::handles),
            pressures: self.liquid.pressures().to_vec(),
            searched_at: self
                .liquid
                .searched_at()
                .iter()
                .copied()
                .map(pair)
                .collect(),
        }
    }

    /// Replaces the physics that `from_lasting` has built anew by the physics of the file.
    pub fn make_exact(&mut self, exact: Exact<PhysicsWorld>) -> Result<(), String> {
        let fits = exact.crates.len() == self.crates.len()
            && exact.walkers.len() == self.walkers.len()
            && exact.catapult.is_some() == self.catapult.is_some();
        if !fits {
            return Err("the two parts do not belong together".into());
        }
        self.world = exact.world;
        self.terrain.set_handles(exact.ground);
        for (item, body) in self.crates.iter_mut().zip(exact.crates) {
            item.body = body;
        }
        for (walker, handle) in self.walkers.iter_mut().zip(exact.walkers) {
            if let (State::Body { body, .. }, Some(handle)) = (&mut walker.state, handle) {
                *body = handle;
            }
        }
        if let (Some(catapult), Some(handles)) = (&mut self.catapult, exact.catapult) {
            catapult.set_handles(handles);
        }
        let searched_at = exact.searched_at.into_iter().map(vector).collect();
        self.liquid
            .make_exact(exact.pressures, searched_at, &self.terrain);
        self.cover();
        Ok(())
    }
}

impl Simulation {
    pub fn crate_sleeps(&self, item: &Crate) -> bool {
        self.world.bodies[item.body].is_sleeping()
    }
}
