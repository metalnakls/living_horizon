//! World-scoped schedule for rare ambient scenes.
const FIRST:[u32;23]=[0,3,5,0,0,0,6,8,4,5,4,3,2,6,3,2,7,3,2,3,5,0,0];
const MAGIC:&[u8;8]=b"LHEGG001";
const NONE:u32=u32::MAX;
/// Persisted counters. The current light transition is deliberately session-only.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Calendar {pub days:u32,pub quiet_until:u32,from:[u32;3],came:[u32;3],bright:Option<bool>}
impl Calendar {
 pub fn new(mut roll:impl FnMut(u32)->u32)->Self {Self{days:0,quiet_until:0,from:[2+roll(2)%2,2+roll(2)%2,2+roll(2)%2],came:[NONE;3],bright:None}}
 /// A day is counted on a dark-to-bright transition in the overworld, including a slept night.
 pub fn tick(&mut self,overworld:bool,bright:bool)->bool {if !overworld {self.bright=None;return false;}let dawn=self.bright==Some(false)&&bright;self.bright=Some(bright);if dawn {self.days=self.days.saturating_add(1);}dawn}
 pub fn allows(&self,number:usize)->bool {FIRST.get(number).is_some_and(|first|number>0 && self.days>=*first && self.days>=self.quiet_until)}
 pub fn shown(&mut self,random:u32){self.quiet_until=self.days.saturating_add(2+random%3);}
 fn daily_index(number:usize)->Option<usize>{match number {3..=5=>Some(number-3),_=>None}}
 pub fn daily_due(&self,number:usize)->bool {Self::daily_index(number).is_some_and(|i|self.days>=self.from[i] && self.came[i]!=self.days)}
 pub fn daily_came(&mut self,number:usize){if let Some(i)=Self::daily_index(number){self.came[i]=self.days;}}
 pub fn daily_seen(&mut self,number:usize,random:u32){if let Some(i)=Self::daily_index(number){self.from[i]=self.days.saturating_add(1+random%3);}}
 pub fn encode(&self)->Vec<u8> {let mut out=MAGIC.to_vec();for v in [self.days,self.quiet_until,self.from[0],self.from[1],self.from[2],self.came[0],self.came[1],self.came[2]]{out.extend(v.to_be_bytes());}out}
 pub fn decode(data:&[u8])->Option<Self> {if data.len()!=40 || &data[..8]!=MAGIC{return None;}let mut values=[0;8];for (i,n) in values.iter_mut().enumerate(){*n=u32::from_be_bytes(data[8+i*4..12+i*4].try_into().ok()?);}if values[0]==NONE || values[1]==NONE || values[2..5].contains(&NONE){return None;}Some(Self{days:values[0],quiet_until:values[1],from:[values[2],values[3],values[4]],came:[values[5],values[6],values[7]],bright:None})}
}
/// Private append-only calendar history; invalid or unknown revisions are never overwritten.
pub struct Store {path:std::path::PathBuf,pub calendar:Calendar}
impl Store {
 pub fn open(path:std::path::PathBuf,mut roll:impl FnMut(u32)->u32)->std::io::Result<Self> {
  let revisions=crate::journal::read(&path)?;
  if revisions.damaged {return Err(std::io::Error::new(std::io::ErrorKind::InvalidData,"damaged calendar history"));}
  let calendar=match revisions.current {Some(data)=>Calendar::decode(&data).ok_or_else(||std::io::Error::new(std::io::ErrorKind::InvalidData,"unknown calendar revision"))?,None=>{let c=Calendar::new(&mut roll);crate::journal::append(&path,&c.encode())?;c}};
  Ok(Self{path,calendar})
 }
 /// A failed save does not advance the in-memory calendar.
 pub fn tick(&mut self,overworld:bool,bright:bool)->std::io::Result<bool> {
  let before=self.calendar.clone();if !self.calendar.tick(overworld,bright){return Ok(false);}
  if let Err(e)=crate::journal::append(&self.path,&self.calendar.encode()){self.calendar=before;return Err(e);}Ok(true)
 }
 pub fn save(&self)->std::io::Result<bool> {crate::journal::append(&self.path,&self.calendar.encode())}
 pub fn shown(&mut self,random:u32)->std::io::Result<()> {let before=self.calendar.clone();self.calendar.shown(random);if let Err(e)=self.save(){self.calendar=before;return Err(e);}Ok(())}
 pub fn daily_came(&mut self,number:usize)->std::io::Result<()> {let before=self.calendar.clone();self.calendar.daily_came(number);if let Err(e)=self.save(){self.calendar=before;return Err(e);}Ok(())}
 pub fn daily_seen(&mut self,number:usize,random:u32)->std::io::Result<()> {let before=self.calendar.clone();self.calendar.daily_seen(number,random);if let Err(e)=self.save(){self.calendar=before;return Err(e);}Ok(())}
}
#[cfg(test)] mod tests {
 use super::*;
 #[test] fn calendar_counts_only_known_overworld_dawns_and_round_trips(){let mut c=Calendar::new(|_|0);assert!(!c.tick(true,true));assert!(!c.tick(true,false));assert!(c.tick(true,true));assert_eq!(c.days,1);c.tick(false,false);assert!(!c.tick(true,true));assert_eq!(Calendar::decode(&c.encode()).unwrap().days,1);assert!(Calendar::decode(&c.encode()[..39]).is_none());}
 #[test] fn quiet_days_and_daily_events_follow_schedule(){let mut c=Calendar::new(|_|0);assert!(!c.allows(1));c.days=3;assert!(c.allows(1));assert!(c.daily_due(3));c.daily_came(3);assert!(!c.daily_due(3));c.daily_seen(3,2);c.shown(1);assert!(!c.allows(2));c.days=6;assert!(c.daily_due(3));assert!(c.allows(2));}
 #[test] fn store_preserves_revisions_and_reopens(){let p=std::env::temp_dir().join(format!("living-calendar-{}-{}",std::process::id(),std::thread::current().name().unwrap_or("test")));let mut s=Store::open(p.clone(),|_|0).unwrap();s.tick(true,false).unwrap();assert!(s.tick(true,true).unwrap());let r=crate::journal::read(&p).unwrap();assert_eq!(Calendar::decode(&r.previous.unwrap()).unwrap().days,0);assert_eq!(Calendar::decode(&r.current.unwrap()).unwrap().days,1);assert_eq!(Store::open(p.clone(),|_|1).unwrap().calendar.days,1);std::fs::remove_file(p).unwrap();}
 #[test] fn store_refuses_unknown_revision(){let p=std::env::temp_dir().join(format!("living-calendar-unknown-{}",std::process::id()));crate::journal::append(&p,b"unrecognized").unwrap();assert!(Store::open(p.clone(),|_|0).is_err());assert_eq!(crate::journal::read(&p).unwrap().current.unwrap(),b"unrecognized");std::fs::remove_file(p).unwrap();}
}
