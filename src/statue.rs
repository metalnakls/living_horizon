//! A statue advances only when both its old and new positions are off screen.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Frame {pub position:[f64;3],pub yaw:f32,pub pose:u8,pub side:f32,pub age:u32,pub moves:u32}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Step {pub active:bool,pub plan:bool,pub moved:bool}
pub struct Statue {frame:Frame,seen:u32,shown:bool,next:Option<[f64;3]>,planning:bool}
fn finite(p:[f64;3])->bool {p.iter().all(|n|n.is_finite())}
fn yaw(from:[f64;3],to:[f64;3])->f32 {(-(to[0]-from[0])).atan2(to[2]-from[2]).to_degrees() as f32}
/// View cone from the original: vertical field of view, aspect ratio and eight-degree margin.
pub fn on_screen(eye:[f64;3],forward:[f64;3],yaw_degrees:f64,point:[f64;3],vertical_fov:f64,aspect:f64)->bool {
 if !finite(eye)||!finite(forward)||!finite(point)||!yaw_degrees.is_finite()||!vertical_fov.is_finite()||!(0. ..180.).contains(&vertical_fov)||!aspect.is_finite()||aspect<=0. {return false;}
 let length=forward.iter().map(|n|n*n).sum::<f64>().sqrt();if length<=1e-12{return false;}let f=forward.map(|n|n/length);let a=yaw_degrees.to_radians();let right=[a.cos(),0.,a.sin()];let up=[f[1]*right[2]-f[2]*right[1],f[2]*right[0]-f[0]*right[2],f[0]*right[1]-f[1]*right[0]];let ulen=up.iter().map(|n|n*n).sum::<f64>().sqrt();if ulen<=1e-12{return false;}let up=up.map(|n|n/ulen);let to=[point[0]-eye[0],point[1]-eye[1],point[2]-eye[2]];let dot=|v:[f64;3]|(0..3).map(|i|to[i]*v[i]).sum::<f64>();let depth=dot(f);if depth<=0. {return false;}let half=(vertical_fov/2.).to_radians();let high=(half+8f64.to_radians()).min(1.5);let wide=((half.tan()*aspect).atan()+8f64.to_radians()).min(1.5);dot(right).abs()<=depth*wide.tan() && dot(up).abs()<=depth*high.tan()
}
impl Statue {
 pub fn begin(position:[f64;3],viewer:[f64;3])->Option<Self> {if !finite(position)||!finite(viewer){return None;}Some(Self{frame:Frame{position,yaw:yaw(position,viewer),pose:0,side:1.,age:0,moves:0},seen:0,shown:false,next:None,planning:false})}
 pub fn frame(&self)->Frame {self.frame}
 pub fn next(&self)->Option<[f64;3]> {self.next}
 /// Complete the current terrain and sight search; no candidate means change stance in place.
 pub fn planned(&mut self,candidate:Option<[f64;3]>)->bool {if !self.planning{return false;}let next=candidate.unwrap_or(self.frame.position);if !finite(next)||(next[1]-self.frame.position[1]).abs()>8. {return false;}self.next=Some(next);self.planning=false;true}
 pub fn tick(&mut self,viewer:[f64;3],drawn:bool,on_screen:bool,in_sight:bool,next_on_screen:bool,pose_roll:u32,side_roll:bool)->Step {
  let gone=Step{active:false,plan:false,moved:false};if !finite(viewer)||!drawn{return gone;}self.frame.age=self.frame.age.saturating_add(1);let distance=(viewer[0]-self.frame.position[0]).hypot(viewer[2]-self.frame.position[2]);if distance<16.||self.frame.age>12000{return gone;}
  let mut plan=false;if on_screen {if in_sight {self.seen=self.seen.saturating_add(1);}}else if self.shown && self.seen>=10 {if distance<24. {return gone;}self.seen=0;self.next=None;self.planning=true;plan=true;}self.shown=on_screen;
  let mut moved=false;if !on_screen && !next_on_screen {if let Some(next)=self.next.take(){self.frame.position=next;self.frame.yaw=yaw(next,viewer);let candidate=1+(pose_roll%6) as u8;self.frame.pose=if candidate==self.frame.pose {1+candidate%6}else{candidate};self.frame.side=if side_roll {1.}else{-1.};self.frame.moves=self.frame.moves.saturating_add(1);moved=true;}}
  Step{active:true,plan,moved}
 }
}
/// The original seven fixed body/head stances: bow, body turn and crouch.
pub fn stance(pose:u8)->Option<(f32,f32,bool)> {[(0.,0.,false),(35.,0.,false),(-25.,0.,false),(0.,50.,false),(20.,0.,true),(0.,40.,true),(10.,35.,false)].get(pose as usize).copied()}
#[cfg(test)] mod tests {
 use super::*;
 fn statue()->Statue {Statue::begin([100.,64.,0.],[0.,64.,0.]).unwrap()}
 fn tick(s:&mut Statue,viewer:[f64;3],screen:bool,sight:bool,next_screen:bool)->Step{s.tick(viewer,true,screen,sight,next_screen,0,true)}
 #[test] fn only_moves_after_being_seen_then_away(){let mut s=statue();for _ in 0..9{assert!(!tick(&mut s,[0.,64.,0.],true,true,false).plan);}assert!(!tick(&mut s,[0.,64.,0.],false,true,false).plan);for _ in 0..10{tick(&mut s,[0.,64.,0.],true,true,false);}assert!(tick(&mut s,[0.,64.,0.],false,true,false).plan);assert!(s.planned(Some([92.,64.,0.])));assert!(!tick(&mut s,[0.,64.,0.],false,true,true).moved);assert!(tick(&mut s,[0.,64.,0.],false,true,false).moved);assert_eq!(s.frame().position,[92.,64.,0.]);}
 #[test] fn occluded_does_not_count_and_close_ends_on_look_away(){let mut s=statue();for _ in 0..20 {tick(&mut s,[0.,64.,0.],true,false,false);}assert!(!tick(&mut s,[0.,64.,0.],false,true,false).plan);let mut s=Statue::begin([22.,64.,0.],[0.,64.,0.]).unwrap();for _ in 0..10{tick(&mut s,[0.,64.,0.],true,true,false);}assert!(!tick(&mut s,[0.,64.,0.],false,true,false).active);assert!(!tick(&mut statue(),[85.,64.,0.],true,true,false).active);}
 #[test] fn empty_plan_changes_pose_and_invalid_height_does_not_teleport(){let mut s=statue();for _ in 0..10{tick(&mut s,[0.,64.,0.],true,true,false);}tick(&mut s,[0.,64.,0.],false,true,false);assert!(!s.planned(Some([90.,73.,0.])));assert!(s.planned(None));assert!(tick(&mut s,[0.,64.,0.],false,true,false).moved);assert_ne!(s.frame().pose,0);assert_eq!(s.frame().position,[100.,64.,0.]);}
 #[test] fn view_projection_rejects_behind_and_off_screen(){let f=[0.,0.,1.];assert!(on_screen([0.;3],f,0.,[0.,0.,10.],70.,16./9.));assert!(!on_screen([0.;3],f,0.,[0.,0.,-10.],70.,16./9.));assert!(!on_screen([0.;3],f,0.,[100.,0.,10.],70.,16./9.));assert!(!on_screen([0.;3],f,0.,[0.,100.,10.],70.,16./9.));assert!(!on_screen([0.;3],f,0.,[0.,0.,10.],70.,0.));}
 #[test] fn correct_stances_and_lifetime(){assert_eq!(stance(4),Some((20.,0.,true)));assert_eq!(stance(7),None);let mut s=statue();for _ in 0..12000 {assert!(tick(&mut s,[0.,64.,0.],true,false,false).active);}assert!(!tick(&mut s,[0.,64.,0.],true,false,false).active);}
}
