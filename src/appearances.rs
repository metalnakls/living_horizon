//! A world's last received MCUI appearances for real offline players.
//! Never export them through the player picker or the network.
use std::path::{Path, PathBuf};
use std::sync::Arc;

const LIMIT: usize = 128;
const SIZE: usize = 64 * 64 * 4;

pub struct Appearance {
    name: String,
    pub id: u128,
    pub slim: bool,
    pub hidden: bool,
    pub pixels: Option<Arc<[u8]>>,
    pub location: String,
}

#[derive(Default)]
pub struct Cache {
    entries: Vec<Appearance>,
    dirty: bool,
    file: Option<PathBuf>,
    job: Option<std::thread::JoinHandle<std::io::Result<bool>>>,
}

fn valid(name: &str) -> bool {
    (1..=16).contains(&name.len()) &&
        name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

impl Cache {
    pub fn open(journal: Option<&Path>) -> Self {
        let Some(path) = journal.map(|p| p.with_file_name("appearance.lhjournal")) else {
            return Self::default();
        };
        let mut cache = Self::default();
        let Ok(saved) = crate::journal::read(&path) else { return cache };
        if let Some(data) = saved.current {
            let Some(decoded) = Self::decode(&data) else { return cache };
            cache = decoded;
        }
        if !saved.damaged { cache.file = Some(path); }
        cache
    }

    pub fn remember(&mut self, name: &str, id: u128, skin: Option<(&[u8], bool)>, hidden: bool) {
        use std::hash::{DefaultHasher, Hash, Hasher};
        if !valid(name) || skin.is_some_and(|(image, _)| image.len() != SIZE) { return; }
        let (pixels, slim) = skin.map_or((None, false), |(p, slim)| (Some(p), slim));
        if self.get(name).is_some_and(|a| a.id == id && a.slim == slim &&
            a.hidden == hidden && a.pixels.as_deref() == pixels) { return; }
        self.entries.retain(|a| a.id != id && !a.name.eq_ignore_ascii_case(name));
        if self.entries.len() == LIMIT { self.entries.remove(0); }
        let mut hash = DefaultHasher::new();
        pixels.hash(&mut hash);
        let location = format!("skins/peer_{id:032x}_{:016x}", hash.finish());
        self.entries.push(Appearance {
            name: name.to_owned(), id, slim, hidden, pixels: pixels.map(Arc::from), location,
        });
        self.dirty = true;
    }

    pub fn get(&self, name: &str) -> Option<&Appearance> {
        self.entries.iter().find(|a| a.name.eq_ignore_ascii_case(name))
    }

    fn encode(&self) -> Vec<u8> {
        let mut data = b"LHA1".to_vec();
        for a in &self.entries {
            data.push(a.name.len() as u8);
            data.extend_from_slice(a.name.as_bytes());
            data.extend_from_slice(&a.id.to_be_bytes());
            data.push(u8::from(a.slim) | (u8::from(a.hidden)<<1) | (u8::from(a.pixels.is_some())<<2));
            if let Some(pixels) = &a.pixels { data.extend_from_slice(pixels); }
        }
        data
    }

    fn decode(bytes: &[u8]) -> Option<Self> {
        let mut rest = bytes.strip_prefix(b"LHA1")?;
        let mut cache = Self::default();
        while !rest.is_empty() {
            let len = usize::from(*rest.first()?);
            let name = std::str::from_utf8(rest.get(1..1+len)?).ok()?;
            let id = u128::from_be_bytes(rest.get(1+len..17+len)?.try_into().ok()?);
            let flags = *rest.get(17+len)?;
            if !valid(name) || flags > 7 || flags & 5 == 1 || cache.entries.len() == LIMIT
                || cache.get(name).is_some() || cache.entries.iter().any(|a| a.id == id) {
                return None;
            }
            rest = rest.get(18+len..)?;
            let skin = if flags & 4 != 0 {
                let image = rest.get(..SIZE)?;
                rest = &rest[SIZE..];
                Some((image, flags & 1 != 0))
            } else { None };
            cache.remember(name, id, skin, flags & 2 != 0);
        }
        cache.dirty = false;
        Some(cache)
    }

    pub fn save(&mut self, wait: bool) {
        if let Some(job) = self.job.take() {
            if !wait && !job.is_finished() {
                self.job = Some(job);
                return;
            }
            if !matches!(job.join(), Ok(Ok(_))) {
                self.file = None;
                eprintln!("Living Horizon: could not save appearance history");
            }
        }
        if !self.dirty { return; }
        let Some(path) = self.file.clone() else { return };
        let data = self.encode();
        self.dirty = false;
        if wait {
            if crate::journal::append(&path, &data).is_err() {
                self.file = None;
                eprintln!("Living Horizon: could not save appearance history");
            }
        } else {
            self.job = Some(std::thread::spawn(move || crate::journal::append(&path, &data)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn appearance_round_trip_tracks_model_armor_and_return_to_default() {
        let mut cache = Cache::default();
        let pixels = [73; SIZE];
        cache.remember("Visitor", 90, Some((&pixels, true)), true);
        let bytes = cache.encode();
        let mut restored = Cache::decode(&bytes).unwrap();
        assert!(Cache::decode(&bytes[..bytes.len()-1]).is_none());
        let old = restored.get("visitor").unwrap();
        assert!(old.slim && old.hidden && old.pixels.as_deref() == Some(&pixels[..]));
        restored.remember("Visitor", 90, Some((&pixels, true)), true);
        assert!(!restored.dirty);
        restored.remember("Visitor", 90, None, false);
        let latest = restored.get("visitor").unwrap();
        assert!(latest.pixels.is_none() && !latest.hidden);
        assert!(restored.encode().len() < 64);
    }
}
