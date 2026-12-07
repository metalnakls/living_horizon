//! Bounded and versioned offline-player records; fake host players are never saved.
use crate::protocol::{Look, Mount, Player};
use std::collections::HashSet;
const MAGIC: &[u8; 4] = b"LHP1";
const LIMIT: usize = 2048;
const MAX_BYTES: usize = 8 * 1024 * 1024;
fn put_string(out: &mut Vec<u8>, value: &str) -> Option<()> {
    let n: u32 = value.len().try_into().ok()?;
    if n > 262_144 || out.len().saturating_add(4).saturating_add(n as usize) > MAX_BYTES {
        return None;
    }
    out.extend_from_slice(&n.to_be_bytes());
    out.extend_from_slice(value.as_bytes());
    Some(())
}
fn optional(out: &mut Vec<u8>, value: &Option<String>) -> Option<()> {
    match value {
        Some(v) => {
            out.push(1);
            put_string(out, v)?;
        }
        None => out.push(0),
    }
    Some(())
}
fn double(out: &mut Vec<u8>, v: f64) {
    out.extend_from_slice(&v.to_be_bytes());
}
fn float(out: &mut Vec<u8>, v: f32) {
    out.extend_from_slice(&v.to_be_bytes());
}
/// Encode an entire revision deterministically; reject invalid data instead of truncating it.
pub fn encode(players: &[Player]) -> Option<Vec<u8>> {
    let mut list: Vec<_> = players.iter().filter(|p| !p.test).collect();
    if list.len() > LIMIT {
        return None;
    }
    list.sort_unstable_by_key(|p| p.name.to_ascii_lowercase());
    let mut out = MAGIC.to_vec();
    out.extend_from_slice(&(list.len() as u16).to_be_bytes());
    let mut seen = HashSet::new();
    for p in list {
        if p.name.is_empty()
            || p.dimension.is_empty()
            || !seen.insert(p.name.to_ascii_lowercase())
            || !p.position.iter().all(|n| n.is_finite())
            || !p.yaw.is_finite()
            || !p.pitch.is_finite()
        {
            return None;
        }
        put_string(&mut out, &p.name)?;
        put_string(&mut out, &p.dimension)?;
        for n in p.position {
            double(&mut out, n);
        }
        float(&mut out, p.yaw);
        out.push(u8::from(p.riding));
        match p.vehicle {
            Some(v) => {
                out.push(1);
                out.extend_from_slice(&v.to_be_bytes());
            }
            None => out.push(0),
        }
        match &p.mount {
            Some(m) => {
                if !m.seat.iter().all(|n| n.is_finite())
                    || !m.yaw.is_finite()
                    || !m.rider_yaw.is_finite()
                {
                    return None;
                }
                out.push(1);
                put_string(&mut out, &m.kind)?;
                put_string(&mut out, &m.nbt)?;
                for n in m.seat {
                    double(&mut out, n);
                }
                float(&mut out, m.yaw);
                float(&mut out, m.rider_yaw);
            }
            None => out.push(0),
        }
        match &p.look {
            Some(l) => {
                out.push(1);
                optional(&mut out, &l.textures)?;
                optional(&mut out, &l.signature)?;
                let n: u8 = l.gear.len().try_into().ok()?;
                out.push(n);
                for g in &l.gear {
                    put_string(&mut out, g)?;
                }
                optional(&mut out, &l.mca)?;
            }
            None => out.push(0),
        }
        out.extend_from_slice(&p.last_seen.to_be_bytes());
        out.push(u8::from(p.gliding));
        float(&mut out, p.pitch);
        if out.len() > MAX_BYTES {
            return None;
        }
    }
    Some(out)
}
struct Reader<'a>(&'a [u8]);
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        if n > self.0.len() {
            return None;
        }
        let (a, b) = self.0.split_at(n);
        self.0 = b;
        Some(a)
    }
    fn bytes<const N: usize>(&mut self) -> Option<[u8; N]> {
        self.take(N)?.try_into().ok()
    }
    fn byte(&mut self) -> Option<u8> {
        Some(self.bytes::<1>()?[0])
    }
    fn boolean(&mut self) -> Option<bool> {
        match self.byte()? {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        }
    }
    fn string(&mut self) -> Option<String> {
        let n = u32::from_be_bytes(self.bytes()?) as usize;
        if n > 262_144 {
            return None;
        }
        Some(std::str::from_utf8(self.take(n)?).ok()?.to_owned())
    }
    fn optional(&mut self) -> Option<Option<String>> {
        if self.boolean()? {
            Some(Some(self.string()?))
        } else {
            Some(None)
        }
    }
    fn double(&mut self) -> Option<f64> {
        let v = f64::from_be_bytes(self.bytes()?);
        v.is_finite().then_some(v)
    }
    fn float(&mut self) -> Option<f32> {
        let v = f32::from_be_bytes(self.bytes()?);
        v.is_finite().then_some(v)
    }
}
pub fn decode(data: &[u8]) -> Option<Vec<Player>> {
    if data.len() > MAX_BYTES {
        return None;
    }
    let mut r = Reader(data);
    if r.take(4)? != MAGIC {
        return None;
    }
    let count = u16::from_be_bytes(r.bytes()?) as usize;
    if count > LIMIT {
        return None;
    }
    let mut out = Vec::with_capacity(count);
    let mut seen = HashSet::new();
    for _ in 0..count {
        let name = r.string()?;
        let dimension = r.string()?;
        if name.is_empty() || dimension.is_empty() || !seen.insert(name.to_ascii_lowercase()) {
            return None;
        }
        let position = [r.double()?, r.double()?, r.double()?];
        let yaw = r.float()?;
        let riding = r.boolean()?;
        let vehicle = if r.boolean()? {
            Some(u128::from_be_bytes(r.bytes()?))
        } else {
            None
        };
        let mount = if r.boolean()? {
            Some(Mount {
                kind: r.string()?,
                nbt: r.string()?,
                seat: [r.double()?, r.double()?, r.double()?],
                yaw: r.float()?,
                rider_yaw: r.float()?,
            })
        } else {
            None
        };
        let look = if r.boolean()? {
            let textures = r.optional()?;
            let signature = r.optional()?;
            let count = r.byte()? as usize;
            let mut gear = Vec::with_capacity(count);
            for _ in 0..count {
                gear.push(r.string()?);
            }
            Some(Look {
                textures,
                signature,
                gear,
                mca: r.optional()?,
            })
        } else {
            None
        };
        let last_seen = i64::from_be_bytes(r.bytes()?);
        let gliding = r.boolean()?;
        let pitch = r.float()?;
        out.push(Player {
            name,
            position,
            yaw,
            dimension,
            online: false,
            riding,
            vehicle,
            mount,
            look,
            last_seen,
            test: false,
            gliding,
            pitch,
        });
    }
    if !r.0.is_empty() {
        return None;
    }
    Some(out)
}
/// Persistent real players and transient host test figures, keyed case-insensitively.
#[derive(Default)]
pub struct Book {
    real: std::collections::BTreeMap<String, Player>,
    tests: std::collections::BTreeMap<String, Player>,
}
impl Book {
    pub fn from_saved(players: Vec<Player>) -> Self {
        let real = players
            .into_iter()
            .map(|p| (p.name.to_ascii_lowercase(), p))
            .collect();
        Self {
            real,
            tests: Default::default(),
        }
    }
    pub fn saved(&self) -> Vec<Player> {
        self.real.values().cloned().collect()
    }
    pub fn visible(&self) -> Vec<Player> {
        self.real
            .values()
            .chain(self.tests.values())
            .cloned()
            .collect()
    }
    /// A complete host list replaces only its test figures. Real players omitted by it stay remembered.
    pub fn merge(&mut self, incoming: Vec<Player>) -> bool {
        let before = self.saved();
        self.tests.clear();
        for mut p in incoming {
            let key = p.name.to_ascii_lowercase();
            if p.test {
                if !self.real.contains_key(&key) {
                    self.tests.insert(key, p);
                }
                continue;
            }
            if let Some(old) = self.real.get(&key) {
                if p.look.is_none() {
                    p.look = old.look.clone();
                } else if let (Some(new), Some(previous)) = (&mut p.look, &old.look) {
                    if new.textures.is_none() {
                        new.textures = previous.textures.clone();
                        new.signature = previous.signature.clone();
                    }
                    if new.mca.is_none() {
                        new.mca = previous.mca.clone();
                    }
                }
                if p.riding && p.mount.is_none() && old.riding {
                    p.mount = old.mount.clone();
                }
                if p.last_seen == 0 {
                    p.last_seen = old.last_seen;
                }
            }
            // A real player always takes precedence over a same-name host test.
            self.tests.remove(&key);
            // Refuse to evict a real memory when the bounded store is full.
            if self.real.len() < LIMIT || self.real.contains_key(&key) {
                self.real.insert(key, p);
            }
        }
        before != self.saved()
    }
    /// Remember a locally observed logout without clearing host test figures.
    pub fn observe(&mut self, player: Player) -> bool {
        let mut current: Vec<_> = self.tests.values().cloned().collect();
        current.push(player);
        self.merge(current)
    }
    pub fn wake(&mut self, name: &str) -> bool {
        let key = name.to_ascii_lowercase();
        self.tests.remove(&key);
        self.real.remove(&key).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn player() -> Player {
        Player {
            name: "Alex".into(),
            position: [1., 64., -2.],
            yaw: 33.,
            dimension: "minecraft:overworld".into(),
            online: false,
            riding: true,
            vehicle: Some(42),
            mount: Some(Mount {
                kind: "minecraft:horse".into(),
                nbt: "{Saddle:1b}".into(),
                seat: [0., 1., 0.],
                yaw: 4.,
                rider_yaw: 9.,
            }),
            look: Some(Look {
                textures: Some("texture".into()),
                signature: Some("signature".into()),
                gear: vec!["helmet".into()],
                mca: Some("variant".into()),
            }),
            last_seen: 123,
            test: false,
            gliding: false,
            pitch: 0.,
        }
    }
    #[test]
    fn locally_observed_logout_keeps_host_test_figures() {
        let mut b = Book::default();
        let mut fake = player();
        fake.name = "Test".into();
        fake.test = true;
        b.merge(vec![fake]);
        assert!(b.observe(player()));
        assert_eq!(b.visible().len(), 2);
        let mut same_name = player();
        same_name.test = true;
        let mut book = Book::default();
        book.merge(vec![same_name]);
        assert!(book.observe(player()));
        assert_eq!(book.visible().len(), 1);
    }
    #[test]
    fn complete_lists_keep_real_players_and_remove_missing_host_tests() {
        let real = player();
        let mut fake = player();
        fake.name = "Test".into();
        fake.test = true;
        let mut b = Book::default();
        assert!(b.merge(vec![real.clone(), fake]));
        assert_eq!(b.saved(), vec![real.clone()]);
        assert_eq!(b.visible().len(), 2);
        assert!(!b.merge(vec![]));
        assert_eq!(b.visible(), vec![real]);
        assert!(b.wake("aLeX"));
        assert!(b.saved().is_empty());
    }
    #[test]
    fn partial_reports_keep_known_appearance_mount_and_last_seen() {
        let p = player();
        let mut b = Book::default();
        assert!(b.merge(vec![p.clone()]));
        let mut update = p.clone();
        update.look = None;
        update.mount = None;
        update.last_seen = 0;
        assert!(!b.merge(vec![update]));
        assert_eq!(b.saved(), vec![p]);
    }
    #[test]
    fn host_test_does_not_replace_a_real_player() {
        let p = player();
        let mut b = Book::default();
        b.merge(vec![p.clone()]);
        let mut fake = p.clone();
        fake.test = true;
        fake.position = [4., 5., 6.];
        assert!(!b.merge(vec![fake]));
        assert_eq!(b.visible(), vec![p]);
    }
    #[test]
    fn roundtrip_keeps_all_offline_appearance_and_mount_fields() {
        let p = player();
        let b = encode(&[p.clone()]).unwrap();
        assert_eq!(decode(&b), Some(vec![p]));
    }
    #[test]
    fn fake_players_are_not_persisted() {
        let mut p = player();
        p.test = true;
        assert_eq!(decode(&encode(&[p]).unwrap()), Some(vec![]));
    }
    #[test]
    fn rejects_damage_duplicates_and_nonfinite_data() {
        let p = player();
        let mut b = encode(&[p.clone()]).unwrap();
        b.pop();
        assert!(decode(&b).is_none());
        let mut q = p.clone();
        q.name = "aLeX".into();
        assert!(encode(&[p.clone(), q]).is_none());
        let mut q = p;
        q.position[0] = f64::NAN;
        assert!(encode(&[q]).is_none());
    }
    #[test]
    fn output_is_stable_across_input_order() {
        let p = player();
        let mut q = p.clone();
        q.name = "bob".into();
        assert_eq!(encode(&[p.clone(), q.clone()]), encode(&[q, p]));
    }
}
