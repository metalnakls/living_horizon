//! A distant elytra crossing followed by a smooth dive behind terrain.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Frame {pub position:[f64;3],pub previous:[f64;3],pub velocity:[f64;3],pub yaw:f32,pub previous_yaw:f32,pub pitch:f32,pub previous_pitch:f32,pub age:u32}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Terrain {pub top:f64,pub hill:usize,pub dive_y:f64}
/// All seven crossing heights must be known, and a hill needs its own known rear column.
pub fn terrain(crossing:[Option<f64>;7],hills:[(Option<f64>,Option<f64>);8])->Option<Terrain> {
 let mut top=f64::NEG_INFINITY;for y in crossing {let y=y.filter(|n|n.is_finite())?;top=top.max(y);}let mut best:Option<(usize,f64,f64)>=None;
 for (i,(high,back)) in hills.into_iter().enumerate(){let (Some(high),Some(back))=(high.filter(|n|n.is_finite()),back.filter(|n|n.is_finite())) else{continue;};if best.is_none_or(|(_,old,_)|high>old){best=Some((i,high,back));}}
 let (hill,high,back)=best?;Some(Terrain{top,hill,dive_y:(high-8.).min(back-4.)})
}
fn finite(p:[f64;3])->bool {p.iter().all(|n|n.is_finite())}
pub struct Glider {start:[f64;3],end:[f64;3],finish:[f64;3],bend:[f64;2],cross:u32,dive:u32,called:bool,frame:Frame}
impl Glider {
 pub fn begin(start:[f64;3],end:[f64;3],finish:[f64;3],dive_roll:u32,called:bool)->Option<Self> {
  if !finite(start)||!finite(end)||!finite(finish){return None;}let dx=end[0]-start[0];let dz=end[2]-start[2];let length=dx.hypot(dz);if length<=1e-9{return None;}let cross=((length/0.55) as u32).clamp(360,640);let dive=80+dive_roll%41;let ahead=length/f64::from(cross)*f64::from(dive)/2.;let bend=[end[0]+dx/length*ahead,end[2]+dz/length*ahead];let frame=Frame{position:start,previous:start,velocity:[0.;3],yaw:0.,previous_yaw:0.,pitch:0.,previous_pitch:0.,age:0};let mut g=Self{start,end,finish,bend,cross,dive,called,frame};g.place(true);Some(g)
 }
 pub fn at(&self,t:f64)->[f64;3] {
  if t<=f64::from(self.cross){let f=(t/f64::from(self.cross)).clamp(0.,1.);return [0,1,2].map(|i|self.start[i]+(self.end[i]-self.start[i])*f);}
  let since=(t-f64::from(self.cross)).clamp(0.,f64::from(self.dive));let u=since/f64::from(self.dive);let v=1.-u;let fall=(self.end[1]-self.start[1])/f64::from(self.cross);
  [v*v*self.end[0]+2.*u*v*self.bend[0]+u*u*self.finish[0],self.end[1]+fall*since+(self.finish[1]-self.end[1]-fall*f64::from(self.dive))*u*u*u,v*v*self.end[2]+2.*u*v*self.bend[1]+u*u*self.finish[2]]
 }
 fn place(&mut self,first:bool){let p=self.at(f64::from(self.frame.age));let next=self.at(f64::from(self.frame.age)+1.);let velocity=[0,1,2].map(|i|next[i]-p[i]);let yaw=(-velocity[0]).atan2(velocity[2]).to_degrees() as f32;let pitch=(-velocity[1].atan2(velocity[0].hypot(velocity[2])).to_degrees() as f32).clamp(-20.,75.);let f=&mut self.frame;f.previous=if first {p}else{f.position};f.previous_yaw=if first {yaw}else{f.yaw};f.previous_pitch=if first {pitch}else{f.pitch};f.position=p;f.velocity=velocity;f.yaw=yaw;f.pitch=pitch;}
 pub fn tick(&mut self,viewer:[f64;3],drawn:bool,bright:bool)->bool {if !finite(viewer){return false;}self.frame.age=self.frame.age.saturating_add(1);self.place(false);let p=self.frame.position;self.frame.age<=self.cross+self.dive && (viewer[0]-p[0]).hypot(viewer[2]-p[2])>=24. && drawn && (self.called||bright)}
 pub fn frame(&self)->Frame {self.frame}
 pub fn durations(&self)->(u32,u32) {(self.cross,self.dive)}
}
#[cfg(test)] mod tests {
 use super::*;
 fn glider()->Glider {Glider::begin([200.,120.,-100.],[200.,110.,100.],[250.,60.,150.],0,false).unwrap()}
 #[test] fn known_ground_and_highest_hill(){let mut hills=[(None,None);8];hills[0]=(Some(80.),Some(76.));hills[1]=(Some(90.),Some(84.));assert_eq!(terrain([Some(70.);7],hills),Some(Terrain{top:70.,hill:1,dive_y:80.}));let mut crossing=[Some(70.);7];crossing[3]=None;assert_eq!(terrain(crossing,hills),None);assert_eq!(terrain([Some(70.);7],[(None,None);8]),None);}
 #[test] fn crossing_and_dive_are_continuous(){let g=glider();let (cross,dive)=g.durations();assert_eq!((cross,dive),(363,80));assert_eq!(g.at(0.),[200.,120.,-100.]);assert_eq!(g.at(cross as f64),[200.,110.,100.]);let p=g.at(cross as f64+1e-5);let q=g.at(cross as f64);assert!((0..3).all(|i|(p[i]-q[i]).abs()<0.001));let p=g.at((cross+dive) as f64);assert!((0..3).all(|i|(p[i]-[250.,60.,150.][i]).abs()<1e-9));}
 #[test] fn frame_interpolates_and_faces_flight(){let mut g=glider();let before=g.frame();assert_eq!(before.previous,before.position);assert!(g.tick([0.,64.,0.],true,true));let f=g.frame();assert_eq!(f.previous,before.position);assert!(f.position[2]>before.position[2]);assert!(f.pitch>0.);assert_eq!(f.yaw,0.);}
 #[test] fn day_distance_and_lifetime_are_enforced(){assert!(!glider().tick([200.,64.,-100.],true,true));assert!(!glider().tick([0.,64.,0.],false,true));assert!(!glider().tick([0.,64.,0.],true,false));let mut g=glider();let (cross,dive)=g.durations();for _ in 0..cross+dive {assert!(g.tick([0.,64.,0.],true,true));}assert!(!g.tick([0.,64.,0.],true,true));}
 #[test] fn invalid_or_degenerate_path_is_rejected(){assert!(Glider::begin([0.;3],[0.;3],[1.;3],0,false).is_none());assert!(Glider::begin([f64::NAN,0.,0.],[1.;3],[2.;3],0,false).is_none());}
}
