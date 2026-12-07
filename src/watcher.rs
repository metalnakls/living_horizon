//! A distant observer watches through a spyglass while the player does.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Frame {pub position:[f64;3],pub yaw:f32,pub pitch:f32,pub raised:bool,pub age:u32}
#[derive(Default)]
pub struct Session {idle:u32,far:u32,rolled:bool}
impl Session {
 /// A single one-in-four chance after sixty ticks of looking far in a scoping session.
 pub fn tick(&mut self,scoping:bool,looking_far:bool,quiet:bool,roll:u32)->bool {self.idle=self.idle.saturating_add(1);if !scoping{self.far=0;self.rolled=false;return false;}if looking_far{self.far=self.far.saturating_add(1);}if self.far>60 && !self.rolled && quiet && self.idle>6000 {self.rolled=true;if roll%4==0 {self.idle=0;return true;}}false}
}
fn finite(p:[f64;3])->bool {p.iter().all(|n|n.is_finite())}
/// The spyglass projection; `fraction` is 0.6 when selecting a spot and 1 while watching.
pub fn in_scope(eye:[f64;3],forward:[f64;3],yaw_degrees:f64,point:[f64;3],fov:f64,aspect:f64,fraction:f64)->bool {
 if !finite(eye)||!finite(forward)||!finite(point)||!yaw_degrees.is_finite()||!fov.is_finite()||!(0. ..180.).contains(&fov)||!aspect.is_finite()||aspect<=0.||!fraction.is_finite()||fraction<=0. {return false;}
 let len=forward.iter().map(|n|n*n).sum::<f64>().sqrt();if len<=1e-12{return false;}let f=forward.map(|n|n/len);let yaw=yaw_degrees.to_radians();let right=[yaw.cos(),0.,yaw.sin()];let up=[f[1]*right[2]-f[2]*right[1],f[2]*right[0]-f[0]*right[2],f[0]*right[1]-f[1]*right[0]];let ulen=up.iter().map(|n|n*n).sum::<f64>().sqrt();if ulen<=1e-12{return false;}let up=up.map(|n|n/ulen);let to=[point[0]-eye[0],point[1]-eye[1],point[2]-eye[2]];let dot=|v:[f64;3]|(0..3).map(|i|to[i]*v[i]).sum::<f64>();let depth=dot(f);if depth<=0.{return false;}let high=(fov*0.1/2.).to_radians();let wide=(high.tan()*aspect).atan();dot(right).abs()<=depth*(wide*fraction).min(1.5).tan() && dot(up).abs()<=depth*(high*fraction).min(1.5).tan()
}
fn face(position:[f64;3],viewer_eye:[f64;3],raised:bool)->(f32,f32) {let dx=viewer_eye[0]-position[0];let dz=viewer_eye[2]-position[2];let across=dx.hypot(dz);let yaw=(-dx).atan2(dz).to_degrees() as f32;let pitch=if raised {(-(viewer_eye[1]-(position[1]+1.62)).atan2(across)).to_degrees() as f32}else{0.};(yaw,pitch)}
pub struct Watcher {frame:Frame,called:bool,scoped:bool,seen:bool,unseen:u32,unscoped:u32,phase:u32}
impl Watcher {
 pub fn begin(position:[f64;3],viewer_eye:[f64;3],called:bool,roll:u32)->Option<Self> {if !finite(position)||!finite(viewer_eye){return None;}let (yaw,pitch)=face(position,viewer_eye,true);Some(Self{frame:Frame{position,yaw,pitch,raised:true,age:0},called,scoped:false,seen:false,unseen:0,unscoped:0,phase:60+roll%100})}
 pub fn frame(&self)->Frame {self.frame}
 /// A seen watcher leaves after six missed scope ticks or immediately on lowering the spyglass.
 pub fn tick(&mut self,viewer:[f64;3],viewer_eye:[f64;3],drawn:bool,scoping:bool,in_view:bool,in_sight:bool,roll:u32)->bool {
  if !finite(viewer)||!finite(viewer_eye)||!drawn{return false;}self.frame.age=self.frame.age.saturating_add(1);let distance=(viewer[0]-self.frame.position[0]).hypot(viewer[2]-self.frame.position[2]);if distance<48.||self.frame.age>2400{return false;}
  if scoping{self.scoped=true;}else if self.scoped || {self.unscoped=self.unscoped.saturating_add(1);self.unscoped>400}{return false;}
  if scoping {if in_view && in_sight {self.seen=true;self.unseen=0;}else if self.seen {self.unseen=self.unseen.saturating_add(1);if self.unseen>5{return false;}}}
  self.phase=self.phase.saturating_sub(1);if self.phase==0 {self.frame.raised=!self.frame.raised;self.phase=if self.frame.raised {60+roll%100}else{30+roll%70};}
  let (yaw,pitch)=face(self.frame.position,viewer_eye,self.frame.raised);self.frame.yaw=yaw;self.frame.pitch=pitch;true
 }
 pub fn called(&self)->bool {self.called}
}
/// The original rejects views pitched above the horizon by more than twenty degrees.
pub fn looking_far(pitch:f32,hit_distance:Option<f64>)->bool {pitch.is_finite() && pitch>=-20. && hit_distance.is_none_or(|d|d.is_finite() && d>80.)}
#[cfg(test)] mod tests {
 use super::*;
 #[test] fn one_roll_per_long_far_scope(){let mut s=Session::default();for _ in 0..6000{assert!(!s.tick(false,false,true,0));}for _ in 0..60{assert!(!s.tick(true,true,true,0));}assert!(s.tick(true,true,true,0));for _ in 0..100{assert!(!s.tick(true,true,true,0));}s.tick(false,false,true,0);for _ in 0..6000{s.tick(false,false,true,0);}for _ in 0..60{assert!(!s.tick(true,true,true,1));}assert!(!s.tick(true,true,true,1));assert!(!s.tick(true,true,true,0));}
 #[test] fn spyglass_view_is_narrow_and_requires_positive_depth(){let eye=[0.;3];let f=[0.,0.,1.];assert!(in_scope(eye,f,0.,[0.,0.,100.],70.,16./9.,1.));assert!(!in_scope(eye,f,0.,[20.,0.,100.],70.,16./9.,1.));assert!(!in_scope(eye,f,0.,[0.,0.,-100.],70.,16./9.,1.));assert!(in_scope(eye,f,0.,[9.,0.,100.],70.,16./9.,1.));assert!(!in_scope(eye,f,0.,[9.,0.,100.],70.,16./9.,0.6));}
 #[test] fn watcher_waits_and_leaves_on_lower_or_lost_view(){let mut w=Watcher::begin([100.,64.,0.],[0.,65.62,0.],false,0).unwrap();for _ in 0..20{assert!(w.tick([0.,64.,0.],[0.,65.62,0.],true,true,true,true,0));}for _ in 0..5{assert!(w.tick([0.,64.,0.],[0.,65.62,0.],true,true,false,false,0));}assert!(!w.tick([0.,64.,0.],[0.,65.62,0.],true,true,false,false,0));let mut w=Watcher::begin([100.,64.,0.],[0.,65.62,0.],false,0).unwrap();assert!(w.tick([0.,64.,0.],[0.,65.62,0.],true,true,true,true,0));assert!(!w.tick([0.,64.,0.],[0.,65.62,0.],true,false,false,false,0));}
 #[test] fn raising_and_lowering_phase_and_called_patience(){let mut w=Watcher::begin([100.,64.,0.],[0.,65.62,0.],true,0).unwrap();for _ in 0..59{assert!(w.tick([0.,64.,0.],[0.,65.62,0.],true,false,false,false,0));assert!(w.frame().raised);}assert!(w.tick([0.,64.,0.],[0.,65.62,0.],true,false,false,false,0));assert!(!w.frame().raised);for _ in 0..30{assert!(w.tick([0.,64.,0.],[0.,65.62,0.],true,false,false,false,0));}assert!(w.frame().raised);}
 #[test] fn looking_far_filters_near_obstructions_and_sky(){assert!(looking_far(0.,None));assert!(looking_far(-20.,Some(81.)));assert!(!looking_far(-20.1,None));assert!(!looking_far(0.,Some(80.)));assert!(!looking_far(0.,Some(f64::NAN)));}
}
