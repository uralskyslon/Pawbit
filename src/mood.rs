use std::time::Duration;

/// Rolling window used to recognize a burst of interaction.
pub const ACTIVITY_WINDOW: Duration = Duration::from_secs(8);
/// After this much inactivity, Puff is considered sleepy.
pub const SLEEP_AFTER: Duration = Duration::from_secs(30);
const PLAYFUL_TAPS: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    Playful,
    Content,
    Sleepy,
}

impl Mood {
    /// Derive Puff's mood from recent interaction without storing extra state.
    pub fn from_activity(idle_for: Duration, recent_taps: usize) -> Self {
        if recent_taps >= PLAYFUL_TAPS {
            Self::Playful
        } else if idle_for < SLEEP_AFTER {
            Self::Content
        } else {
            Self::Sleepy
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Playful => "Весёлый",
            Self::Content => "Довольный",
            Self::Sleepy => "Дремлет",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn burst_of_taps_makes_puff_playful() {
        assert_eq!(
            Mood::from_activity(Duration::from_secs(1), 4),
            Mood::Playful
        );
    }

    #[test]
    fn recent_single_interaction_keeps_puff_content() {
        assert_eq!(
            Mood::from_activity(Duration::from_secs(29), 1),
            Mood::Content
        );
    }

    #[test]
    fn inactivity_makes_puff_sleepy() {
        assert_eq!(
            Mood::from_activity(Duration::from_secs(30), 0),
            Mood::Sleepy
        );
    }

    #[test]
    fn playful_mood_requires_a_full_burst() {
        assert_eq!(
            Mood::from_activity(Duration::from_secs(2), 3),
            Mood::Content
        );
    }
}
