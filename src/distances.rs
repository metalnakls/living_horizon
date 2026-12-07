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
#[cfg(test)]
mod tests {
    use super::*;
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
