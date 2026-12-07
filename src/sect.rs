//! The campfire gathering: notice, turn, approach and depart.
const RING:f64=2.6;
fn yaw(from:[f64;3],to:[f64;3])->f32 {(-(to[0]-from[0])).atan2(to[2]-from[2]).to_degrees() as f32}
fn wrap(a:f32)->f32 {(a+180.).rem_euclid(360.)-180.}
fn approach(a:f32,b:f32,step:f32)->f32 {a+wrap(b-a).clamp(-step,step)}
/// A terrain sample. `open` means dry exposed ground excluding ice and leaves.
#[derive(Clone,Copy,Debug)]
pub struct Column {pub height:f64,pub open:bool}
/// Four surrounding columns must be dry and within a block of the open center.
/// Missing approach heights inherit the preceding one, as in the original encounter.
pub fn site(center:Option<Column>,ring:[Option<Column>;4],along:[Option<f64>;5],feet:f64)->Option<[f64;7]> {
 let center=center?;if !center.open || !center.height.is_finite() || !feet.is_finite(){return None;}
 if ring.into_iter().any(|c|c.is_none_or(|v|!v.open || !v.height.is_finite() || (v.height-center.height).abs()>1.)){return None;}
 let mut result=[center.height;7];for i in 0..5 {result[i+1]=along[i].filter(|v|v.is_finite()).unwrap_or(result[i]);}result[6]=feet;Some(result)
}
/// A visible head or chest keeps a figure visible; both must be blocked to hide it.
pub fn combined_sight(head:Option<bool>,chest:Option<bool>)->Option<bool> {match (head,chest){(Some(true),_)|(_,Some(true))=>Some(true),(Some(false),Some(false))=>Some(false),_=>None}}
/// A delayed ray belongs only to the same scene and nearby observer and figure.
pub fn sight_current(generation:u64,current:u64,started:u64,now:u64,eye:[f64;3],current_eye:[f64;3],person:[f64;3],current_person:[f64;3])->bool {
 let distance=|a:[f64;3],b:[f64;3]|(0..3).map(|i|(a[i]-b[i]).powi(2)).sum::<f64>();generation==current && now>=started && now-started<=40 && distance(eye,current_eye)<=4. && distance(person,current_person)<=4.
}
#[derive(Clone,Copy,Debug)]
pub struct Person {pub position:[f64;3],pub previous:[f64;3],pub body:f32,pub previous_body:f32,pub head:f32,pub previous_head:f32,pub standing:bool,pub gone:bool,pub walked:u32,pub hidden:u32,pub offset:f32,pub turn_at:u32,pub stand_at:u32}
#[derive(Clone,Copy,Debug)]
pub struct Member {pub angle:f64,pub ground:f64,pub offset:f32,pub turn_at:u32,pub stand_at:u32}
pub struct Sect {pub fire:[f64;3],pub people:Vec<Person>,pub running:bool,pub noticed:bool,pub scattering:bool,pub fire_on:bool,pub age:u32,called:bool,looked:u32,since_notice:u32,since_scatter:u32,empty_for:u32,to:[f64;2],heights:[f64;7]}
impl Sect {
 pub fn begin(fire:[f64;3],to:[f64;2],heights:[f64;7],members:&[Member],running:bool,called:bool)->Option<Self> {
  if !(6..=8).contains(&members.len()) || !fire.iter().chain(to.iter()).chain(heights.iter()).all(|v|v.is_finite()) || members.iter().any(|m|!m.angle.is_finite() || !m.ground.is_finite() || !m.offset.is_finite() || m.offset.abs()>20.) {return None;}
  let people=members.iter().enumerate().map(|(i,m)|{let p=[fire[0]+m.angle.cos()*RING,m.ground,fire[2]+m.angle.sin()*RING];let direction=yaw(p,fire);Person{position:p,previous:p,body:direction,previous_body:direction,head:direction,previous_head:direction,standing:i==0,gone:false,walked:0,hidden:0,offset:m.offset,turn_at:m.turn_at,stand_at:m.stand_at}}).collect();
  Some(Self{fire,people,running,noticed:false,scattering:false,fire_on:true,age:0,called,looked:0,since_notice:0,since_scatter:0,empty_for:0,to,heights})
 }
 /// Apply a completed distant head/chest visibility sample. Unknown leaves the previous count unchanged.
 pub fn apply_sight(&mut self,index:usize,seen:Option<bool>) {if let Some(p)=self.people.get_mut(index).filter(|p|!p.gone && p.walked>=132){match seen {Some(true)=>p.hidden=0,Some(false)=>p.hidden=p.hidden.saturating_add(4),None=>{}}}}
 /// `seen` reports head/chest visibility when sampled; unknown does not count as hidden.
 pub fn tick(&mut self,viewer:[f64;3],bright:bool,scoping:bool,aimed:bool,fire_drawn:bool,mut drawn:impl FnMut([f64;3])->bool,mut ground:impl FnMut(f64,f64)->Option<f64>,mut seen:impl FnMut(usize,[f64;3])->Option<bool>)->bool {
  if !viewer.iter().all(|v|v.is_finite()){return false;}self.age=self.age.saturating_add(1);
  let distance=(viewer[0]-self.fire[0]).hypot(viewer[2]-self.fire[2]);
  if !self.scattering && (distance<60. || !fire_drawn){return false;}if self.fire_on && (distance<60. || !fire_drawn){self.fire_on=false;}
  if !self.noticed && scoping && aimed {self.looked+=1;self.noticed=self.looked>=6;}
  if self.noticed && !self.scattering && !scoping {self.scattering=true;}
  let over=(!self.called && bright) || (!self.scattering && self.age>14000) || (self.scattering && self.since_scatter>1200);
  if over {self.fire_on=self.fire_on && self.scattering && !bright;}
  if self.noticed {self.since_notice=self.since_notice.saturating_add(1);}if self.scattering {self.since_scatter=self.since_scatter.saturating_add(1);}
  let dx=self.to[0]-self.fire[0];let dz=self.to[1]-self.fire[2];let len=dx*dx+dz*dz;let mut left=0;
  for (i,p) in self.people.iter_mut().enumerate(){if p.gone{continue;}p.previous=p.position;p.previous_body=p.body;p.previous_head=p.head;
   if self.scattering {
    if self.age%4==0 && p.walked>=132 {match seen(i,p.position){Some(true)=>p.hidden=0,Some(false)=>p.hidden=p.hidden.saturating_add(4),None=>{}}}
    if self.since_scatter>=p.stand_at {if !p.standing {p.standing=true;}else{let target=yaw(p.position,viewer)+p.offset;p.body=approach(p.body,target,6.);p.head=p.body;let a=f64::from(p.body).to_radians();let pace=if self.running {0.28}else{0.16};p.position[0]-=a.sin()*pace;p.position[2]+=a.cos()*pace;p.walked=p.walked.saturating_add(1);
      let t=if len<=0. {0.}else{(((p.position[0]-self.fire[0])*dx+(p.position[2]-self.fire[2])*dz)/len).clamp(0.,1.)};let f=t*6.;let k=(f.floor() as usize).min(5);let fallback=self.heights[k]+(self.heights[k+1]-self.heights[k])*(f-k as f64);let y=ground(p.position[0],p.position[2]).filter(|v|v.is_finite()).unwrap_or(fallback);p.position[1]+=(y-p.position[1])*0.3;}}
   }else if self.noticed {let target=yaw(p.position,viewer);if self.since_notice>p.turn_at {p.body=approach(p.body,target,3.);}let wanted=p.body+wrap(target-p.body).clamp(-80.,80.);p.head=approach(p.head,wanted,5.);}
   let near=self.scattering && (viewer[0]-p.position[0]).hypot(viewer[2]-p.position[2])<40.;if over || near || (p.walked>=140 && p.hidden>=6) || !drawn(p.position){p.gone=true;}else{left+=1;}
  }
  if left==0 {self.empty_for=self.empty_for.saturating_add(1);if !self.fire_on || self.empty_for>1200{return false;}}true
 }
}
#[cfg(test)] mod tests {
 use super::*;
 fn group()->Sect {let m:Vec<_>=(0..6).map(|i|Member{angle:i as f64*std::f64::consts::TAU/6.,ground:64.,offset:0.,turn_at:if i==0 {0}else{10},stand_at:if i==0{0}else{4}}).collect();Sect::begin([100.,64.,0.],[0.,0.],[64.;7],&m,false,false).unwrap()}
 fn tick(s:&mut Sect,scope:bool,aim:bool,bright:bool,seen:Option<bool>)->bool{s.tick([0.,64.,0.],bright,scope,aim,true,|_|true,|_,_|Some(64.),|_,_|seen)}
 #[test] fn spyglass_notices_then_stands_and_approaches(){let mut s=group();for _ in 0..5 {assert!(tick(&mut s,true,true,false,Some(true)));assert!(!s.noticed);}tick(&mut s,true,true,false,Some(true));assert!(s.noticed);for _ in 0..40 {tick(&mut s,true,false,false,Some(true));}assert!(!s.scattering);tick(&mut s,false,false,false,Some(true));assert!(s.scattering);for _ in 0..50 {tick(&mut s,false,false,false,Some(true));}assert!(s.people.iter().all(|p|p.standing && p.walked>0));assert!(s.people.iter().all(|p|p.position[0]<103.));}
 #[test] fn proximity_dawn_and_unknown_visibility(){let mut s=group();assert!(!s.tick([50.,64.,0.],false,false,false,true,|_|true,|_,_|None,|_,_|None));let mut s=group();assert!(!tick(&mut s,false,false,true,Some(true)));let mut s=group();for _ in 0..6{tick(&mut s,true,true,false,None);}for _ in 0..160{tick(&mut s,false,false,false,None);}assert!(s.people.iter().any(|p|!p.gone));}
 #[test] fn hidden_walkers_leave_but_embers_remain(){let mut s=group();for _ in 0..6{tick(&mut s,true,true,false,Some(false));}for _ in 0..210 {assert!(tick(&mut s,false,false,false,Some(false)));}assert!(s.people.iter().all(|p|p.gone));assert!(s.fire_on);}
 #[test] fn open_flat_site_and_missing_approach_heights(){let c=Column{height:64.,open:true};let heights=site(Some(c),[Some(c);4],[Some(65.),None,Some(68.),None,None],70.).unwrap();assert_eq!(heights,[64.,65.,65.,68.,68.,68.,70.]);let mut ring=[Some(c);4];ring[1]=Some(Column{height:65.01,open:true});assert!(site(Some(c),ring,[None;5],70.).is_none());ring[1]=Some(Column{height:64.,open:false});assert!(site(Some(c),ring,[None;5],70.).is_none());assert!(site(None,[Some(c);4],[None;5],70.).is_none());}
 #[test] fn distant_sight_ignores_unknown_and_tracks_blockage(){let mut s=group();s.people[0].walked=140;s.apply_sight(0,Some(false));assert_eq!(s.people[0].hidden,4);s.apply_sight(0,None);assert_eq!(s.people[0].hidden,4);s.apply_sight(0,Some(false));assert_eq!(s.people[0].hidden,8);s.apply_sight(0,Some(true));assert_eq!(s.people[0].hidden,0);}
 #[test] fn head_and_chest_sight_distinguish_unknown(){assert_eq!(combined_sight(Some(true),None),Some(true));assert_eq!(combined_sight(None,Some(true)),Some(true));assert_eq!(combined_sight(Some(false),Some(false)),Some(false));assert_eq!(combined_sight(Some(false),None),None);assert_eq!(combined_sight(None,None),None);}
 #[test] fn stale_sight_never_affects_another_scene_or_moved_actor(){let ok=|generation,current,started,now,eye,actor|sight_current(generation,current,started,now,[0.;3],eye,[0.;3],actor);assert!(ok(3,3,100,140,[2.,0.,0.],[0.,0.,2.]));assert!(!ok(3,4,100,101,[0.;3],[0.;3]));assert!(!ok(3,3,100,141,[0.;3],[0.;3]));assert!(!ok(3,3,100,99,[0.;3],[0.;3]));assert!(!ok(3,3,100,101,[2.1,0.,0.],[0.;3]));assert!(!ok(3,3,100,101,[0.;3],[0.,0.,2.1]));}
 #[test] fn rejects_invalid_group(){assert!(Sect::begin([0.;3],[0.;2],[0.;7],&[],false,false).is_none());}
}
