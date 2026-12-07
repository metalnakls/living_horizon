//! Stable, bounded on-disk representation of visual mob memories.
use crate::paths::Ground;
const MAGIC: &[u8; 4] = b"LHM2";
const LEGACY_MAGIC: &[u8; 4] = b"LHM1";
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
    let mut r = Reader { rest: data };
    let version = r.take(4)?;
    if version != MAGIC && version != LEGACY_MAGIC {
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
        let passenger = if version == MAGIC {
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
        assert_eq!(m.ground.as_ref().unwrap().heights[0], 64.);
    }
    #[test]
    fn legacy_snapshot_remains_readable() {
        let mut m = [mob()];
        let mut bytes = encode(&mut m).unwrap();
        bytes[..4].copy_from_slice(LEGACY_MAGIC);
        let passenger_offset = 6 + 16 + 2 + m[0].kind.len() + 24 + 12 + 4 + 3 + 4;
        bytes.remove(passenger_offset);
        let decoded = decode(&bytes).unwrap();
        assert!(!decoded[0].passenger);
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
