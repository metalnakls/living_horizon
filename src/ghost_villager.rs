//! A pale villager wanders a short way around a village and fades when noticed.
#[derive(Clone,Copy,Debug)]
pub struct Frame {pub position:[f64;3],pub previous:[f64;3],pub yaw:f32,pub previous_yaw:f32,pub head:f32,pub previous_head:f32,pub age:u32,pub leaving:Option<u32>,pub walked:f64,pub walking:bool}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Step {pub active:bool,pub needs_route:bool}
struct Route {direction:[f64;2],length:f64,walked:f64,heights:[f64;5]}
pub struct GhostVillager {frame:Frame,home:[f64;2],floor:f64,phase:f64,look:f32,seen:u32,staring:Option<u32>,pause:u32,route:Option<Route>,called:bool}
fn approach(current:f32,target:f32,max:f32)->f32 {current+((target-current+180.).rem_euclid(360.)-180.).clamp(-max,max)}
impl GhostVillager {
 pub fn begin(position:[f64;3],yaw:f32,pause:u32,phase:f64,called:bool)->Option<Self> {
  if !position.iter().all(|n|n.is_finite()) || !yaw.is_finite() || !phase.is_finite() || !(40..140).contains(&pause){return None;}
  let p=[position[0],position[1]+0.1,position[2]];Some(Self{frame:Frame{position:p,previous:p,yaw,previous_yaw:yaw,head:0.,previous_head:0.,age:0,leaving:None,walked:0.,walking:false},home:[p[0],p[2]],floor:position[1],phase,look:0.,seen:0,staring:None,pause,route:None,called})
 }
 /// Supply a pre-sampled path after a request. Failed paths leave a new pause.
 pub fn set_route(&mut self,direction:[f64;2],length:f64,heights:[f64;5],pause:u32)->bool {
  self.pause=pause.clamp(20,119);let x=self.frame.position[0]+direction[0]*length;let z=self.frame.position[2]+direction[1]*length;
  if self.staring.is_some() || self.frame.leaving.is_some() || !direction.iter().chain(heights.iter()).all(|n|n.is_finite()) || !length.is_finite() || (direction[0].hypot(direction[1])-1.).abs()>1e-5 || !(3. ..=10.).contains(&length) || heights.windows(2).any(|p|(p[1]-p[0]).abs()>1.) || (heights[0]-self.floor).abs()>1. || (x-self.home[0]).hypot(z-self.home[1])>24. {return false;}
  self.route=Some(Route{direction,length,walked:0.,heights});self.frame.walking=true;true
 }
 /// `ground` is Some(height) for valid loaded ground, or sampled far ground.
 pub fn tick(&mut self,viewer:[f64;3],drawn:bool,bright:bool,looked:bool,ground:impl FnOnce(f64,f64,f64)->Option<f64>)->Step {
  let gone=Step{active:false,needs_route:false};if !drawn || !viewer.iter().all(|n|n.is_finite()) || (viewer[0]-self.frame.position[0]).hypot(viewer[2]-self.frame.position[2])<20. {return gone;}
  self.frame.age=self.frame.age.saturating_add(1);self.frame.previous=self.frame.position;self.frame.previous_yaw=self.frame.yaw;self.frame.previous_head=self.frame.head;let mut needs_route=false;
  if self.staring.is_none() && self.frame.leaving.is_none() && self.frame.age>50 && looked {self.seen=self.seen.saturating_add(1);if self.seen>=30 {self.staring=Some(0);self.route=None;self.frame.walking=false;}}
  if let Some(stare)=&mut self.staring {let target=(-(viewer[0]-self.frame.position[0])).atan2(viewer[2]-self.frame.position[2]).to_degrees() as f32;self.frame.yaw=approach(self.frame.yaw,target,6.);self.frame.head=approach(self.frame.head,0.,6.);*stare+=1;if *stare>60 && self.frame.leaving.is_none(){self.frame.leaving=Some(0);}}
  else if let Some(route)=&mut self.route {let heading=(-route.direction[0]).atan2(route.direction[1]).to_degrees() as f32;let difference=(heading-self.frame.yaw+180.).rem_euclid(360.)-180.;
   if difference.abs()>10. {self.frame.yaw=approach(self.frame.yaw,heading,12.);}else {self.frame.yaw=heading;self.frame.head=approach(self.frame.head,0.,6.);let x=self.frame.position[0]+route.direction[0]*0.045;let z=self.frame.position[2]+route.direction[1]*0.045;let progress=((route.walked+0.045)/route.length).clamp(0.,1.)*4.;let i=(progress.floor() as usize).min(3);let sample=route.heights[i]+(route.heights[i+1]-route.heights[i])*(progress-i as f64);
    if route.walked>=route.length {self.route=None;self.frame.walking=false;}else if let Some(y)=ground(x,z,sample).filter(|n|n.is_finite() && (n-self.floor).abs()<=1.2) {self.frame.position[0]=x;self.frame.position[2]=z;route.walked+=0.045;self.frame.walked=route.walked;self.floor+=(y-self.floor)*0.2;}else{self.route=None;self.frame.walking=false;}}}
  else {self.pause=self.pause.saturating_sub(1);needs_route=self.pause==0 && self.frame.leaving.is_none();self.frame.head=approach(self.frame.head,self.look,4.);}
  if self.frame.leaving.is_none() && (self.frame.age>2400 || (!self.called && bright)) {self.frame.leaving=Some(0);self.route=None;self.frame.walking=false;}
  if let Some(t)=&mut self.frame.leaving {*t+=1;if *t>50 {return gone;}}
  self.frame.position[1]=self.floor+0.1+0.05*(self.frame.age as f64*0.06+self.phase).sin();Step{active:true,needs_route}
 }
 pub fn home(&self)->[f64;2] {self.home}
 pub fn floor(&self)->f64 {self.floor}
 pub fn glance(&mut self,angle:f32) {if angle.is_finite(){self.look=angle.clamp(-60.,60.);}}
 pub fn frame(&self)->Frame {self.frame}
}
pub fn opacity(age:f32,leaving:Option<u32>,partial:f32)->f32 {let shown=(age/50.).clamp(0.,1.);leaving.map_or(shown,|t|shown.min((1.-(t as f32+partial.clamp(0.,1.))/50.).clamp(0.,1.)))}
#[cfg(test)] mod tests {
 use super::*;
 fn figure()->GhostVillager {GhostVillager::begin([80.,64.,0.],0.,40,0.,false).unwrap()}
 #[test] fn route_waits_turns_and_stops_on_bad_ground(){let mut g=figure();for _ in 0..39 {assert!(!g.tick([0.;3],true,false,false,|_,_,y|Some(y)).needs_route);}assert!(g.tick([0.;3],true,false,false,|_,_,y|Some(y)).needs_route);assert!(g.set_route([1.,0.],3.,[64.;5],20));for _ in 0..8 {g.tick([0.;3],true,false,false,|_,_,y|Some(y));}assert!(g.frame().position[0]>80.);g.tick([0.;3],true,false,false,|_,_,_|None);assert!(!g.frame().walking);}
 #[test] fn notice_then_stare_and_fade(){let mut g=figure();for _ in 0..50 {assert!(g.tick([0.;3],true,false,true,|_,_,y|Some(y)).active);}for _ in 0..30 {assert!(g.tick([0.;3],true,false,true,|_,_,y|Some(y)).active);}for _ in 0..60 {assert!(g.tick([0.;3],true,false,false,|_,_,y|Some(y)).active);}assert!(g.frame().leaving.is_some());for _ in 0..49 {assert!(g.tick([0.;3],true,false,false,|_,_,y|Some(y)).active);}assert!(!g.tick([0.;3],true,false,false,|_,_,y|Some(y)).active);}
 #[test] fn dawn_fades_while_near_and_undrawn_end_now(){let mut g=figure();assert!(g.tick([0.;3],true,true,false,|_,_,y|Some(y)).active);assert_eq!(g.frame().leaving,Some(1));assert!(!figure().tick([61.,0.,0.],true,false,false,|_,_,y|Some(y)).active);assert!(!figure().tick([0.;3],false,false,false,|_,_,y|Some(y)).active);}
 #[test] fn path_bounds_and_opacity(){let mut g=figure();assert!(!g.set_route([1.,0.],3.,[64.,64.,66.,64.,64.],20));assert!(!g.set_route([1.,0.],11.,[64.;5],20));assert_eq!(opacity(25.,None,0.),0.5);assert_eq!(opacity(100.,Some(25),0.),0.5);}
}
