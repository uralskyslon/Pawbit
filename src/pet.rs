//! Gentle, offline-first companion state shared by Windows and Android.
//!
//! The model deliberately has no death state, critical needs, or punitive decay.
const OFFLINE_STEP: u64 = 10 * 60;
const HUNGER_STEP_COUNT: u64 = 24;
const MAX_CATCH_UP: u64 = 7 * 24 * 60 * 60;
const MIN_FULLNESS: u8 = 35;
const MIN_PLAY_ENERGY: u8 = 20;
const MAX_BOND: u16 = 1_000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PetKind {
    #[default]
    Puff,
    Tappy,
}
impl PetKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::Puff => "puff",
            Self::Tappy => "tappy",
        }
    }
    fn parse(value: &str) -> Option<Self> {
        match value {
            "puff" => Some(Self::Puff),
            "tappy" => Some(Self::Tappy),
            _ => None,
        }
    }
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Puff => "Пуф",
            Self::Tappy => "Таппи",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PetMood {
    Happy,
    Content,
    Sleepy,
    Hungry,
}
impl PetMood {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Happy => "Радуется",
            Self::Content => "Доволен",
            Self::Sleepy => "Хочет отдохнуть",
            Self::Hungry => "Не отказался бы от угощения",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interaction {
    Pet,
    Feed,
    Play,
    Rest,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PetState {
    pub kind: PetKind,
    /// Fullness never falls below a safe floor.
    pub fullness: u8,
    pub energy: u8,
    /// Long-term affection, from 0 to 1000.
    pub bond: u16,
    pub experience: u64,
    /// Unix timestamp of the last fully processed offline interval.
    pub last_updated: u64,
}
impl Default for PetState {
    fn default() -> Self {
        Self {
            kind: PetKind::Puff,
            fullness: 100,
            energy: 100,
            bond: 0,
            experience: 0,
            last_updated: 0,
        }
    }
}
impl PetState {
    pub fn mood(&self) -> PetMood {
        if self.energy <= 25 {
            PetMood::Sleepy
        } else if self.fullness <= 45 {
            PetMood::Hungry
        } else if self.bond >= 100 {
            PetMood::Content
        } else {
            PetMood::Happy
        }
    }

    /// Apply bounded offline time: fullness drops one point per four hours,
    /// never below 35; energy recovers while the app is closed.
    pub fn advance(&mut self, now_unix: u64) -> bool {
        if self.last_updated == 0 {
            self.last_updated = now_unix;
            return true;
        }
        let elapsed = now_unix.saturating_sub(self.last_updated);
        if elapsed < OFFLINE_STEP {
            return false;
        }
        let bounded = elapsed.min(MAX_CATCH_UP);
        let steps = bounded / OFFLINE_STEP;
        let hunger_steps = steps / HUNGER_STEP_COUNT;
        self.fullness = self
            .fullness
            .saturating_sub(hunger_steps.min(u8::MAX as u64) as u8)
            .max(MIN_FULLNESS);
        self.energy = self
            .energy
            .saturating_add(steps.min(u8::MAX as u64) as u8)
            .min(100);
        if elapsed > MAX_CATCH_UP {
            self.last_updated = now_unix;
        } else {
            self.last_updated = self
                .last_updated
                .saturating_add(steps.saturating_mul(OFFLINE_STEP));
        }
        true
    }

    pub fn interact(&mut self, action: Interaction) {
        match action {
            Interaction::Pet => {
                self.bond = self.bond.saturating_add(2).min(MAX_BOND);
                self.experience = self.experience.saturating_add(1);
            }
            Interaction::Feed => {
                self.fullness = self.fullness.saturating_add(25).min(100);
                self.bond = self.bond.saturating_add(1).min(MAX_BOND);
                self.experience = self.experience.saturating_add(2);
            }
            Interaction::Play => {
                self.energy = self.energy.saturating_sub(12).max(MIN_PLAY_ENERGY);
                self.fullness = self.fullness.saturating_sub(2).max(MIN_FULLNESS);
                self.bond = self.bond.saturating_add(3).min(MAX_BOND);
                self.experience = self.experience.saturating_add(4);
            }
            Interaction::Rest => {
                self.energy = self.energy.saturating_add(25).min(100);
                self.bond = self.bond.saturating_add(1).min(MAX_BOND);
                self.experience = self.experience.saturating_add(1);
            }
        }
    }

    pub fn set_kind(&mut self, kind: PetKind) {
        self.kind = kind;
    }

    /// Versioned line format that can be appended to existing save files.
    pub fn encode(&self) -> String {
        format!(
            "P1|{}|{}|{}|{}|{}|{}",
            self.kind.as_str(),
            self.fullness,
            self.energy,
            self.bond,
            self.experience,
            self.last_updated
        )
    }

    pub fn decode(value: &str) -> Option<Self> {
        let fields: Vec<_> = value.trim().split('|').collect();
        if fields.len() != 7 || fields[0] != "P1" {
            return None;
        }
        let state = Self {
            kind: PetKind::parse(fields[1])?,
            fullness: fields[2].parse().ok()?,
            energy: fields[3].parse().ok()?,
            bond: fields[4].parse().ok()?,
            experience: fields[5].parse().ok()?,
            last_updated: fields[6].parse().ok()?,
        };
        if state.fullness > 100 || state.energy > 100 || state.bond > MAX_BOND {
            return None;
        }
        Some(state)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn default_state_roundtrips_for_both_species() {
        let mut pet = PetState::default();
        assert_eq!(PetState::decode(&pet.encode()), Some(pet.clone()));
        pet.set_kind(PetKind::Tappy);
        assert_eq!(PetState::decode(&pet.encode()), Some(pet));
    }
    #[test]
    fn offline_progress_is_gentle_and_bounded() {
        let mut pet = PetState {
            fullness: 100,
            energy: 20,
            last_updated: 1_000,
            ..PetState::default()
        };
        assert!(pet.advance(1_000 + 24 * 60 * 60));
        assert_eq!(pet.fullness, 94);
        assert_eq!(pet.energy, 100);
        pet.fullness = 40;
        pet.energy = 0;
        pet.last_updated = 1_000;
        pet.advance(1_000 + MAX_CATCH_UP + 10_000);
        assert_eq!(pet.fullness, MIN_FULLNESS);
        assert_eq!(pet.energy, 100);
        assert_eq!(pet.last_updated, 1_000 + MAX_CATCH_UP + 10_000);
    }
    #[test]
    fn clock_rollback_does_not_make_needs_worse() {
        let mut pet = PetState {
            fullness: 80,
            energy: 60,
            last_updated: 10_000,
            ..PetState::default()
        };
        assert!(!pet.advance(5_000));
        assert_eq!(pet.fullness, 80);
        assert_eq!(pet.energy, 60);
        assert_eq!(pet.last_updated, 10_000);
    }
    #[test]
    fn care_actions_never_create_critical_needs() {
        let mut pet = PetState {
            fullness: 35,
            energy: 20,
            bond: 999,
            ..PetState::default()
        };
        pet.interact(Interaction::Play);
        assert_eq!(pet.fullness, 35);
        assert_eq!(pet.energy, 20);
        assert_eq!(pet.bond, 1_000);
        pet.interact(Interaction::Feed);
        pet.interact(Interaction::Rest);
        assert_eq!(pet.fullness, 60);
        assert_eq!(pet.energy, 45);
        assert_eq!(pet.experience, 7);
    }
    #[test]
    fn invalid_or_out_of_range_saves_are_rejected() {
        assert!(PetState::decode("P1|unknown|100|100|0|0|0").is_none());
        assert!(PetState::decode("P1|puff|101|100|0|0|0").is_none());
        assert!(PetState::decode("P1|puff|100|100|1001|0|0").is_none());
        assert!(PetState::decode("P2|puff|100|100|0|0|0").is_none());
    }
}
