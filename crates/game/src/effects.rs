//! Decides which effects are heard, without a sound device and without Bevy.
//!
//! [`Effects`] lists what happened in the ticks of a frame. [`Voices`] then leaves out what would
//! be too much at once. Neither changes the simulation.

use sim::{Action, Report, State, Walker};
use std::collections::BTreeSet;
use std::time::Duration;

/// Real time from one start of an effect to its next one.
const GAP: Duration = Duration::from_millis(100);
/// Most effects that sound at once.
const AT_ONCE: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    /// The player gives a skill or ends one.
    Skill,
    Refusal,
    Spawn,
    Crate,
    Pour,
    /// The player removes ground.
    Remove,
    /// A walker starts to float.
    Splash,
    /// The catapult fires.
    Throw,
    /// The catapult's arm breaks a crate.
    Break,
    Rescue,
    Loss,
}

impl Effect {
    /// In the order of the declaration.
    pub const ALL: [Self; 11] = [
        Self::Skill,
        Self::Refusal,
        Self::Spawn,
        Self::Crate,
        Self::Pour,
        Self::Remove,
        Self::Splash,
        Self::Throw,
        Self::Break,
        Self::Rescue,
        Self::Loss,
    ];

    /// Whether it is always heard first. Every other effect has a lower rank.
    fn comes_first(self) -> bool {
        matches!(self, Self::Rescue | Self::Loss | Self::Refusal)
    }

    /// Its name in the asset library.
    pub fn name(self) -> &'static str {
        match self {
            Self::Skill => "skill",
            Self::Refusal => "refusal",
            Self::Spawn => "spawn",
            Self::Crate => "crate",
            Self::Pour => "pour",
            Self::Remove => "remove",
            Self::Splash => "splash",
            Self::Throw => "throw",
            Self::Break => "break",
            Self::Rescue => "rescue",
            Self::Loss => "loss",
        }
    }
}

/// The effect of an action that was not refused.
fn done(action: Action) -> Effect {
    match action {
        Action::Spawn => Effect::Spawn,
        Action::Crate { .. } => Effect::Crate,
        Action::Pour { .. } => Effect::Pour,
        Action::Carve { .. } => Effect::Remove,
        Action::Fire => Effect::Throw,
        // The open bucket and Clear all have no sound of their own.
        Action::Assign { .. } | Action::Release { .. } | Action::Bucket | Action::Clear => {
            Effect::Skill
        }
    }
}

/// What carries a walker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Support {
    Ground,
    Liquid,
    /// It falls, flies or tumbles.
    Nothing,
}

fn support(state: State) -> Support {
    match state {
        State::Walk
        | State::Stand
        | State::Recover { .. }
        | State::Dig { .. }
        | State::Tunnel { .. }
        | State::Bridge { .. }
        | State::Block => Support::Ground,
        State::Body { afloat: true, .. } => Support::Liquid,
        State::Body { afloat: false, .. } | State::Fall { .. } => Support::Nothing,
    }
}

/// The effects that wait for the next picture.
#[derive(Debug, Default)]
pub struct Effects {
    /// Each at most once, because the same effect does not start twice in a frame.
    waiting: Vec<Effect>,
    /// Walkers that have splashed and have not stood on ground since then.
    splashed: BTreeSet<u32>,
}

impl Effects {
    pub fn add(&mut self, effect: Effect) {
        if !self.waiting.contains(&effect) {
            self.waiting.push(effect);
        }
    }

    /// Adds the effects of a tick. `walkers` are those after it.
    pub fn after_tick(&mut self, actions: &[Action], report: &Report, walkers: &[Walker]) {
        for (place, action) in actions.iter().enumerate() {
            let refused = report.refused.iter().any(|(i, _)| *i == place);
            self.add(if refused {
                Effect::Refusal
            } else {
                done(*action)
            });
        }
        for (happened, effect) in [
            (!report.broken.is_empty(), Effect::Break),
            (!report.rescued.is_empty(), Effect::Rescue),
            (!report.lost.is_empty(), Effect::Loss),
        ] {
            if happened {
                self.add(effect);
            }
        }
        for gone in report.lost.iter().map(|l| &l.walker).chain(&report.rescued) {
            self.splashed.remove(gone);
        }
        for walker in walkers {
            self.carry(walker.id, support(walker.state));
        }
    }

    fn carry(&mut self, walker: u32, by: Support) {
        match by {
            Support::Ground => {
                self.splashed.remove(&walker);
            }
            Support::Liquid => {
                if self.splashed.insert(walker) {
                    self.add(Effect::Splash);
                }
            }
            Support::Nothing => {}
        }
    }

    /// Another simulation begins, whose walkers have the same numbers.
    pub fn restart(&mut self) {
        self.splashed.clear();
    }

    /// What has happened since the last call.
    pub fn take(&mut self) -> Vec<Effect> {
        std::mem::take(&mut self.waiting)
    }
}

/// An effect that starts now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Start {
    pub effect: Effect,
    /// Never used twice.
    pub number: u64,
    /// The number of an earlier effect that has to stop for it.
    pub replaces: Option<u64>,
}

#[derive(Debug)]
struct Sounding {
    effect: Effect,
    number: u64,
    ends: Duration,
}

/// Keeps effects from flooding the player. Its clock is real time.
#[derive(Debug, Default)]
pub struct Voices {
    /// When each effect last started, in the order of [`Effect::ALL`].
    started: [Option<Duration>; Effect::ALL.len()],
    /// What still sounds, the oldest first.
    sounding: Vec<Sounding>,
    next: u64,
}

impl Voices {
    /// The effects that start now. The others are dropped for good, because each has its picture.
    /// When too many sound, a rescue, a loss or a refusal takes the place of the oldest effect of
    /// lower rank. `length` states how long an effect lasts.
    pub fn start(
        &mut self,
        now: Duration,
        wanted: Vec<Effect>,
        length: impl Fn(Effect) -> Duration,
    ) -> Vec<Start> {
        self.sounding.retain(|s| s.ends > now);
        let mut wanted = wanted;
        // So nothing that starts now is replaced at once.
        wanted.sort_by_key(|effect| !effect.comes_first());
        let mut starts = vec![];
        for effect in wanted {
            let last = self.started[effect as usize];
            if last.is_some_and(|last| now.saturating_sub(last) < GAP) {
                continue;
            }
            let mut replaces = None;
            if self.sounding.len() >= AT_ONCE {
                let lower = |s: &Sounding| !s.effect.comes_first();
                let oldest = self.sounding.iter().position(lower);
                let Some(oldest) = oldest.filter(|_| effect.comes_first()) else {
                    continue;
                };
                replaces = Some(self.sounding.remove(oldest).number);
            }
            let number = self.next;
            self.next += 1;
            self.started[effect as usize] = Some(now);
            self.sounding.push(Sounding {
                effect,
                number,
                ends: now + length(effect),
            });
            starts.push(Start {
                effect,
                number,
                replaces,
            });
        }
        starts
    }

    /// Everything was stopped, because the sound is off.
    pub fn stop(&mut self) {
        self.sounding.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::{BrokenCrate, Cause, Facing, Loss, Pose, Refusal, Skill, Vector};

    fn ms(ms: u64) -> Duration {
        Duration::from_millis(ms)
    }

    #[test]
    fn effects_are_in_the_order_of_their_numbers() {
        for (i, effect) in Effect::ALL.into_iter().enumerate() {
            assert_eq!(effect as usize, i);
        }
    }

    /// Each action has its effect, and a refused one has that of refusals only.
    #[test]
    fn actions_have_effects() {
        let skill = Skill::Dig;
        for (action, effect) in [
            (Action::Spawn, Effect::Spawn),
            (Action::Pour { x: 1, y: 1 }, Effect::Pour),
            (Action::Fire, Effect::Throw),
            (Action::Assign { walker: 0, skill }, Effect::Skill),
            (Action::Release { walker: 0 }, Effect::Skill),
            (Action::Bucket, Effect::Skill),
        ] {
            let mut effects = Effects::default();
            effects.after_tick(&[action], &Report::default(), &[]);
            assert_eq!(effects.take(), [effect]);
            assert_eq!(effects.take(), [], "it is heard once");
            let report = Report {
                refused: vec![(0, Refusal::NotReady)],
                ..Report::default()
            };
            effects.after_tick(&[action], &report, &[]);
            assert_eq!(effects.take(), [Effect::Refusal]);
            // Only the second of two is refused.
            let report = Report {
                refused: vec![(1, Refusal::NotReady)],
                ..Report::default()
            };
            effects.after_tick(&[action, action], &report, &[]);
            assert_eq!(effects.take(), [effect, Effect::Refusal]);
        }
    }

    /// "Many at once", and what the report alone tells.
    #[test]
    fn events_have_one_effect_each() {
        let loss = |walker| Loss {
            walker,
            cause: Cause::Impact,
            feet: Vector::ZERO,
            facing: Facing::Left,
        };
        let report = Report {
            refused: vec![],
            rescued: vec![20, 21],
            lost: (0..20).map(loss).collect(),
            broken: vec![BrokenCrate {
                pose: Pose::default(),
                density: 1.0,
            }],
        };
        let mut effects = Effects::default();
        effects.after_tick(&[], &report, &[]);
        let all = [Effect::Break, Effect::Rescue, Effect::Loss];
        assert_eq!(effects.take(), all);
    }

    /// "Bobbing walker".
    #[test]
    fn a_walker_splashes_again_only_after_standing_on_ground() {
        let mut effects = Effects::default();
        let mut splashes = |walker, by: &[Support]| {
            let heard = by.iter().filter(|by| {
                effects.carry(walker, **by);
                effects.take() == [Effect::Splash]
            });
            heard.count()
        };
        use Support::{Ground, Liquid, Nothing};
        assert_eq!(splashes(1, &[Nothing, Liquid, Nothing, Liquid, Nothing]), 1);
        assert_eq!(splashes(2, &[Liquid]), 1, "another walker has its own");
        assert_eq!(splashes(1, &[Liquid, Ground, Nothing, Liquid, Liquid]), 1);
        effects.restart();
        effects.carry(1, Liquid);
        assert_eq!(effects.take(), [Effect::Splash]);
    }

    #[test]
    fn the_same_effect_waits_for_a_tenth_of_a_second() {
        let mut voices = Voices::default();
        let mut start = |at, wanted: &[Effect]| {
            let starts = voices.start(ms(at), wanted.to_vec(), |_| ms(10));
            starts.iter().map(|s| s.effect).collect::<Vec<_>>()
        };
        assert_eq!(start(0, &[Effect::Loss]), [Effect::Loss]);
        assert_eq!(
            start(99, &[Effect::Loss, Effect::Pour]),
            [Effect::Pour],
            "another effect does not wait"
        );
        assert_eq!(start(100, &[]), [], "what was left out is not played later");
        assert_eq!(start(100, &[Effect::Loss]), [Effect::Loss]);
        assert_eq!(start(199, &[Effect::Loss]), []);
    }

    #[test]
    fn at_most_eight_effects_sound_at_once() {
        let mut voices = Voices::default();
        let length = |effect| ms(if effect == Effect::Skill { 200 } else { 1000 });
        let first = voices.start(ms(0), Effect::ALL.to_vec(), length);
        let heard: Vec<_> = first.iter().map(|s| s.effect).collect();
        let important = [Effect::Refusal, Effect::Rescue, Effect::Loss];
        assert_eq!(heard[..3], important, "they come first");
        use Effect::{Break, Crate, Pour, Remove, Skill, Spawn, Throw};
        assert_eq!(heard[3..], [Skill, Spawn, Crate, Pour, Remove]);
        assert!(first.iter().all(|s| s.replaces.is_none()));
        // The skill has ended, and makes room for one other.
        assert_eq!(voices.start(ms(199), vec![Throw, Break], length), []);
        let late = voices.start(ms(200), vec![Throw, Break], length);
        assert_eq!(late.len(), 1);
        assert_eq!((late[0].effect, late[0].replaces), (Throw, None));
        // After the sound was off, nothing takes a place any more.
        voices.stop();
        assert_eq!(voices.start(ms(300), vec![Break], length).len(), 1);
    }

    /// A rescue, a loss and a refusal take the place of the oldest effect of lower rank.
    #[test]
    fn important_effects_are_heard_first() {
        use Effect::{Loss, Pour, Refusal, Rescue, Skill, Spawn, Throw};
        let mut voices = Voices::default();
        let mut start = |at, wanted: &[Effect]| {
            let starts = voices.start(ms(at), wanted.to_vec(), |_| ms(60_000));
            let short = starts.iter().map(|s| (s.effect, s.number, s.replaces));
            short.collect::<Vec<_>>()
        };
        assert_eq!(start(0, &[Loss]), [(Loss, 0, None)]);
        for i in 1..8 {
            let effect = [Pour, Skill][i as usize % 2];
            assert_eq!(start(i * 100, &[effect]), [(effect, i, None)]);
        }
        // The loss is the oldest, but not of lower rank.
        assert_eq!(start(800, &[Spawn, Rescue]), [(Rescue, 8, Some(1))]);
        assert_eq!(
            start(899, &[Rescue]),
            [],
            "the time between two still counts"
        );
        assert_eq!(
            start(900, &[Rescue, Throw, Loss, Refusal]),
            [
                (Rescue, 9, Some(2)),
                (Loss, 10, Some(3)),
                (Refusal, 11, Some(4))
            ]
        );
        for (at, number) in [(1000, 12), (1100, 13), (1200, 14)] {
            assert_eq!(start(at, &[Loss]), [(Loss, number, Some(number - 7))]);
        }
        // Now all eight are of the same rank, so further ones are left out.
        assert_eq!(start(1300, &[Loss, Skill]), []);
    }
}
