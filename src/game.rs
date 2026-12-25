//! Small, deterministic game state. No input identities are stored.
#[derive(Clone, Debug)]
pub struct Game {
    pub clicks: u64,
    pub coins: u64,
    pub power: u32,
    pub skin: u32,
    pub unlocked: u32,
    pub accessory: u32,
    pub accessories: u32,
}

impl Default for Game {
    fn default() -> Self {
        Self {
            clicks: 0,
            coins: 0,
            power: 1,
            skin: 0,
            unlocked: 1,
            accessory: 0,
            accessories: 0,
        }
    }
}

impl Game {
    pub fn tap(&mut self) {
        self.clicks = self.clicks.saturating_add(1);
        self.coins = self.coins.saturating_add(self.power as u64);
    }
    pub fn upgrade_cost(&self) -> u64 {
        20u64.saturating_mul(2u64.saturating_pow(self.power.saturating_sub(1).min(30)))
    }
    pub fn upgrade(&mut self) -> bool {
        let cost = self.upgrade_cost();
        if self.power >= 20 || self.coins < cost {
            return false;
        }
        self.coins -= cost;
        self.power += 1;
        true
    }
    pub fn skin_cost(skin: u32) -> u64 {
        match skin {
            0 => 0,
            1 => 50,
            2 => 150,
            3 => 400,
            _ => u64::MAX,
        }
    }
    pub fn select_skin(&mut self, skin: u32) -> bool {
        if skin >= 4 {
            return false;
        }
        let bit = 1u32 << skin;
        if self.unlocked & bit == 0 {
            let cost = Self::skin_cost(skin);
            if self.coins < cost {
                return false;
            }
            self.coins -= cost;
            self.unlocked |= bit;
        }
        self.skin = skin;
        true
    }
    pub fn achievements(&self) -> u32 {
        [10, 100, 1000, 10000]
            .iter()
            .filter(|&&n| self.clicks >= n)
            .count() as u32
    }
    pub fn accessory_cost(id: u32) -> u64 {
        match id {
            0 => 0,
            1 => 80,
            2 => 220,
            3 => 600,
            _ => u64::MAX,
        }
    }
    pub fn select_accessory(&mut self, id: u32) -> bool {
        if id > 3 {
            return false;
        }
        if id != 0 {
            let bit = 1 << (id - 1);
            if self.accessories & bit == 0 {
                let cost = Self::accessory_cost(id);
                if self.coins < cost {
                    return false;
                }
                self.coins -= cost;
                self.accessories |= bit;
            }
        }
        self.accessory = id;
        true
    }
    pub fn encode(&self) -> String {
        format!(
            "2,{},{},{},{},{},{},{}",
            self.clicks,
            self.coins,
            self.power,
            self.skin,
            self.unlocked,
            self.accessory,
            self.accessories
        )
    }
    pub fn decode(s: &str) -> Option<Self> {
        let p: Vec<&str> = s.trim().split(',').collect();
        if !((p.len() == 6 && p[0] == "1") || (p.len() == 8 && p[0] == "2")) {
            return None;
        }
        let g = Self {
            clicks: p[1].parse().ok()?,
            coins: p[2].parse().ok()?,
            power: p[3].parse().ok()?,
            skin: p[4].parse().ok()?,
            unlocked: p[5].parse().ok()?,
            accessory: if p[0] == "2" { p[6].parse().ok()? } else { 0 },
            accessories: if p[0] == "2" { p[7].parse().ok()? } else { 0 },
        };
        if !(1..=20).contains(&g.power)
            || g.skin >= 32
            || g.unlocked & 1 == 0
            || g.unlocked & (1 << g.skin) == 0
            || g.accessory > 3
            || g.accessories & !7 != 0
            || (g.accessory > 0 && g.accessories & (1 << (g.accessory - 1)) == 0)
        {
            return None;
        }
        Some(g)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn progression_and_roundtrip() {
        let mut g = Game::default();
        for _ in 0..50 {
            g.tap();
        }
        assert!(g.upgrade());
        assert!(g.select_skin(1) == false);
        for _ in 0..10 {
            g.tap();
        }
        assert!(g.select_skin(1));
        assert_eq!(g.achievements(), 1);
        assert_eq!(Game::decode(&g.encode()).unwrap().encode(), g.encode());
    }
    #[test]
    fn rejects_invalid_saves() {
        assert!(Game::decode("1,0,0,0,0,1").is_none());
        assert!(Game::decode("1,0,0,1,3,1").is_none());
        assert!(Game::decode("bad").is_none());
        assert!(Game::decode("2,0,0,1,0,1,3,1").is_none());
    }
    #[test]
    fn accessories_and_legacy_saves() {
        let mut g = Game::decode("1,100,100,1,0,1").unwrap();
        assert!(g.select_accessory(1));
        assert_eq!(g.coins, 20);
        assert!(!g.select_accessory(2));
        assert!(g.select_accessory(0));
        assert!(g.select_accessory(1));
        assert_eq!(g.coins, 20);
        assert_eq!(Game::decode(&g.encode()).unwrap().accessory, 1);
    }
}
