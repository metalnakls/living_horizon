//! A distant herd pauses and turns toward the player.
use std::collections::HashSet;

#[derive(Clone, Debug, PartialEq)]
pub struct Candidate {
    pub id: [i32; 4],
    pub kind: String,
    pub position: [f64; 3],
    pub visible: bool,
}

/// The nearest visible group of three to twelve animals of one kind.
pub fn select(candidates: &[Candidate], viewer: [f64; 3], reach: f64) -> Vec<[i32; 4]> {
    if !viewer.iter().all(|n| n.is_finite()) || !reach.is_finite() { return Vec::new(); }
    let distance = |p: [f64; 3], q: [f64; 3]| (p[0]-q[0]).powi(2)+(p[1]-q[1]).powi(2)+(p[2]-q[2]).powi(2);
    let mut ids = HashSet::new();
    let mut pool: Vec<_> = candidates.iter().filter(|c| {
        let d = (c.position[0]-viewer[0]).hypot(c.position[2]-viewer[2]);
        c.visible && c.position.iter().all(|n| n.is_finite()) && d >= 60. && d <= reach.min(250.)
            && eligible(&c.kind) && ids.insert(c.id)
    }).collect();
    pool.sort_by(|a,b| distance(a.position,viewer).total_cmp(&distance(b.position,viewer)));
    for first in &pool {
        let mut group: Vec<_> = pool.iter().copied().filter(|c| c.kind==first.kind
            && (c.position[0]-first.position[0]).hypot(c.position[2]-first.position[2])<=16.
            && (c.position[1]-first.position[1]).abs()<=8.).collect();
        if group.len()<3 {continue;}
        group.sort_by(|a,b| distance(a.position,first.position).total_cmp(&distance(b.position,first.position)));
        return group.into_iter().take(12).map(|c|c.id).collect();
    }
    Vec::new()
}

pub fn eligible(kind: &str) -> bool {
    matches!(kind, "minecraft:cow" | "minecraft:mooshroom" | "minecraft:sheep" | "minecraft:pig"
        | "minecraft:horse" | "minecraft:donkey" | "minecraft:mule" | "minecraft:goat"
        | "minecraft:llama" | "minecraft:trader_llama" | "minecraft:camel")
}

fn wrap(deg:f32)->f32 {(deg+180.).rem_euclid(360.)-180.}
fn approach(from:f32,to:f32,limit:f32)->f32 {from+wrap(to-from).clamp(-limit,limit)}
/// A held animal turns its head first and its body after eight ticks.
pub fn turn(body:f32, head:f32, pitch:f32, position:[f64;3], eye:[f64;3], age:u32)->Option<(f32,f32,f32)> {
    if !body.is_finite() || !head.is_finite() || !pitch.is_finite()
        || !position.iter().chain(eye.iter()).all(|n|n.is_finite()) {return None;}
    let dx=eye[0]-position[0];let dz=eye[2]-position[2];
    let target=(dz.atan2(dx).to_degrees() as f32)-90.;
    let body=if age>8 {approach(body,target,9.)}else{body};
    let head=approach(head,target,15.);let head=body+wrap(head-body).clamp(-50.,50.);
    let target_pitch=(-(eye[1]-position[1]).atan2(dx.hypot(dz)).to_degrees()) as f32;
    Some((body,head,pitch+(target_pitch-pitch)*0.3))
}

pub struct Herd {pub ids:Vec<[i32;4]>, pub center:[f64;3], age:u32, hold:u32, seen_at:Option<u32>, seen_scoping:bool}
impl Herd {
    pub fn begin(ids:Vec<[i32;4]>,center:[f64;3],roll:u32)->Option<Self> {
        if ids.len()<3||ids.len()>12||!center.iter().all(|n|n.is_finite())||ids.iter().collect::<HashSet<_>>().len()!=ids.len(){return None;}
        Some(Self{ids,center,age:0,hold:600+roll%201,seen_at:None,seen_scoping:false})
    }
    pub fn age(&self)->u32 {self.age}
    /// A vanished group releases immediately; a seen group holds for ten seconds or until its spyglass is lowered.
    pub fn tick(&mut self,viewer:[f64;3],center:[f64;3],count:usize,looked:bool,scoping:bool)->bool {
        if count==0 || !viewer.iter().chain(center.iter()).all(|n|n.is_finite()) {return false;}
        self.center=center;self.age=self.age.saturating_add(1);
        if looked {self.seen_at.get_or_insert(self.age);self.seen_scoping|=scoping;}
        let stared=self.seen_at.is_some_and(|seen|self.age-seen>200 || (self.seen_scoping&&!scoping));
        !stared && !(self.seen_at.is_none()&&self.age>self.hold)
            && (viewer[0]-center[0]).hypot(viewer[2]-center[2])>=40.
    }
}

#[cfg(test)] mod tests {
 use super::*;
 fn c(id:i32,kind:&str,x:f64,y:f64,z:f64,visible:bool)->Candidate {Candidate{id:[id,0,0,0],kind:format!("minecraft:{kind}"),position:[x,y,z],visible}}
 #[test] fn nearest_visible_same_kind_group_is_selected() {
  let all=vec![c(1,"cow",80.,64.,0.,true),c(2,"cow",82.,64.,0.,true),c(3,"cow",84.,64.,0.,false),c(4,"sheep",83.,64.,0.,true),c(5,"cow",100.,64.,0.,true),c(6,"cow",102.,64.,0.,true),c(7,"cow",104.,64.,0.,true)];
  assert_eq!(select(&all,[0.,64.,0.],250.),vec![[5,0,0,0],[6,0,0,0],[7,0,0,0]]);
 }
 #[test] fn deduplicates_limits_and_filters_heights() {
  let mut all:Vec<_>=(0..16).map(|i|c(i,"cow",100.+i as f64*0.2,64.,0.,true)).collect();all.push(all[0].clone());all.push(c(40,"cow",100.,73.,0.,true));
  let out=select(&all,[0.,64.,0.],250.);assert_eq!(out.len(),12);assert!(!out.contains(&[40,0,0,0]));assert!(select(&all,[0.,64.,0.],90.).is_empty());
 }
 #[test] fn head_leads_then_body_and_neck_is_bounded() {
  let(mut body,mut head,mut pitch)=(0.,0.,0.);for age in 1..=8 {(body,head,pitch)=turn(body,head,pitch,[0.;3],[100.,10.,0.],age).unwrap();assert_eq!(body,0.);assert!(wrap(head-body).abs()<=50.);}
  (body,head,_)=turn(body,head,pitch,[0.;3],[100.,10.,0.],9).unwrap();assert_eq!(body,-9.);assert!(wrap(head-body).abs()<=50.);
 }
 #[test] fn unseen_expires_and_nearby_or_vanished_releases() {
  let mut h=Herd::begin(vec![[1;4],[2;4],[3;4]],[100.,64.,0.],0).unwrap();for _ in 0..600 {assert!(h.tick([0.;3],[100.,64.,0.],3,false,false));}assert!(!h.tick([0.;3],[100.,64.,0.],3,false,false));
  let mut h=Herd::begin(vec![[1;4],[2;4],[3;4]],[100.,64.,0.],0).unwrap();assert!(!h.tick([61.,64.,0.],[100.,64.,0.],3,false,false));
  let mut h=Herd::begin(vec![[1;4],[2;4],[3;4]],[100.,64.,0.],0).unwrap();assert!(!h.tick([0.;3],[100.,64.,0.],0,false,false));
 }
 #[test] fn spyglass_release_and_seen_timeout() {
  let mut h=Herd::begin(vec![[1;4],[2;4],[3;4]],[100.,64.,0.],0).unwrap();assert!(h.tick([0.;3],[100.,64.,0.],3,true,true));assert!(!h.tick([0.;3],[100.,64.,0.],3,false,false));
  let mut h=Herd::begin(vec![[1;4],[2;4],[3;4]],[100.,64.,0.],0).unwrap();assert!(h.tick([0.;3],[100.,64.,0.],3,true,false));for _ in 0..200 {assert!(h.tick([0.;3],[100.,64.,0.],3,false,false));}assert!(!h.tick([0.;3],[100.,64.,0.],3,false,false));
 }
}
