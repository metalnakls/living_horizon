//! Distant figure ranges. Zero means no configured limit.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub mobs: f64,
    pub entities: f64,
    pub players: f64,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            mobs: 512.,
            entities: 4000.,
            players: 4000.,
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Visibility {
    pub mobs: bool,
    pub entities: bool,
    pub players: bool,
}
impl Default for Visibility {
    fn default() -> Self {
        Self {
            mobs: true,
            entities: true,
            players: true,
        }
    }
}
pub fn within(distance_squared: f64, limit: f64) -> bool {
    distance_squared.is_finite()
        && distance_squared >= 0.0
        && (limit == 0.0 || distance_squared <= limit * limit)
}
/// The last slider step means all available offline figures.
pub fn offline_limit(value: f64) -> usize {
    if !value.is_finite() {
        return 256;
    }
    if value >= 1001.0 {
        usize::MAX
    } else {
        value.clamp(0.0, 1000.0).round() as usize
    }
}

/// Keep the nearest figures, using the name to break equal-distance ties.
pub fn nearest<T>(figures: &mut Vec<(f64, &str, T)>, limit: usize) {
    figures.retain(|(distance, _, _)| distance.is_finite() && *distance >= 0.0);
    figures.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(b.1)));
    figures.truncate(limit);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn offline_limit_has_original_default_and_unlimited_step() {
        assert_eq!(offline_limit(0.), 0);
        assert_eq!(offline_limit(256.), 256);
        assert_eq!(offline_limit(1000.), 1000);
        assert_eq!(offline_limit(1001.), usize::MAX);
        assert_eq!(offline_limit(f64::NAN), 256);
    }
    #[test]
    fn selects_nearest_and_breaks_ties_by_name() {
        let mut items = vec![
            (25., "far", 4),
            (4., "z", 2),
            (f64::NAN, "bad", 0),
            (4., "a", 1),
            (1., "near", 3),
        ];
        nearest(&mut items, 3);
        assert_eq!(
            items
                .into_iter()
                .map(|(_, name, _)| name)
                .collect::<Vec<_>>(),
            ["near", "a", "z"]
        );
        let mut empty = vec![(1., "one", ())];
        nearest(&mut empty, 0);
        assert!(empty.is_empty());
    }
    #[test]
    fn default_ranges_and_unlimited() {
        let d = Limits::default();
        assert_eq!((d.mobs, d.entities, d.players), (512., 4000., 4000.));
        assert!(within(512. * 512., d.mobs));
        assert!(!within(513. * 513., d.mobs));
        assert!(within(1e12, 0.));
        assert!(!within(f64::NAN, 0.));
    }
}
