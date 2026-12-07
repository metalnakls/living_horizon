//! Coordination for pairs of visual offline players.
use std::collections::HashMap;

pub const REACH: f64 = 24.;
pub const SPACING: f64 = 16.;
pub const GAP: f64 = 2.;
pub const WAIT: u64 = 600;

#[derive(Clone, Debug)]
pub struct Pair {
    pub caller: String,
    pub listener: String,
    pub started: u64,
    pub arrived: Option<u64>,
    pub duration: u64,
    pub route: Vec<[f64; 3]>,
    pub cursor: usize,
    pub failed: bool,
}

#[derive(Default)]
pub struct Book { pairs: Vec<Pair> }
impl Book {
    pub fn pairs(&self) -> &[Pair] { &self.pairs }
    pub fn partner(&self, name: &str) -> Option<&Pair> {
        self.pairs.iter().find(|p| p.caller == name || p.listener == name)
    }
    pub fn partner_mut(&mut self, name: &str) -> Option<&mut Pair> {
        self.pairs.iter_mut().find(|p| p.caller == name || p.listener == name)
    }
    /// A caller and listener are reserved together, including during the walk.
    pub fn begin(&mut self, caller: &str, listener: &str, positions: &HashMap<String,[f64;3]>, tick: u64, duration: u64) -> bool {
        if caller == listener || self.partner(caller).is_some() || self.partner(listener).is_some() { return false; }
        let (Some(a),Some(b)) = (positions.get(caller),positions.get(listener)) else { return false };
        if !a.iter().chain(b.iter()).all(|n| n.is_finite()) || distance2(*a,*b) > REACH*REACH { return false; }
        if self.pairs.iter().any(|p| positions.get(&p.caller).into_iter().chain(positions.get(&p.listener)).any(|q| distance2(*q,*b) < SPACING*SPACING)) { return false; }
        self.pairs.push(Pair { caller: caller.into(), listener: listener.into(), started: tick, arrived: None, duration: duration.clamp(400,799), route: Vec::new(), cursor: 0, failed: false });
        true
    }
    /// The listener waits at most 600 ticks; after arrival both use one shared clock.
    pub fn arrive(&mut self, caller: &str, tick: u64) -> bool {
        let Some(p) = self.pairs.iter_mut().find(|p| p.caller == caller && p.arrived.is_none()) else { return false };
        if tick.saturating_sub(p.started) >= WAIT { return false; }
        p.arrived = Some(tick); true
    }
    /// Drop both halves when a player disappears, becomes unavailable or moves too far.
    pub fn retain(&mut self, tick: u64, mut position: impl FnMut(&str) -> Option<[f64;3]>) {
        self.pairs.retain(|p| {
            if p.failed { return false; }
            let (Some(a),Some(b)) = (position(&p.caller),position(&p.listener)) else { return false };
            if !a.iter().chain(b.iter()).all(|n| n.is_finite()) { return false; }
            match p.arrived {
                None => tick.saturating_sub(p.started) < WAIT,
                Some(at) => tick.saturating_sub(at) < p.duration && distance2(a,b) <= (GAP+2.)*(GAP+2.),
            }
        });
    }
    pub fn cancel(&mut self, name: &str) { self.pairs.retain(|p| p.caller != name && p.listener != name); }
}
fn distance2(a:[f64;3], b:[f64;3]) -> f64 { (0..3).map(|i| (a[i]-b[i]).powi(2)).sum() }

/// Nodding and head sway for alternating 60-tick speaking turns.
pub fn pose(tick: u64, caller: bool) -> (f32,f32) {
    let speaking = (tick / 60) % 2 == if caller { 0 } else { 1 };
    let nod = if speaking { (tick as f64 * 0.5).sin() as f32 * 7. } else if tick % 90 < 12 { 6. } else { 0. };
    let sway = if speaking { (tick as f64 * 0.17).sin() as f32 * 6. } else { 0. };
    (nod,sway)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn people() -> HashMap<String,[f64;3]> { [("a",[0.,64.,0.]),("b",[3.,64.,0.]),("c",[5.,64.,0.]),("d",[7.,64.,0.]),("e",[40.,64.,0.]),("f",[42.,64.,0.])].into_iter().map(|(n,p)|(n.into(),p)).collect() }
    #[test] fn pairs_reserve_both_people_and_keep_other_chats_apart() {
        let p=people(); let mut b=Book::default();
        assert!(b.begin("a","b",&p,10,500));
        assert!(!b.begin("a","c",&p,10,500));
        assert!(!b.begin("c","d",&p,10,500));
        assert!(b.begin("e","f",&p,10,500));
        b.cancel("b"); assert!(b.partner("a").is_none());
        assert!(b.begin("c","d",&p,11,500));
    }
    #[test] fn waiting_expiry_and_interruptions_free_both_sides() {
        let mut p=people(); let mut b=Book::default();
        assert!(b.begin("a","b",&p,0,400));
        b.retain(599,|n|p.get(n).copied()); assert!(b.partner("a").is_some());
        b.retain(600,|n|p.get(n).copied()); assert!(b.partner("a").is_none());
        assert!(b.begin("a","b",&p,700,400)); assert!(b.arrive("a",701));
        p.insert("b".into(),[5.,64.,0.]); b.retain(702,|n|p.get(n).copied()); assert!(b.partner("a").is_none());
    }
    #[test] fn shared_clock_ends_pair_and_speakers_alternate() {
        let p=people(); let mut b=Book::default(); assert!(b.begin("a","b",&p,0,400)); assert!(b.arrive("a",1));
        b.retain(400,|n|p.get(n).copied()); assert!(b.partner("b").is_some());
        b.retain(401,|n|p.get(n).copied()); assert!(b.partner("b").is_none());
        assert_ne!(pose(61,true),pose(61,false));
    }
}
