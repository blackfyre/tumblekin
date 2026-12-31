//! How often a level lets the player use each skill and each tool. Rules: `skill-supply`.

use crate::hash::Hasher;
use crate::simulation::{Action, Refusal};
use crate::walker::Skill;

/// What a level can offer. Clear all and the bucket of the catapult are always there, without a
/// number, so they are not listed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    Skill(Skill),
    Spawn,
    /// Light and heavy ones together.
    Crate,
    Pour,
    Remove,
    Fire,
}

impl Item {
    pub const ALL: [Self; 11] = [
        Self::Skill(Skill::Dig),
        Self::Skill(Skill::Bridge),
        Self::Skill(Skill::Block),
        Self::Skill(Skill::Swim),
        Self::Skill(Skill::SoftLanding),
        Self::Skill(Skill::Tunnel),
        Self::Spawn,
        Self::Crate,
        Self::Pour,
        Self::Remove,
        Self::Fire,
    ];

    /// Its place in [`Self::ALL`].
    fn place(self) -> usize {
        match self {
            Self::Skill(Skill::Dig) => 0,
            Self::Skill(Skill::Bridge) => 1,
            Self::Skill(Skill::Block) => 2,
            Self::Skill(Skill::Swim) => 3,
            Self::Skill(Skill::SoftLanding) => 4,
            Self::Skill(Skill::Tunnel) => 5,
            Self::Spawn => 6,
            Self::Crate => 7,
            Self::Pour => 8,
            Self::Remove => 9,
            Self::Fire => 10,
        }
    }

    /// What an action uses up when it is accepted.
    pub(crate) fn of(action: Action) -> Option<Self> {
        match action {
            Action::Spawn => Some(Self::Spawn),
            Action::Crate { .. } => Some(Self::Crate),
            Action::Pour { .. } => Some(Self::Pour),
            Action::Carve { .. } => Some(Self::Remove),
            Action::Fire => Some(Self::Fire),
            Action::Assign { skill, .. } => Some(Self::Skill(skill)),
            Action::Bucket | Action::Release { .. } | Action::Clear => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Offer {
    /// The level does not offer it.
    Missing,
    Unlimited,
    /// So many uses are left. A level starts with 1 to [`Offer::MOST`].
    Left(u8),
}

impl Offer {
    /// Highest number that a level can give.
    pub const MOST: u8 = 99;

    /// Why it cannot be used, if so.
    fn refusal(self) -> Option<Refusal> {
        match self {
            Self::Missing => Some(Refusal::NotOffered),
            Self::Left(0) => Some(Refusal::UsedUp),
            Self::Unlimited | Self::Left(_) => None,
        }
    }
}

/// What a level offers, and later what is left of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Supply([Offer; Item::ALL.len()]);

impl Supply {
    /// Everything, without a limit.
    pub fn unlimited() -> Self {
        Self([Offer::Unlimited; Item::ALL.len()])
    }

    /// These numbers, and nothing else.
    pub fn only(numbers: &[(Item, u8)]) -> Self {
        let mut offers = [Offer::Missing; Item::ALL.len()];
        for (item, number) in numbers {
            assert!(
                (1..=Offer::MOST).contains(number),
                "a level gives 1 to {} of {item:?}, not {number}",
                Offer::MOST
            );
            offers[item.place()] = Offer::Left(*number);
        }
        Self(offers)
    }

    /// The same, and these without a limit.
    pub fn and_unlimited(mut self, items: &[Item]) -> Self {
        for item in items {
            self.0[item.place()] = Offer::Unlimited;
        }
        self
    }

    pub fn offer(&self, item: Item) -> Offer {
        self.0[item.place()]
    }

    /// Whether the player can still use it, now or later.
    pub(crate) fn has(&self, item: Item) -> bool {
        self.offer(item).refusal().is_none()
    }

    pub(crate) fn check(&self, item: Item) -> Result<(), Refusal> {
        self.offer(item).refusal().map_or(Ok(()), Err)
    }

    /// Takes one away, after [`Self::check`].
    pub(crate) fn use_up(&mut self, item: Item) {
        if let Offer::Left(left) = &mut self.0[item.place()] {
            *left = left.saturating_sub(1);
        }
    }

    /// Adds what is limited to the state hash. A level without limits has nothing that can change,
    /// so its hashes are the same as before there was a supply.
    pub(crate) fn hash(&self, h: &mut Hasher) {
        if self.0.iter().all(|offer| *offer == Offer::Unlimited) {
            return;
        }
        for offer in self.0 {
            h.word(match offer {
                Offer::Missing => 1 << 8,
                Offer::Unlimited => 2 << 8,
                Offer::Left(left) => 3 << 8 | u64::from(left),
            });
        }
    }
}
