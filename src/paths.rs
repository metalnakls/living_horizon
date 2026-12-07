//! Bounded walking loops selected only on known walkable ground.
const RADIUS: i32 = 8;
const SIZE: usize = 17;
const STEP: f64 = 1.05;
const WALK: f64 = 0.11;

#[derive(Clone, Copy)]
struct Step {
    x: f64,
    z: f64,
    pause: u32,
    graze: bool,
}
const fn step(x: f64, z: f64, pause: u32, graze: bool) -> Step {
    Step { x, z, pause, graze }
}
// The same paths, from widest to narrowest, as Living Horizon's MobAnimations.
const PATHS: &[&[Step]] = &[
    &[
        step(0., 3., 60, true),
        step(2.5, 5., 50, false),
        step(4.5, 3.5, 70, true),
        step(3.5, 0.5, 40, false),
        step(0., 0., 90, false),
    ],
    &[
        step(1., 3., 30, false),
        step(0., 6., 110, true),
        step(-1., 3., 40, false),
        step(0., 0., 80, false),
    ],
    &[
        step(1.5, 1.5, 30, false),
        step(-1., 3., 60, true),
        step(1., 5., 70, false),
        step(0., 2.5, 30, true),
        step(0., 0., 80, false),
    ],
    &[
        step(-2., 2., 40, false),
        step(-1., 4., 70, true),
        step(2., 4., 40, false),
        step(2., 1., 60, true),
        step(0., 0., 70, false),
    ],
    &[
        step(0., 2., 60, true),
        step(1.8, 2.5, 40, false),
        step(2., 0.5, 60, true),
        step(0., 0., 80, false),
    ],
    &[step(0., 3., 100, true), step(0., 0., 80, false)],
    &[step(0., 1.5, 80, true), step(0., 0., 100, false)],
];

#[derive(Clone)]
pub struct Ground {
    pub origin: [f64; 3],
    pub heights: [f64; SIZE * SIZE],
}
impl Ground {
    pub fn height(&self, x: f64, z: f64) -> Option<f64> {
        let i = x.floor() as i32 - self.origin[0].floor() as i32 + RADIUS;
        let j = z.floor() as i32 - self.origin[2].floor() as i32 + RADIUS;
        if !(0..SIZE as i32).contains(&i) || !(0..SIZE as i32).contains(&j) {
            return None;
        }
        let h = self.heights[i as usize * SIZE + j as usize];
        h.is_finite().then_some(h)
    }
    /// Find a bounded cardinal route to a reachable cell beside a target block.
    pub fn route_adjacent(
        &self,
        from: [f64; 3],
        target: [i32; 3],
        width: f64,
    ) -> Option<Vec<[f64; 3]>> {
        use std::collections::{HashMap, VecDeque};
        let start = (from[0].floor() as i32, from[2].floor() as i32);
        let point = |p: (i32, i32)| -> Option<[f64; 3]> {
            let x = f64::from(p.0) + 0.5;
            let z = f64::from(p.1) + 0.5;
            Some([x, self.walkable(x, z, width)?, z])
        };
        let first = point(start)?;
        if (first[1] - from[1]).abs() > STEP {
            return None;
        }
        let mut queue = VecDeque::from([start]);
        let mut parent = HashMap::from([(start, start)]);
        while let Some(p) = queue.pop_front() {
            let at = point(p)?;
            if (p.0 - target[0]).abs() + (p.1 - target[2]).abs() == 1
                && (at[1] - f64::from(target[1])).abs() <= STEP
            {
                let mut route = vec![at];
                let mut node = p;
                while node != start {
                    node = parent[&node];
                    route.push(point(node)?);
                }
                route.reverse();
                return Some(route);
            }
            for next in [
                (p.0 + 1, p.1),
                (p.0 - 1, p.1),
                (p.0, p.1 + 1),
                (p.0, p.1 - 1),
            ] {
                if parent.contains_key(&next) {
                    continue;
                }
                let Some(to) = point(next) else { continue };
                if (to[1] - at[1]).abs() > STEP {
                    continue;
                }
                parent.insert(next, p);
                queue.push_back(next);
            }
        }
        None
    }
    /// Choose the farthest reachable safe spot within four blocks, as the original guard does.
    pub fn retreat_route(
        &self,
        from: [f64; 3],
        threat: [f64; 3],
        width: f64,
        anchor: [f64; 3],
        roam: f64,
    ) -> Option<Vec<[f64; 3]>> {
        use std::collections::{HashMap, VecDeque};
        if !from
            .iter()
            .chain(threat.iter())
            .chain(anchor.iter())
            .all(|n| n.is_finite())
            || !roam.is_finite()
            || roam < 0.0
        {
            return None;
        }
        let start = (from[0].floor() as i32, from[2].floor() as i32);
        let point = |p: (i32, i32)| -> Option<[f64; 3]> {
            let x = f64::from(p.0) + 0.5;
            let z = f64::from(p.1) + 0.5;
            if (x - from[0]).hypot(z - from[2]) > 4.5 || (x - anchor[0]).hypot(z - anchor[2]) > roam
            {
                return None;
            }
            Some([x, self.walkable(x, z, width)?, z])
        };
        let first = point(start)?;
        if (first[1] - from[1]).abs() > STEP {
            return None;
        }
        let mut queue = VecDeque::from([start]);
        let mut parent = HashMap::from([(start, start)]);
        let mut best = None;
        let mut farthest = 25.0;
        while let Some(p) = queue.pop_front() {
            let at = point(p)?;
            let distance = (at[0] - threat[0]).powi(2) + (at[2] - threat[2]).powi(2);
            if distance > farthest {
                farthest = distance;
                best = Some(p);
            }
            for next in [
                (p.0 + 1, p.1),
                (p.0 - 1, p.1),
                (p.0, p.1 + 1),
                (p.0, p.1 - 1),
            ] {
                if parent.contains_key(&next) {
                    continue;
                }
                let Some(to) = point(next) else { continue };
                if (to[1] - at[1]).abs() > STEP {
                    continue;
                }
                parent.insert(next, p);
                queue.push_back(next);
            }
        }
        let mut at = best?;
        let mut route = vec![point(at)?];
        while at != start {
            at = parent[&at];
            route.push(point(at)?);
        }
        route.reverse();
        Some(route)
    }

    fn walkable(&self, x: f64, z: f64, width: f64) -> Option<f64> {
        let h = self.height(x, z)?;
        let half = (width / 2.0 - 0.1).max(0.2);
        for (dx, dz) in [(-half, 0.), (half, 0.), (0., -half), (0., half)] {
            if (self.height(x + dx, z + dz)? - h).abs() > STEP {
                return None;
            }
        }
        Some(h)
    }
}
#[derive(Clone)]
pub struct Plan {
    ground: Ground,
    path: usize,
    angle: f64,
    mirror: bool,
    duration: u32,
    width: f64,
}
#[derive(Debug)]
pub struct Pose {
    pub position: [f64; 3],
    pub yaw: f32,
    pub walking: bool,
    pub grazing: bool,
}
fn transform(x: f64, z: f64, angle: f64, mirror: bool) -> (f64, f64) {
    let x = if mirror { -x } else { x };
    let (s, c) = angle.sin_cos();
    (x * c + z * s, -x * s + z * c)
}
fn duration(path: &[Step]) -> u32 {
    let (mut x, mut z, mut ticks) = (0., 0., 0);
    for p in path {
        ticks += (((p.x - x).hypot(p.z - z) / WALK).ceil() as u32).max(1) + p.pause;
        x = p.x;
        z = p.z;
    }
    ticks
}
fn fits(ground: &Ground, path: &[Step], angle: f64, mirror: bool, width: f64) -> bool {
    let [x, _, z] = ground.origin;
    let Some(mut last) = ground.height(x, z) else {
        return false;
    };
    let (mut px, mut pz) = (0., 0.);
    for p in path {
        let n = (((p.x - px).hypot(p.z - pz) / 0.25).ceil() as usize).max(1);
        for k in 1..=n {
            let t = k as f64 / n as f64;
            let (dx, dz) = transform(px + (p.x - px) * t, pz + (p.z - pz) * t, angle, mirror);
            let Some(h) = ground.walkable(x + dx, z + dz, width) else {
                return false;
            };
            if (h - last).abs() > STEP {
                return false;
            }
            last = h;
        }
        px = p.x;
        pz = p.z;
    }
    true
}
impl Plan {
    /// Choose a wide safe loop; unknown columns and steep steps reject a candidate.
    pub fn choose(ground: Ground, width: f64, seed: u64) -> Option<Self> {
        let mut candidates = Vec::new();
        let mut widest: f64 = 0.;
        let bias = (seed as i64).rem_euclid(8) as usize;
        let mirror_first = seed & 128 != 0;
        for (index, path) in PATHS.iter().enumerate() {
            let extent = path.iter().map(|p| p.x.hypot(p.z)).fold(0., f64::max);
            'search: for k in 0..8 {
                for m in 0..2 {
                    let angle = (k + bias) as f64 * std::f64::consts::FRAC_PI_4;
                    let mirror = (m == 1) != mirror_first;
                    if fits(&ground, path, angle, mirror, width) {
                        candidates.push((index, angle, mirror, extent));
                        widest = widest.max(extent);
                        break 'search;
                    }
                }
            }
        }
        candidates.retain(|c| c.3 >= widest * 0.6);
        if candidates.is_empty() {
            return None;
        }
        let i = ((seed as i64 >> 11).rem_euclid(candidates.len() as i64)) as usize;
        let (path, angle, mirror, _) = candidates[i];
        Some(Self {
            ground,
            path,
            angle,
            mirror,
            duration: duration(PATHS[path]),
            width,
        })
    }
    /// A refresh of the same route can keep its animation phase.
    pub fn same_route(&self, other: &Self) -> bool {
        self.path == other.path
            && self.angle == other.angle
            && self.mirror == other.mirror
            && self.ground.origin == other.ground.origin
    }
    /// Move only onto the sampled ground; even a catch-up shortcut may not cross an edge.
    pub fn step_toward(&self, from: [f64; 3], target: [f64; 2]) -> Option<[f64; 3]> {
        let dx = target[0] - from[0];
        let dz = target[1] - from[2];
        let distance = dx.hypot(dz);
        if distance < 1e-6 {
            return Some(from);
        }
        let amount = distance.min(WALK);
        let x = from[0] + dx / distance * amount;
        let z = from[2] + dz / distance * amount;
        let height = self.ground.walkable(x, z, self.width)?;
        if (height - from[1]).abs() > STEP {
            return None;
        }
        Some([x, height, z])
    }
    pub fn ground(&self) -> &Ground {
        &self.ground
    }
    pub fn origin(&self) -> [f64; 3] {
        self.ground.origin
    }
    pub fn sample(&self, tick: u64) -> Pose {
        let mut t = (tick % u64::from(self.duration)) as u32;
        let (mut px, mut pz) = (0., 0.);
        for p in PATHS[self.path] {
            let dx = p.x - px;
            let dz = p.z - pz;
            let walk = ((dx.hypot(dz) / WALK).ceil() as u32).max(1);
            let moving = t < walk;
            let u = if moving {
                f64::from(t) / f64::from(walk)
            } else {
                1.
            };
            if t < walk + p.pause {
                let (x, z) = transform(px + dx * u, pz + dz * u, self.angle, self.mirror);
                let (hx, hz) = transform(dx, dz, self.angle, self.mirror);
                let wx = self.ground.origin[0] + x;
                let wz = self.ground.origin[2] + z;
                return Pose {
                    position: [
                        wx,
                        self.ground.height(wx, wz).unwrap_or(self.ground.origin[1]),
                        wz,
                    ],
                    yaw: (hz.atan2(hx).to_degrees() - 90.) as f32,
                    walking: moving,
                    grazing: !moving && p.graze,
                };
            }
            t -= walk + p.pause;
            px = p.x;
            pz = p.z;
        }
        unreachable!()
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn retreat_routes_around_obstacles_without_crossing_unknown_ground() {
        let mut ground = super::Ground {
            origin: [0.5, 64., 0.5],
            heights: [64.; 289],
        };
        // A wall immediately behind the player forces a sideways step before retreating.
        ground.heights[7 * 17 + 8] = f64::NAN;
        let route = ground
            .retreat_route([0.5, 64., 0.5], [3., 64., 0.5], 0.6, [0.5, 64., 0.5], 8.)
            .unwrap();
        assert!(route.iter().any(|p| p[2] != 0.5));
        assert!(route.iter().all(|p| ground.height(p[0], p[2]).is_some()));
        let end = route.last().unwrap();
        assert!((end[0] - 3.).hypot(end[2] - 0.5) > 5.);
        assert!(route.iter().all(|p| (p[0] - 0.5).hypot(p[2] - 0.5) <= 4.5));
    }
    #[test]
    fn retreat_stays_within_roam_and_refuses_inaccessible_ground() {
        let mut ground = super::Ground {
            origin: [0.5, 64., 0.5],
            heights: [64.; 289],
        };
        assert!(
            ground
                .retreat_route([0.5, 64., 0.5], [3., 64., 0.5], 0.6, [0.5, 64., 0.5], 1.)
                .is_none()
        );
        for (x, z) in [(7, 8), (9, 8), (8, 7), (8, 9)] {
            ground.heights[x * 17 + z] = f64::NAN;
        }
        assert!(
            ground
                .retreat_route([0.5, 64., 0.5], [3., 64., 0.5], 0.6, [0.5, 64., 0.5], 8.)
                .is_none()
        );
    }
    #[test]
    fn routes_around_unknown_ground_and_rejects_unreachable_beds() {
        let mut ground = super::Ground {
            origin: [0.5, 64., 0.5],
            heights: [64.; 289],
        };
        for z in -8..=7 {
            ground.heights[9 * 17 + (z + 8) as usize] = f64::NAN;
        }
        let route = ground
            .route_adjacent([0.5, 64., 0.5], [3, 64, 0], 0.6)
            .unwrap();
        assert!(route.iter().any(|p| p[2] > 7.));
        let end = route.last().unwrap();
        assert_eq!(
            (end[0].floor() as i32 - 3).abs() + (end[2].floor() as i32).abs(),
            1
        );
        ground.heights[9 * 17 + 16] = f64::NAN;
        assert!(
            ground
                .route_adjacent([0.5, 64., 0.5], [3, 64, 0], 0.6)
                .is_none()
        );
    }

    use super::*;
    fn flat() -> Ground {
        Ground {
            origin: [0.5, 64., 0.5],
            heights: [64.; SIZE * SIZE],
        }
    }
    #[test]
    fn pauses_preserve_the_original_sitting_markers() {
        let plan = Plan::choose(flat(), 0.6, 42).unwrap();
        let mut grazing = false;
        let mut walking = false;
        for tick in 0..plan.duration {
            let pose = plan.sample(u64::from(tick));
            assert!(!(pose.walking && pose.grazing));
            grazing |= pose.grazing;
            walking |= pose.walking;
        }
        assert!(walking && grazing);
    }

    #[test]
    fn loops_are_bounded_and_return_home() {
        let p = Plan::choose(flat(), 0.9, 42).unwrap();
        let a = p.sample(0);
        let b = p.sample(u64::from(p.duration));
        assert_eq!(a.position, b.position);
        for t in 0..p.duration {
            let q = p.sample(u64::from(t));
            assert!((q.position[0] - 0.5).hypot(q.position[2] - 0.5) < 8.);
        }
    }
    #[test]
    fn rejects_unknown_ground_and_steep_cliffs() {
        let mut g = flat();
        for i in 0..SIZE {
            for j in 0..SIZE {
                if i != 8 || j != 8 {
                    g.heights[i * SIZE + j] = f64::NAN;
                }
            }
        }
        assert!(Plan::choose(g, 0.9, 1).is_none());
        let mut g = flat();
        for i in 0..SIZE {
            for j in 0..SIZE {
                if i != 8 || j != 8 {
                    g.heights[i * SIZE + j] = 70.;
                }
            }
        }
        assert!(Plan::choose(g, 0.9, 1).is_none());
    }
    #[test]
    fn catch_up_stops_before_unknown_ground() {
        let mut g = flat();
        let p = Plan::choose(g.clone(), 0.9, 2).unwrap();
        assert!(p.step_toward([0.5, 64., 0.5], [1.5, 0.5]).is_some());
        for j in 0..SIZE {
            g.heights[9 * SIZE + j] = f64::NAN;
        }
        let p = Plan { ground: g, ..p };
        assert!(p.step_toward([0.7, 64., 0.5], [1.5, 0.5]).is_none());
    }
    #[test]
    fn width_checks_prevent_walking_off_narrow_edges() {
        let mut g = flat();
        for i in 0..SIZE {
            for j in 0..SIZE {
                if i != 8 {
                    g.heights[i * SIZE + j] = f64::NAN;
                }
            }
        }
        assert!(Plan::choose(g, 2.5, 10).is_none());
    }
}
