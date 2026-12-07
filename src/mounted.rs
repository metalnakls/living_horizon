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
/// A visual airborne mount drifts through loaded, clear space near its saved home.
#[derive(Clone)]
pub struct AirMount {
    home:[f64;3], yaw:f32, target:Option<[f64;3]>, retry:u64, random:u64,
}
impl AirMount {
    pub fn new(home:[f64;3],yaw:f32,seed:u64,tick:u64)->Self {
        Self {home,yaw,target:None,retry:tick.saturating_add(40+seed%100),random:seed}
    }
    fn unit(&mut self)->f64 {
        self.random=self.random.wrapping_add(0x9e3779b97f4a7c15);
        let mut z=self.random; z=(z^(z>>30)).wrapping_mul(0xbf58476d1ce4e5b9);z=(z^(z>>27)).wrapping_mul(0x94d049bb133111eb);z^=z>>31;
        (z>>11) as f64/((1u64<<53) as f64)
    }
    pub fn needs_target(&self,tick:u64)->bool { self.target.is_none() && tick>=self.retry }
    pub fn step(&mut self,rider:[f64;3],seat:[f64;3],tick:u64,roam:f64,allow_plan:bool,
        mut clear:impl FnMut([f64;3],[f64;3])->bool)->Option<Step> {
        if !roam.is_finite() || roam<0. || !self.yaw.is_finite() || !self.home.iter().chain(rider.iter()).chain(seat.iter()).all(|n|n.is_finite()) { return None; }
        let current=boats::mount_position(rider,seat,self.yaw);
        let reach=roam.min(24.);
        if self.target.is_some_and(|t|(t[0]-self.home[0]).hypot(t[2]-self.home[2])>reach) {
            self.target=None; self.retry=tick;
        }
        if self.needs_target(tick) && allow_plan {
            if reach>=4. {
                for _ in 0..8 {
                    let angle=self.unit()*std::f64::consts::TAU; let distance=4.+self.unit()*(reach-4.);
                    let target=[self.home[0]+angle.cos()*distance,self.home[1]+(self.unit()*2.-1.)*4.,self.home[2]+angle.sin()*distance];
                    let delta: [f64;3]=std::array::from_fn(|i|target[i]-current[i]);let length=delta.iter().map(|n|n*n).sum::<f64>().sqrt();
                    if length<4. || !length.is_finite() {continue}
                    let steps=length.ceil() as usize;
                    if (1..=steps).all(|n| {let p=std::array::from_fn(|i|current[i]+delta[i]*n as f64/steps as f64);clear(p,rider_position(p,seat,self.yaw))}) {self.target=Some(target);break;}
                }
            }
            if self.target.is_none() {let delay=100+(self.unit()*100.) as u64;self.retry=tick.saturating_add(delay);}
        }
        let target=self.target?;let d:[f64;3]=std::array::from_fn(|i|target[i]-current[i]);let length=d.iter().map(|n|n*n).sum::<f64>().sqrt();
        if length<1e-9 {self.target=None;self.retry=tick.saturating_add(160+(self.unit()*400.) as u64);return None;}
        let fraction=(0.06/length).min(1.);let next=std::array::from_fn(|i|current[i]+d[i]*fraction);
        let desired=(-d[0]).atan2(d[2]).to_degrees() as f32;let turn=(desired-self.yaw+180.).rem_euclid(360.)-180.;
        let yaw=(self.yaw+turn.clamp(-10.,10.)+180.).rem_euclid(360.)-180.;let next_rider=rider_position(next,seat,yaw);
        if !clear(next,next_rider) {self.target=None;self.retry=tick.saturating_add(100+(self.unit()*200.) as u64);return None;}
        self.yaw=yaw;if fraction>=1. {self.target=None;self.retry=tick.saturating_add(160+(self.unit()*400.) as u64);}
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
 #[test] fn air_mount_moves_within_home_and_stops_if_blocked() {
  let home=[0.,80.,0.];let seat=[0.,-1.,0.];let mut a=AirMount::new(home,0.,5,0);let mut rider=rider_position(home,seat,0.);
  assert!(a.step(rider,seat,0,20.,true,|_,_|true).is_none());
  let step=a.step(rider,seat,200,20.,true,|_,_|true).unwrap();assert!((step.mount[0].powi(2)+(step.mount[2]).powi(2)).sqrt()<=20.);assert!((step.mount[1]-home[1]).abs()<=4.);rider=step.rider;
  assert!(a.step(rider,seat,201,20.,true,|_,_|false).is_none());assert!(!a.needs_target(202));
 }
 #[test] fn reduced_roam_cancels_an_outside_destination() {
  let home=[0.,80.,0.];let mut a=AirMount::new(home,0.,5,0);let first=a.step(home,[0.;3],200,20.,true,|_,_|true).unwrap();
  assert!(a.step(first.rider,[0.;3],201,1.,false,|_,_|true).is_none());assert!(a.needs_target(201));
 }
 #[test] fn air_mount_stays_bounded_over_a_long_run_with_a_rotated_seat() {
  let home=[12.,90.,-7.];let seat=[0.6,-1.2,0.3];let mut mount=AirMount::new(home,170.,99,0);let mut rider=rider_position(home,seat,170.);let mut yaw=170.;let mut moves=0;
  for tick in 0..5000 {
   let previous=boats::mount_position(rider,seat,yaw);
   if let Some(step)=mount.step(rider,seat,tick,18.,true,|_,_|true) {
    let distance=(0..3).map(|i|(step.mount[i]-previous[i]).powi(2)).sum::<f64>().sqrt();
    let turn=(step.yaw-yaw+180.).rem_euclid(360.)-180.;
    assert!(distance<=0.0600001);assert!(turn.abs()<=10.0001);
    assert!((step.mount[0]-home[0]).hypot(step.mount[2]-home[2])<=18.000001);
    assert!((step.mount[1]-home[1]).abs()<=4.000001);
    for i in 0..3 {assert!((boats::mount_position(step.rider,seat,step.yaw)[i]-step.mount[i]).abs()<1e-8);}
    rider=step.rider;yaw=step.yaw;moves+=1;
   }
  }
  assert!(moves>1000);
 }
 #[test] fn air_target_search_respects_budget_and_rechecks_the_path() {
  let home=[0.,80.,0.];let mut mount=AirMount::new(home,0.,42,0);let mut probes=0;
  assert!(mount.step(home,[0.;3],200,24.,false,|_,_|{probes+=1;true}).is_none());assert_eq!(probes,0);
  assert!(mount.step(home,[0.;3],200,24.,true,|m,_|{probes+=1;(m[0]-home[0]).hypot(m[2]-home[2])<2.}).is_none());
  assert!(probes>8 && probes<=400);assert!(!mount.needs_target(201));
 }
 #[test] fn air_mount_refuses_unloaded_path_and_too_small_roam() {
  let home=[0.,80.,0.];let mut a=AirMount::new(home,0.,42,0);assert!(a.step(home,[0.;3],200,3.,true,|_,_|true).is_none());
  let mut b=AirMount::new(home,0.,42,0);assert!(b.step(home,[0.;3],200,20.,true,|_,_|false).is_none());
 }
 #[test] fn rejects_unbounded_or_nonfinite_motion() {
  let home=[0.5,64.,0.5];let mut m=GroundMount::new(home,0.);let plan=Plan::choose(Ground{origin:home,heights:[64.;289]},0.9,42).unwrap();m.set_plan(Some(plan),0);
  assert!(m.step(home,[0.;3],1,f64::NAN,|_|true,|_|true).is_none());
 }
}
