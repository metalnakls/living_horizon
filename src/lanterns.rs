//! Lanterns rise from villages, drift on a common wind and fade at dawn.
#[derive(Clone,Copy,Debug)]
pub struct Lantern {pub origin:[f64;3],pub ceiling:f64,pub phase:f32,pub green:f32,pub delay:u32,pub climb:u32}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Sample {pub position:[f64;3],pub alpha:f32,pub flicker:f32,pub green:f32,pub tip_x:f32,pub tip_z:f32}
fn finite(p:[f64;3])->bool {p.iter().all(|n|n.is_finite())}
/// Distinct nearby village markers, retaining first occurrence.
pub fn villages(markers:&[[f64;3]],viewer:[f64;3],reach:f64)->Vec<[f64;3]> {if !finite(viewer)||!reach.is_finite(){return Vec::new();}let far=reach.min(400.);let mut out:Vec<[f64;3]>=Vec::new();for &p in markers {if !finite(p){continue;}let dist=(p[0]-viewer[0]).hypot(p[2]-viewer[2]);if dist<80.||dist>far||out.iter().any(|q|(p[0]-q[0]).hypot(p[2]-q[2])<30.){continue;}out.push(p);}out}
/// Height and eased elapsed time, preserving the original 60-tick lift.
pub fn rise(t:f64,ceiling:f64,climb:u32)->Option<(f64,f64)> {if !t.is_finite()||t<0.||!ceiling.is_finite()||ceiling<=0.||climb==0{return None;}let going=if t<60.{t*t/120.}else{t-30.};Some((ceiling*going/f64::from(climb),going))}
pub struct Lanterns {center:[f64;3],lanterns:Vec<Lantern>,wind:[f64;2],age:u32,end:u32,leaving:Option<u32>,called:bool}
impl Lanterns {
 pub fn begin(center:[f64;3],lanterns:Vec<Lantern>,wind:[f64;2],called:bool)->Option<Self> {if !finite(center)||lanterns.is_empty()||lanterns.len()>240||!wind.iter().all(|n|n.is_finite())||lanterns.iter().any(|l|!finite(l.origin)||!l.ceiling.is_finite()||!(120. ..=200.).contains(&l.ceiling)||!l.phase.is_finite()||!l.green.is_finite()||!(150. ..=205.).contains(&l.green)||l.delay>=400||!(1000..=1500).contains(&l.climb)){return None;}let end=lanterns.iter().map(|l|l.delay+l.climb+31).max()?;Some(Self{center,lanterns,wind,age:0,end,leaving:None,called})}
 pub fn tick(&mut self,viewer:[f64;3],drawn:bool,bright:bool)->bool {if !finite(viewer)||!drawn{return false;}self.age=self.age.saturating_add(1);if self.age>self.end||(viewer[0]-self.center[0]).hypot(viewer[2]-self.center[2])<48.{return false;}if self.leaving.is_none()&&!self.called&&bright{self.leaving=Some(0);}if let Some(t)=&mut self.leaving {*t+=1;if *t>60{return false;}}true}
 pub fn center(&self)->[f64;3]{self.center}
 pub fn age(&self)->u32{self.age}
 pub fn samples(&self,partial:f32)->Vec<Sample> {let partial=partial.clamp(0.,1.);let time=self.age as f64+f64::from(partial);let shown=self.leaving.map_or(1.,|t|(1.-(t as f32+partial)/60.).clamp(0.,1.));self.lanterns.iter().filter_map(|l|{let t=time-f64::from(l.delay);let (h,going)=rise(t,l.ceiling,l.climb)?;if h>=l.ceiling{return None;}let alpha=shown*(t/40.).min(1.) as f32*(((1.-h/l.ceiling)/0.2).clamp(0.,1.) as f32);if alpha<=0.01{return None;}let carried=going*(0.4+0.6*(h/60.).min(1.));let phase=f64::from(l.phase);let x=l.origin[0]+self.wind[0]*carried+0.8*(t*0.03+phase).sin();let z=l.origin[2]+self.wind[1]*carried+0.8*(t*0.025+phase*1.7).cos();let flicker=(0.8+0.2*(0.5+0.5*(t*0.7+phase).sin()*(t*0.23+phase*2.).sin())) as f32;Some(Sample{position:[x,l.origin[1]+h,z],alpha,flicker,green:l.green,tip_x:(6.*(t*0.021+phase).sin()) as f32,tip_z:(6.*(t*0.017+phase*1.3).cos()) as f32})}).collect()}
}
#[cfg(test)] mod tests {
 use super::*;
 fn spec(delay:u32)->Lantern {Lantern{origin:[100.,65.,0.],ceiling:120.,phase:0.,green:180.,delay,climb:1000}}
 fn scene()->Lanterns {Lanterns::begin([100.,64.,0.],vec![spec(0),spec(200)],[0.03,0.],false).unwrap()}
 #[test] fn village_markers_deduplicate_and_respect_range(){let got=villages(&[[90.,0.,0.],[100.,0.,0.],[140.,0.,0.],[20.,0.,0.],[500.,0.,0.]],[0.;3],400.);assert_eq!(got,vec![[90.,0.,0.],[140.,0.,0.]]);}
 #[test] fn village_dedup_does_not_discard_candidates_before_shuffle(){let points:Vec<_>=(0..8).map(|i|[80.+i as f64*35.,64.,0.]).collect();assert_eq!(villages(&points,[0.;3],400.).len(),8);}
 #[test] fn lift_eases_into_steady_rise(){assert_eq!(rise(0.,120.,1000),Some((0.,0.)));assert_eq!(rise(60.,120.,1000),Some((3.6,30.)));assert_eq!(rise(90.,120.,1000),Some((7.2,60.)));assert!(rise(-1.,120.,1000).is_none());}
 #[test] fn release_is_staggered_and_wind_drifts(){let mut s=scene();assert!(s.samples(0.).is_empty());for _ in 0..100{assert!(s.tick([0.;3],true,false));}let v=s.samples(0.);assert_eq!(v.len(),1);assert!(v[0].position[0]>100.);assert!(v[0].position[1]>65.);for _ in 0..150{s.tick([0.;3],true,false);}assert_eq!(s.samples(0.).len(),2);}
 #[test] fn dawn_fades_over_sixty_ticks_and_near_ends(){let mut s=scene();for _ in 0..100{s.tick([0.;3],true,false);}let before=s.samples(0.)[0].alpha;assert!(s.tick([0.;3],true,true));for _ in 0..29{assert!(s.tick([0.;3],true,true));}assert!(s.samples(0.)[0].alpha<before);for _ in 0..30{assert!(s.tick([0.;3],true,true));}assert!(!s.tick([0.;3],true,true));assert!(!scene().tick([53.,64.,0.],true,false));}
 #[test] fn called_scene_ignores_dawn_and_invalid_specs_are_rejected(){let mut s=Lanterns::begin([100.,64.,0.],vec![spec(0)],[0.03,0.],true).unwrap();for _ in 0..100{assert!(s.tick([0.;3],true,true));}let mut bad=spec(0);bad.ceiling=f64::NAN;assert!(Lanterns::begin([100.,64.,0.],vec![bad],[0.,0.],false).is_none());}
}
