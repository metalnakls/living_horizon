//! Track actual player-list departures separately from entity tracking range.
use std::collections::{HashMap, HashSet};

pub struct Presence<T> {
    online: HashSet<String>,
    seen: HashMap<String, T>,
}
impl<T> Default for Presence<T> {
    fn default() -> Self {
        Self {
            online: HashSet::new(),
            seen: HashMap::new(),
        }
    }
}
impl<T> Presence<T> {
    /// Update the complete server player-info map. Missing entities alone are not logouts.
    pub fn update(
        &mut self,
        names: impl IntoIterator<Item = String>,
        observations: impl IntoIterator<Item = (String, T)>,
    ) -> (Vec<String>, Vec<T>) {
        let now: HashSet<String> = names.into_iter().map(|n| n.to_ascii_lowercase()).collect();
        let arrived: Vec<_> = now.difference(&self.online).cloned().collect();
        for (name, value) in observations {
            let key = name.to_ascii_lowercase();
            if now.contains(&key) {
                self.seen.insert(key, value);
            }
        }
        let departed: Vec<_> = self.online.difference(&now).cloned().collect();
        let mut offline = Vec::new();
        for name in departed {
            if let Some(value) = self.seen.remove(&name) {
                offline.push(value);
            }
        }
        self.online = now;
        (arrived, offline)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_player_list_departure_creates_offline_record() {
        let mut p = Presence::default();
        let (arrived, left) = p.update(vec!["Alex".into()], vec![("Alex".into(), 12)]);
        assert_eq!(arrived, vec!["alex"]);
        assert!(left.is_empty());
        let (_, left) = p.update(vec!["alex".into()], vec![]);
        assert!(left.is_empty());
        let (_, left) = p.update(Vec::new(), Vec::new());
        assert_eq!(left, vec![12]);
        assert!(p.update(Vec::new(), Vec::new()).1.is_empty());
    }
    #[test]
    fn never_seen_or_not_online_players_do_not_create_records() {
        let mut p = Presence::default();
        p.update(vec!["Alex".into()], vec![("Other".into(), 3)]);
        assert!(p.update(Vec::new(), Vec::new()).1.is_empty());
    }
    #[test]
    fn latest_observation_wins() {
        let mut p = Presence::default();
        p.update(vec!["a".into()], vec![("a".into(), 1)]);
        p.update(vec!["a".into()], vec![("A".into(), 2)]);
        assert_eq!(p.update(Vec::new(), Vec::new()).1, vec![2]);
    }
}
