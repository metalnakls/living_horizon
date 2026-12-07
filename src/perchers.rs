//! Robins on fields, tits on leaves and ducks on inland water.
use std::f64::consts::{PI, TAU};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Kind { Robin, Tit, Duck }
impl Kind {
 fn index(self)->usize {match self {Self::Robin=>0,Self::Tit=>1,Self::Duck=>2}}
 fn count(self)->(u32,u32) {match self {Self::Robin=>(1,3),Self::Tit=>(2,4),Self::Duck=>(2,6)}}
 fn pace(self)->u32 {if self==Self::Duck {300}else{260}}
 fn wary(self)->f64 {if self==Self::Duck {14.}else{7.}}
 fn scale(self)->f32 {match self {Self::Robin=>0.8,Self::Tit=>0.6,Self::Duck=>0.9}}
}
struct Random(u64);
impl Random {
 fn next(&mut self)->u64 {self.0=self.0.wrapping_add(0x9e3779b97f4a7c15);let mut z=self.0;z=(z^(z>>30)).wrapping_mul(0xbf58476d1ce4e5b9);z=(z^(z>>27)).wrapping_mul(0x94d049bb133111eb);z^(z>>31)}
 fn unit(&mut self)->f64 {(self.next()>>11) as f64/((1u64<<53) as f64)}
 fn int(&mut self,n:u32)->u32 {(self.next()%u64::from(n)) as u32}
 fn gaussian(&mut self)->f64 {(-2.*(1.-self.unit()).ln()).sqrt()*(TAU*self.unit()).cos()}
}
#[derive(Clone,Copy,Debug)]
pub struct Figure {pub kind:Kind,pub previous:[f64;3],pub position:[f64;3],pub yaw:f32,pub size:f32,pub perched:bool,pub wing:f32}
struct Bird {figure:Figure,from:[f64;3],to:[f64;3],timer:u32,length:u32,rest:u32,flying:bool}
struct Group {kind:Kind,spot:[f64;3],age:u32,stay:u32,leaving:Option<u32>,birds:Vec<Bird>}
pub struct Perchers {random:Random,probe:u32,cooldown:[u32;3],spots:[Vec<[f64;3]>;3],groups:Vec<Group>,viewer:[f64;3],eye:f64}
impl Perchers {
 pub fn new(seed:u64)->Self {let mut r=Random(seed);let cooldown=[r.int(260),r.int(260),r.int(300)];Self{random:r,probe:0,cooldown,spots:Default::default(),groups:Vec::new(),viewer:[0.;3],eye:1.62}}
 pub fn clear(&mut self){for s in &mut self.spots{s.clear();}self.groups.clear();}
 /// `habitat` finds a field, tree or inland-water site; `perch` checks where that kind can land.
 /// Both callbacks operate only on loaded data, so birds cannot land inside unknown terrain.
 pub fn tick(&mut self,viewer:[f64;3],eye:f64,reach:f64,density:f64,size:f64,day:bool,rain:bool,enabled:[bool;3],mut habitat:impl FnMut(i32,i32)->Option<(Kind,f64)>,mut perch:impl FnMut(Kind,i32,i32)->Option<f64>){
  if !viewer.iter().all(|n|n.is_finite()) || !eye.is_finite() || !reach.is_finite() || !density.is_finite() || !size.is_finite(){return;}
  self.viewer=viewer;self.eye=eye.max(0.);let reach=reach.max(0.);
  for sites in &mut self.spots {sites.retain(|p|(p[0]-viewer[0]).hypot(p[2]-viewer[2])<reach.max(100.)*1.2);}
  self.probe=self.probe.saturating_sub(1);
  if self.probe==0 {self.probe=30;for _ in 0..3 {let a=self.random.unit()*TAU;let d=6.+self.random.unit()*90.;let x=(viewer[0]+a.cos()*d).floor() as i32;let z=(viewer[2]+a.sin()*d).floor() as i32;if let Some((kind,y))=habitat(x,z).filter(|(_,y)|y.is_finite()){let sites=&mut self.spots[kind.index()];if sites.len()>=16 {sites.remove(0);}sites.push([x as f64+0.5,y,z as f64+0.5]);}}}
  for kind in [Kind::Robin,Kind::Tit,Kind::Duck] {let k=kind.index();self.cooldown[k]=self.cooldown[k].saturating_sub(1);if self.cooldown[k]!=0 {continue;}let d=(density/100.).max(0.);let pace=if d<=0. {kind.pace()}else{(kind.pace() as f64/d).max(40.) as u32};self.cooldown[k]=pace/2+self.random.int(pace);
   let max_dist=if kind==Kind::Duck {200.} else {160.};let candidates:Vec<_>=self.spots[k].iter().copied().filter(|p|{let dist=(p[0]-viewer[0]).hypot(p[2]-viewer[2]);dist>kind.wary()+if kind==Kind::Duck {10.}else{4.} && dist<reach.min(max_dist)}).collect();
   if !day || rain || !enabled[k] || self.groups.iter().filter(|g|g.kind==kind && g.leaving.is_none()).count()>=(3.*d).round() as usize || candidates.is_empty(){continue;}
   let spot=candidates[self.random.int(candidates.len() as u32) as usize];let (min,max)=kind.count();let count=min+self.random.int(max-min+1);let mut birds=Vec::new();
   for _ in 0..count {let mut at=spot;for _ in 0..8 {let x=(spot[0]+self.random.gaussian()*2.).floor() as i32;let z=(spot[2]+self.random.gaussian()*2.).floor() as i32;if let Some(y)=perch(kind,x,z).filter(|v|v.is_finite()){at=[x as f64+0.5,y,z as f64+0.5];break;}}
    let figure=Figure{kind,previous:at,position:at,yaw:(self.random.unit()*360.) as f32,size:kind.scale()*(0.9+self.random.unit() as f32*0.2)*size.max(1.) as f32,perched:true,wing:80.};let length=20+self.random.int(60);birds.push(Bird{figure,from:at,to:at,timer:length,length,rest:self.random.int(120),flying:false});}
   self.groups.push(Group{kind,spot,age:0,stay:2400+self.random.int(3600),leaving:None,birds});
  }
  for g in &mut self.groups {g.age=g.age.saturating_add(1);let k=g.kind.index();if g.leaving.is_none() && (!enabled[k] || (rain && g.age>200)){g.leaving=Some(0);}let leaving=g.leaving.is_some() || g.age>g.stay;
   // Ducks take off together to another reachable patch when approached.
   let ducks_near=g.kind==Kind::Duck && g.birds.iter().all(|b|!b.flying) && g.birds.iter().any(|b|(b.figure.position[0]-viewer[0]).hypot(b.figure.position[2]-viewer[2])<14.);
   let mut duck_target=None;if ducks_near && !leaving {let cx=g.birds.iter().map(|b|b.figure.position[0]).sum::<f64>()/g.birds.len() as f64;let cz=g.birds.iter().map(|b|b.figure.position[2]).sum::<f64>()/g.birds.len() as f64;let away=(cx-viewer[0]).atan2(cz-viewer[2]);for _ in 0..16 {let a=away+self.random.gaussian()*0.6;let d=12.+self.random.unit()*24.;let x=(cx+a.sin()*d).floor() as i32;let z=(cz+a.cos()*d).floor() as i32;if (x as f64-viewer[0]).hypot(z as f64-viewer[2])<20. {continue;}if let Some(y)=perch(Kind::Duck,x,z).filter(|n|n.is_finite()){duck_target=Some([x as f64+0.5,y,z as f64+0.5]);break;}}if let Some(target)=duck_target {g.spot=target;}else if g.leaving.is_none(){g.leaving=Some(0);}}
   for b in &mut g.birds {let f=&mut b.figure;f.previous=f.position;let near=(f.position[0]-viewer[0]).hypot(f.position[2]-viewer[2])<g.kind.wary() && (g.kind==Kind::Duck || (f.position[1]-viewer[1]).abs()<6.);
    if b.timer>=b.length.saturating_add(b.rest) || (near && !b.flying) || (ducks_near && duck_target.is_some()) || leaving && !b.flying {
     let escape=near || leaving || ducks_near;let mut angle=if escape {(f.position[0]-viewer[0]).atan2(f.position[2]-viewer[2])+self.random.gaussian()*0.4}else{self.random.unit()*TAU};let mut distance=if leaving {60.}else if escape {12.+self.random.unit()*10.}else if self.random.int(if g.kind==Kind::Tit {6}else if g.kind==Kind::Duck {40}else{10})==0 {3.+self.random.unit()*5.}else if g.kind==Kind::Duck {1.+self.random.unit()*2.5}else{0.5+self.random.unit()*0.4};
     let mut x=f.position[0]+angle.sin()*distance;let mut z=f.position[2]+angle.cos()*distance;if let Some(t)=duck_target {x=t[0]+self.random.gaussian()*2.;z=t[2]+self.random.gaussian()*2.;}
     if !escape && (x-g.spot[0]).hypot(z-g.spot[2])>10. {x=g.spot[0]+self.random.gaussian()*2.;z=g.spot[2]+self.random.gaussian()*2.;}
     let target=if leaving {Some([x,f.position[1],z])}else{perch(g.kind,x.floor() as i32,z.floor() as i32).filter(|y|y.is_finite()).map(|y|[x.floor()+0.5,y,z.floor()+0.5])};
     b.from=f.position;b.to=target.unwrap_or(b.from);distance=(b.to[0]-b.from[0]).hypot(b.to[2]-b.from[2]);let swims=g.kind==Kind::Duck && water_path(b.from,b.to,&mut perch);b.flying=escape || if g.kind==Kind::Duck {!swims} else {distance>1.5} || (b.to[1]-b.from[1]).abs()>0.5;b.length=if b.flying {20+(distance*5.) as u32}else if g.kind==Kind::Duck {(distance*25.) as u32+1}else{6};b.timer=0;b.rest=0;if distance>0.05 {angle=(-(b.to[0]-b.from[0])).atan2(b.to[2]-b.from[2]);f.yaw=angle.to_degrees() as f32;}
    }
    b.timer=b.timer.saturating_add(1);let t=(b.timer as f64/b.length.max(1) as f64).min(1.);let arc=if b.flying {1.5+(b.to[0]-b.from[0]).hypot(b.to[2]-b.from[2])*0.15}else if g.kind==Kind::Duck {0.}else{0.35};for i in 0..3 {f.position[i]=b.from[i]+(b.to[i]-b.from[i])*t;}f.position[1]+=(t*PI).sin()*arc;if g.kind==Kind::Duck && !b.flying {f.position[1]+=(g.age as f64*0.12).sin()*0.03-0.1;}
    if t>=1. && !leaving {match perch(g.kind,b.to[0].floor() as i32,b.to[2].floor() as i32).filter(|n|n.is_finite()){Some(y)=>{b.from[1]=y;b.to[1]=y;f.position[1]=y+if g.kind==Kind::Duck {(g.age as f64*0.12).sin()*0.03-0.1}else{0.};},None=>{b.rest=0;}}}
    f.perched=!b.flying || t>=1.;f.wing=if f.perched {80.}else{(g.age as f64*0.75).sin() as f32*38.};if b.timer==b.length {b.flying=false;b.rest=30+self.random.int(120);}
   }
   if leaving && g.leaving.is_none() && g.age>g.stay+400 {g.leaving=Some(0);}if let Some(age)=g.leaving.as_mut(){*age+=1;}
  }
  self.groups.retain(|g|g.leaving.is_none_or(|a|a<120));
 }
 pub fn figures(&self)->impl Iterator<Item=Figure>+'_ {self.groups.iter().flat_map(move |g|g.birds.iter().map(move |b|{let mut f=b.figure;if !f.perched {f.position=crate::birds::keep_clear(f.position,self.viewer,self.eye);f.previous=crate::birds::keep_clear(f.previous,self.viewer,self.eye);}if let Some(a)=g.leaving {if a>=40 {f.size*=((120-a) as f32/80.).max(0.);}}f}))}
}
fn water_path(from:[f64;3],to:[f64;3],perch:&mut impl FnMut(Kind,i32,i32)->Option<f64>)->bool {
 let distance=(to[0]-from[0]).hypot(to[2]-from[2]);let steps=(distance*2.).ceil() as usize;
 for i in 1..=steps {let t=i as f64/steps as f64;let x=(from[0]+(to[0]-from[0])*t).floor() as i32;let z=(from[2]+(to[2]-from[2])*t).floor() as i32;if !perch(Kind::Duck,x,z).is_some_and(|y|y.is_finite() && (y-from[1]).abs()<=0.5) {return false;}}true
}
#[cfg(test)] mod tests {
 use super::*;
 fn tick(p:&mut Perchers,v:[f64;3],on:[bool;3]){p.tick(v,1.62,160.,100.,1.,true,false,on,|_,_|Some((Kind::Robin,64.)),|_,_,_|Some(64.));}
 #[test] fn field_birds_spawn_and_stop_when_disabled(){let mut p=Perchers::new(1);p.probe=1;p.cooldown=[1,1,1];tick(&mut p,[0.,64.,0.],[true;3]);assert_eq!(p.groups.len(),1);assert_eq!(p.groups[0].kind,Kind::Robin);assert!((1..=3).contains(&p.groups[0].birds.len()));for _ in 0..120 {tick(&mut p,[0.,64.,0.],[false;3]);}assert!(p.groups.is_empty());}
 #[test] fn approaching_robin_takes_flight(){let mut p=Perchers::new(8);p.probe=1;p.cooldown=[1,1,1];tick(&mut p,[0.,64.,0.],[true;3]);let at=p.groups[0].birds[0].figure.position;tick(&mut p,at,[true;3]);assert!(p.groups[0].birds[0].flying);}
 #[test] fn ducks_swim_only_across_continuous_water(){assert!(water_path([0.5,64.,0.5],[3.5,64.,0.5],&mut |_,_,_|Some(64.)));assert!(!water_path([0.5,64.,0.5],[3.5,64.,0.5],&mut |_,x,_|if x==2 {None}else{Some(64.)}));}
 #[test] fn no_habitat_produces_no_birds(){let mut p=Perchers::new(2);p.probe=1;p.cooldown=[1,1,1];p.tick([0.,64.,0.],1.62,160.,100.,1.,true,false,[true;3],|_,_|None,|_,_,_|Some(64.));assert!(p.groups.is_empty());}
}
