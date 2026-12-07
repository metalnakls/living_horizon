//! Visual-only fishing for remembered players.

/// Three open water blocks in a cardinal direction, with air over each.
pub fn shore(spot: [i32; 3], side: [i32; 2], mut water_and_air: impl FnMut([i32; 3]) -> bool) -> Option<[f64; 3]> {
    if !matches!(side, [1, 0] | [-1, 0] | [0, 1] | [0, -1]) { return None; }
    for k in 1..=3 {
        let at = [spot[0].checked_add(side[0] * k)?, spot[1].checked_sub(1)?, spot[2].checked_add(side[1] * k)?];
        if !water_and_air(at) { return None; }
    }
    Some([f64::from(spot[0]) + f64::from(side[0] * 3) + 0.5, f64::from(spot[1]) - 0.1, f64::from(spot[2]) + f64::from(side[1] * 3) + 0.5])
}

/// Fishers reserve the shoreline while walking there as well as while fishing.
pub fn available(spot: [i32; 3], occupied: &[[i32; 3]]) -> bool {
    occupied.iter().all(|other| {
        let dx = f64::from(spot[0]) - f64::from(other[0]);
        let dy = f64::from(spot[1]) - f64::from(other[1]);
        let dz = f64::from(spot[2]) - f64::from(other[2]);
        dx * dx + dy * dy + dz * dz >= 16.0 * 16.0
    })
}

/// The bobber moves a little on the surface and dips for the source's 12-tick bite.
pub fn bobber_y(water_y: f64, tick: u64, bite: i32) -> f64 {
    water_y + ((tick as f64) * 0.15).sin() * 0.03 - if bite <= 0 && bite > -12 { 0.25 } else { 0.0 }
}

/// A wake advances from three blocks away to the bobber in the final 40 ticks.
pub fn wake(water: [f64; 3], bite: i32, name: &str) -> Option<[f64; 3]> {
    if !(1..=40).contains(&bite) { return None; }
    let hash = name.encode_utf16().fold(0i32, |n,c| n.wrapping_mul(31).wrapping_add(i32::from(c)));
    let angle = f64::from(hash & 7) * std::f64::consts::PI / 4.;
    let distance = f64::from(bite) * 3. / 40.;
    Some([water[0] + angle.cos()*distance, water[1] + 0.1, water[2] + angle.sin()*distance])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shore_requires_three_open_water_blocks_and_is_overflow_safe() {
        assert_eq!(shore([4,64,5], [1,0], |_| true), Some([7.5,63.9,5.5]));
        assert_eq!(shore([4,64,5], [1,0], |p| p[0] != 6), None);
        assert_eq!(shore([4,64,5], [1,1], |_| true), None);
        assert_eq!(shore([i32::MAX,64,5], [1,0], |_| true), None);
    }
    #[test]
    fn wake_moves_toward_bobber_only_during_final_40_ticks() {
        let water = [1., 64., 2.];
        assert!(wake(water, 41, "OfflineTest").is_none());
        let a = wake(water, 40, "OfflineTest").unwrap();
        let b = wake(water, 1, "OfflineTest").unwrap();
        assert!(((a[0]-1.).hypot(a[2]-2.)-3.).abs() < 1e-9);
        assert!(((b[0]-1.).hypot(b[2]-2.)-0.075).abs() < 1e-9);
        assert!(wake(water, 0, "OfflineTest").is_none());
    }
    #[test]
    fn fishers_keep_their_distance_and_bobber_dips_only_during_bite() {
        assert!(!available([15,64,0], &[[0,64,0]]));
        assert!(available([16,64,0], &[[0,64,0]]));
        assert!((bobber_y(64., 0, 0) - 63.75).abs() < 1e-9);
        assert_eq!(bobber_y(64., 0, -12), 64.);
    }
}
