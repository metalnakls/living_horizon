//! Stable, bounded on-disk representation of visual mob memories.
use crate::paths::Ground;
const MAGIC: &[u8; 4] = b"LHM4";
const V3_MAGIC: &[u8; 4] = b"LHM3";
const V2_MAGIC: &[u8; 4] = b"LHM2";
const LEGACY_MAGIC: &[u8; 4] = b"LHM1";
const MAX_NBT: usize = 262_144;
const MAX_MOBS: usize = 4096;

pub struct SavedMob {
    pub id: [i32; 4],
    pub kind: String,
    pub position: [f64; 3],
    pub yaw: f32,
    pub head_yaw: f32,
    pub head_pitch: f32,
    pub age: i32,
    pub variant: u8,
    pub variant2: u8,
    pub color: u8,
    pub light: u32,
    pub ground: Option<Ground>,
    pub passenger: bool,
    pub nbt: Option<Vec<u8>>,
    /// Unix milliseconds when last observed; zero means unknown in older snapshots.
    pub seen_at_ms: u64,
}
fn push_f64(out: &mut Vec<u8>, v: f64) {
    out.extend_from_slice(&v.to_be_bytes());
}
fn push_f32(out: &mut Vec<u8>, v: f32) {
    out.extend_from_slice(&v.to_be_bytes());
}
/// Encode a whole version in UUID order, so an unchanged snapshot stays unchanged.
pub fn encode(mobs: &mut [SavedMob]) -> Option<Vec<u8>> {
    if mobs.len() > MAX_MOBS {
        return None;
    }
    mobs.sort_unstable_by_key(|m| m.id);
    let mut out = Vec::new();
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&(mobs.len() as u16).to_be_bytes());
    for m in mobs {
        if m.kind.is_empty()
            || m.kind.len() > 1024
            || !m.position.iter().all(|n| n.is_finite())
            || ![m.yaw, m.head_yaw, m.head_pitch]
                .iter()
                .all(|n| n.is_finite())
        {
            return None;
        }
        // Refuse the whole revision before allocating beyond the journal limit.
        // Never truncate appearance data or replace a prior complete revision.
        let nbt_len = m.nbt.as_ref().map_or(0, Vec::len);
        let entry_len = 16
            + 2
            + m.kind.len()
            + 24
            + 12
            + 4
            + 3
            + 4
            + 1
            + 1
            + 4
            + if m.ground.is_some() { 24 + 289 } else { 0 }
            + nbt_len
            + 8;
        if out.len().saturating_add(entry_len) > crate::journal::MAX_RECORD {
            return None;
        }
        for id in m.id {
            out.extend_from_slice(&id.to_be_bytes());
        }
        out.extend_from_slice(&(m.kind.len() as u16).to_be_bytes());
        out.extend_from_slice(m.kind.as_bytes());
        for n in m.position {
            push_f64(&mut out, n);
        }
        for n in [m.yaw, m.head_yaw, m.head_pitch] {
            push_f32(&mut out, n);
        }
        out.extend_from_slice(&m.age.to_be_bytes());
        out.extend_from_slice(&[m.variant, m.variant2, m.color]);
        out.extend_from_slice(&m.light.to_be_bytes());
        out.push(u8::from(m.passenger));
        if m.nbt
            .as_ref()
            .is_some_and(|b| b.is_empty() || b.len() > MAX_NBT)
        {
            return None;
        }
        if let Some(g) = &m.ground {
            if !g.origin.iter().all(|n| n.is_finite()) {
                return None;
            }
            out.push(1);
            for n in g.origin {
                push_f64(&mut out, n);
            }
            let base = g.origin[1].floor();
            for h in g.heights {
                let value = if h.is_finite() {
                    ((h - base) * 16.).round().clamp(-127., 127.) as i8
                } else {
                    i8::MIN
                };
                out.push(value as u8);
            }
        } else {
            out.push(0);
        }
        let nbt = m.nbt.as_deref().unwrap_or(&[]);
        out.extend_from_slice(&(nbt.len() as u32).to_be_bytes());
        out.extend_from_slice(nbt);
        out.extend_from_slice(&m.seen_at_ms.to_be_bytes());
    }
    Some(out)
}
struct Reader<'a> {
    rest: &'a [u8],
}
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let (a, b) = self.rest.split_at_checked(n)?;
        self.rest = b;
        Some(a)
    }
    fn n<const N: usize>(&mut self) -> Option<[u8; N]> {
        self.take(N)?.try_into().ok()
    }
    fn u8(&mut self) -> Option<u8> {
        Some(self.take(1)?[0])
    }
    fn f64(&mut self) -> Option<f64> {
        let x = f64::from_be_bytes(self.n()?);
        x.is_finite().then_some(x)
    }
    fn f32(&mut self) -> Option<f32> {
        let x = f32::from_be_bytes(self.n()?);
        x.is_finite().then_some(x)
    }
}
pub fn decode(data: &[u8]) -> Option<Vec<SavedMob>> {
    if data.len() > crate::journal::MAX_RECORD {
        return None;
    }
    let mut r = Reader { rest: data };
    let version = r.take(4)?;
    if version != MAGIC && version != V3_MAGIC && version != V2_MAGIC && version != LEGACY_MAGIC {
        return None;
    }
    let count = u16::from_be_bytes(r.n()?) as usize;
    if count > MAX_MOBS {
        return None;
    }
    let mut mobs = Vec::with_capacity(count);
    for _ in 0..count {
        let mut id = [0; 4];
        for n in &mut id {
            *n = i32::from_be_bytes(r.n()?);
        }
        let len = u16::from_be_bytes(r.n()?) as usize;
        if len == 0 || len > 1024 {
            return None;
        }
        let kind = std::str::from_utf8(r.take(len)?).ok()?.to_owned();
        let position = [r.f64()?, r.f64()?, r.f64()?];
        let yaw = r.f32()?;
        let head_yaw = r.f32()?;
        let head_pitch = r.f32()?;
        let age = i32::from_be_bytes(r.n()?);
        let variant = r.u8()?;
        let variant2 = r.u8()?;
        let color = r.u8()?;
        let light = u32::from_be_bytes(r.n()?);
        let passenger = if version != LEGACY_MAGIC {
            match r.u8()? {
                0 => false,
                1 => true,
                _ => return None,
            }
        } else {
            false
        };
        let ground = match r.u8()? {
            0 => None,
            1 => {
                let origin = [r.f64()?, r.f64()?, r.f64()?];
                let base = origin[1].floor();
                let mut heights = [f64::NAN; 289];
                for h in &mut heights {
                    let v = r.u8()? as i8;
                    *h = if v == i8::MIN {
                        f64::NAN
                    } else {
                        base + f64::from(v) / 16.
                    };
                }
                Some(Ground { origin, heights })
            }
            _ => return None,
        };
        let nbt = if version == MAGIC || version == V3_MAGIC {
            let len = u32::from_be_bytes(r.n()?) as usize;
            if len > MAX_NBT {
                return None;
            }
            if len == 0 {
                None
            } else {
                Some(r.take(len)?.to_vec())
            }
        } else {
            None
        };
        let seen_at_ms = if version == MAGIC {u64::from_be_bytes(r.n()?)} else {0};
        mobs.push(SavedMob {
            id,
            kind,
            position,
            yaw,
            head_yaw,
            head_pitch,
            age,
            variant,
            variant2,
            color,
            light,
            ground,
            passenger,
            nbt,
            seen_at_ms,
        });
    }
    if !r.rest.is_empty() {
        return None;
    }
    Some(mobs)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn mob() -> SavedMob {
        SavedMob {
            id: [1, 2, 3, 4],
            kind: "minecraft:cow".into(),
            position: [1.5, 64., 2.5],
            yaw: 30.,
            head_yaw: 40.,
            head_pitch: 5.,
            age: -24000,
            variant: 1,
            variant2: 2,
            color: 3,
            light: 240,
            passenger: true,
            nbt: Some(vec![10, 0, 0]),
            seen_at_ms: 1_700_000_123_456,
            ground: Some(Ground {
                origin: [1.5, 64., 2.5],
                heights: [64.; 289],
            }),
        }
    }
    #[test]
    fn roundtrip_preserves_identity_appearance_and_ground() {
        let mut m = [mob()];
        let b = encode(&mut m).unwrap();
        let decoded = decode(&b).unwrap();
        let m = &decoded[0];
        assert_eq!(m.id, [1, 2, 3, 4]);
        assert_eq!(m.kind, "minecraft:cow");
        assert_eq!(m.age, -24000);
        assert!(m.passenger);
        assert_eq!(m.seen_at_ms, 1_700_000_123_456);
        assert_eq!(m.nbt.as_deref(), Some(&[10, 0, 0][..]));
        assert_eq!(m.ground.as_ref().unwrap().heights[0], 64.);
    }
    #[test]
    fn oversized_revision_is_rejected_without_truncating_a_mob() {
        let mut mobs: Vec<_> = (0..33)
            .map(|id| {
                let mut m = mob();
                m.id[0] = id;
                m.nbt = Some(vec![1; MAX_NBT]);
                m
            })
            .collect();
        assert!(encode(&mut mobs).is_none());
        assert!(
            mobs.iter()
                .all(|m| m.nbt.as_ref().unwrap().len() == MAX_NBT)
        );
        mobs.truncate(31);
        let data = encode(&mut mobs).unwrap();
        assert!(data.len() <= crate::journal::MAX_RECORD);
        assert_eq!(decode(&data).unwrap().len(), 31);
        assert!(decode(&vec![0; crate::journal::MAX_RECORD + 1]).is_none());
    }
    #[test]
    fn legacy_snapshots_remain_readable() {
        let mut m = [mob()];
        let mut v3 = encode(&mut m).unwrap();
        v3[..4].copy_from_slice(V3_MAGIC);
        v3.truncate(v3.len() - 8);
        let restored = decode(&v3).unwrap();
        assert_eq!(restored[0].seen_at_ms, 0);
        assert_eq!(restored[0].nbt.as_deref(), Some(&[10, 0, 0][..]));
        m[0].nbt = None;
        let mut v2 = encode(&mut m).unwrap();
        v2.truncate(v2.len() - 8);
        v2[..4].copy_from_slice(V2_MAGIC);
        v2.truncate(v2.len() - 4);
        let decoded = decode(&v2).unwrap();
        assert!(decoded[0].passenger);
        assert!(decoded[0].nbt.is_none());
        let mut v1 = v2;
        v1[..4].copy_from_slice(LEGACY_MAGIC);
        let passenger_offset = 6 + 16 + 2 + m[0].kind.len() + 24 + 12 + 4 + 3 + 4;
        v1.remove(passenger_offset);
        let decoded = decode(&v1).unwrap();
        assert!(!decoded[0].passenger);
        assert!(decoded[0].nbt.is_none());
        assert_eq!(decoded[0].id, m[0].id);
        assert_eq!(decoded[0].ground.as_ref().unwrap().heights[0], 64.);
    }
    #[test]
    fn malformed_or_truncated_snapshots_are_rejected() {
        let mut m = [mob()];
        let mut b = encode(&mut m).unwrap();
        assert!(decode(&b[..b.len() - 1]).is_none());
        b.push(0);
        assert!(decode(&b).is_none());
        m[0].position[0] = f64::NAN;
        assert!(encode(&mut m).is_none());
    }
}
