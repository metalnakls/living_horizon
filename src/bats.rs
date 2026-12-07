//! Visual-only night bat groups, including loaded-ceiling roosts.
const TAU:f64=std::f64::consts::TAU;
#[derive(Clone,Copy,Debug)]
pub struct Bat { pub id:u64,pub position:[f64;3],pub previous:[f64;3],pub yaw:f32,pub resting:bool,pub scale:f32,pub age:u32 }
struct Flyer { bat:Bat, velocity:[f64;3] }
struct Group { center:[f64;3],age:u32,life:u32,departure:Option<u32>,birds:Vec<Flyer> }
struct Random(u64);
impl Random {
 fn next(&mut self)->u64 { self.0=self.0.wrapping_add(0x9e3779b97f4a7c15); let mut z=self.0; z=(z^(z>>30)).wrapping_mul(0xbf58476d1ce4e5b9);z=(z^(z>>27)).wrapping_mul(0x94d049bb133111eb);z^(z>>31) }
 fn unit(&mut self)->f64 { (self.next()>>11) as f64/((1u64<<53) as f64) }
 fn integer(&mut self,n:u32)->u32 { (self.next()%u64::from(n)) as u32 }
 fn gaussian(&mut self)->f64 { (-2.*(1.-self.unit()).ln()).sqrt()*(TAU*self.unit()).cos() }
}
pub struct Bats { random:Random,cooldown:u32,groups:Vec<Group>,next_id:u64 }
impl Bats {
 pub fn new(seed:u64)->Self { let mut r=Random(seed ^ 0x62617473); let cooldown=r.integer(300); Self {random:r,cooldown,groups:Vec::new(),next_id:1} }
 pub fn clear(&mut self) { self.groups.clear(); }
 /// `ceiling` must return only a loaded, sturdy underside with two air blocks below.
 pub fn tick(&mut self,viewer:[f64;3],eye:f64,day:bool,reach:f64,density:f64,enabled:bool,mut ceiling:impl FnMut(f64,f64,f64)->Option<[f64;3]>) {
  for group in &mut self.groups {
   group.age=group.age.saturating_add(1);
   if let Some(age)=&mut group.departure {
    *age+=1; for b in &mut group.birds { b.bat.previous=b.bat.position; b.velocity[0]*=1.02; b.velocity[2]*=1.02; for i in 0..3 { b.bat.position[i]+=b.velocity[i]; } b.bat.yaw=(-b.velocity[0]).atan2(b.velocity[2]).to_degrees() as f32; b.bat.age=group.age; b.bat.scale=if *age<40 {1.} else {(1.-(*age-40) as f32/80.).max(0.)}; } continue;
   }
   let dx=group.center[0]-viewer[0]; let dz=group.center[2]-viewer[2]; let dist=dx.hypot(dz);
   if dist<16. { let (nx,nz)=if dist<0.001 {(1.,0.)} else {(dx/dist,dz/dist)}; let step=(16.-dist).min(0.32);group.center[0]+=nx*step;group.center[2]+=nz*step; }
   for b in &mut group.birds {
    b.bat.previous=b.bat.position; b.bat.age=group.age;
    if b.bat.resting {
     let d=(b.bat.position[0]-viewer[0]).hypot(b.bat.position[2]-viewer[2]);
     if d<6. && (b.bat.position[1]-viewer[1]).abs()<6. {
      b.bat.resting=false; let angle=(b.bat.position[0]-viewer[0]).atan2(b.bat.position[2]-viewer[2]);b.velocity=[angle.sin()*0.3,-0.1,angle.cos()*0.3];
     } else {continue;}
    }
    b.velocity[0]+=self.random.gaussian()*0.06+(group.center[0]-b.bat.position[0])*0.004;
    b.velocity[1]+=self.random.gaussian()*0.04+(group.center[1]-b.bat.position[1])*0.006;
    b.velocity[2]+=self.random.gaussian()*0.06+(group.center[2]-b.bat.position[2])*0.004;
    let body_y=b.bat.position[1].clamp(viewer[1],viewer[1]+eye.max(0.));
    let offset=[b.bat.position[0]-viewer[0],b.bat.position[1]-body_y,b.bat.position[2]-viewer[2]];
    let near=(offset.iter().map(|x|x*x).sum::<f64>()).sqrt();
    if near<8. && near>0.001 {let push=0.25*(1.-near/8.)/near;for i in 0..3 {b.velocity[i]+=offset[i]*push;}}
    let speed=(b.velocity.iter().map(|x|x*x).sum::<f64>()).sqrt(); if speed>0.35 {for v in &mut b.velocity {*v*=0.35/speed;}}
    for i in 0..3 {b.bat.position[i]+=b.velocity[i];}
    let body_y=b.bat.position[1].clamp(viewer[1],viewer[1]+eye.max(0.));
    let delta=[b.bat.position[0]-viewer[0],b.bat.position[1]-body_y,b.bat.position[2]-viewer[2]];
    let d=(delta.iter().map(|x|x*x).sum::<f64>()).sqrt();
    if d<4. { if d<0.001 {b.bat.position=[viewer[0],body_y+4.,viewer[2]];} else {b.bat.position=[viewer[0]+delta[0]*4./d,body_y+delta[1]*4./d,viewer[2]+delta[2]*4./d];} }
    b.bat.yaw=(-b.velocity[0]).atan2(b.velocity[2]).to_degrees() as f32;
   }
   if day || !enabled || group.age>=group.life {
    let n=group.birds.len() as f64; let cx=group.birds.iter().map(|b|b.bat.position[0]).sum::<f64>()/n; let cz=group.birds.iter().map(|b|b.bat.position[2]).sum::<f64>()/n;
    for b in &mut group.birds {let dx=b.bat.position[0]-cx; let dz=b.bat.position[2]-cz;let angle=if dx.hypot(dz)<0.5 {self.random.unit()*TAU} else {dx.atan2(dz)+self.random.gaussian()*0.8};let speed=0.18+self.random.unit()*0.12;b.velocity=[angle.sin()*speed,0.06+self.random.unit()*0.08,angle.cos()*speed];b.bat.resting=false;}
    group.departure=Some(0);
   }
  }
  self.groups.retain(|g|g.departure.is_none_or(|age|age<120));
  self.cooldown=self.cooldown.saturating_sub(1);
  if self.cooldown==0 {
   let density=(density/100.).max(0.);let pace=if density==0. {300} else {(300./density).max(40.) as u32};self.cooldown=pace/2+self.random.integer(pace);
   if !day && enabled && self.groups.iter().filter(|g|g.departure.is_none()).count()<(3.*density).round() as usize {
    let r=&mut self.random;let bearing=r.unit()*TAU;let roost=r.integer(2)==0;let distance=if roost {10.+r.unit()*30.} else {18.+r.unit()*(reach.max(100.).min(140.)-18.)};
    let center=[viewer[0]-bearing.sin()*distance,viewer[1]+4.+r.unit()*22.,viewer[2]+bearing.cos()*distance];let life=1200+r.integer(2400);let count=2+r.integer(6);let mut birds=Vec::new();
    for _ in 0..count {
     let roof=if roost {ceiling(center[0]+r.gaussian()*4.,center[2]+r.gaussian()*4.,viewer[1])} else {None};
     let position=roof.unwrap_or_else(||[center[0]+r.gaussian()*4.,center[1]+r.gaussian()*2.,center[2]+r.gaussian()*4.]);
     let id=self.next_id; self.next_id=self.next_id.wrapping_add(1).max(1);
     birds.push(Flyer {bat:Bat{id,position,previous:position,yaw:(r.unit()*360.) as f32,resting:roof.is_some(),scale:1.,age:0},velocity:[0.;3]});
    }
    self.groups.push(Group{center,age:0,life,departure:None,birds});
   }
  }
 }
 pub fn bats(&self)->impl Iterator<Item=Bat>+'_ { self.groups.iter().flat_map(|g|g.birds.iter().map(|b|b.bat)) }
}

#[cfg(test)]
mod tests {
 use super::*;
 #[test] fn night_only_and_day_causes_gradual_departure() {
  let mut b=Bats::new(1);b.cooldown=1;b.tick([0.,64.,0.],1.62,true,100.,100.,true,|_,_,_|None);assert_eq!(b.bats().count(),0);
  b.cooldown=1;b.tick([0.,64.,0.],1.62,false,100.,100.,true,|_,_,_|None);assert!((2..=7).contains(&b.bats().count()));
  b.tick([0.,64.,0.],1.62,true,100.,100.,true,|_,_,_|None);assert!(b.groups[0].departure.is_some());
  for _ in 0..120 {b.tick([0.,64.,0.],1.62,true,100.,100.,true,|_,_,_|None);}assert_eq!(b.bats().count(),0);
 }
 #[test] fn roosts_remain_until_approached_then_fly() {
  let mut b=Bats::new(4);b.cooldown=1;
  for _ in 0..40 {b.cooldown=1;b.tick([0.,64.,0.],1.62,false,100.,500.,true,|x,z,_|Some([x,68.,z]));if b.bats().any(|b|b.resting){break;}}
  let target=b.bats().find(|b|b.resting).unwrap().position;
  b.tick([target[0],64.,target[2]],1.62,false,100.,500.,true,|_,_,_|None);
  assert!(!b.bats().find(|b|b.previous==target).unwrap().resting);
 }
 #[test] fn disabled_and_zero_density_do_not_spawn() {
  let mut b=Bats::new(8);for _ in 0..1000 {b.tick([0.,64.,0.],1.62,false,100.,0.,true,|_,_,_|None);}assert_eq!(b.bats().count(),0);
  b.cooldown=1;b.tick([0.,64.,0.],1.62,false,100.,100.,false,|_,_,_|None);assert_eq!(b.bats().count(),0);
 }
}
