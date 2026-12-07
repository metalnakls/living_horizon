//! A remembered pet sits in the distance, then runs away when noticed.
#[derive(Clone,Copy,Debug)]
pub struct Candidate {pub id:[i32;4],pub owner:Option<[i32;4]>,pub seen_at_ms:u64,pub pet:bool}
/// A natural encounter needs a pet owned by this player and unseen for a full game day.
pub fn choose(candidates:&[Candidate],owner:[i32;4],now_ms:u64,called:bool,roll:u64)->Option<[i32;4]> {
    let owned:Vec<_>=candidates.iter().filter(|c|c.pet && c.owner==Some(owner)).collect();
    let lost:Vec<_>=owned.iter().copied().filter(|c|c.seen_at_ms>0 && now_ms.checked_sub(c.seen_at_ms).is_some_and(|age|age>1_200_000)).collect();
    let pool=if !lost.is_empty(){lost}else if called{owned}else{Vec::new()};
    (!pool.is_empty()).then(||pool[(roll as usize)%pool.len()].id)
}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Frame {pub position:[f64;3],pub previous:[f64;3],pub yaw:f32,pub previous_yaw:f32,pub head:f32,pub previous_head:f32,pub running:bool,pub age:u32}
pub struct Pet {frame:Frame,seen:u32,fleeing:Option<u32>,direction:[f64;2],called:bool}
fn finite(p:[f64;3])->bool {p.iter().all(|n|n.is_finite())}
fn wrap(a:f32)->f32 {(a+180.).rem_euclid(360.)-180.}
fn toward(from:[f64;3],to:[f64;3])->f32 {((to[2]-from[2]).atan2(to[0]-from[0]).to_degrees() as f32)-90.}
impl Pet {
 pub fn begin(position:[f64;3],viewer:[f64;3],called:bool)->Option<Self> {if !finite(position)||!finite(viewer){return None;}let yaw=toward(position,viewer);Some(Self{frame:Frame{position,previous:position,yaw,previous_yaw:yaw,head:yaw,previous_head:yaw,running:false,age:0},seen:0,fleeing:None,direction:[0.;2],called})}
 pub fn frame(&self)->Frame {self.frame}
 /// `ground` is consulted only for loaded terrain; `hidden` is authoritative only when known.
 pub fn tick(&mut self,viewer:[f64;3],drawn:bool,bright:bool,looked:bool,hidden:bool,turn:f64,mut ground:impl FnMut(f64,f64)->Option<f64>)->bool {
  if !finite(viewer)||!drawn||(!self.called&&bright){return false;}let p=self.frame.position;let across=(p[0]-viewer[0]).hypot(p[2]-viewer[2]);self.frame.age=self.frame.age.saturating_add(1);if self.frame.age>3600||across<12.{return false;}
  self.frame.previous=p;self.frame.previous_yaw=self.frame.yaw;self.frame.previous_head=self.frame.head;
  if self.fleeing.is_none(){if looked {self.seen=self.seen.saturating_add(1);}if across<48.||self.seen>=40 {let a=(p[0]-viewer[0]).atan2(p[2]-viewer[2])+turn.clamp(-0.5,0.5);self.direction=[a.sin(),a.cos()];self.fleeing=Some(0);self.frame.running=true;}}
  if let Some(t)=&mut self.fleeing {self.frame.position[0]+=self.direction[0]*0.3;self.frame.position[2]+=self.direction[1]*0.3;if let Some(y)=ground(self.frame.position[0],self.frame.position[2]).filter(|n|n.is_finite()){self.frame.position[1]=y;}let yaw=(-self.direction[0]).atan2(self.direction[1]).to_degrees() as f32;self.frame.yaw=yaw;self.frame.head=yaw;*t+=1;return *t<=120 && !(*t>10 && hidden);}
  let target=toward(p,viewer);let diff=wrap(target-self.frame.yaw);if diff.abs()>50. {self.frame.yaw+=diff.clamp(-3.,3.);}self.frame.head+=wrap(target-self.frame.head).clamp(-8.,8.);self.frame.head=self.frame.yaw+wrap(self.frame.head-self.frame.yaw).clamp(-50.,50.);true
 }
}
#[cfg(test)] mod tests {
 use super::*;
 fn c(id:i32,seen:u64,owner:Option<[i32;4]>,pet:bool)->Candidate{Candidate{id:[id;4],owner,seen_at_ms:seen,pet}}
 #[test] fn owner_and_elapsed_time_are_required(){let owner=[1;4];let now=2_000_000;let c=[c(1,0,Some(owner),true),c(2,800_000,Some(owner),true),c(3,799_999,Some(owner),true),c(4,1,Some([2;4]),true),c(5,1,Some(owner),false)];assert_eq!(choose(&c,owner,now,false,0),Some([3;4]));assert_eq!(choose(&c,owner,100,false,0),None);assert_eq!(choose(&c[..2],owner,now,true,0),Some([1;4]));}
 #[test] fn sight_accumulates_and_pet_runs_away(){let mut p=Pet::begin([100.,64.,0.],[0.,64.,0.],false).unwrap();for i in 0..39{assert!(p.tick([0.,64.,0.],true,false,true,false,0.,|_,_|None));assert!(!p.frame().running,"{i}");}assert!(p.tick([0.,64.,0.],true,false,true,false,0.,|_,_|Some(65.)));let f=p.frame();assert!(f.running&&f.position[0]>100.&&f.position[1]==65.);}
 #[test] fn hidden_run_and_dawn_end_the_scene(){let mut p=Pet::begin([45.,64.,0.],[0.,64.,0.],false).unwrap();for _ in 0..10{assert!(p.tick([0.,64.,0.],true,false,false,true,0.,|_,_|None));}assert!(!p.tick([0.,64.,0.],true,false,false,true,0.,|_,_|None));let mut p=Pet::begin([100.,64.,0.],[0.,64.,0.],false).unwrap();assert!(!p.tick([0.;3],true,true,false,false,0.,|_,_|None));}
 #[test] fn close_and_unavailable_terrain_end_scene(){let mut p=Pet::begin([100.,64.,0.],[0.,64.,0.],false).unwrap();assert!(!p.tick([90.,64.,0.],true,false,false,false,0.,|_,_|None));let mut p=Pet::begin([100.,64.,0.],[0.,64.,0.],true).unwrap();assert!(!p.tick([0.;3],false,false,false,false,0.,|_,_|None));}
 #[test] fn sightings_accumulate_and_run_expires_after_120_ticks(){let mut p=Pet::begin([100.,64.,0.],[0.,64.,0.],false).unwrap();for _ in 0..39 {assert!(p.tick([0.,64.,0.],true,false,true,false,0.,|_,_|None));assert!(p.tick([0.,64.,0.],true,false,false,false,0.,|_,_|None));}assert!(p.tick([0.,64.,0.],true,false,true,false,0.,|_,_|None));for _ in 0..119 {assert!(p.tick([0.,64.,0.],true,false,false,false,0.,|_,_|None));}assert!(!p.tick([0.,64.,0.],true,false,false,false,0.,|_,_|None));}
 #[test] fn seated_head_and_body_turn_at_different_rates(){let mut p=Pet::begin([100.,64.,0.],[0.,64.,0.],false).unwrap();let initial=p.frame();assert!(p.tick([100.,64.,100.],true,false,false,false,0.,|_,_|None));let f=p.frame();assert!((f.yaw-initial.yaw).abs()<=3.01);assert!((f.head-initial.head).abs()<=8.01);assert!(wrap(f.head-f.yaw).abs()<=50.01);assert_eq!(f.position,initial.position);}
 #[test] fn called_pet_ignores_daylight(){let mut p=Pet::begin([100.,64.,0.],[0.,64.,0.],true).unwrap();assert!(p.tick([0.,64.,0.],true,true,false,false,0.,|_,_|None));}
}
