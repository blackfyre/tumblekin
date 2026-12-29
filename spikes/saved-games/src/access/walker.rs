use super::*;
use crate::save::{Bits, Motion, SavedState, SavedSwim, SavedWalker, pair, vector};

impl Walker {
    pub fn saved(&self, bodies: &RigidBodySet) -> SavedWalker {
        SavedWalker {
            id: self.id,
            feet: pair(self.feet),
            looks_right: self.facing == Facing::Right,
            state: match self.state {
                State::Walk => SavedState::Walk,
                State::Stand => SavedState::Stand,
                State::Fall { speed } => SavedState::Fall { speed: Bits(speed) },
                State::Recover { left } => SavedState::Recover { left },
                State::Dig { worked } => SavedState::Dig { worked },
                State::Bridge {
                    steps,
                    worked,
                    waited,
                } => SavedState::Bridge {
                    steps,
                    worked,
                    waited,
                },
                State::Block => SavedState::Block,
                State::Body {
                    body,
                    calm,
                    afloat,
                    pushed,
                    passes,
                } => SavedState::Body {
                    motion: Motion::of(&bodies[body]),
                    calm,
                    afloat,
                    pushed: pushed.map(Bits),
                    passes,
                },
            },
            since: self.since,
            under: self.under,
            covered: self.covered,
            tired: self.tired,
            swim: self.swim.map(|swim| SavedSwim {
                active: swim.active,
                clear: swim.clear,
                surface: Bits(swim.surface),
                from: Bits(swim.from),
                ticks: swim.ticks,
                climb: swim.climb.map(|(place, left)| (pair(place), left)),
            }),
        }
    }
}

impl Simulation {
    pub fn restore_walker(&mut self, saved: &SavedWalker) {
        let i = self.walkers.len();
        let mut walker = Walker::new(saved.id, vector(saved.feet), saved.since);
        walker.facing = if saved.looks_right {
            Facing::Right
        } else {
            Facing::Left
        };
        walker.under = saved.under;
        walker.covered = saved.covered;
        walker.tired = saved.tired;
        self.walkers.push(walker);
        let state = match saved.state {
            SavedState::Walk => State::Walk,
            SavedState::Stand => State::Stand,
            SavedState::Fall { speed } => State::Fall { speed: speed.0 },
            SavedState::Recover { left } => State::Recover { left },
            SavedState::Dig { worked } => State::Dig { worked },
            SavedState::Bridge {
                steps,
                worked,
                waited,
            } => State::Bridge {
                steps,
                worked,
                waited,
            },
            SavedState::Block => State::Block,
            SavedState::Body {
                motion,
                calm,
                afloat,
                pushed,
                passes,
            } => {
                self.throw(i, Vector::ZERO);
                let State::Body { body, .. } = self.walkers[i].state else {
                    unreachable!("it was just made a body");
                };
                motion.give_to(&mut self.world.bodies[body]);
                let own = self.world.bodies[body].colliders()[0];
                self.world.colliders[own].set_collision_groups(body_groups(passes));
                State::Body {
                    body,
                    calm,
                    afloat,
                    pushed: pushed.map(|bits| bits.0),
                    passes,
                }
            }
        };
        let walker = &mut self.walkers[i];
        walker.state = state;
        walker.since = saved.since;
        walker.swim = saved.swim.as_ref().map(|swim| Swim {
            active: swim.active,
            clear: swim.clear,
            surface: swim.surface.0,
            from: swim.from.0,
            ticks: swim.ticks,
            climb: swim.climb.map(|(place, left)| (vector(place), left)),
        });
    }
}
