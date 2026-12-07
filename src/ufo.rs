//! A visual saucer visits a remembered cow.
/// One eligible remembered cow. Candidates already exclude live or handover figures.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Cow {pub id:[i32;4],pub position:[f64;3],pub adult:bool}
/// Prefer a cow within roughly 45 degrees of the view; otherwise choose one around the player.
pub fn choose_cow(cows:&[Cow],viewer:[f64;3],yaw_degrees:f64,called:bool,reach:f64,random:u64)->Option<Cow> {
 if !viewer.iter().all(|n|n.is_finite()) || !yaw_degrees.is_finite() || !reach.is_finite(){return None;}
 let yaw=yaw_degrees.to_radians();let look=[-yaw.sin(),yaw.cos()];let min=if called {24.}else{80.};let max=reach.min(400.);let mut ahead=Vec::new();let mut around=Vec::new();
 for cow in cows.iter().copied().filter(|c|c.adult && c.position.iter().all(|n|n.is_finite())) {let dx=cow.position[0]-viewer[0];let dz=cow.position[2]-viewer[2];let distance=dx.hypot(dz);if distance<min || distance>max {continue;}if (dx*look[0]+dz*look[1])/distance>0.7 {ahead.push(cow);}else{around.push(cow);}}
 let candidates=if ahead.is_empty(){&around}else{&ahead};if candidates.is_empty(){None}else{Some(candidates[(random%candidates.len() as u64) as usize])}
}
/// A visual twin rises under the saucer; the remembered cow remains untouched.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct UfoFrame {pub previous:[f64;3],pub position:[f64;3],pub ground:[f64;3],pub cow_y:f64,pub cow_visible:bool,pub beam:f32,pub spin:f32,pub tilt:f32,pub heading:f32}
pub struct Ufo {ground:[f64;3],from:[f64;3],away:[f64;2],position:[f64;3],previous:[f64;3],heading:f32,age:u32,out:f64,speed:f64,frame:UfoFrame}
impl Ufo {
 /// The caller chooses valid dry ground alongside an adult remembered cow and an approach angle.
 pub fn begin(ground:[f64;3],angle:f64,turn_right:bool)->Option<Self> {if !ground.iter().all(|n|n.is_finite()) || !angle.is_finite(){return None;}let from=[ground[0]+angle.sin()*420.,ground[1]+90.,ground[2]+angle.cos()*420.];let leave=angle+if turn_right {std::f64::consts::FRAC_PI_2}else{-std::f64::consts::FRAC_PI_2};let heading=(-(ground[0]-from[0])).atan2(ground[2]-from[2]).to_degrees() as f32;let frame=UfoFrame{previous:from,position:from,ground,cow_y:ground[1],cow_visible:true,beam:0.,spin:0.,tilt:0.,heading};Some(Self{ground,from,away:[leave.sin(),leave.cos()],position:from,previous:from,heading,age:0,out:0.,speed:0.,frame})}
 /// Advance one client tick; returns false once the saucer is too small or has timed out.
 pub fn tick(&mut self,viewer:[f64;3],pixels_per_radian:f64)->bool {if !viewer.iter().all(|n|n.is_finite()) || !pixels_per_radian.is_finite() || pixels_per_radian<=0. {return false;}self.age=self.age.saturating_add(1);self.previous=self.position;let hover=self.ground[1]+16.+0.4*(f64::from(self.age)*0.15).sin();let mut beam=0.;let tilt;
  if self.age<=240 {let t=f64::from(self.age)/240.;let ease=1.-(1.-t).powi(3);self.position=[self.from[0]+(self.ground[0]-self.from[0])*ease,self.from[1]+(hover-self.from[1])*ease,self.from[2]+(self.ground[2]-self.from[2])*ease];tilt=(14.*(1.-ease)) as f32;}
  else if self.age<=520 {self.position=[self.ground[0],hover,self.ground[2]];tilt=0.;if self.age<=300 {beam=(self.age-240) as f32/60.;}else if self.age<=480 {beam=1.;}else {beam=(1.-(self.age-480) as f32/20.).max(0.);}}
  else {let k=self.age-520;self.heading=(-self.away[0]).atan2(self.away[1]).to_degrees() as f32;self.speed=(self.speed+0.02).min(4.);self.out+=self.speed;self.position=[self.ground[0]+self.away[0]*self.out,self.ground[1]+16.+self.out*0.3,self.ground[2]+self.away[1]*self.out];tilt=(k as f32*0.15).min(25.);let distance=((0..3).map(|i|(self.position[i]-viewer[i]).powi(2)).sum::<f64>()).sqrt();if k>6000 || (distance>0. && 14./distance*pixels_per_radian<1.) {return false;}}
  let cow_y=if self.age<=300 {self.ground[1]}else if self.age<=480 {let t=f64::from(self.age-300)/180.;self.ground[1]+13.2*t*t*(3.-2.*t)}else{self.ground[1]+13.2};self.frame=UfoFrame{previous:self.previous,position:self.position,ground:self.ground,cow_y,cow_visible:self.age<=484,beam,spin:(self.age as f32*7.)%360.,tilt,heading:self.heading};true
 }
 pub fn frame(&self)->UfoFrame {self.frame}
}
#[cfg(test)] mod tests {
 use super::*;
 #[test] fn cow_selection_prefers_ahead_respects_reach_and_ignores_calves(){let cows=[Cow{id:[1;4],position:[0.,64.,100.],adult:true},Cow{id:[2;4],position:[100.,64.,0.],adult:true},Cow{id:[3;4],position:[0.,64.,90.],adult:false}];assert_eq!(choose_cow(&cows,[0.,64.,0.],0.,false,400.,0).unwrap().id,[1;4]);assert_eq!(choose_cow(&cows,[0.,64.,0.],90.,false,400.,0).unwrap().id,[1;4]);assert!(choose_cow(&cows,[0.,64.,0.],0.,false,79.,0).is_none());}
 #[test] fn saucer_approaches_beams_lifts_twin_and_leaves(){let mut u=Ufo::begin([10.,70.,20.],0.,true).unwrap();for _ in 0..240 {assert!(u.tick([0.,70.,0.],1000.));}assert!((u.frame().position[0]-10.).abs()<1e-8);assert_eq!(u.frame().beam,0.);for _ in 0..60 {u.tick([0.,70.,0.],1000.);}assert_eq!(u.frame().beam,1.);assert_eq!(u.frame().cow_y,70.);for _ in 0..180 {u.tick([0.,70.,0.],1000.);}assert!((u.frame().cow_y-83.2).abs()<1e-8);for _ in 0..5 {u.tick([0.,70.,0.],1000.);}assert!(!u.frame().cow_visible);for _ in 0..36 {u.tick([0.,70.,0.],1000.);}assert!(u.frame().position[0]>10.);}
}
