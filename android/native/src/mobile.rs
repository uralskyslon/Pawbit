use pawbit::atelier::{self, LEGACY_TOTAL, TOTAL};

pub struct Mobile {
    pub owned: Vec<bool>,
    pub skin: Option<usize>,
    pub hat: Option<usize>,
    pub theme: Option<usize>,
}
impl Default for Mobile {
    fn default() -> Self {
        Self {
            owned: vec![false; TOTAL],
            skin: None,
            hat: None,
            theme: None,
        }
    }
}
impl Mobile {
    pub fn encode(&self) -> String {
        let bits: String = self
            .owned
            .iter()
            .map(|b| if *b { '1' } else { '0' })
            .collect();
        format!(
            "M1,{},{},{},{}",
            self.skin.map(|n| n as i32).unwrap_or(-1),
            self.hat.map(|n| n as i32).unwrap_or(-1),
            self.theme.map(|n| n as i32).unwrap_or(-1),
            bits
        )
    }
    pub fn decode(s: &str) -> Option<Self> {
        let p: Vec<_> = s.split(',').collect();
        if p.len() != 5
            || p[0] != "M1"
            || (p[4].len() != TOTAL && p[4].len() != LEGACY_TOTAL)
            || !p[4].bytes().all(|b| b == b'0' || b == b'1')
        {
            return None;
        }
        let mut owned: Vec<bool> = p[4].bytes().map(|b| b == b'1').collect();
        owned.resize(TOTAL, false);
        let read = |s: &str, k: usize| -> Option<Option<usize>> {
            let n: i32 = s.parse().ok()?;
            if n == -1 {
                return Some(None);
            }
            let n = usize::try_from(n).ok()?;
            if n >= TOTAL || atelier::kind(n) != k || !owned[n] {
                return None;
            }
            Some(Some(n))
        };
        Some(Self {
            skin: read(p[1], 0)?,
            hat: read(p[2], 1)?,
            theme: read(p[3], 2)?,
            owned,
        })
    }
    pub fn select(&mut self, id: usize) -> bool {
        if id >= TOTAL || !self.owned[id] {
            return false;
        }
        match atelier::kind(id) {
            0 => self.skin = Some(id),
            1 => self.hat = if self.hat == Some(id) { None } else { Some(id) },
            _ => self.theme = Some(id),
        }
        true
    }
    pub fn reward(&mut self, seed: u64) -> Option<usize> {
        let pool: Vec<_> = (0..TOTAL).filter(|&i| !self.owned[i]).collect();
        if pool.is_empty() {
            return None;
        }
        let id = pool[(seed % pool.len() as u64) as usize];
        self.owned[id] = true;
        Some(id)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selection_and_save() {
        let mut m = Mobile::default();
        assert!(!m.select(0));
        let id = m.reward(42).unwrap();
        assert!(m.select(id));
        let decoded = Mobile::decode(&m.encode()).unwrap();
        assert!(decoded.owned[id]);
        assert!(Mobile::decode("M1,-1,-1,-1,0").is_none());
    }
}
