//! A saucer crosses the sky, pauses and leaves along a new heading.
use crate::ufo::UfoFrame;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Phase {Cruise,Hover,Away}
pub struct Pass {position:[f64;3],previous:[f64;3],direction:[f64;2],away:[f64;3],stop:f64,travelled:f64,speed:f64,hover_y:f64,hover_ticks:u32,timer:u32,age:u32,heading:f32,tilt:f32,phase:Phase}
impl Pass {
 /// The arguments are drawn once so the scene is deterministic after it starts.
 pub fn begin(viewer:[f64;3],sea_level:f64,look:f64,ahead:f64,side:f64,height:f64,stop_offset:f64,hover_ticks:u32,turn:f64,up:f64)->Option<Self> {
  if !viewer.iter().all(|n|n.is_finite()) || ![sea_level,look,ahead,side,height,stop_offset,turn,up].iter().all(|n|n.is_finite()) || !matches!(side,-1.0|1.0) || !(0.08..=0.20).contains(&up) {return None;}
  let forward=[-look.sin(),look.cos()];let direction=[-forward[1]*side,forward[0]*side];let position=[viewer[0]+forward[0]*ahead-direction[0]*650.,viewer[1].max(sea_level)+height,viewer[2]+forward[1]*ahead-direction[1]*650.];let nx=direction[0]*turn.cos()-direction[1]*turn.sin();let nz=direction[0]*turn.sin()+direction[1]*turn.cos();let len=(1.+up*up).sqrt();let heading=(-direction[0]).atan2(direction[1]).to_degrees() as f32;
  Some(Self{position,previous:position,direction,away:[nx/len,up/len,nz/len],stop:(650.+stop_offset).max(0.),travelled:0.,speed:0.,hover_y:position[1],hover_ticks:hover_ticks.clamp(40,79),timer:0,age:0,heading,tilt:14.,phase:Phase::Cruise})
 }
 pub fn tick(&mut self,viewer:[f64;3],pixels_per_radian:f64)->bool {
  if !viewer.iter().all(|n|n.is_finite()) || !pixels_per_radian.is_finite() || pixels_per_radian<=0. {return false;}
  self.age=self.age.saturating_add(1);self.previous=self.position;
  match self.phase {
   Phase::Cruise=>{let step=((self.stop-self.travelled)*0.12).clamp(0.1,3.5);self.travelled+=step;self.position[0]+=self.direction[0]*step;self.position[2]+=self.direction[1]*step;self.tilt=(14.*step/3.5) as f32;if self.stop-self.travelled<0.5 {self.phase=Phase::Hover;self.timer=self.hover_ticks;self.hover_y=self.position[1];}}
   Phase::Hover=>{self.position[1]=self.hover_y+0.6*(self.age as f64*0.2).sin();self.tilt=0.;self.timer=self.timer.saturating_sub(1);if self.timer==0 {self.heading=(-self.away[0]).atan2(self.away[2]).to_degrees() as f32;self.speed=0.2;self.timer=0;self.phase=Phase::Away;}}
   Phase::Away=>{self.speed=(self.speed+0.03).min(4.);for i in 0..3 {self.position[i]+=self.away[i]*self.speed;}self.tilt=(self.tilt+0.5).min(20.);self.timer=self.timer.saturating_add(1);let distance=((0..3).map(|i|(self.position[i]-viewer[i]).powi(2)).sum::<f64>()).sqrt();if self.timer>6000 || (distance>0. && 14./distance*pixels_per_radian<1.) {return false;}}
  }true
 }
 pub fn frame(&self)->UfoFrame {UfoFrame{previous:self.previous,position:self.position,ground:self.position,cow_y:0.,cow_visible:false,beam:0.,spin:(self.age as f32*9.)%360.,tilt:self.tilt,heading:self.heading}}
}
#[cfg(test)] mod tests {
 use super::*;
 #[test] fn crosses_brakes_hovers_and_departures_change_direction(){let mut p=Pass::begin([0.,64.,0.],63.,0.,250.,1.,130.,0.,40,0.8,0.1).unwrap();let start=p.position;for _ in 0..400 {assert!(p.tick([0.,64.,0.],1000.));if p.phase==Phase::Hover {break;}}assert_eq!(p.phase,Phase::Hover);assert!((p.position[0]-start[0]).abs()>600.);let hover=p.position;for _ in 0..40 {assert!(p.tick([0.,64.,0.],1000.));}assert_eq!(p.phase,Phase::Away);for _ in 0..30 {assert!(p.tick([0.,64.,0.],1000.));}assert!(p.position[1]>hover[1]);assert!((p.position[2]-hover[2]).abs()>1.);}
 #[test] fn invalid_parameters_are_rejected(){assert!(Pass::begin([f64::NAN,0.,0.],63.,0.,200.,1.,110.,0.,40,0.4,0.1).is_none());assert!(Pass::begin([0.;3],63.,0.,200.,0.,110.,0.,40,0.4,0.1).is_none());}
}
