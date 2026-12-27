//! Local room, optional tasks, focus sessions and companion milestones.
use crate::pet::PetState;

pub const ROOMS: [&str; 4] = [
    "Тихая комната",
    "Лесной домик",
    "Звёздная студия",
    "Тёплая мастерская",
];
pub const FURNITURE: [&str; 4] = ["Полка", "Растение", "Лампа", "Подушка"];
#[derive(Clone, Debug)]
pub struct Task {
    pub id: u64,
    pub title: String,
    pub weekly: bool,
    pub reward: u64,
    pub completed_period: Option<u64>,
}
#[derive(Clone, Debug)]
pub struct Life {
    pub room: usize,
    pub furniture: u8,
    pub first_seen: u64,
    pub focus_end: u64,
    pub focus_reward: u64,
    pub sessions: u64,
    pub active_seconds: u64,
    pub milestones: u8,
    pub tasks: Vec<Task>,
}
impl Default for Life {
    fn default() -> Self {
        Self {
            room: 0,
            furniture: 3,
            first_seen: 0,
            focus_end: 0,
            focus_reward: 0,
            sessions: 0,
            active_seconds: 0,
            milestones: 0,
            tasks: vec![
                Task {
                    id: 1,
                    title: "Сделать перерыв".into(),
                    weekly: false,
                    reward: 50,
                    completed_period: None,
                },
                Task {
                    id: 2,
                    title: "Завершить важное дело".into(),
                    weekly: true,
                    reward: 200,
                    completed_period: None,
                },
            ],
        }
    }
}
fn hex(s: &str) -> String {
    s.as_bytes().iter().map(|b| format!("{b:02x}")).collect()
}
fn unhex(s: &str) -> Option<String> {
    if s.len() % 2 != 0 || !s.is_ascii() {
        return None;
    }
    let b = (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok())
        .collect::<Option<Vec<_>>>()?;
    String::from_utf8(b).ok()
}
impl Life {
    pub fn init(&mut self, now: u64) {
        if self.first_seen == 0 {
            self.first_seen = now;
        }
    }
    pub fn observe(&mut self, clicks: u64, pet: &PetState) {
        for (i, n) in [10, 100, 1000, 10000].iter().enumerate() {
            if clicks >= *n {
                self.milestones |= 1 << i;
            }
        }
        if pet.bond >= 100 {
            self.milestones |= 16;
        }
        if self.sessions > 0 {
            self.milestones |= 32;
        }
    }
    pub fn period(now: u64, weekly: bool) -> u64 {
        if weekly {
            (now / 86400 + 3) / 7
        } else {
            now / 86400
        }
    }
    pub fn add_task(&mut self, title: &str, weekly: bool, reward: u64) -> bool {
        let title = title.trim();
        if self.tasks.len() >= 12
            || title.is_empty()
            || title.chars().count() > 48
            || title.chars().any(char::is_control)
            || !(10..=500).contains(&reward)
        {
            return false;
        }
        let id = self
            .tasks
            .iter()
            .map(|t| t.id)
            .max()
            .unwrap_or(0)
            .saturating_add(1);
        self.tasks.push(Task {
            id,
            title: title.into(),
            weekly,
            reward,
            completed_period: None,
        });
        true
    }
    pub fn complete(&mut self, index: usize, now: u64) -> u64 {
        let Some(t) = self.tasks.get_mut(index) else {
            return 0;
        };
        let p = Self::period(now, t.weekly);
        if t.completed_period == Some(p) {
            return 0;
        }
        t.completed_period = Some(p);
        t.reward
    }
    pub fn remove_task(&mut self, index: usize) -> bool {
        if index >= self.tasks.len() {
            return false;
        }
        self.tasks.remove(index);
        true
    }
    pub fn start_focus(&mut self, minutes: u64, now: u64) -> bool {
        if self.focus_end != 0 || ![25, 50].contains(&minutes) {
            return false;
        }
        self.focus_end = now.saturating_add(minutes * 60);
        self.focus_reward = minutes * 4;
        true
    }
    pub fn finish_focus(&mut self, now: u64) -> u64 {
        if self.focus_end == 0 || now < self.focus_end {
            return 0;
        }
        let reward = self.focus_reward;
        self.focus_end = 0;
        self.focus_reward = 0;
        self.sessions = self.sessions.saturating_add(1);
        reward
    }
    pub fn cancel_focus(&mut self) {
        self.focus_end = 0;
        self.focus_reward = 0;
    }
    pub fn encode(&self) -> String {
        let tasks = self
            .tasks
            .iter()
            .map(|t| {
                format!(
                    "{}:{}:{}:{}:{}",
                    t.id,
                    hex(&t.title),
                    t.weekly as u8,
                    t.reward,
                    t.completed_period
                        .map(|p| p.to_string())
                        .unwrap_or_else(|| "-".into())
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "L2|{}|{}|{}|{}|{}|{}|{}|{}|{}",
            self.room,
            self.furniture,
            self.first_seen,
            self.focus_end,
            self.focus_reward,
            self.sessions,
            self.milestones,
            tasks,
            self.active_seconds
        )
    }
    pub fn decode(s: &str) -> Option<Self> {
        let p: Vec<_> = s.split('|').collect();
        if !((p.len() == 9 && p[0] == "L1") || (p.len() == 10 && p[0] == "L2")) {
            return None;
        }
        let room = p[1].parse().ok()?;
        let furniture: u8 = p[2].parse().ok()?;
        let focus_reward: u64 = p[5].parse().ok()?;
        let milestones: u8 = p[7].parse().ok()?;
        if room >= ROOMS.len() || furniture > 15 || focus_reward > 200 || milestones > 63 {
            return None;
        }
        let mut tasks = Vec::new();
        if !p[8].is_empty() {
            for row in p[8].split(',') {
                let f: Vec<_> = row.split(':').collect();
                if f.len() != 5 || tasks.len() >= 12 {
                    return None;
                }
                let title = unhex(f[1])?;
                let reward: u64 = f[3].parse().ok()?;
                if title.trim().is_empty()
                    || title.chars().count() > 48
                    || title.chars().any(char::is_control)
                    || !(10..=500).contains(&reward)
                {
                    return None;
                }
                let weekly = match f[2] {
                    "0" => false,
                    "1" => true,
                    _ => return None,
                };
                tasks.push(Task {
                    id: f[0].parse().ok()?,
                    title,
                    weekly,
                    reward,
                    completed_period: if f[4] == "-" {
                        None
                    } else {
                        Some(f[4].parse().ok()?)
                    },
                });
            }
        }
        Some(Self {
            room,
            furniture,
            first_seen: p[3].parse().ok()?,
            focus_end: p[4].parse().ok()?,
            focus_reward,
            sessions: p[6].parse().ok()?,
            active_seconds: if p[0] == "L2" { p[9].parse().ok()? } else { 0 },
            milestones,
            tasks,
        })
    }
    pub fn history(&self, pet: &PetState) -> String {
        format!(
            "{} · знакомство {} UTC · привязанность {} · опыт {} · сессии {} · вехи {}/6",
            pet.kind.display_name(),
            self.first_seen,
            pet.bond,
            pet.experience,
            self.sessions,
            self.milestones.count_ones()
        )
    }
}
/// Portable envelope. Checksum detects accidental corruption.
pub fn backup(lines: [&str; 5]) -> String {
    let payload = lines
        .iter()
        .map(|s| format!("x{}", hex(s)))
        .collect::<Vec<_>>()
        .join("\n");
    let sum = payload.bytes().fold(0xcbf29ce484222325u64, |h, b| {
        (h ^ b as u64).wrapping_mul(0x100000001b3)
    });
    format!("PAWBIT-BACKUP-1\n{sum:016x}\n{payload}")
}
pub fn restore(s: &str) -> Option<[String; 5]> {
    if s.len() > 100_000 {
        return None;
    }
    let mut lines = s.lines();
    if lines.next()? != "PAWBIT-BACKUP-1" {
        return None;
    }
    let expected = u64::from_str_radix(lines.next()?, 16).ok()?;
    let encoded: Vec<_> = lines.collect();
    if encoded.len() != 5 {
        return None;
    }
    let payload = encoded.join("\n");
    let sum = payload.bytes().fold(0xcbf29ce484222325u64, |h, b| {
        (h ^ b as u64).wrapping_mul(0x100000001b3)
    });
    if sum != expected {
        return None;
    }
    let out: Vec<String> = encoded
        .into_iter()
        .map(|s| s.strip_prefix('x').and_then(unhex))
        .collect::<Option<_>>()?;
    crate::game::Game::decode(&out[0])?;
    crate::collection::Collection::decode(&out[1])?;
    PetState::decode(&out[2])?;
    Life::decode(&out[3])?;
    out.try_into().ok()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tasks_focus_and_backup() {
        let mut l = Life::default();
        assert_eq!(l.complete(0, 100), 50);
        assert_eq!(l.complete(0, 101), 0);
        assert_eq!(l.complete(0, 86400), 50);
        assert!(l.start_focus(25, 100));
        assert_eq!(l.finish_focus(1599), 0);
        assert_eq!(l.finish_focus(1600), 100);
        assert_eq!(l.finish_focus(1601), 0);
        let a = crate::game::Game::default().encode();
        let b = crate::collection::Collection::default().encode();
        let c = PetState {
            kind: crate::pet::PetKind::Tappy,
            ..PetState::default()
        }
        .encode();
        let d = l.encode();
        let data = backup([&a, &b, &c, &d, ""]);
        assert!(restore(&data).is_some());
        assert!(restore(&(data + "0")).is_none());
    }
}
