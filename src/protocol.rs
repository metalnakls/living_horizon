//! Living Horizon server position message decoding.
//! The source sends Java DataOutput records over `livinghorizon:positions`.

#[derive(Debug, PartialEq)]
pub struct Mob {
    pub id: u128,
    pub position: [f64; 3],
    pub kind: i16,
    pub dimension: String,
    pub baby: bool,
    pub variant: i32,
    pub extra: Option<String>,
}

#[derive(Debug, PartialEq)]
pub struct Mobs {
    pub dimension: String,
    pub center: [f64; 2],
    pub radius: f64,
    pub mobs: Vec<Mob>,
}

struct Reader<'a> {
    data: &'a [u8],
}
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let (head, tail) = self.data.split_at_checked(n)?;
        self.data = tail;
        Some(head)
    }
    fn byte(&mut self) -> Option<u8> {
        Some(self.take(1)?[0])
    }
    fn number<const N: usize>(&mut self) -> Option<[u8; N]> {
        self.take(N)?.try_into().ok()
    }
    fn varint(&mut self) -> Option<usize> {
        let mut n = 0u32;
        for shift in (0..35).step_by(7) {
            let b = self.byte()?;
            if shift == 28 && b & 0xf0 != 0 {
                return None;
            }
            n |= u32::from(b & 0x7f) << shift;
            if b & 0x80 == 0 {
                return usize::try_from(n).ok();
            }
        }
        None
    }
    fn count(&mut self) -> Option<usize> {
        let count = self.varint()?;
        (count <= self.data.len()).then_some(count)
    }
    fn record(&mut self) -> Option<Reader<'a>> {
        let len = self.count()?;
        Some(Reader {
            data: self.take(len)?,
        })
    }
    fn double(&mut self) -> Option<f64> {
        Some(f64::from_be_bytes(self.number()?))
    }
    fn string(&mut self) -> Option<String> {
        let len = u16::from_be_bytes(self.number()?) as usize;
        let bytes = self.take(len)?;
        // Java's modified UTF-8 represents UTF-16 code units, including NUL
        // and surrogate pairs, rather than ordinary UTF-8 scalar values.
        let mut units = Vec::with_capacity(bytes.len());
        let mut pos = 0;
        while pos < bytes.len() {
            let a = bytes[pos];
            pos += 1;
            let value = if a & 0x80 == 0 && a != 0 {
                u16::from(a)
            } else if a & 0xe0 == 0xc0 {
                let b = *bytes.get(pos)?;
                pos += 1;
                if b & 0xc0 != 0x80 {
                    return None;
                }
                let n = (u16::from(a & 0x1f) << 6) | u16::from(b & 0x3f);
                if n != 0 && n < 0x80 {
                    return None;
                }
                n
            } else if a & 0xf0 == 0xe0 {
                let b = *bytes.get(pos)?;
                let c = *bytes.get(pos + 1)?;
                pos += 2;
                if b & 0xc0 != 0x80 || c & 0xc0 != 0x80 {
                    return None;
                }
                let n =
                    (u16::from(a & 0xf) << 12) | (u16::from(b & 0x3f) << 6) | u16::from(c & 0x3f);
                if n < 0x800 {
                    return None;
                }
                n
            } else {
                return None;
            };
            units.push(value);
        }
        String::from_utf16(&units).ok()
    }
}

/// Decode the byte-array envelope used by Fabric and NeoForge's payload codec.
/// The VarInt length belongs to the channel payload, not the positions message.
pub fn payload_message(data: &[u8]) -> Option<&[u8]> {
    let mut reader = Reader { data };
    let size = reader.varint()?;
    if size > 1_000_000 || size != reader.data.len() {
        return None;
    }
    reader.take(size)
}

/// Decode version 3–6 mob reports. Unsupported message kinds and damaged
/// records return None; later fields within a length-delimited record are skipped.
pub fn decode_mobs(data: &[u8]) -> Option<Mobs> {
    if data.len() > 1_000_000 {
        return None;
    }
    let mut r = Reader { data };
    let version = i32::from_be_bytes(r.number()?);
    let oldest = i32::from_be_bytes(r.number()?);
    if version < 3 || oldest > 6 || oldest < 0 || r.byte()? != 1 {
        return None;
    }
    let count = r.count()?;
    let mut dimensions = Vec::with_capacity(count.min(256));
    for _ in 0..count {
        dimensions.push(r.string()?);
    }
    let mut head = r.record()?;
    let dimension = dimensions.get(head.varint()?)?.clone();
    let center = [head.double()?, head.double()?];
    let radius = head.double()?;
    if !center.iter().all(|n| n.is_finite()) || !radius.is_finite() {
        return None;
    }
    let count = r.count()?;
    let mut mobs = Vec::with_capacity(count.min(4096));
    for _ in 0..count {
        let mut m = r.record()?;
        let id = u128::from_be_bytes(m.number()?);
        let position = [m.double()?, m.double()?, m.double()?];
        if !position.iter().all(|n| n.is_finite()) {
            return None;
        }
        let kind = i16::from_be_bytes(m.number()?);
        let dimension = dimensions.get(m.varint()?)?.clone();
        let flags = m.byte()?;
        let variant = i32::from_be_bytes(m.number()?);
        let extra = if flags & 2 != 0 {
            Some(m.string()?)
        } else {
            None
        };
        mobs.push(Mob {
            id,
            position,
            kind,
            dimension,
            baby: flags & 1 != 0,
            variant,
            extra,
        });
    }
    Some(Mobs {
        dimension,
        center,
        radius,
        mobs,
    })
}

#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    pub textures: Option<String>,
    pub signature: Option<String>,
    pub gear: Vec<String>,
    pub mca: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Mount {
    pub kind: String,
    pub nbt: String,
    pub seat: [f64; 3],
    pub yaw: f32,
    pub rider_yaw: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Player {
    pub name: String,
    pub position: [f64; 3],
    pub yaw: f32,
    pub dimension: String,
    pub online: bool,
    pub riding: bool,
    pub vehicle: Option<u128>,
    pub mount: Option<Mount>,
    pub look: Option<Look>,
    pub last_seen: i64,
    pub test: bool,
    pub gliding: bool,
    pub pitch: f32,
}

#[derive(Debug, PartialEq)]
pub struct Players {
    pub offline: bool,
    pub part: Option<(usize, usize)>,
    pub listed: bool,
    pub players: Vec<Player>,
}

impl Reader<'_> {
    fn float(&mut self) -> Option<f32> {
        Some(f32::from_be_bytes(self.number()?))
    }
    fn optional_string(&mut self) -> Option<Option<String>> {
        match self.byte()? {
            0 => Some(None),
            1 => Some(Some(self.string()?)),
            _ => None,
        }
    }
}

/// Decode online or paged offline player reports without trusting lengths,
/// dimension indices or the amount of data sent by the server.
pub fn decode_players(data: &[u8]) -> Option<Players> {
    if data.len() > 1_000_000 {
        return None;
    }
    let mut r = Reader { data };
    let version = i32::from_be_bytes(r.number()?);
    let oldest = i32::from_be_bytes(r.number()?);
    if version < 3 || oldest > 6 || oldest < 0 {
        return None;
    }
    let offline = match r.byte()? {
        0 => false,
        2 => true,
        _ => return None,
    };
    let count = r.count()?;
    let mut dimensions = Vec::with_capacity(count.min(256));
    for _ in 0..count {
        dimensions.push(r.string()?);
    }
    let (part, listed) = if offline {
        let mut h = r.record()?;
        let index = h.varint()?;
        let total = h.varint()?;
        if index >= total {
            return None;
        }
        let listed = if h.data.is_empty() {
            true
        } else {
            h.byte()? != 0
        };
        (Some((index, total)), listed)
    } else {
        (None, true)
    };
    let count = r.count()?;
    let mut players = Vec::with_capacity(count.min(1024));
    for _ in 0..count {
        let mut p = r.record()?;
        let name = p.string()?;
        let position = [p.double()?, p.double()?, p.double()?];
        let yaw = p.float()?;
        if !position.iter().all(|n| n.is_finite()) || !yaw.is_finite() {
            return None;
        }
        let dimension = dimensions.get(p.varint()?)?.clone();
        let flags = p.byte()?;
        let vehicle = if flags & 4 != 0 {
            Some(u128::from_be_bytes(p.number()?))
        } else {
            None
        };
        let last_seen = if flags & 64 != 0 {
            i64::from_be_bytes(p.number()?)
        } else {
            0
        };
        let mut look = if flags & 16 != 0 {
            let textures = p.optional_string()?;
            let signature = p.optional_string()?;
            let count = usize::from(p.byte()?);
            let mut gear = Vec::with_capacity(count);
            for _ in 0..count {
                gear.push(p.string()?);
            }
            Some(Look {
                textures,
                signature,
                gear,
                mca: None,
            })
        } else {
            None
        };
        let mount = if flags & 8 != 0 {
            let kind = p.string()?;
            let nbt = p.string()?;
            let seat = [p.double()?, p.double()?, p.double()?];
            let yaw = p.float()?;
            let rider_yaw = p.float()?;
            if !seat.iter().all(|n| n.is_finite()) || !yaw.is_finite() || !rider_yaw.is_finite() {
                return None;
            }
            Some(Mount {
                kind,
                nbt,
                seat,
                yaw,
                rider_yaw,
            })
        } else {
            None
        };
        let gliding = flags & 128 != 0;
        let pitch = if gliding { p.float()? } else { 0.0 };
        if !pitch.is_finite() {
            return None;
        }
        if let Some(look) = &mut look
            && !p.data.is_empty()
        {
            look.mca = p.optional_string()?;
        }
        players.push(Player {
            name,
            position,
            yaw,
            dimension,
            online: flags & 1 != 0,
            riding: flags & 2 != 0,
            vehicle,
            mount,
            look,
            last_seen,
            test: flags & 32 != 0,
            gliding,
            pitch,
        });
    }
    Some(Players {
        offline,
        part,
        listed,
        players,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_empty_java_mob_report_and_rejects_truncation() {
        // version 6, compatible from 3, mob report, one dimension "x",
        // 25-byte coverage record (dimension 0 and three zero doubles), no mobs.
        let bytes = [
            0, 0, 0, 6, 0, 0, 0, 3, 1, 1, 0, 1, b'x', 25, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ];
        assert_eq!(
            decode_mobs(&bytes),
            Some(Mobs {
                dimension: "x".into(),
                center: [0., 0.],
                radius: 0.,
                mobs: vec![]
            })
        );
        assert!(decode_mobs(&bytes[..bytes.len() - 1]).is_none());
    }

    #[test]
    fn reads_java_length_prefixed_payload_and_rejects_bad_envelopes() {
        let data = include_bytes!("../tests/fixtures/mobs-v6.bin");
        let mut framed = vec![data.len() as u8];
        framed.extend_from_slice(data);
        assert_eq!(
            decode_mobs(payload_message(&framed).unwrap())
                .unwrap()
                .mobs
                .len(),
            1
        );
        assert!(payload_message(data).is_none());
        assert!(payload_message(&framed[..framed.len() - 1]).is_none());
        framed.push(0);
        assert!(payload_message(&framed).is_none());
        let mut long = vec![0x80, 0x01];
        long.extend_from_slice(&[0; 128]);
        assert_eq!(payload_message(&long).unwrap().len(), 128);
        assert!(payload_message(&[0xff, 0xff, 0xff, 0xff, 0x1f]).is_none());
    }

    #[test]
    fn accepts_the_no_coverage_sentinel() {
        let mut bytes = include_bytes!("../tests/fixtures/mobs-v6.bin").to_vec();
        let radius = 49;
        bytes[radius..radius + 8].copy_from_slice(&(-1.0f64).to_be_bytes());
        assert_eq!(decode_mobs(&bytes).unwrap().radius, -1.0);
    }

    #[test]
    fn reads_server_mob_and_coverage() {
        let data = include_bytes!("../tests/fixtures/mobs-v6.bin");
        let report = decode_mobs(data).unwrap();
        assert_eq!(report.dimension, "minecraft:overworld");
        assert_eq!(report.center, [1.5, -4.25]);
        assert_eq!(report.radius, 512.0);
        assert_eq!(
            report.mobs,
            [Mob {
                id: 0x00112233445566778899aabbccddeeff,
                position: [12.5, 64., -8.75],
                kind: 42,
                dimension: "minecraft:overworld".into(),
                baby: true,
                variant: 7,
                extra: Some("saddle".into()),
            }]
        );
    }

    #[test]
    fn reads_paged_player_with_equipment_and_gliding() {
        let data = include_bytes!("../tests/fixtures/players-v6.bin");
        let report = decode_players(data).unwrap();
        assert_eq!(report.offline, true);
        assert_eq!(report.part, Some((0, 1)));
        assert_eq!(report.listed, true);
        let player = &report.players[0];
        assert_eq!(player.name, "Lisa");
        assert_eq!(player.position, [12.5, 64., -8.75]);
        assert_eq!(player.yaw, 90.);
        assert_eq!(player.dimension, "minecraft:overworld");
        assert!(player.online && player.gliding);
        assert_eq!(player.last_seen, 123456);
        assert_eq!(player.pitch, 15.);
        assert_eq!(player.look.as_ref().unwrap().gear, ["hat"]);
        assert!(decode_players(&data[..data.len() - 1]).is_none());
    }

    #[test]
    fn reads_java_modified_utf8_nul_and_supplementary_character() {
        let mut r = Reader {
            data: &[0, 8, 0xc0, 0x80, 0xed, 0xa0, 0xbd, 0xed, 0xb8, 0x80],
        };
        assert_eq!(r.string().as_deref(), Some("\0😀"));
    }
}
