//! Visual potion-like effects for offline players in hazardous blocks.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Swirl { FireResistance, WaterBreathing }

/// Fire takes precedence when a body touches both hazards. Water is measured at the eye.
pub fn swirl(in_fire: bool, eye_y: f64, water_y: i32, water_height: Option<f32>) -> Option<Swirl> {
    if in_fire { return Some(Swirl::FireResistance); }
    let h = water_height?;
    (eye_y.is_finite() && h.is_finite() && h > 0. && eye_y >= f64::from(water_y) && eye_y < f64::from(water_y)+f64::from(h)).then_some(Swirl::WaterBreathing)
}
impl Swirl {
    pub fn rgba(self) -> [f32;4] { match self {
        Self::FireResistance => [1.,153./255.,0.,1.],
        Self::WaterBreathing => [152./255.,218./255.,192./255.,1.],
    }}
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn fire_wins_and_water_requires_the_eye_below_the_surface() {
        assert_eq!(swirl(true,64.5,64,Some(0.9)),Some(Swirl::FireResistance));
        assert_eq!(swirl(false,64.5,64,Some(0.9)),Some(Swirl::WaterBreathing));
        assert_eq!(swirl(false,64.9,64,Some(0.8)),None);
        assert_eq!(swirl(false,64.5,64,None),None);
        assert_eq!(swirl(false,f64::NAN,64,Some(1.)),None);
    }
    #[test] fn colors_match_original_potions() {
        assert_eq!(Swirl::FireResistance.rgba(),[1.,0.6,0.,1.]);
        assert_eq!(Swirl::WaterBreathing.rgba(),[152./255.,218./255.,192./255.,1.]);
    }
}
