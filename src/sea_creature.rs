//! A huge sea creature rises, dives and slaps its tail on the water.
const WATERLINE:f32=-0.15;
const SKIN:u32=0x34404c;const SHEEN:u32=0x4a5866;const FIN:u32=0x2a333d;const FOAM:u32=0xe6eef2;
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Part {pub min:[f32;3],pub max:[f32;3],pub color:u32}
#[derive(Clone,Debug,PartialEq)]
pub struct Geometry {pub boxes:Vec<Part>,pub tail_angle:f32}
#[derive(Clone,Copy,Debug)]
struct Drop {x:f32,z:f32,vx:f32,vy:f32,vz:f32,size:f32,delay:f32}
pub fn ocean(name:&str)->bool {name.to_ascii_lowercase().contains("ocean")}
/// A candidate needs an ocean center and seven known open-water samples.
pub fn open_water(biome:&str,columns:[Option<f64>;7])->Option<f64> {
 if !ocean(biome) || columns.iter().any(|c|c.is_none_or(|y|!y.is_finite())) {return None;}
 columns[0]
}
fn smooth(t:f32)->f32 {let t=t.clamp(0.,1.);t*t*(3.-2.*t)}
fn lerp(a:f32,b:f32,t:f32)->f32 {a+(b-a)*t}
fn cut(out:&mut Vec<Part>,lo:[f32;3],hi:[f32;3],color:u32) {let from=lo[1].max(WATERLINE);if hi[1]>from {out.push(Part{min:[lo[0],from,lo[2]],max:hi,color});}}
/// The 13 segmented back, ridge, dorsal fin and surface foam.
fn back(out:&mut Vec<Part>,t:f32) {
 let lift=if t<60. {lerp(-3.5,1.6,smooth(t/60.))} else if t<140. {1.6+0.12*((t-60.)*0.08).sin()} else {lerp(1.6,-4.5,smooth((t-140.)/60.))};
 let crest=8.-16.*t/200.;
 for i in 0..13 {let z=-12.+2.*i as f32;let r=2.6*(1.-(z/14.).powi(2)).max(0.05).sqrt();let top=lift-0.018*(z-crest).powi(2);if top<=WATERLINE {continue;}let bottom=top-1.6*r;
  cut(out,[-r,bottom,z-1.],[r,top,z+1.],SKIN);cut(out,[-r*0.5,top-0.01,z-1.],[r*0.5,top+0.08,z+1.],SHEEN);
  if (-10. ..=4.).contains(&z){cut(out,[-0.12,top,z-0.35],[0.12,top+0.45,z+0.35],FIN);}
  if i==3 {cut(out,[-0.2,top,z-1.],[0.2,top+1.,z+0.8],FIN);cut(out,[-0.15,top+1.,z-0.9],[0.15,top+1.5,z],FIN);}
  if bottom<0.1 {cut(out,[-r-0.35,-0.12,z-1.1],[r+0.35,0.06,z+1.1],FOAM);}
 }
}
/// Tail pieces use a shared X rotation around the waterline while they slap down.
fn tail(out:&mut Vec<Part>,t:f32)->f32 {
 let raised=if t<50. {lerp(-7.5,0.,smooth(t/50.))}else{0.08*(t*0.15).sin()};let fall=if t<90. {0.}else{((t-90.)/12.).clamp(0.,1.)};let base=5.+raised;
 cut(out,[-0.7,WATERLINE,-0.6],[0.7,base+0.6,0.6],SKIN);
 for side in [-1f32,1.] {for (x0,x1,y0,y1) in [(0.3,2.,base,base+1.5),(2.,3.8,base+0.4,base+2.),(3.8,5.4,base+0.9,base+2.5)] {let a=side*x0;let b=side*x1;cut(out,[a.min(b),y0,-0.22],[a.max(b),y1,0.22],FIN);}}
 if t>40. && fall==0. {for k in 0..6 {let dx=if k%2==0 {1.}else{-1.}*(1.2+0.8*(k/2) as f32);let drop=(t+k as f32*7.)%18.;let y=base+0.4*(k/2) as f32-drop*drop*0.03;cut(out,[dx-0.08,y-0.25,-0.08],[dx+0.08,y,0.08],FOAM);}}
 90.*fall*fall
}
fn splash(out:&mut Vec<Part>,drops:&[Drop],t:f32){if t<30. {let spread=6.+t*0.06;cut(out,[-spread,-0.12,-0.6],[spread,0.04,8.2+t*0.06],FOAM);}
 for d in drops {let own=t-d.delay;if own<0. {continue;}let x=d.x+d.vx*own;let z=d.z+d.vz*own;let y=d.vy*own-0.5*0.035*own*own;let h=d.size/2.;cut(out,[x-h,y-h,z-h],[x+h,y+h,z+h],FOAM);}}
fn random(seed:&mut u64)->f32 {*seed=seed.wrapping_add(0x9e3779b97f4a7c15);let mut z=*seed;z=(z^(z>>30)).wrapping_mul(0xbf58476d1ce4e5b9);z=(z^(z>>27)).wrapping_mul(0x94d049bb133111eb);((z^(z>>31))>>40) as f32/(1u32<<24) as f32}
pub struct SeaCreature {origin:[f64;3],direction:[f64;2],age:u32,drops:Vec<Drop>}
impl SeaCreature {
 pub fn begin(origin:[f64;3],direction:[f64;2],seed:u64)->Option<Self> {if !origin.iter().chain(direction.iter()).all(|n|n.is_finite()){return None;}let n=direction[0].hypot(direction[1]);if n<1e-8{return None;}let mut seed=seed;let drops=(0..22).map(|_|{let x=(random(&mut seed)-0.5)*11.;Drop{x,z:1.+random(&mut seed)*6.5,vx:(random(&mut seed)-0.5)*0.16,vy:0.3+random(&mut seed)*0.35,vz:(random(&mut seed)-0.5)*0.16,size:0.3+random(&mut seed)*if x.abs()<3. {0.9}else{0.5},delay:(random(&mut seed)*6.).floor()}}).collect();Some(Self{origin,direction:[direction[0]/n,direction[1]/n],age:0,drops})}
 pub fn age(&self)->u32 {self.age}
 pub fn position(&self,partial:f32)->[f64;3] {let t=(self.age as f32+partial.clamp(0.,1.)).min(260.) as f64;[self.origin[0]+self.direction[0]*t*0.08,self.origin[1],self.origin[2]+self.direction[1]*t*0.08]}
 pub fn yaw(&self)->f32 {(-self.direction[0]).atan2(self.direction[1]).to_degrees() as f32}
 pub fn tick(&mut self,viewer:[f64;3],drawn:bool)->bool {if !viewer.iter().all(|n|n.is_finite())||!drawn{return false;}self.age=self.age.saturating_add(1);let p=self.position(0.);self.age<=440&&(viewer[0]-p[0]).hypot(viewer[2]-p[2])>=60.}
 pub fn geometry(&self,partial:f32)->Geometry {let t=self.age as f32+partial.clamp(0.,1.);let mut boxes=Vec::new();let mut tail_angle=0.;if t<200. {back(&mut boxes,t);}else if (260. ..362.).contains(&t){tail_angle=tail(&mut boxes,t-260.);}else if (362. ..420.).contains(&t){splash(&mut boxes,&self.drops,t-362.);}Geometry{boxes,tail_angle}}
}
#[cfg(test)] mod tests {
 use super::*;
 fn s()->SeaCreature {SeaCreature::begin([150.,63.,0.],[1.,0.],42).unwrap()}
 #[test] fn rises_and_never_renders_below_water(){let mut s=s();assert!(s.geometry(0.).boxes.is_empty());for _ in 0..80{assert!(s.tick([0.;3],true));}let g=s.geometry(0.);assert!(g.boxes.iter().any(|b|b.color==SKIN));assert!(g.boxes.iter().all(|b|b.min[1]>=WATERLINE));}
 #[test] fn dives_then_tail_rises_slaps_and_splashes(){let mut s=s();for _ in 0..200{s.tick([0.;3],true);}assert!(s.geometry(0.).boxes.is_empty());for _ in 0..110{s.tick([0.;3],true);}let g=s.geometry(0.);assert!(g.boxes.iter().any(|b|b.color==FIN));assert_eq!(g.tail_angle,0.);for _ in 0..46{s.tick([0.;3],true);}assert!(s.geometry(0.).tail_angle>0.);for _ in 0..10{s.tick([0.;3],true);}assert!(s.geometry(0.).boxes.iter().any(|b|b.color==FOAM));}
 #[test] fn motion_stops_at_tail_and_lifetime_ends(){let mut s=s();for _ in 0..260{assert!(s.tick([0.;3],true));}let p=s.position(0.);for _ in 0..180{assert!(s.tick([0.;3],true));}assert_eq!(p,s.position(0.));assert!(!s.tick([0.;3],true));}
 #[test] fn nearby_or_undrawn_cancels(){assert!(!s().tick([100.,63.,0.],true));assert!(!s().tick([0.;3],false));assert!(SeaCreature::begin([0.;3],[0.;2],1).is_none());}
 #[test] fn open_water_rejects_land_unknown_and_non_oceans(){let mut samples=[Some(63.);7];assert_eq!(open_water("minecraft:deep_ocean",samples),Some(63.));samples[4]=None;assert_eq!(open_water("minecraft:ocean",samples),None);samples[4]=Some(f64::NAN);assert_eq!(open_water("minecraft:ocean",samples),None);assert_eq!(open_water("minecraft:river",[Some(63.);7]),None);}
 #[test] fn ocean_biome_matching_is_case_insensitive(){assert!(ocean("minecraft:deep_cold_ocean"));assert!(ocean("MOD:OCEAN"));assert!(!ocean("minecraft:river"));}
}
