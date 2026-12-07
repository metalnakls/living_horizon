//! A pale boat drifts over open water, then sinks and fades after being watched.
#[derive(Clone,Copy,Debug)]
pub struct Frame {pub position:[f64;3],pub previous:[f64;3],pub yaw:f32,pub previous_yaw:f32,pub age:u32,pub leaving:Option<u32>}
pub struct GhostBoat {frame:Frame,surface:f64,direction:[f64;2],turn:f32,seen:u32,called:bool}
impl GhostBoat {
 pub fn begin(position:[f64;3],direction:[f64;2],yaw:f32,turn:f32,called:bool)->Option<Self> {
  if !position.iter().chain(direction.iter()).all(|n|n.is_finite()) || !yaw.is_finite() || !turn.is_finite() || (direction[0].hypot(direction[1])-1.).abs()>1e-5 || !(0.05..=0.15).contains(&turn.abs()) {return None;}
  let surface=position[1]-0.1;let p=[position[0],surface,position[2]];Some(Self{frame:Frame{position:p,previous:p,yaw,previous_yaw:yaw,age:0,leaving:None},surface,direction,turn,seen:0,called})
 }
 /// `water` accepts an unloaded column when it is unknown, as in the original.
 pub fn tick(&mut self,viewer:[f64;3],drawn:bool,bright:bool,looked:bool,water:impl FnOnce(f64,f64)->bool)->bool {
  if !drawn || !viewer.iter().all(|n|n.is_finite()) || (!self.called && bright) {return false;}
  self.frame.age=self.frame.age.saturating_add(1);self.frame.previous=self.frame.position;self.frame.previous_yaw=self.frame.yaw;
  let x=self.frame.position[0]+self.direction[0]*0.012;let z=self.frame.position[2]+self.direction[1]*0.012;if water(x,z){self.frame.position[0]=x;self.frame.position[2]=z;}
  self.frame.yaw+=self.turn;if self.frame.leaving.is_none() && looked {self.seen=self.seen.saturating_add(1);if self.seen>=60 {self.frame.leaving=Some(0);}}
  if self.frame.leaving.is_none() && self.frame.age>3600 {self.frame.leaving=Some(0);}
  let sinking=self.frame.leaving.unwrap_or(0) as f64/80.;self.frame.position[1]=self.surface+0.04*(self.frame.age as f64*0.05).sin()-0.5*sinking;
  if let Some(t)=&mut self.frame.leaving {*t+=1;if *t>80{return false;}}
  (viewer[0]-self.frame.position[0]).hypot(viewer[2]-self.frame.position[2])>=28.
 }
 pub fn frame(&self)->Frame {self.frame}
}
pub fn opacity(leaving:Option<u32>,partial:f32)->f32 {match leaving {None=>1.,Some(t)=>(1.-(t as f32+partial.clamp(0.,1.))/80.).clamp(0.,1.)}}
#[cfg(test)] mod tests {
 use super::*;
 fn boat()->GhostBoat {GhostBoat::begin([80.,64.,0.],[1.,0.],0.,0.1,false).unwrap()}
 #[test] fn drifts_and_stops_at_land(){let mut b=boat();for _ in 0..100 {assert!(b.tick([0.;3],true,false,false,|_,_|true));}assert!((b.frame().position[0]-81.2).abs()<1e-8);let x=b.frame().position[0];b.tick([0.;3],true,false,false,|_,_|false);assert_eq!(b.frame().position[0],x);}
 #[test] fn seen_ticks_accumulate_then_sink_and_fade(){let mut b=boat();for _ in 0..59 {assert!(b.tick([0.;3],true,false,true,|_,_|true));b.tick([0.;3],true,false,false,|_,_|true);}assert!(b.frame().leaving.is_none());assert!(b.tick([0.;3],true,false,true,|_,_|true));assert_eq!(b.frame().leaving,Some(1));let y=b.frame().position[1];for _ in 0..79 {assert!(b.tick([0.;3],true,false,false,|_,_|true));}assert!(b.frame().position[1]<y-0.4);assert!(!b.tick([0.;3],true,false,false,|_,_|true));}
 #[test] fn near_daylight_and_undrawn_end_the_scene(){assert!(!boat().tick([53.,0.,0.],true,false,false,|_,_|true));assert!(!boat().tick([0.;3],true,true,false,|_,_|true));assert!(!boat().tick([0.;3],false,false,false,|_,_|true));}
 #[test] fn called_scene_can_remain_in_daylight(){let mut b=GhostBoat::begin([80.,64.,0.],[1.,0.],0.,-0.1,true).unwrap();assert!(b.tick([0.;3],true,true,false,|_,_|true));}
 #[test] fn fade_is_bounded_and_invalid_inputs_are_rejected(){assert_eq!(opacity(None,0.),1.);assert_eq!(opacity(Some(40),0.),0.5);assert_eq!(opacity(Some(80),0.),0.);assert!(GhostBoat::begin([f64::NAN,0.,0.],[1.,0.],0.,0.1,false).is_none());}
}
