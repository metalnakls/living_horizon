//! A dark figure waves from a high summit until it is noticed.
#[derive(Clone,Copy,Debug)]
pub struct Frame {pub position:[f64;3],pub yaw:f32,pub previous_yaw:f32,pub age:u32}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Step {pub active:bool,pub newly_seen:bool}
pub struct Waver {frame:Frame,called:bool}
impl Waver {
 pub fn begin(position:[f64;3],viewer:[f64;3],called:bool)->Option<Self> {
  if !position.iter().chain(viewer.iter()).all(|n|n.is_finite()){return None;}
  let yaw=(-(viewer[0]-position[0])).atan2(viewer[2]-position[2]).to_degrees() as f32;
  Some(Self{frame:Frame{position,yaw,previous_yaw:yaw,age:0},called})
 }
 pub fn tick(&mut self,viewer:[f64;3],drawn:bool,looked:bool)->Step {
  if !drawn || !viewer.iter().all(|n|n.is_finite()){return Step{active:false,newly_seen:false};}
  self.frame.age=self.frame.age.saturating_add(1);self.frame.previous_yaw=self.frame.yaw;
  self.frame.yaw=(-(viewer[0]-self.frame.position[0])).atan2(viewer[2]-self.frame.position[2]).to_degrees() as f32;
  let seen=self.frame.age>30 && looked;let near=(viewer[0]-self.frame.position[0]).hypot(viewer[2]-self.frame.position[2])<24.;
  Step{active:!seen && !near && self.frame.age<=if self.called {1800}else{600},newly_seen:seen && !self.called}
 }
 pub fn frame(&self)->Frame {self.frame}
}
/// The right arm rises after 30 ticks and waves around its shoulder.
pub fn arm_angle(age:f32)->f32 {
 if !age.is_finite() || age<=30. {return 0.;}
 let elapsed=age-30.;-(150.+22.*(elapsed*0.55).sin())*(elapsed/8.).min(1.)
}
/// Choose uniformly from the highest quarter of visible valid summits.
pub fn choose_summit(points:&[[f64;3]],visible:&[bool],roll:u32)->Option<[f64;3]> {
 if points.len()!=visible.len(){return None;}
 let mut candidates:Vec<_>=points.iter().zip(visible).filter_map(|(p,seen)|(*seen && p.iter().all(|n|n.is_finite())).then_some(*p)).collect();
 candidates.sort_by(|a,b|b[1].total_cmp(&a[1]));let count=(candidates.len()+3)/4;if count==0 {None}else{Some(candidates[roll as usize%count])}
}
#[cfg(test)] mod tests {
 use super::*;
 #[test] fn seen_after_standing_disappears_and_records_once(){let mut w=Waver::begin([80.,100.,0.],[0.,64.,0.],false).unwrap();for _ in 0..30 {let s=w.tick([0.,64.,0.],true,true);assert!(s.active&&!s.newly_seen);}let s=w.tick([0.,64.,0.],true,true);assert!(!s.active&&s.newly_seen);}
 #[test] fn near_lost_and_patience_end_it(){assert!(!Waver::begin([80.,100.,0.],[0.;3],false).unwrap().tick([57.,64.,0.],true,false).active);assert!(!Waver::begin([80.,100.,0.],[0.;3],false).unwrap().tick([0.;3],false,false).active);for (called,limit) in [(false,600),(true,1800)] {let mut w=Waver::begin([80.,100.,0.],[0.;3],called).unwrap();for _ in 0..limit{assert!(w.tick([0.;3],true,false).active);}assert!(!w.tick([0.;3],true,false).active);}}
 #[test] fn called_sight_does_not_change_daily_history(){let mut w=Waver::begin([80.,100.,0.],[0.;3],true).unwrap();for _ in 0..30 {w.tick([0.;3],true,false);}let s=w.tick([0.;3],true,true);assert!(!s.active&&!s.newly_seen);}
 #[test] fn chooses_only_the_highest_visible_quarter(){let p=[[0.,1.,0.],[0.,5.,0.],[0.,3.,0.],[0.,2.,0.],[0.,4.,0.]];assert_eq!(choose_summit(&p,&[true;5],0),Some(p[1]));assert_eq!(choose_summit(&p,&[true;5],1),Some(p[4]));assert_eq!(choose_summit(&p,&[false;5],0),None);assert_eq!(choose_summit(&p,&[],0),None);}
 #[test] fn wave_starts_after_stand_and_turns_to_player(){assert_eq!(arm_angle(30.),0.);assert!(arm_angle(38.)< -100.);let mut w=Waver::begin([80.,100.,0.],[0.;3],false).unwrap();let old=w.frame().yaw;w.tick([80.,100.,100.],true,false);assert_eq!(w.frame().previous_yaw,old);assert_eq!(w.frame().yaw,0.);}
}
