//! Initial loaded-ground wandering for a visual offline player.
use crate::paths::Plan;

/// A body-volume or support query in block-local coordinates.
#[derive(Clone, Copy)]
pub enum Check {
    Body { min: [f64; 3], max: [f64; 3] },
    Support { x: f64, z: f64, top: f64 },
}

/// Check the live blocks under and around a proposed step. A missing block or
/// collision is rejected by the caller's query instead of trusting old samples.
pub fn safe_step(
    mut check: impl FnMut([i32; 3], Check) -> bool,
    p: [f64; 3],
    width: f64,
    height: f64,
) -> bool {
    if !p.iter().all(|n| n.is_finite())
        || !width.is_finite()
        || !height.is_finite()
        || !(0.0..=16.0).contains(&width)
        || !(0.0..=16.0).contains(&height)
        || width == 0.0
        || height == 0.0
    {
        return false;
    }
    let half = (width / 2.0 - 1e-5).max(0.0);
    let min = [p[0] - half, p[1] + 1e-5, p[2] - half];
    let max = [p[0] + half, p[1] + height - 1e-5, p[2] + half];
    for x in (min[0].floor() as i32)..=(max[0].floor() as i32) {
        for y in (min[1].floor() as i32)..=(max[1].floor() as i32) {
            for z in (min[2].floor() as i32)..=(max[2].floor() as i32) {
                let origin = [f64::from(x), f64::from(y), f64::from(z)];
                let local_min = std::array::from_fn(|i| min[i] - origin[i]);
                let local_max = std::array::from_fn(|i| max[i] - origin[i]);
                if !check(
                    [x, y, z],
                    Check::Body {
                        min: local_min,
                        max: local_max,
                    },
                ) {
                    return false;
                }
            }
        }
    }
    let y = (p[1] - 1e-5).floor() as i32;
    for (dx, dz) in [
        (0., 0.),
        (-half, -half),
        (-half, half),
        (half, -half),
        (half, half),
    ] {
        let x = (p[0] + dx).floor() as i32;
        let z = (p[2] + dz).floor() as i32;
        if !check(
            [x, y, z],
            Check::Support {
                x: p[0] + dx - f64::from(x),
                z: p[2] + dz - f64::from(z),
                top: p[1] - f64::from(y),
            },
        ) {
            return false;
        }
    }
    true
}

/// Keep guarding for the original 80 ticks after a visible threat disappears.
#[derive(Clone, Default)]
pub struct GuardState {
    pub target: Option<[f64; 3]>,
    until: u64,
}
impl GuardState {
    pub fn scan(&mut self, tick: u64, target: Option<[f64; 3]>) {
        self.target = target;
        if target.is_some() {
            self.until = tick.saturating_add(80);
        }
    }
    pub fn active(&self, tick: u64) -> bool {
        tick < self.until
    }
}
/// Blocks the original offline-player activity can stop to look at.
pub fn interesting(name: &str) -> bool {
    matches!(
        name.strip_prefix("minecraft:").unwrap_or(name),
        "chest"
            | "trapped_chest"
            | "barrel"
            | "ender_chest"
            | "crafting_table"
            | "furnace"
            | "blast_furnace"
            | "smoker"
            | "anvil"
            | "enchanting_table"
            | "composter"
            | "lectern"
            | "cartography_table"
            | "brewing_stand"
            | "cauldron"
            | "fletching_table"
            | "grindstone"
            | "loom"
            | "smithing_table"
            | "stonecutter"
            | "jukebox"
            | "bell"
    )
}

/// Fires and furnaces the original treats as evening gathering places.
pub fn hearth(name: &str) -> bool {
    matches!(name.strip_prefix("minecraft:").unwrap_or(name),
        "campfire" | "soul_campfire" | "furnace" | "blast_furnace" | "smoker")
}

/// Evening begins at 11000 and ends when the player starts seeking a bed.
pub fn evening(day_time: i64, night: bool) -> bool {
    !night && day_time.rem_euclid(24000) >= 11000
}

#[derive(Clone)]
pub struct Visit {
    pub target: [i32; 3],
    pub block: String,
    pub route: Vec<[f64; 3]>,
    pub cursor: usize,
    pub until: u64,
}

/// The original selects a stable six in ten by lowercase Java string hash.
pub fn shelters(name: &str) -> bool {
    let hash = name.to_lowercase().encode_utf16().fold(0i32, |n, c| n.wrapping_mul(31).wrapping_add(i32::from(c)));
    let mut z = (hash as i64 as u64).wrapping_add(17u64.wrapping_mul(0x9e3779b97f4a7c15));
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    ((z ^ (z >> 31)) as i64).rem_euclid(10) < 6
}

#[derive(Clone)]
pub struct WarmJourney {
    pub hearth: [i32; 3],
    pub spot: [i32; 3],
    pub route: Vec<[f64; 3]>,
    pub cursor: usize,
    pub until: u64,
}

#[derive(Clone)]
pub struct ShelterJourney {
    pub target: [i32; 3],
    pub route: Vec<[f64; 3]>,
    pub cursor: usize,
}

#[derive(Clone)]
pub struct BedJourney {
    pub head: [i32; 3],
    pub facing: i32,
    pub route: Vec<[f64; 3]>,
    pub cursor: usize,
    pub sleeping: bool,
}

#[derive(Clone)]
pub struct Resting {
    pub anchor: [f64; 3],
    pub fish_request: bool,
    pub fish_retry: u64,
    pub warm: Option<WarmJourney>,
    pub warm_request: bool,
    pub warm_retry: u64,
    pub shelter: Option<ShelterJourney>,
    pub shelter_retry: u64,
    pub bed: Option<BedJourney>,
    pub bed_retry: u64,
    pub visit: Option<Visit>,
    pub visit_retry: u64,
    plan: Option<Plan>,
    started: u64,
    checked: u64,
    retry: u64,
}
impl Resting {
    pub fn new(anchor: [f64; 3]) -> Self {
        Self {
            anchor,
            fish_request: false,
            fish_retry: 0,
            warm: None,
            warm_request: false,
            warm_retry: 0,
            shelter: None,
            shelter_retry: 0,
            bed: None,
            bed_retry: 0,
            visit: None,
            visit_retry: 0,
            plan: None,
            started: 0,
            checked: 0,
            retry: 0,
        }
    }
    /// A changed server position starts a new life; repeated reports do not reset it.
    pub fn report(&mut self, anchor: [f64; 3]) -> bool {
        let changed = (0..3).any(|i| (anchor[i] - self.anchor[i]).abs() > 0.01);
        if changed {
            self.anchor = anchor;
            self.fish_request = false;
            self.fish_retry = 0;
            self.warm = None;
            self.warm_request = false;
            self.warm_retry = 0;
            self.shelter = None;
            self.shelter_retry = 0;
            self.bed = None;
            self.bed_retry = 0;
            self.visit = None;
            self.visit_retry = 0;
            self.plan = None;
            self.retry = 0;
        }
        changed
    }
    pub fn needs_plan(&self, tick: u64) -> bool {
        (self.plan.is_none() && tick >= self.retry)
            || (self.plan.is_some() && tick.saturating_sub(self.checked) >= 100)
    }
    pub fn set_plan(&mut self, plan: Option<Plan>, tick: u64) {
        let same = self
            .plan
            .as_ref()
            .zip(plan.as_ref())
            .is_some_and(|(a, b)| a.same_route(b));
        if !same {
            self.started = tick;
        }
        self.checked = tick;
        self.plan = plan;
        self.retry = tick.saturating_add(200);
    }
    pub fn forget_plan(&mut self) {
        self.plan = None;
        self.retry = 0;
    }
    /// Return one bounded step on known ground, or stay where we are.
    pub fn next(&self, current: [f64; 3], tick: u64) -> Option<([f64; 3], f32, bool)> {
        if tick.saturating_sub(self.checked) >= 100 {
            return None;
        }
        let plan = self.plan.as_ref()?;
        let pose = plan.sample(tick.saturating_sub(self.started));
        let next = plan.step_toward(current, [pose.position[0], pose.position[2]])?;
        let settled = (current[0] - pose.position[0]).hypot(current[2] - pose.position[2]) < 0.03;
        Some((next, pose.yaw, pose.grazing && settled))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn evening_hearths_match_the_source_set_and_time_window() {
        use super::{evening, hearth};
        for block in ["campfire", "soul_campfire", "furnace", "blast_furnace", "smoker"] { assert!(hearth(block)); }
        assert!(!hearth("minecraft:crafting_table"));
        assert!(!evening(10999, false));
        assert!(evening(11000, false));
        assert!(!evening(13000, true));
        assert!(evening(35000, false));
    }

    use super::*;
    use crate::paths::Ground;
    #[test]
    fn guarding_waits_before_calming() {
        let mut g = GuardState::default();
        assert!(!g.active(0));
        g.scan(10, Some([2., 64., 0.]));
        assert!(g.active(89));
        g.scan(50, None);
        assert!(g.active(89));
        assert!(!g.active(90));
    }
    #[test]
    fn recognizes_the_original_workstation_set() {
        assert!(interesting("minecraft:crafting_table"));
        assert!(interesting("minecraft:bell"));
        assert!(!interesting("minecraft:campfire"));
        assert!(!interesting("minecraft:stone"));
    }
    #[test]
    fn checks_live_obstacles_floor_and_unloaded_cells() {
        let check = |wall: bool, floor: bool, loaded: bool| {
            move |pos: [i32; 3], what: Check| {
                if !loaded {
                    return false;
                }
                match what {
                    Check::Body { .. } => !(wall && pos == [1, 64, 0]),
                    Check::Support { .. } => floor && pos[1] == 63,
                }
            }
        };
        assert!(safe_step(
            check(false, true, true),
            [0.8, 64., 0.5],
            0.6,
            1.8
        ));
        assert!(!safe_step(
            check(true, true, true),
            [0.8, 64., 0.5],
            0.6,
            1.8
        ));
        assert!(!safe_step(
            check(false, false, true),
            [0.8, 64., 0.5],
            0.6,
            1.8
        ));
        assert!(!safe_step(
            check(false, true, false),
            [0.8, 64., 0.5],
            0.6,
            1.8
        ));
        assert!(!safe_step(
            check(false, true, true),
            [f64::NAN, 64., 0.5],
            0.6,
            1.8
        ));
    }

    #[test]
    fn a_pause_only_seats_a_player_after_it_reaches_the_target() {
        let anchor = [0.5, 64., 0.5];
        let ground = Ground {
            origin: anchor,
            heights: [64.; 289],
        };
        let plan = Plan::choose(ground, 0.6, 42).unwrap();
        let mut life = Resting::new(anchor);
        life.set_plan(Some(plan.clone()), 0);
        let tick = (0..100).find(|&t| plan.sample(t).grazing).unwrap();
        let target = plan.sample(tick).position;
        assert!(life.next(target, tick).unwrap().2);
        assert!(!life.next(anchor, tick).unwrap().2);
    }

    #[test]
    fn refreshing_the_same_route_keeps_its_progress() {
        let anchor = [0.5, 64., 0.5];
        let ground = Ground {
            origin: anchor,
            heights: [64.; 289],
        };
        let plan = Plan::choose(ground, 0.6, 42).unwrap();
        let mut life = Resting::new(anchor);
        life.set_plan(Some(plan.clone()), 10);
        assert!(life.needs_plan(110));
        assert!(life.next(anchor, 110).is_none());
        life.set_plan(Some(plan), 110);
        let next = life.next(anchor, 110).unwrap().0;
        assert!((next[0] - anchor[0]).hypot(next[2] - anchor[2]) > 0.01);
        assert!(!life.needs_plan(209));
        assert!(life.needs_plan(210));
    }

    #[test]
    fn repeated_reports_preserve_the_plan_and_changed_reports_reset_it() {
        let anchor = [0.5, 64., 0.5];
        let ground = Ground {
            origin: anchor,
            heights: [64.; 289],
        };
        let plan = Plan::choose(ground, 0.6, 42).unwrap();
        let mut life = Resting::new(anchor);
        assert!(life.needs_plan(1));
        life.set_plan(Some(plan), 10);
        assert!(!life.report(anchor));
        let mut p = anchor;
        for tick in 10..100 {
            p = life.next(p, tick).unwrap().0;
        }
        assert!((p[0] - anchor[0]).hypot(p[2] - anchor[2]) > 0.1);
        assert!(life.needs_plan(110));
        assert!(life.next(p, 110).is_none());
        assert!(life.report([20.5, 64., 0.5]));
        assert!(life.needs_plan(120));
        assert!(life.next(p, 120).is_none());
        life.set_plan(None, 120);
        assert!(!life.needs_plan(319));
        assert!(life.needs_plan(320));
    }
}
