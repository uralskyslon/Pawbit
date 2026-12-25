//! Lifetime activity and equipped base skin. Spendable clicks live in Collection.
#[derive(Clone, Debug)]
pub struct Game {
    pub clicks: u64,
    pub skin: u32,
    pub unlocked: u32,
    pub accessory: u32,
    pub accessories: u32,
}
impl Default for Game {
    fn default() -> Self {
        Self {
            clicks: 0,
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
    }
    // Keep the old wire format readable so existing saves retain their unlocks.
    pub fn encode(&self) -> String {
        format!(
            "2,{},0,1,{},{},{},{}",
            self.clicks, self.skin, self.unlocked, self.accessory, self.accessories
        )
    }
    pub fn decode(s: &str) -> Option<Self> {
        let p: Vec<_> = s.trim().split(',').collect();
        if !((p.len() == 6 && p[0] == "1") || (p.len() == 8 && p[0] == "2")) {
            return None;
        }
        let g = Self {
            clicks: p[1].parse().ok()?,
            skin: p[4].parse().ok()?,
            unlocked: p[5].parse().ok()?,
            accessory: if p[0] == "2" { p[6].parse().ok()? } else { 0 },
            accessories: if p[0] == "2" { p[7].parse().ok()? } else { 0 },
        };
        let _: u64 = p[2].parse().ok()?;
        if g.skin >= 32
            || g.unlocked & 1 == 0
            || g.unlocked & (1 << g.skin) == 0
            || g.accessory > 3
            || g.accessories > 7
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
    fn roundtrip_and_legacy() {
        let mut g = Game::decode("2,100,20,2,1,3,1,1").unwrap();
        g.tap();
        assert_eq!(Game::decode(&g.encode()).unwrap().clicks, 101);
        assert_eq!(g.skin, 1);
        assert!(Game::decode("2,0,0,1,33,1,0,0").is_none());
    }
}
