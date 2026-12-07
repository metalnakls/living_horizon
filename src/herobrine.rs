//! State for the distant white-eyed figure. Rendering and visibility are supplied by the caller.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame { pub position: [f64; 3], pub yaw: f32, pub previous_yaw: f32, pub age: u32 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step { pub active: bool, pub newly_seen: bool }
pub struct Herobrine { frame: Frame, called: bool, leave_in: Option<u32> }
impl Herobrine {
    pub fn begin(position: [f64; 3], viewer: [f64; 3], called: bool) -> Option<Self> {
        if !position.iter().chain(viewer.iter()).all(|v| v.is_finite()) { return None; }
        let yaw = (-(viewer[0] - position[0])).atan2(viewer[2] - position[2]).to_degrees() as f32;
        Some(Self { frame: Frame { position, yaw, previous_yaw: yaw, age: 0 }, called, leave_in: None })
    }
    /// `drawn` is terrain availability; `looked` includes line of sight. `roll` selects 60–100 ticks.
    pub fn tick(&mut self, viewer: [f64; 3], drawn: bool, looked: bool, roll: u32) -> Step {
        let inactive = Step { active: false, newly_seen: false };
        if !drawn || !viewer.iter().all(|v| v.is_finite()) { return inactive; }
        self.frame.age = self.frame.age.saturating_add(1);
        self.frame.previous_yaw = self.frame.yaw;
        self.frame.yaw = (-(viewer[0] - self.frame.position[0])).atan2(viewer[2] - self.frame.position[2]).to_degrees() as f32;
        let across = (viewer[0] - self.frame.position[0]).hypot(viewer[2] - self.frame.position[2]);
        if across < 24.0 || across > 600.0 || (!self.called && self.frame.age > 12000) { return inactive; }
        let newly_seen = self.leave_in.is_none() && looked;
        if newly_seen { self.leave_in = Some(60 + roll % 41); }
        let active = if let Some(left) = &mut self.leave_in { *left -= 1; *left > 0 } else { !self.called || self.frame.age <= 1800 };
        Step { active, newly_seen: newly_seen && !self.called }
    }
    pub fn frame(&self) -> Frame { self.frame }
}
#[cfg(test)] mod tests {
    use super::*;
    fn figure(called: bool) -> Herobrine { Herobrine::begin([100., 64., 0.], [0., 64., 0.], called).unwrap() }
    #[test] fn sight_records_once_and_fades_after_the_selected_delay() {
        for (roll, delay) in [(0, 60), (40, 100)] {
            let mut h = figure(false);
            let first = h.tick([0.,64.,0.], true, true, roll);
            assert!(first.active && first.newly_seen);
            for _ in 1..delay-1 { let s = h.tick([0.,64.,0.], true, true, 0); assert!(s.active && !s.newly_seen); }
            assert!(!h.tick([0.,64.,0.], true, true, 0).active);
        }
    }
    #[test] fn distance_and_drawn_ground_end_the_scene() {
        for (viewer,drawn) in [([77.,64.,0.],true), ([-501.,64.,0.],true), ([0.,64.,0.],false)] { assert!(!figure(false).tick(viewer,drawn,false,0).active); }
        assert!(figure(false).tick([76.,64.,0.],true,false,0).active);
        assert!(figure(false).tick([-500.,64.,0.],true,false,0).active);
    }
    #[test] fn unobserved_daily_and_called_scenes_expire_at_original_limits() {
        for (called, limit) in [(false,12000), (true,1800)] { let mut h=figure(called); for _ in 0..limit { assert!(h.tick([0.,64.,0.],true,false,0).active); } assert!(!h.tick([0.,64.,0.],true,false,0).active); }
    }
    #[test] fn called_scene_does_not_record_daily_sighting() {
        let mut h=figure(true); let s=h.tick([0.,64.,0.],true,true,0); assert!(s.active && !s.newly_seen);
    }
    #[test] fn turns_to_follow_viewer_and_rejects_nonfinite_positions() {
        assert!(Herobrine::begin([f64::NAN,0.,0.],[0.;3],false).is_none());
        let mut h=figure(false); let old=h.frame().yaw; h.tick([100.,64.,100.],true,false,0); assert_eq!(h.frame().previous_yaw,old); assert_eq!(h.frame().yaw,0.);
    }
}
