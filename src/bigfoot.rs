//! A distant forest figure follows a sampled path and vanishes behind cover.
const PACE:f64=0.075;
#[derive(Clone,Copy,Debug)]
pub struct Frame {pub position:[f64;3],pub previous:[f64;3],pub yaw:f32,pub head_yaw:f32,pub previous_head_yaw:f32,pub age:u32}
pub struct Bigfoot {frame:Frame,direction:[f64;2],heights:[f64;7],sight:[bool;7],walk:u32,walked:f64,seen:u32,hidden:u32}
impl Bigfoot {
 pub fn begin(start:[f64;3],direction:[f64;2],heights:[f64;7],sight:[bool;7],walk:u32)->Option<Self> {
  if !start.iter().chain(direction.iter()).chain(heights.iter()).all(|n|n.is_finite()) || (direction[0].hypot(direction[1])-1.).abs()>1e-5 || !(220..=319).contains(&walk) || heights.windows(2).any(|p|(p[1]-p[0]).abs()>4.) {return None;}
  let position=[start[0],heights[0],start[2]];let yaw=(-direction[0]).atan2(direction[1]).to_degrees() as f32;
  Some(Self{frame:Frame{position,previous:position,yaw,head_yaw:0.,previous_head_yaw:0.,age:0},direction,heights,sight,walk,walked:0.,seen:0,hidden:0})
 }
 /// `ground` is a live loaded column, or None to use the sampled route.
 /// `sight` is live visibility, or None to use the sampled far route.
 pub fn tick(&mut self,viewer:[f64;3],drawn:bool,ground:impl FnOnce(f64,f64)->Option<f64>,sight:impl FnOnce([f64;3])->Option<bool>)->bool {
  if !drawn || !viewer.iter().all(|n|n.is_finite()) {return false;}
  self.frame.age=self.frame.age.saturating_add(1);self.frame.previous=self.frame.position;self.frame.previous_head_yaw=self.frame.head_yaw;
  self.frame.position[0]+=self.direction[0]*PACE;self.frame.position[2]+=self.direction[1]*PACE;self.walked+=PACE;
  let progress=(self.walked/(self.walk as f64*PACE)).clamp(0.,1.)*6.;let index=(progress.floor() as usize).min(5);let t=progress-index as f64;
  let sampled=self.heights[index]+(self.heights[index+1]-self.heights[index])*t;
  let floor=ground(self.frame.position[0],self.frame.position[2]).filter(|n|n.is_finite()).unwrap_or(sampled);self.frame.position[1]+=(floor-self.frame.position[1])*0.3;
  let target=(-(viewer[0]-self.frame.position[0])).atan2(viewer[2]-self.frame.position[2]).to_degrees() as f32;
  let relative=(target-self.frame.yaw+180.).rem_euclid(360.)-180.;let look_at=self.walk*2/5;
  let wanted=if self.frame.age>look_at && self.frame.age<look_at+40 {relative.clamp(-100.,100.)} else {0.};self.frame.head_yaw+=(wanted-self.frame.head_yaw).clamp(-8.,8.);
  let visible=sight(self.frame.position).unwrap_or(self.sight[(progress.round() as usize).min(6)]);
  if visible {self.seen=self.seen.saturating_add(1);self.hidden=0;}else{self.hidden=self.hidden.saturating_add(1);}
  let gone=self.hidden>=4 && (self.seen>=40 || self.frame.age>self.walk);
  !gone && self.frame.age<=self.walk+400 && (viewer[0]-self.frame.position[0]).hypot(viewer[2]-self.frame.position[2])>=18.
 }
 pub fn frame(&self)->Frame {self.frame}
}
/// Maximize sky and block channels independently over feet and head probes.
pub fn packed_light(samples:[u8;3])->u32 {
 let sky=samples.iter().map(|v|v>>4).max().unwrap_or(0);
 let block=samples.iter().map(|v|v&15).max().unwrap_or(0);
 u32::from(sky)*16 | (u32::from(block)*16)<<8
}
pub fn forest(name:&str)->bool {let name=name.to_ascii_lowercase();["forest","taiga","jungle","wood","grove","pale_garden"].iter().any(|part|name.contains(part))}
/// Prefer a far route, then one hidden at its start, with two visible later samples.
pub fn choose_route(distances:&[f64],sights:&[[bool;7]],roll:u32)->Option<usize> {
 if distances.len()!=sights.len(){return None;}let mut best=None;let mut candidates=Vec::new();
 for (i,(distance,sight)) in distances.iter().zip(sights).enumerate() {if !distance.is_finite() || sight[1..].iter().filter(|v|**v).count()<2 {continue;}let rank=u8::from(*distance>=80.)*2+u8::from(!sight[0]);
  if best.is_none_or(|old|rank>old){best=Some(rank);candidates.clear();}if best==Some(rank){candidates.push(i);}}
 if candidates.is_empty(){None}else{Some(candidates[roll as usize%candidates.len()])}
}
#[cfg(test)] mod tests {
 use super::*;
 fn figure()->Bigfoot {Bigfoot::begin([80.,64.,0.],[1.,0.],[64.;7],[true;7],220).unwrap()}
 #[test] fn walks_and_vanishes_only_after_sustained_cover(){let mut b=figure();for _ in 0..40 {assert!(b.tick([0.,64.,0.],true,|_,_|Some(64.),|_|Some(true)));}let x=b.frame().position[0];assert!((x-83.).abs()<1e-8);for _ in 0..3{assert!(b.tick([0.,64.,0.],true,|_,_|None,|_|Some(false)));}assert!(!b.tick([0.,64.,0.],true,|_,_|None,|_|Some(false)));}
 #[test] fn combines_independent_sky_and_block_probes(){assert_eq!(packed_light([0xf0,0x04,0xa9]),0x90f0);assert_eq!(packed_light([0;3]),0);assert_eq!(packed_light([0xff;3]),0xf0f0);}
 #[test] fn near_and_undrawn_end_the_scene(){assert!(!figure().tick([70.,64.,0.],true,|_,_|None,|_|None));assert!(!figure().tick([0.;3],false,|_,_|None,|_|None));}
 #[test] fn route_ranking_prefers_far_and_hidden_start(){let visible=[true;7];let mut hidden=visible;hidden[0]=false;assert_eq!(choose_route(&[50.,100.,100.],&[hidden,visible,hidden],0),Some(2));assert_eq!(choose_route(&[50.],&[[false;7]],0),None);}
 #[test] fn invalid_routes_and_forest_names(){assert!(Bigfoot::begin([0.;3],[1.,0.],[0.,0.,0.,5.,0.,0.,0.],[true;7],220).is_none());assert!(forest("minecraft:old_growth_pine_taiga"));assert!(forest("minecraft:pale_garden"));assert!(!forest("minecraft:plains"));}
 #[test] fn turns_head_then_returns(){let mut b=figure();for _ in 0..100 {assert!(b.tick([80.,64.,100.],true,|_,_|None,|_|Some(true)));}assert!(b.frame().head_yaw.abs()>0.);for _ in 0..45 {assert!(b.tick([80.,64.,100.],true,|_,_|None,|_|Some(true)));}assert_eq!(b.frame().head_yaw,0.);}
}
