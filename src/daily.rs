//! Daily encounters choose a time once per lived day and retry if no place is found.
use crate::calendar::Calendar;
pub struct Daily {number:usize,day:Option<u32>,wait:u32}
impl Daily {
 pub fn new(number:usize)->Option<Self> {(3..=5).contains(&number).then_some(Self{number,day:None,wait:0})}
 pub fn due(&mut self,calendar:&Calendar,random:u32)->bool {
  if self.day!=Some(calendar.days){self.day=Some(calendar.days);self.wait=600+random%21000;}
  if !calendar.daily_due(self.number){return false;}self.wait=self.wait.saturating_sub(1);if self.wait>0{return false;}self.wait=200;true
 }
}
#[cfg(test)] mod tests {
 use super::*;
 #[test] fn waits_for_its_scheduled_day_and_retries_after_failed_search(){let mut c=Calendar::new(|_|0);let mut d=Daily::new(3).unwrap();for _ in 0..1000 {assert!(!d.due(&c,0));}c.days=2;for _ in 0..599 {assert!(!d.due(&c,0));}assert!(d.due(&c,0));for _ in 0..199 {assert!(!d.due(&c,0));}assert!(d.due(&c,0));c.daily_came(3);for _ in 0..300 {assert!(!d.due(&c,0));}}
 #[test] fn new_dawn_draws_a_fresh_time(){let mut c=Calendar::new(|_|0);c.days=2;let mut d=Daily::new(4).unwrap();for _ in 0..599 {assert!(!d.due(&c,0));}c.days=3;assert!(!d.due(&c,200));for _ in 0..798 {assert!(!d.due(&c,0));}assert!(d.due(&c,0));assert!(Daily::new(2).is_none());}
}
