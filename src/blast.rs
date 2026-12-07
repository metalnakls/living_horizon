//! Visual creeper blast memory and airborne motion.
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug)]
pub struct Creeper { pub id: u32, pub position: [f64;3], pub swell: i32, pub max_swell: i32 }
impl Creeper {
    pub fn swelling(self) -> f64 { f64::from(self.swell) / f64::from(self.max_swell.saturating_sub(2).max(1)) }
}
fn distance2(a:[f64;3],b:[f64;3])->f64 { (0..3).map(|i|(a[i]-b[i]).powi(2)).sum() }

/// Remember only fuses seen from this figure. A vanished tracked fuse past 60%
/// is the original client's indication that it exploded.
#[derive(Clone, Default)]
pub struct Tracker { tracked: HashMap<u32,Creeper> }
impl Tracker {
    pub fn tick(&mut self, position:[f64;3], present:&[Creeper], scan:bool, mut seen:impl FnMut([f64;3])->bool) -> Vec<[f64;3]> {
        let ids:HashSet<u32>=present.iter().map(|c|c.id).collect();
        let mut blasts=Vec::new();
        self.tracked.retain(|id, old| {
            if !ids.contains(id) {
                if old.swelling()>0.6 && distance2(position,old.position)<=49. && seen([old.position[0],old.position[1]+1.,old.position[2]]) { blasts.push(old.position); }
                false
            } else if let Some(now)=present.iter().find(|c|c.id==*id) {
                *old=*now; distance2(position,now.position)<=196.
            } else { false }
        });
        if scan {
            for c in present {
                if c.swell>0 && distance2(position,c.position)<49. && !self.tracked.contains_key(&c.id) && seen([c.position[0],c.position[1]+1.,c.position[2]]) { self.tracked.insert(c.id,*c); }
            }
        }
        blasts
    }
}

#[derive(Clone, Debug)]
pub struct Flight { pub home:[f64;3], pub position:[f64;3], pub velocity:[f64;3], pub blast:[f64;3] }
impl Flight {
    pub fn new(position:[f64;3], blast:[f64;3]) -> Option<Self> {
        if !position.iter().chain(blast.iter()).all(|n|n.is_finite()) { return None; }
        let dx=position[0]-blast[0]; let dz=position[2]-blast[2]; let dist=dx.hypot(dz);
        if dist>7. { return None; }
        let strength=0.5+(1.-dist/7.)*1.2; let (nx,nz)=if dist<0.001 {(1.,0.)} else {(dx/dist,dz/dist)};
        Some(Self {home:position,position,velocity:[nx*strength,0.35+strength*0.3,nz*strength],blast})
    }
    /// Per-axis substeps prevent crossing thin obstacles; a missing floor leaves it airborne.
    pub fn tick(&mut self, mut fits:impl FnMut([f64;3])->bool, mut floor:impl FnMut([f64;3])->Option<f64>) -> bool {
        self.velocity[1]=(self.velocity[1]-0.08)*0.98; self.velocity[0]*=0.91; self.velocity[2]*=0.91;
        for axis in [0,2] {
            let count=(self.velocity[axis].abs()/0.1).ceil().max(1.) as usize; let step=self.velocity[axis]/count as f64;
            for _ in 0..count { let mut p=self.position; p[axis]+=step; if fits(p) { self.position=p; } else { self.velocity[axis]=0.; break; } }
        }
        let vy=self.velocity[1];
        if vy<=0. {
            if let Some(y)=floor(self.position).filter(|y| y.is_finite() && *y<=self.position[1]+0.01 && self.position[1]+vy<=*y) {
                let mut p=self.position; p[1]=y; if fits(p) { self.position=p; self.velocity=[0.;3]; return true; }
            }
        }
        let count=(vy.abs()/0.1).ceil().max(1.) as usize; let step=vy/count as f64;
        for _ in 0..count { let mut p=self.position; p[1]+=step; if fits(p) { self.position=p; } else { self.velocity[1]=0.; break; } }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn c(s:i32)->Creeper { Creeper{id:4,position:[2.,64.,0.],swell:s,max_swell:30} }
    #[test] fn only_a_seen_advanced_fuse_can_trigger() {
        let mut t=Tracker::default(); let p=[0.,64.,0.];
        t.tick(p,&[c(2)],true,|_|false); assert!(t.tick(p,&[],true,|_|true).is_empty());
        t.tick(p,&[c(2)],true,|_|true); t.tick(p,&[c(18)],false,|_|true); assert_eq!(t.tick(p,&[],false,|_|true),vec![[2.,64.,0.]]);
        t.tick(p,&[c(2)],true,|_|true); assert!(t.tick(p,&[],true,|_|true).is_empty());
    }
    #[test] fn blast_requires_line_of_sight_and_range() {
        let mut t=Tracker::default(); let p=[0.,64.,0.];
        t.tick(p,&[c(20)],true,|_|true); assert!(t.tick(p,&[],false,|_|false).is_empty());
        assert!(Flight::new([8.,64.,0.],[0.,64.,0.]).is_none());
    }
    #[test] fn flight_rises_lands_and_obeys_walls() {
        let mut f=Flight::new([1.,64.,0.],[0.,64.,0.]).unwrap(); let mut high=64.; let mut landed=false;
        for _ in 0..200 { landed=f.tick(|p|p[0]<2. && p[1]>=64., |_|Some(64.)); high=f.position[1].max(high); if landed {break;} }
        assert!(landed); assert!(high>64.5); assert!(f.position[0]<2.); assert_eq!(f.position[1],64.);
    }
}
