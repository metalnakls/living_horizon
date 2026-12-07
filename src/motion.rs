//! Idle pose for a visual memory when no ground path has been chosen.
/// Stable mixing for the per-entity glance sequence.
fn mix(seed: u64, counter: i64) -> i64 {
    let mut z = seed.wrapping_add((counter as u64).wrapping_mul(0x9e3779b97f4a7c15));
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    (z ^ (z >> 31)) as i64
}
fn look(seed: u64, step: i64) -> f32 {
    (mix(seed, step).rem_euclid(101) - 50) as f32 * 0.9
}
/// Head movement from Living Horizon: glance, pause, then glance elsewhere.
pub fn glance(seed: u64, tick: u64) -> f32 {
    let tick = tick as i64;
    let step = tick.div_euclid(70);
    let u = ((tick.rem_euclid(70) as f32) / 20.0).clamp(0.0, 1.0);
    let u = u * u * (3.0 - 2.0 * u);
    let a = look(seed, step - 1);
    a + (look(seed, step) - a) * u
}
/// Bring a memory's head back to its last real pose near handover.
pub fn home(distance: f64, handover: f64) -> f32 {
    let t = ((handover + 48.0 - distance) / 40.0).clamp(0.0, 1.0) as f32;
    t * t * (3.0 - 2.0 * t)
}
/// Turn by at most eight degrees across the shortest arc.
pub fn approach_degrees(current: f32, target: f32) -> f32 {
    let delta = (target - current + 180.0).rem_euclid(360.0) - 180.0;
    current + delta.clamp(-8.0, 8.0)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn glance_is_bounded_stable_and_not_synchronized() {
        assert_eq!(glance(42, 100), glance(42, 100));
        assert_ne!(glance(42, 100), glance(43, 100));
        for tick in 0..1000 {
            assert!(glance(42, tick).abs() <= 45.0);
        }
    }
    #[test]
    fn handover_and_turn_are_smooth() {
        assert_eq!(home(200.0, 100.0), 0.0);
        assert_eq!(home(100.0, 100.0), 1.0);
        assert_eq!(approach_degrees(179.0, -179.0), 181.0);
        assert_eq!(approach_degrees(0.0, 50.0), 8.0);
    }
}
