//! Local collectibles. Chest rewards are chosen from items not yet owned.
#[derive(Clone, Debug, Default)]
pub struct Collection {
    pub skins: u32,
    pub decor: u32,
    pub themes: u16,
    pub equipped_decor: u8,
    pub theme: u8,
    pub spent: u64,
    pub next_chest: u64,
    pub rare_next: u64,
    pub sequence: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Skin,
    Decor,
    Theme,
}
pub const SHOP_SKINS: usize = 8;
pub const SKINS: usize = 32;
pub const DECOR: usize = 24;
pub const THEMES: usize = 12;
impl Collection {
    pub fn buy_skin(&mut self, game: &mut crate::game::Game, id: usize) -> bool {
        if id >= SKINS {
            return false;
        }
        if !self.owns(Kind::Skin, id) {
            if id >= SHOP_SKINS {
                return false;
            }
            let cost = id as u64 * 100;
            if self.available(game.clicks) < cost {
                return false;
            }
            self.spent = self.spent.saturating_add(cost);
            self.grant(Kind::Skin, id);
        }
        game.skin = id as u32;
        game.unlocked |= 1u32 << id;
        true
    }
    pub fn equip(&mut self, kind: Kind, id: usize) -> bool {
        if !self.owns(kind, id) {
            return false;
        }
        match kind {
            Kind::Decor => {
                self.equipped_decor = if self.equipped_decor as usize == id + 1 {
                    0
                } else {
                    (id + 1) as u8
                }
            }
            Kind::Theme => self.theme = id as u8,
            Kind::Skin => return false,
        }
        true
    }
    pub fn available(&self, clicks: u64) -> u64 {
        clicks.saturating_sub(self.spent)
    }
    pub fn next(&self, rare: bool) -> u64 {
        if rare {
            self.rare_next
        } else {
            self.next_chest
        }
    }
    pub fn owns(&self, kind: Kind, id: usize) -> bool {
        match kind {
            Kind::Skin => id < SKINS && (id == 0 || self.skins & (1u32 << id) != 0),
            Kind::Decor => id < DECOR && self.decor & (1u32 << id) != 0,
            Kind::Theme => id < THEMES && (id == 0 || self.themes & (1u16 << id) != 0),
        }
    }
    fn grant(&mut self, kind: Kind, id: usize) {
        match kind {
            Kind::Skin => self.skins |= 1u32 << id,
            Kind::Decor => self.decor |= 1u32 << id,
            Kind::Theme => self.themes |= 1u16 << id,
        }
    }
    pub fn open(&mut self, clicks: u64, now: u64, rare: bool) -> Option<(Kind, usize)> {
        let cost = if rare { 5000 } else { 2000 };
        if self.available(clicks) < cost || now < self.next(rare) {
            return None;
        }
        let mut pool = Vec::new();
        // Rare chests favor interface themes and high-numbered skins.
        for id in SHOP_SKINS..SKINS {
            if !self.owns(Kind::Skin, id) {
                pool.push((Kind::Skin, id));
            }
        }
        for id in 0..DECOR {
            if !self.owns(Kind::Decor, id) {
                pool.push((Kind::Decor, id));
            }
        }
        for id in 1..THEMES {
            if !self.owns(Kind::Theme, id) {
                for _ in 0..if rare { 5 } else { 1 } {
                    pool.push((Kind::Theme, id));
                }
            }
        }
        if pool.is_empty() {
            return None;
        }
        let mut seed =
            now ^ self.sequence.wrapping_mul(0x9e3779b97f4a7c15) ^ clicks.rotate_left(17);
        seed ^= seed >> 30;
        seed = seed.wrapping_mul(0xbf58476d1ce4e5b9);
        seed ^= seed >> 27;
        seed = seed.wrapping_mul(0x94d049bb133111eb);
        seed ^= seed >> 31;
        let reward = pool[(seed % pool.len() as u64) as usize];
        self.grant(reward.0, reward.1);
        self.spent = self.spent.saturating_add(cost);
        if rare {
            self.rare_next = now.saturating_add(1800);
        } else {
            self.next_chest = now.saturating_add(1800);
        }
        self.sequence = self.sequence.saturating_add(1);
        Some(reward)
    }
    pub fn encode(&self) -> String {
        format!(
            "C2,{},{},{},{},{},{},{},{},{}",
            self.skins,
            self.decor,
            self.themes,
            self.equipped_decor,
            self.theme,
            self.spent,
            self.next_chest,
            self.sequence,
            self.rare_next
        )
    }
    pub fn decode(s: &str) -> Option<Self> {
        let p: Vec<_> = s.split(',').collect();
        if !((p.len() == 9 && p[0] == "C1") || (p.len() == 10 && p[0] == "C2")) {
            return None;
        }
        let c = Self {
            skins: p[1].parse().ok()?,
            decor: p[2].parse().ok()?,
            themes: p[3].parse().ok()?,
            equipped_decor: p[4].parse().ok()?,
            theme: p[5].parse().ok()?,
            spent: p[6].parse().ok()?,
            next_chest: p[7].parse().ok()?,
            sequence: p[8].parse().ok()?,
            rare_next: if p[0] == "C2" {
                p[9].parse().ok()?
            } else {
                p[7].parse().ok()?
            },
        };
        if c.decor >> DECOR != 0
            || c.themes >> THEMES != 0
            || c.equipped_decor as usize > DECOR
            || c.theme as usize >= THEMES
            || !c.owns(Kind::Theme, c.theme as usize)
            || (c.equipped_decor > 0 && !c.owns(Kind::Decor, c.equipped_decor as usize - 1))
        {
            return None;
        }
        Some(c)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chest_cost_cooldown_and_collection() {
        let mut c = Collection::default();
        assert!(c.open(1999, 100, false).is_none());
        let (k, id) = c.open(2000, 100, false).unwrap();
        assert!(c.owns(k, id));
        assert_eq!(c.available(7000), 5000);
        assert!(c.open(7000, 1899, false).is_none());
        assert!(c.open(7000, 100, true).is_some());
        assert_eq!(Collection::decode(&c.encode()).unwrap().spent, 7000);
    }
    #[test]
    fn clicks_buy_shop_skins() {
        let mut c = Collection::default();
        let mut g = crate::game::Game::default();
        g.clicks = 1000;
        assert!(c.buy_skin(&mut g, 1));
        assert_eq!(c.available(g.clicks), 900);
        assert!(!c.buy_skin(&mut g, 8));
        assert!(c.buy_skin(&mut g, 1));
        assert_eq!(c.available(g.clicks), 900);
        assert!(!c.equip(Kind::Decor, 0));
    }
    #[test]
    fn full_collection_does_not_spend_clicks() {
        let mut c = Collection {
            skins: u32::MAX,
            decor: (1 << DECOR) - 1,
            themes: (1 << THEMES) - 1,
            ..Collection::default()
        };
        assert!(c.open(10000, 100, true).is_none());
        assert_eq!(c.spent, 0);
    }
}
