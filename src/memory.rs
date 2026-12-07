//! Visual-only memories of entities last observed by the client.
use std::collections::{HashMap, HashSet};
use std::hash::Hash;

struct Memory<T> {
    entity: T,
    last_seen: u64,
}

/// The owner supplies a world-scoped stable key and only eligible live entities.
/// Copies never enter the game's entity lists or participate in simulation.
pub struct Memories<K, T> {
    entries: HashMap<K, Memory<T>>,
    limit: usize,
}

impl<K: Eq + Hash + Clone, T> Memories<K, T> {
    pub fn new(limit: usize) -> Self {
        Self {
            entries: HashMap::new(),
            limit,
        }
    }

    /// Refresh observations. A missing memory whose location is observable is
    /// forgotten: the real entity has moved, died, or otherwise disappeared.
    pub fn update(
        &mut self,
        tick: u64,
        observed: impl IntoIterator<Item = (K, T)>,
        mut observable: impl FnMut(&T) -> bool,
    ) {
        let mut live = HashSet::new();
        for (key, entity) in observed {
            live.insert(key.clone());
            self.entries.insert(
                key,
                Memory {
                    entity,
                    last_seen: tick,
                },
            );
        }
        self.entries
            .retain(|key, memory| live.contains(key) || !observable(&memory.entity));
        let excess = self.entries.len().saturating_sub(self.limit);
        if excess != 0 {
            let mut oldest: Vec<_> = self
                .entries
                .iter()
                .map(|(key, m)| (m.last_seen, key.clone()))
                .collect();
            oldest.sort_unstable_by_key(|(seen, _)| *seen);
            for (_, key) in oldest.into_iter().take(excess) {
                self.entries.remove(&key);
            }
        }
    }

    /// Snapshot all memories without exposing them as game entities.
    pub fn iter(&self) -> impl Iterator<Item = (&K, &T)> {
        self.entries.iter().map(|(key, m)| (key, &m.entity))
    }

    /// Reuse a path while refreshing the visual observation of an entity.
    pub fn get(&self, key: &K) -> Option<&T> {
        self.entries.get(key).map(|m| &m.entity)
    }

    /// Forget a live entity that has become ineligible for a visual copy.
    pub fn forget(&mut self, key: &K) {
        self.entries.remove(key);
    }

    /// Iterate only absent entities; live entities are already drawn by the game.
    pub fn distant<'a>(&'a self, live: &'a HashSet<K>) -> impl Iterator<Item = &'a T> + 'a {
        self.entries
            .iter()
            .filter(move |(key, _)| !live.contains(*key))
            .map(|(_, m)| &m.entity)
    }
    /// Update copies whose real entities are not currently present.
    pub fn distant_mut<'a>(
        &'a mut self,
        live: &'a HashSet<K>,
    ) -> impl Iterator<Item = (&'a K, &'a mut T)> + 'a {
        self.entries
            .iter_mut()
            .filter(move |(key, _)| !live.contains(*key))
            .map(|(key, m)| (&*key, &mut m.entity))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memories_follow_visibility_and_do_not_duplicate_live_entities() {
        let mut memory = Memories::new(4);
        memory.update(1, [(7, 100)], |_| true);
        assert_eq!(memory.distant(&HashSet::from([7])).count(), 0);
        memory.update(2, [], |_| false);
        assert_eq!(
            memory.distant(&HashSet::new()).copied().collect::<Vec<_>>(),
            [100]
        );
        memory.update(3, [(7, 120)], |_| true);
        assert_eq!(
            memory.distant(&HashSet::new()).copied().collect::<Vec<_>>(),
            [120]
        );
        memory.update(4, [], |_| true);
        assert_eq!(memory.distant(&HashSet::new()).count(), 0);
    }

    #[test]
    fn idle_updates_only_absent_entities() {
        let mut memory = Memories::new(4);
        memory.update(1, [(7, 100), (8, 200)], |_| false);
        for (_, value) in memory.distant_mut(&HashSet::from([7])) {
            *value += 1;
        }
        let mut values = memory.distant(&HashSet::new()).copied().collect::<Vec<_>>();
        values.sort();
        assert_eq!(values, [100, 201]);
    }

    #[test]
    fn hidden_or_dead_entities_are_forgotten() {
        let mut memory = Memories::new(4);
        memory.update(1, [(7, 100)], |_| false);
        memory.forget(&7);
        memory.update(2, [], |_| false);
        assert_eq!(memory.distant(&HashSet::new()).count(), 0);
    }

    #[test]
    fn oldest_memory_is_evicted_at_capacity() {
        let mut memory = Memories::new(2);
        memory.update(1, [(1, 10)], |_| false);
        memory.update(2, [(2, 20)], |_| false);
        memory.update(3, [(3, 30)], |_| false);
        let mut values = memory.distant(&HashSet::new()).copied().collect::<Vec<_>>();
        values.sort();
        assert_eq!(values, [20, 30]);
    }
}
