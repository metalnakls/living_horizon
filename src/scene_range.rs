//! Whether a rare figure stands on the near terrain or within the far view.
/// The transition band avoids figures floating where near and far terrain meet.
pub fn drawn(across:f64, near:f64, far:f64, loaded:bool)->bool {
    if !across.is_finite() || !near.is_finite() || !far.is_finite() || across<0. || near<0. || far<0. {return false;}
    if across <= (near-16.).max(0.) {return loaded;}
    across >= near+16. && across <= far
}
#[cfg(test)] mod tests {
 use super::*;
 #[test] fn near_needs_loaded_terrain(){assert!(drawn(100.,128.,512.,true));assert!(!drawn(100.,128.,512.,false));}
 #[test] fn gap_and_far_limit_match_the_terrain_boundary(){assert!(drawn(112.,128.,512.,true));assert!(!drawn(113.,128.,512.,true));assert!(!drawn(143.,128.,512.,true));assert!(drawn(144.,128.,512.,false));assert!(drawn(512.,128.,512.,false));assert!(!drawn(513.,128.,512.,true));}
 #[test] fn no_far_renderer_and_invalid_inputs_never_draw_far_figures(){assert!(!drawn(144.,128.,128.,true));assert!(!drawn(f64::NAN,128.,512.,true));assert!(!drawn(100.,-1.,512.,true));}
}
