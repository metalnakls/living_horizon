//! Safe visual movement of a rider and a ground mount.
use crate::{boats, paths::Plan, resting::Resting};

#[derive(Clone)]
pub struct GroundMount {
    life: Resting,
    pub yaw: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct Step { pub mount: [f64; 3], pub rider: [f64; 3], pub yaw: f32 }

/// The inverse of `mount_position`: mount-local seat coordinates rotate with the mount.
pub fn rider_position(mount: [f64;3], seat: [f64;3], yaw: f32) -> [f64;3] {
    let (sin,cos)=f64::from(yaw).to_radians().sin_cos();
    [mount[0]+seat[0]*cos-seat[2]*sin,mount[1]+seat[1],mount[2]+seat[2]*cos+seat[0]*sin]
}
impl GroundMount {
    pub fn new(home: [f64;3], yaw:f32) -> Self { Self { life:Resting::new(home), yaw } }
    pub fn home(&self) -> [f64;3] { self.life.anchor }
    pub fn needs_plan(&self,tick:u64) -> bool { self.life.needs_plan(tick) }
    pub fn set_plan(&mut self, plan:Option<Plan>, tick:u64) { self.life.set_plan(plan,tick); }
    pub fn step(&mut self, rider:[f64;3],seat:[f64;3],tick:u64,roam:f64,
        mut safe_mount:impl FnMut([f64;3])->bool, mut safe_rider:impl FnMut([f64;3])->bool) -> Option<Step> {
        if !roam.is_finite() || roam<0. || !self.yaw.is_finite() || !rider.iter().chain(seat.iter()).all(|n|n.is_finite()) { return None; }
        let current=boats::mount_position(rider,seat,self.yaw);
        let (next,target,_) = self.life.next(current,tick)?;
        let turn=(target-self.yaw+180.).rem_euclid(360.)-180.;
        let yaw=(self.yaw+turn.clamp(-10.,10.)+180.).rem_euclid(360.)-180.;
        let next_rider=rider_position(next,seat,yaw);
        if (next[0]-self.life.anchor[0]).hypot(next[2]-self.life.anchor[2])>roam || !safe_mount(next) || !safe_rider(next_rider) {
            self.life.set_plan(None,tick); return None;
        }
        self.yaw=yaw;
        Some(Step {mount:next,rider:next_rider,yaw})
    }
}
#[cfg(test)]
mod tests {
 use super::*;
 use crate::paths::Ground;
 #[test] fn seat_rotation_round_trips_for_multiple_headings() {
  for yaw in [0.,45.,90.,180.,270.] {let mount=[3.,64.,-7.];let seat=[0.35,1.5,-0.4];let rider=rider_position(mount,seat,yaw);let got=boats::mount_position(rider,seat,yaw);for i in 0..3 {assert!((got[i]-mount[i]).abs()<1e-10);}}
 }
 #[test] fn both_bodies_must_fit_and_a_blocked_step_cancels_the_route() {
  let home=[0.5,64.,0.5];let plan=Plan::choose(Ground{origin:home,heights:[64.;289]},0.9,42).unwrap();let mut m=GroundMount::new(home,0.);m.set_plan(Some(plan),0);
  let seat=[0.,1.4,0.];let rider=rider_position(home,seat,0.);let first=m.step(rider,seat,1,50.,|_|true,|_|true).unwrap();assert!((first.yaw).abs()<=10.);
  assert!(m.step(first.rider,seat,2,50.,|_|true,|_|false).is_none());assert!(m.step(first.rider,seat,3,50.,|_|true,|_|true).is_none());
 }
 #[test] fn rejects_unbounded_or_nonfinite_motion() {
  let home=[0.5,64.,0.5];let mut m=GroundMount::new(home,0.);let plan=Plan::choose(Ground{origin:home,heights:[64.;289]},0.9,42).unwrap();m.set_plan(Some(plan),0);
  assert!(m.step(home,[0.;3],1,f64::NAN,|_|true,|_|true).is_none());
 }
}
