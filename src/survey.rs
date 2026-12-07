//! Incremental loaded-ground survey for an offline player's roaming area.
use std::collections::{HashMap, VecDeque};

pub const MAX_RADIUS: i32 = 128;
#[derive(Clone)]
pub struct Survey {
    center: [i32; 2],
    radius: i32,
    size: usize,
    heights: Vec<f64>,
    scanned: usize,
}
impl Survey {
    pub fn new(center: [i32; 2], radius: i32) -> Self {
        let radius = radius.clamp(8, MAX_RADIUS);
        let size = (radius * 2 + 1) as usize;
        Self {
            center,
            radius,
            size,
            heights: vec![f64::NAN; size * size],
            scanned: 0,
        }
    }
    fn index(&self, x: i32, z: i32) -> Option<usize> {
        let dx = i64::from(x) - i64::from(self.center[0]);
        let dz = i64::from(z) - i64::from(self.center[1]);
        let radius = i64::from(self.radius);
        if dx.abs() > radius || dz.abs() > radius || dx * dx + dz * dz > radius * radius {
            return None;
        }
        Some((dx + radius) as usize * self.size + (dz + radius) as usize)
    }
    /// Call at most `budget` world queries; unloaded or unsafe columns return None.
    pub fn advance(
        &mut self,
        budget: usize,
        mut sample: impl FnMut(i32, i32) -> Option<f64>,
    ) -> bool {
        let end = self.scanned.saturating_add(budget).min(self.heights.len());
        while self.scanned < end {
            let i = self.scanned;
            self.scanned += 1;
            let Some(x) = self.center[0].checked_add((i / self.size) as i32 - self.radius) else {
                continue;
            };
            let Some(z) = self.center[1].checked_add((i % self.size) as i32 - self.radius) else {
                continue;
            };
            if self.index(x, z).is_some() {
                self.heights[i] = sample(x, z).filter(|v| v.is_finite()).unwrap_or(f64::NAN);
            }
        }
        self.scanned == self.heights.len()
    }
    pub fn height(&self, x: i32, z: i32) -> Option<f64> {
        let h = self.heights[*self.index(x, z).as_ref()?];
        h.is_finite().then_some(h)
    }
    /// One breadth-first search considers all targets rather than searching once per block.
    pub fn route_to_any(
        &self,
        from: [f64; 3],
        targets: &[[i32; 3]],
    ) -> Option<(usize, Vec<[f64; 3]>)> {
        self.route_to_cells(from, targets, false)
    }

    /// Route onto a reachable ground cell, as needed for a covered spot.
    pub fn route_to_any_cell(
        &self,
        from: [f64; 3],
        targets: &[[i32; 3]],
    ) -> Option<(usize, Vec<[f64; 3]>)> {
        self.route_to_cells(from, targets, true)
    }

    fn route_to_cells(
        &self,
        from: [f64; 3],
        targets: &[[i32; 3]],
        exact: bool,
    ) -> Option<(usize, Vec<[f64; 3]>)> {
        if self.scanned != self.heights.len() || targets.is_empty() {
            return None;
        }
        let start = [from[0].floor() as i32, from[2].floor() as i32];
        let index = self.index(start[0], start[1])?;
        let h = self.height(start[0], start[1])?;
        if (h - from[1]).abs() > 1.05 {
            return None;
        }
        // Index only target neighbors actually inside the known survey. Several targets can
        // share a neighbor; retain all of them so a different floor does not mask a valid one.
        let mut neighbors: HashMap<usize, Vec<usize>> = HashMap::new();
        for (n, target) in targets.iter().enumerate() {
            let offsets: &[[i32; 2]] = if exact { &[[0, 0]] } else { &[[1, 0], [-1, 0], [0, 1], [0, -1]] };
            for &[dx, dz] in offsets {
                if let (Some(x), Some(z)) = (target[0].checked_add(dx), target[2].checked_add(dz)) {
                    if let Some(i) = self.index(x, z) {
                        neighbors.entry(i).or_default().push(n);
                    }
                }
            }
        }
        let mut parent = vec![usize::MAX; self.heights.len()];
        parent[index] = index;
        let mut queue = VecDeque::from([index]);
        while let Some(i) = queue.pop_front() {
            let x = self.center[0].checked_add((i / self.size) as i32 - self.radius)?;
            let z = self.center[1].checked_add((i % self.size) as i32 - self.radius)?;
            let y = self.heights[i];
            if let Some(target) = neighbors.get(&i).and_then(|list| {
                list.iter()
                    .copied()
                    .find(|&n| (y - f64::from(targets[n][1])).abs() <= 1.05)
            }) {
                let mut out = Vec::new();
                let mut at = i;
                loop {
                    let x = self.center[0].checked_add((at / self.size) as i32 - self.radius)?;
                    let z = self.center[1].checked_add((at % self.size) as i32 - self.radius)?;
                    out.push([f64::from(x) + 0.5, self.heights[at], f64::from(z) + 0.5]);
                    if parent[at] == at {
                        break;
                    }
                    at = parent[at];
                }
                out.reverse();
                return Some((target, out));
            }
            for [dx, dz] in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
                let (Some(nx), Some(nz)) = (x.checked_add(dx), z.checked_add(dz)) else {
                    continue;
                };
                let Some(j) = self.index(nx, nz) else {
                    continue;
                };
                if parent[j] != usize::MAX
                    || !self.heights[j].is_finite()
                    || (self.heights[j] - y).abs() > 1.05
                {
                    continue;
                }
                parent[j] = i;
                queue.push_back(j);
            }
        }
        None
    }
    pub fn route_adjacent(&self, from: [f64; 3], target: [i32; 3]) -> Option<Vec<[f64; 3]>> {
        self.route_to_any(from, &[target]).map(|(_, route)| route)
    }
}
/// A single active survey keeps the large radius's memory and world queries bounded.
/// Requests are deduplicated and served in arrival order; stale owners can be removed.
#[derive(Default)]
pub struct Queue {
    waiting: VecDeque<String>,
    active: Option<String>,
}
impl Queue {
    pub fn request(&mut self, owner: &str) {
        if self.active.as_deref() != Some(owner) && !self.waiting.iter().any(|name| name == owner) {
            self.waiting.push_back(owner.to_owned());
        }
    }
    pub fn next(&mut self) -> Option<&str> {
        if self.active.is_none() {
            self.active = self.waiting.pop_front();
        }
        self.active.as_deref()
    }
    pub fn finish(&mut self, owner: &str) {
        if self.active.as_deref() == Some(owner) {
            self.active = None;
        }
    }
    pub fn retain(&mut self, mut alive: impl FnMut(&str) -> bool) {
        self.waiting.retain(|name| alive(name));
        if self.active.as_deref().is_some_and(|name| !alive(name)) {
            self.active = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_target_requires_its_cell_to_be_reachable() {
        let mut s = Survey::new([0, 0], 8);
        assert!(s.advance(1000, |x, z| if x == 3 && z == 0 { None } else { Some(64.) }));
        assert!(s.route_to_any_cell([0.5, 64., 0.5], &[[3, 64, 0]]).is_none());
        assert!(s.route_to_any([0.5, 64., 0.5], &[[3, 64, 0]]).is_some());
        let (_, route) = s.route_to_any_cell([0.5, 64., 0.5], &[[2, 64, 0]]).unwrap();
        assert_eq!(route.last(), Some(&[2.5, 64., 0.5]));
    }
    #[test]
    fn samples_incrementally_and_routes_beyond_old_limit() {
        let mut s = Survey::new([0, 0], 50);
        let mut calls = 0;
        assert!(!s.advance(100, |_, _| {
            calls += 1;
            Some(64.)
        }));
        assert!(calls <= 100);
        assert!(s.route_adjacent([0.5, 64., 0.5], [30, 64, 0]).is_none());
        while !s.advance(289, |_, _| Some(64.)) {}
        let p = s.route_adjacent([0.5, 64., 0.5], [30, 64, 0]).unwrap();
        assert_eq!(p.last().unwrap(), &[29.5, 64., 0.5]);
        assert!(s.route_adjacent([0.5, 64., 0.5], [52, 64, 0]).is_none());
    }
    #[test]
    fn does_not_cross_unknown_or_steep_columns() {
        let mut s = Survey::new([0, 0], 8);
        while !s.advance(50, |x, _| if x == 1 { None } else { Some(64.) }) {}
        assert!(s.route_adjacent([0.5, 64., 0.5], [4, 64, 0]).is_none());
        let mut s = Survey::new([0, 0], 8);
        while !s.advance(300, |x, _| Some(if x >= 1 { 70. } else { 64. })) {}
        assert!(s.route_adjacent([0.5, 64., 0.5], [4, 70, 0]).is_none());
    }
    #[test]
    fn one_search_finds_a_reachable_target_after_an_unreachable_one() {
        let mut s = Survey::new([0, 0], 20);
        while !s.advance(200, |x, _| if x == 2 { None } else { Some(64.) }) {}
        let (target, route) = s
            .route_to_any([0.5, 64., 0.5], &[[6, 64, 0], [-6, 64, 0]])
            .unwrap();
        assert_eq!(target, 1);
        assert_eq!(route.last().unwrap(), &[-4.5, 64., 0.5]);
    }
    #[test]
    fn shared_neighbors_keep_targets_on_different_floors() {
        let mut s = Survey::new([0, 0], 8);
        while !s.advance(300, |_, _| Some(64.)) {}
        let (target, _) = s
            .route_to_any([0.5, 64., 0.5], &[[1, 70, 0], [1, 64, 0]])
            .unwrap();
        assert_eq!(target, 1);
    }
    #[test]
    fn surveys_are_deduplicated_fair_and_stale_owners_are_removed() {
        let mut q = Queue::default();
        q.request("a");
        q.request("b");
        q.request("a");
        assert_eq!(q.next(), Some("a"));
        q.request("a");
        q.finish("a");
        assert_eq!(q.next(), Some("b"));
        q.request("c");
        q.retain(|name| name != "b");
        assert_eq!(q.next(), Some("c"));
        q.finish("c");
        assert_eq!(q.next(), None);
    }
    #[test]
    fn coordinate_limits_do_not_overflow() {
        let mut s = Survey::new([i32::MAX, i32::MIN], 8);
        while !s.advance(300, |_, _| Some(64.)) {}
        assert!(s.height(i32::MIN, i32::MAX).is_none());
        assert!(
            s.route_to_any(
                [f64::from(i32::MAX) + 0.5, 64., f64::from(i32::MIN) + 0.5],
                &[[i32::MAX, 64, i32::MIN + 2]]
            )
            .is_some()
        );
    }
    #[test]
    fn clamps_storage_and_rejects_nonfinite_ground() {
        let mut s = Survey::new([0, 0], 999);
        assert_eq!(s.heights.len(), 257 * 257);
        while !s.advance(2000, |_, _| Some(f64::NAN)) {}
        assert!(s.route_adjacent([0.5, 64., 0.5], [1, 64, 0]).is_none());
    }
}
