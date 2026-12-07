//! Coastal gulls circle, land on dry ground, and take off when approached.
use std::f64::consts::TAU;
struct Random(u64);
impl Random {
    fn next(&mut self)->u64 { self.0=self.0.wrapping_add(0x9e3779b97f4a7c15); let mut z=self.0; z=(z^(z>>30)).wrapping_mul(0xbf58476d1ce4e5b9); z=(z^(z>>27)).wrapping_mul(0x94d049bb133111eb); z^(z>>31) }
    fn unit(&mut self)->f64 {(self.next()>>11) as f64/((1u64<<53) as f64)}
    fn int(&mut self,n:u32)->u32 {(self.next()%u64::from(n)) as u32}
    fn gaussian(&mut self)->f64 {(-2.*(1.-self.unit()).ln()).sqrt()*(TAU*self.unit()).cos()}
}
#[derive(Clone,Copy,Debug)]
pub struct Figure { pub position:[f64;3], pub previous:[f64;3], pub yaw:f32, pub bank:f32, pub wing:f32, pub size:f32, pub perched:bool }
#[derive(Clone,Copy)]
enum Mode { Flying, Landing{from:[f64;3],to:[f64;3],tick:u32}, Landed{at:[f64;3],tick:u32,stay:u32}, Rising{from:[f64;3],to:[f64;3],tick:u32} }
struct Gull { figure:Figure, heading:f64, speed:f64, altitude:f64, phase:f64, mode:Mode }
struct Group { spot:[f64;3], age:u32, stay:u32, leaving:Option<u32>, birds:Vec<Gull> }
pub struct Gulls { random:Random, probe:u32, cooldown:u32, spots:Vec<[f64;3]>, groups:Vec<Group>, viewer:[f64;3], eye:f64 }
impl Gulls {
 pub fn new(seed:u64)->Self { let mut r=Random(seed);let cooldown=r.int(500);Self{random:r,probe:0,cooldown,spots:Vec::new(),groups:Vec::new(),viewer:[0.;3],eye:1.62} }
 pub fn clear(&mut self){self.spots.clear();self.groups.clear();}
 /// Coast and beach callbacks return only loaded, usable columns.
 pub fn tick(&mut self,viewer:[f64;3],eye:f64,reach:f64,density:f64,size:f64,day:bool,rain:bool,enabled:bool,mut coast:impl FnMut(i32,i32)->Option<f64>,mut beach:impl FnMut(i32,i32)->Option<f64>) {
  if !viewer.iter().all(|n|n.is_finite()) || !eye.is_finite() || !reach.is_finite() || !density.is_finite() || !size.is_finite(){return;}
  self.viewer=viewer;self.eye=eye.max(0.);let reach=reach.max(0.);
  self.spots.retain(|p|(p[0]-viewer[0]).hypot(p[2]-viewer[2])<=reach.max(100.)*1.2);
  self.probe=self.probe.saturating_sub(1);
  if self.probe==0 {self.probe=30;for _ in 0..3 {let a=self.random.unit()*TAU;let d=6.+self.random.unit()*90.;let x=(viewer[0]+a.cos()*d).floor() as i32;let z=(viewer[2]+a.sin()*d).floor() as i32;if let Some(y)=coast(x,z).filter(|v|v.is_finite()){if self.spots.len()>=16 {self.spots.remove(0);}self.spots.push([x as f64+0.5,y,z as f64+0.5]);}}}
  self.cooldown=self.cooldown.saturating_sub(1);
  if self.cooldown==0 {let d=(density/100.).max(0.);let pace=if d<=0. {500} else {(500./d).max(40.) as u32};self.cooldown=pace/2+self.random.int(pace);
   let available:Vec<_>=self.spots.iter().copied().filter(|p|(p[0]-viewer[0]).hypot(p[2]-viewer[2])<reach).collect();
   if day && !rain && enabled && self.groups.iter().filter(|g|g.leaving.is_none()).count()<(2.*d).round() as usize && !available.is_empty(){let spot=available[self.random.int(available.len() as u32) as usize];let count=3+self.random.int(7);let mut birds=Vec::new();for _ in 0..count {let heading=self.random.unit()*TAU;let altitude=5.+self.random.unit()*18.;let p=[spot[0]+self.random.gaussian()*12.,spot[1]+altitude,spot[2]+self.random.gaussian()*12.];let f=Figure{position:p,previous:p,yaw:heading.to_degrees() as f32,bank:0.,wing:8.,size:((1.+self.random.unit()*0.45)*size.max(1.)) as f32,perched:false};birds.push(Gull{figure:f,heading,speed:(4.+self.random.unit()*3.)/20.,altitude,phase:self.random.unit()*1000.,mode:Mode::Flying});} self.groups.push(Group{spot,age:0,stay:3600+self.random.int(3600),leaving:None,birds});}
  }
  for group in &mut self.groups {group.age=group.age.saturating_add(1);if group.leaving.is_none() && (!enabled || (rain && group.age>200)){group.leaving=Some(0);}let leaving=group.age>group.stay || group.leaving.is_some();
   for bird in &mut group.birds {let f=&mut bird.figure;f.previous=f.position;let near=(f.position[0]-viewer[0]).hypot(f.position[2]-viewer[2])<9.;
    if matches!(bird.mode,Mode::Flying) && !leaving && !near && self.random.int(900)==0 {for _ in 0..6 {let x=(group.spot[0]+self.random.gaussian()*10.).floor() as i32;let z=(group.spot[2]+self.random.gaussian()*10.).floor() as i32;if let Some(y)=beach(x,z).filter(|n|n.is_finite()){bird.mode=Mode::Landing{from:f.position,to:[x as f64+0.5,y,z as f64+0.5],tick:0};break;}}}
    match bird.mode {Mode::Flying=>{let before=bird.heading;bird.heading+=0.035*((group.age as f64+bird.phase)*0.011).sin()+0.02*((group.age as f64+bird.phase)*0.037).sin();let to=(-(group.spot[0]-f.position[0])).atan2(group.spot[2]-f.position[2])+if leaving {std::f64::consts::PI}else{0.};if leaving || (group.spot[0]-f.position[0]).hypot(group.spot[2]-f.position[2])>30. {bird.heading+=0.04*(to-bird.heading).sin();}f.position[0]-=bird.heading.sin()*bird.speed;f.position[2]+=bird.heading.cos()*bird.speed;f.position[1]=group.spot[1]+bird.altitude+3.*((group.age as f64+bird.phase)*0.02).sin()+if leaving {group.age.saturating_sub(group.stay) as f64*0.03}else{0.};f.yaw=bird.heading.to_degrees() as f32;f.bank=((bird.heading-before)*900.).clamp(-35.,35.) as f32;f.wing=if (group.age+bird.phase as u32)%160>28 {8.}else{5.+((group.age as f64+bird.phase)*0.75).sin() as f32*38.};f.perched=false;}
     Mode::Landing{from,to,tick}=>{let tick=tick+1;let t=(tick as f64/90.).min(1.);let a=1.-(1.-t)*(1.-t);for i in 0..3 {f.position[i]=from[i]+(to[i]-from[i])*a;}f.yaw=(-(to[0]-from[0])).atan2(to[2]-from[2]).to_degrees() as f32;f.bank=0.;f.perched=false;f.wing=if t<0.8 {8.}else{(tick as f64*0.75).sin() as f32*38.};bird.mode=if tick>=90 {Mode::Landed{at:to,tick:0,stay:300+self.random.int(900)}}else{Mode::Landing{from,to,tick}};}
     Mode::Landed{at,tick,stay}=>{f.position=at;f.perched=true;f.wing=80.;if self.random.int(80)==0 {f.yaw+=if self.random.int(2)==0 {60.}else{-60.};}if near || leaving || tick>=stay {let away=if near {(at[0]-viewer[0]).atan2(at[2]-viewer[2])}else{self.random.unit()*TAU};bird.mode=Mode::Rising{from:at,to:[at[0]+away.sin()*16.,group.spot[1]+bird.altitude,at[2]+away.cos()*16.],tick:0};}else{bird.mode=Mode::Landed{at,tick:tick+1,stay};}}
     Mode::Rising{from,to,tick}=>{let tick=tick+1;let t=(tick as f64/70.).min(1.);f.position=[from[0]+(to[0]-from[0])*t,from[1]+(to[1]-from[1])*t*t,from[2]+(to[2]-from[2])*t];f.yaw=(-(to[0]-from[0])).atan2(to[2]-from[2]).to_degrees() as f32;f.perched=false;f.wing=(tick as f64*0.75).sin() as f32*38.;bird.mode=if tick>=70 {bird.heading=f64::from(f.yaw.to_radians());Mode::Flying}else{Mode::Rising{from,to,tick}};}
    }
   }
   if leaving && group.leaving.is_none() && group.age>group.stay+1200 {group.leaving=Some(0);}if let Some(age)=group.leaving.as_mut(){*age+=1;}
  }
  self.groups.retain(|g|g.leaving.is_none_or(|a|a<120));
 }
 pub fn figures(&self)->impl Iterator<Item=Figure>+'_ {self.groups.iter().flat_map(move |g|g.birds.iter().map(move |b|{let mut f=b.figure;if !f.perched {f.position=crate::birds::keep_clear(f.position,self.viewer,self.eye);f.previous=crate::birds::keep_clear(f.previous,self.viewer,self.eye);}if let Some(a)=g.leaving {if a>=40 {f.size*=((120-a) as f32/80.).max(0.);}}f}))}
}
#[cfg(test)] mod tests {
 use super::*;
 fn tick(g:&mut Gulls,v:[f64;3],enabled:bool){g.tick(v,1.62,160.,100.,1.,true,false,enabled,|_,_|Some(64.),|_,_|Some(64.));}
 #[test] fn coastal_groups_are_bounded_and_disabled_groups_leave(){let mut g=Gulls::new(1);g.probe=1;g.cooldown=1;tick(&mut g,[0.,64.,0.],true);assert_eq!(g.groups.len(),1);assert!((3..=9).contains(&g.groups[0].birds.len()));for _ in 0..5000 {tick(&mut g,[0.,64.,0.],true);assert!(g.groups.len()<=2);}for _ in 0..120 {tick(&mut g,[0.,64.,0.],false);}assert!(g.groups.is_empty());}
 #[test] fn landing_and_startled_takeoff(){let mut g=Gulls::new(4);g.probe=1;g.cooldown=1;tick(&mut g,[0.,64.,0.],true);let b=&mut g.groups[0].birds[0];b.mode=Mode::Landing{from:[40.,75.,40.],to:[40.,64.,40.],tick:0};for _ in 0..90 {tick(&mut g,[0.,64.,0.],true);}assert!(matches!(g.groups[0].birds[0].mode,Mode::Landed{..}));tick(&mut g,[40.,64.,40.],true);assert!(matches!(g.groups[0].birds[0].mode,Mode::Rising{..}));for _ in 0..70 {tick(&mut g,[40.,64.,40.],true);}assert!(matches!(g.groups[0].birds[0].mode,Mode::Flying));}
 #[test] fn no_coast_means_no_groups(){let mut g=Gulls::new(5);g.probe=1;g.cooldown=1;g.tick([0.,64.,0.],1.62,160.,100.,1.,true,false,true,|_,_|None,|_,_|Some(64.));assert!(g.groups.is_empty());}
}
