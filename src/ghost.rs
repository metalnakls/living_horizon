//! A pale figure walks a short dry route, looks back and disappears.
const PACE:f64=0.045;
#[derive(Clone,Copy,Debug)]
pub struct Frame {pub position:[f64;3],pub previous:[f64;3],pub yaw:f32,pub previous_yaw:f32,pub age:u32,pub walking:bool}
pub struct Ghost {position:[f64;3],previous:[f64;3],direction:[f64;2],floor:f64,heights:[f64;5],length:f64,walk:u32,walked:f64,age:u32,yaw:f32,previous_yaw:f32,phase:f64,seen:bool}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Step {pub active:bool,pub newly_seen:bool}
impl Ghost {
 pub fn begin(start:[f64;3],direction:[f64;2],heights:[f64;5],walk:u32,phase:f64)->Option<Self> {
  let length=direction[0].hypot(direction[1]);if !start.iter().chain(direction.iter()).chain(heights.iter()).all(|n|n.is_finite()) || !phase.is_finite() || (length-1.).abs()>1e-5 || !(160..=259).contains(&walk) || heights.windows(2).any(|w|(w[1]-w[0]).abs()>3.) {return None;}
  let yaw=(-direction[0]).atan2(direction[1]).to_degrees() as f32;let position=[start[0],heights[0]+0.2,start[2]];Some(Self{position,previous:position,direction,floor:heights[0],heights,length:walk as f64*PACE,walk,walked:0.,age:0,yaw,previous_yaw:yaw,phase,seen:false})
 }
 /// `ground` rechecks the next step when loaded, or uses the sampled far route when unknown.
 pub fn tick(&mut self,viewer:[f64;3],ground:impl FnOnce(f64,f64,f64)->Option<f64>,looked:bool,drawn:bool)->Step {
  if !viewer.iter().all(|n|n.is_finite()) || !drawn || (viewer[0]-self.position[0]).hypot(viewer[2]-self.position[2])<10. {return Step{active:false,newly_seen:false};}
  self.age=self.age.saturating_add(1);self.previous=self.position;self.previous_yaw=self.yaw;
  if self.age<=self.walk {let x=self.position[0]+self.direction[0]*PACE;let z=self.position[2]+self.direction[1]*PACE;let progress=((self.walked+PACE)/self.length*4.).clamp(0.,4.);let index=(progress.floor() as usize).min(3);let t=progress-index as f64;let sampled=self.heights[index]+(self.heights[index+1]-self.heights[index])*t;
   if let Some(y)=ground(x,z,sampled).filter(|n|n.is_finite()) {self.position[0]=x;self.position[2]=z;self.walked+=PACE;self.floor+=(y-self.floor)*0.15;}else{self.walk=self.age;}
  }else{let target=(-(viewer[0]-self.position[0])).atan2(viewer[2]-self.position[2]).to_degrees() as f32;let difference=(target-self.yaw+180.).rem_euclid(360.)-180.;self.yaw+=difference.clamp(-9.,9.);}
  self.position[1]=self.floor+0.2+0.08*(self.age as f64*0.08+self.phase).sin();let newly_seen=looked&&!self.seen;self.seen|=looked;Step{active:self.age<=self.walk.saturating_add(50),newly_seen}
 }
 pub fn frame(&self)->Frame {Frame{position:self.position,previous:self.previous,yaw:self.yaw,previous_yaw:self.previous_yaw,age:self.age,walking:self.age<=self.walk}}
}
/// A look within the original angular cone; the caller checks block visibility separately.
pub fn looked_at(eye:[f64;3],direction:[f64;3],target:[f64;3])->bool {
 if !eye.iter().chain(direction.iter()).chain(target.iter()).all(|n|n.is_finite()){return false;}let to=[target[0]-eye[0],target[1]-eye[1],target[2]-eye[2]];let distance=(to.iter().map(|n|n*n).sum::<f64>()).sqrt();let length=(direction.iter().map(|n|n*n).sum::<f64>()).sqrt();if distance<=0. || (length-1.).abs()>1e-5{return false;}let cone=(3f64.atan2(distance)).max(1f64.to_radians());direction.iter().zip(to).map(|(a,b)|a*b).sum::<f64>()/distance>cone.cos()
}
#[cfg(test)] mod tests {
 use super::*;
 #[test] fn walks_stares_and_disappears(){let mut g=Ghost::begin([30.,64.,0.],[1.,0.],[64.;5],160,0.).unwrap();for _ in 0..160 {assert!(g.tick([0.,64.,0.],|_,_,y|Some(y),false,true).active);}assert!((g.frame().position[0]-37.2).abs()<1e-6);for _ in 0..50 {assert!(g.tick([0.,64.,0.],|_,_,y|Some(y),false,true).active);}assert!(!g.tick([0.,64.,0.],|_,_,y|Some(y),false,true).active);}
 #[test] fn near_player_or_unavailable_ground_changes_behavior(){let mut g=Ghost::begin([30.,64.,0.],[1.,0.],[64.;5],160,0.).unwrap();assert!(g.tick([0.,64.,0.],|_,_,_|None,false,true).active);let x=g.frame().position[0];g.tick([0.,64.,0.],|_,_,y|Some(y),false,true);assert_eq!(g.frame().position[0],x);assert!(!g.tick([30.,64.,0.],|_,_,y|Some(y),false,true).active);}
 #[test] fn seeing_is_reported_once_and_look_cone_is_bounded(){let mut g=Ghost::begin([30.,64.,0.],[1.,0.],[64.;5],160,0.).unwrap();assert!(g.tick([0.,64.,0.],|_,_,y|Some(y),true,true).newly_seen);assert!(!g.tick([0.,64.,0.],|_,_,y|Some(y),true,true).newly_seen);assert!(looked_at([0.;3],[1.,0.,0.],[100.,1.,0.]));assert!(!looked_at([0.;3],[1.,0.,0.],[100.,10.,0.]));}
}
