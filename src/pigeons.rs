//! Pigeons perch on high buildings, circle when disturbed and return to their perches.
const TAU:f64=std::f64::consts::TAU;
struct Random(u64);
impl Random {
 fn next(&mut self)->u64 {self.0=self.0.wrapping_add(0x9e3779b97f4a7c15);let mut z=self.0;z=(z^(z>>30)).wrapping_mul(0xbf58476d1ce4e5b9);z=(z^(z>>27)).wrapping_mul(0x94d049bb133111eb);z^(z>>31)}
 fn unit(&mut self)->f64 {(self.next()>>11) as f64/((1u64<<53) as f64)}
 fn int(&mut self,n:u32)->u32 {(self.next()%u64::from(n)) as u32}
}
#[derive(Clone,Copy,Debug)]
pub struct Figure {pub position:[f64;3],pub previous:[f64;3],pub yaw:f32,pub size:f32,pub wing:f32,pub perched:bool}
struct Bird {figure:Figure,perch:[f64;3],angle:f64}
struct Group {spot:[f64;3],age:u32,stay:u32,airborne:Option<u32>,leaving:Option<u32>,birds:Vec<Bird>}
pub struct Pigeons {random:Random,probe:u32,cooldown:u32,spots:Vec<[f64;3]>,groups:Vec<Group>,viewer:[f64;3],eye_height:f64}
impl Pigeons {
 pub fn new(seed:u64)->Self {let mut r=Random(seed);let cooldown=r.int(300);Self {random:r,probe:0,cooldown,spots:Vec::new(),groups:Vec::new(),viewer:[0.;3],eye_height:1.62}}
 pub fn clear(&mut self) {self.spots.clear();self.groups.clear();}
 /// The callbacks return only loaded, still-valid building and perch columns.
 pub fn tick(&mut self,viewer:[f64;3],eye_height:f64,reach:f64,density:f64,size:f64,day:bool,rain:bool,enabled:bool,
  mut building:impl FnMut(i32,i32)->Option<f64>,mut seat:impl FnMut(i32,i32)->Option<f64>) {
  if !viewer.iter().all(|n|n.is_finite()) || !reach.is_finite() || !density.is_finite() || !size.is_finite(){return;}
  self.viewer=viewer;self.eye_height=eye_height.max(0.);
  let reach=reach.max(100.);self.spots.retain(|p|(p[0]-viewer[0]).hypot(p[2]-viewer[2])<=reach*1.2);
  self.probe=self.probe.saturating_sub(1);
  if self.probe==0 {self.probe=30;for _ in 0..3 {let angle=self.random.unit()*TAU;let distance=6.+self.random.unit()*90.;let x=(viewer[0]+angle.cos()*distance).floor() as i32;let z=(viewer[2]+angle.sin()*distance).floor() as i32;if let Some(y)=building(x,z).filter(|v|v.is_finite()) {if self.spots.len()>=16 {self.spots.remove(0);}self.spots.push([f64::from(x)+0.5,y,f64::from(z)+0.5]);}}}
  self.cooldown=self.cooldown.saturating_sub(1);
  if self.cooldown==0 {let d=(density/100.).max(0.);let pace=if d<=0. {300} else {(300./d).max(40.) as u32};self.cooldown=pace/2+self.random.int(pace);
   let candidates:Vec<_>=self.spots.iter().copied().filter(|p|(p[0]-viewer[0]).hypot(p[2]-viewer[2])<reach.min(160.)).collect();
   if day && !rain && enabled && self.groups.iter().filter(|g|g.leaving.is_none()).count()<(2.*d).round() as usize && !candidates.is_empty() {
    let spot=candidates[self.random.int(candidates.len() as u32) as usize];let wanted=3+self.random.int(6);let mut birds=Vec::new();
    for _ in 0..24 {if birds.len()>=wanted as usize {break;}let x=spot[0].floor() as i32+self.random.int(5) as i32-2;let z=spot[2].floor() as i32+self.random.int(5) as i32-2;let Some(y)=seat(x,z) else {continue};if !y.is_finite() || (y-spot[1]).abs()>1.01 {continue;}
     let perch=[f64::from(x)+0.2+self.random.unit()*0.6,y,f64::from(z)+0.2+self.random.unit()*0.6];let angle=self.random.unit()*TAU;let figure=Figure {position:perch,previous:perch,yaw:(self.random.unit()*360.) as f32,size:((0.85+self.random.unit()*0.15)*size.max(1.)) as f32,wing:0.,perched:true};birds.push(Bird{figure,perch,angle});}
    if !birds.is_empty() {self.groups.push(Group{spot,age:0,stay:3600+self.random.int(4800),airborne:None,leaving:None,birds});}
   }
  }
  for group in &mut self.groups {group.age=group.age.saturating_add(1);let distance=(group.spot[0]-viewer[0]).hypot(group.spot[2]-viewer[2]);
   if group.leaving.is_none() && (!enabled || (rain && group.age>200)) {group.leaving=Some(0);group.airborne.get_or_insert(0);}
   let leaving=group.age>group.stay || group.leaving.is_some();
   if group.airborne.is_none() && (distance<10. || leaving) {group.airborne=Some(0);}
   if let Some(age)=group.airborne.as_mut() {*age=age.saturating_add(1);let a=*age;let land=a>300 && distance>16. && !leaving;let mut settled=true;
    for (i,bird) in group.birds.iter_mut().enumerate(){let f=&mut bird.figure;f.previous=f.position;bird.angle+=0.022+i as f64*0.001;let radius=if leaving {6.+f64::from(a)*0.08} else {9.+i as f64*0.7};let target=if land {bird.perch} else {[group.spot[0]+bird.angle.cos()*radius,group.spot[1]+(f64::from(a)*0.06).min(12.)+if leaving {f64::from(a)*0.02} else {0.},group.spot[2]+bird.angle.sin()*radius]};let pull=if land {0.035}else{0.06};let before=f.position;for j in 0..3 {f.position[j]+=(target[j]-f.position[j])*pull;}let dx=f.position[0]-before[0];let dz=f.position[2]-before[2];if dx.abs()+dz.abs()>0.01 {f.yaw=(-dx).atan2(dz).to_degrees() as f32;}f.wing=5.+(f64::from(group.age)*0.75+i as f64).sin() as f32*38.;f.perched=false;if (f.position[1]-bird.perch[1]).abs()>0.05 || (f.position[0]-bird.perch[0]).hypot(f.position[2]-bird.perch[2])>0.1 {settled=false;}}
    if land && settled {group.airborne=None;for b in &mut group.birds {b.figure.position=b.perch;b.figure.previous=b.perch;b.figure.perched=true;b.figure.wing=0.;}}
    if leaving && a>=1200 && group.leaving.is_none() {group.leaving=Some(0);}
   } else {for b in &mut group.birds {b.figure.previous=b.figure.position;if self.random.int(120)==0 {b.figure.yaw+=if self.random.int(2)==0 {90.} else {-90.};}}}
   if let Some(age)=group.leaving.as_mut(){*age+=1;}
  }
  self.groups.retain(|g|g.leaving.is_none_or(|age|age<120));
 }
 pub fn figures(&self)->impl Iterator<Item=Figure>+'_ {self.groups.iter().flat_map(move |g|g.birds.iter().map(move |b| {let mut f=b.figure;if !f.perched {f.position=crate::birds::keep_clear(f.position,self.viewer,self.eye_height);f.previous=crate::birds::keep_clear(f.previous,self.viewer,self.eye_height);}if let Some(age)=g.leaving {if age>=40 {f.size*=((120-age) as f32/80.).max(0.);}}f}))}
}
#[cfg(test)] mod tests {
 use super::*;
 fn tick(p:&mut Pigeons,v:[f64;3],rain:bool,on:bool){p.tick(v,1.62,160.,100.,1.,true,rain,on,|_,_|Some(80.),|_,_|Some(80.));}
 #[test] fn perches_take_off_and_return_when_viewer_leaves(){let mut p=Pigeons::new(1);p.cooldown=1;p.probe=1;tick(&mut p,[0.,64.,0.],false,true);assert_eq!(p.groups.len(),1);assert!(p.figures().all(|f|f.perched));let s=p.groups[0].spot;tick(&mut p,[s[0],64.,s[2]],false,true);assert!(p.figures().all(|f|!f.perched));for _ in 0..600 {tick(&mut p,[s[0]+50.,64.,s[2]],false,true);}assert!(p.groups[0].airborne.is_none());assert!(p.figures().any(|f|f.perched));}
 #[test] fn no_sites_or_disabled_never_spawn_and_existing_fade(){let mut p=Pigeons::new(2);p.cooldown=1;p.tick([0.,64.,0.],1.62,160.,100.,1.,true,false,true,|_,_|None,|_,_|None);assert!(p.groups.is_empty());p.cooldown=1;p.probe=1;tick(&mut p,[0.,64.,0.],false,true);assert_eq!(p.groups.len(),1);tick(&mut p,[0.,64.,0.],false,false);assert!(p.groups[0].leaving.is_some());for _ in 0..119 {tick(&mut p,[0.,64.,0.],false,false);}assert!(p.groups.is_empty());}
}
