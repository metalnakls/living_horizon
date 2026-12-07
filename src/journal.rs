//! Append-only, verified revisions of one world's visual-memory snapshot.
//! A damaged final record never replaces the last complete version.
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufReader, Read, Seek, SeekFrom, Write};
use std::path::Path;

const MAGIC: &[u8; 8] = b"LHREV001";
pub const MAX_RECORD: usize = 8 * 1024 * 1024;

fn checksum(data: &[u8]) -> u64 {
    data.iter().fold(0xcbf29ce484222325u64, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x100000001b3)
    })
}
fn invalid(why: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, why)
}

/// The two newest complete revisions and whether the file has an invalid tail.
pub struct Revisions {
    pub previous: Option<Vec<u8>>,
    pub current: Option<Vec<u8>>,
    pub damaged: bool,
}

pub fn read(path: &Path) -> io::Result<Revisions> {
    let file = match File::open(path) {
        Ok(f) => f,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            return Ok(Revisions {
                previous: None,
                current: None,
                damaged: false,
            });
        }
        Err(e) => return Err(e),
    };
    file.lock_shared()?;
    read_locked(&file)
}

fn read_locked(mut file: &File) -> io::Result<Revisions> {
    file.seek(SeekFrom::Start(0))?;
    let mut reader = BufReader::new(file);
    let mut previous = None;
    let mut current = None;
    loop {
        let mut magic = [0u8; 8];
        let mut got = 0;
        while got < magic.len() {
            match reader.read(&mut magic[got..])? {
                0 if got == 0 => {
                    return Ok(Revisions {
                        previous,
                        current,
                        damaged: false,
                    });
                }
                0 => {
                    return Ok(Revisions {
                        previous,
                        current,
                        damaged: true,
                    });
                }
                n => got += n,
            }
        }
        if &magic != MAGIC {
            return Ok(Revisions {
                previous,
                current,
                damaged: true,
            });
        }
        let mut header = [0u8; 12];
        if reader.read_exact(&mut header).is_err() {
            return Ok(Revisions {
                previous,
                current,
                damaged: true,
            });
        }
        let len = u32::from_be_bytes(header[..4].try_into().unwrap()) as usize;
        let sum = u64::from_be_bytes(header[4..].try_into().unwrap());
        if len > MAX_RECORD {
            return Ok(Revisions {
                previous,
                current,
                damaged: true,
            });
        }
        let mut data = vec![0; len];
        if reader.read_exact(&mut data).is_err() || checksum(&data) != sum {
            return Ok(Revisions {
                previous,
                current,
                damaged: true,
            });
        }
        previous = current.replace(data);
    }
}

/// Append a new revision and read back both the previous and current values.
/// A malformed tail is left intact and no new bytes are appended to it.
pub fn append(path: &Path, data: &[u8]) -> io::Result<bool> {
    if data.len() > MAX_RECORD {
        return Err(invalid("memory revision exceeds size limit"));
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut file = OpenOptions::new()
        .create(true)
        .read(true)
        .append(true)
        .open(path)?;
    file.lock()?;
    let before = read_locked(&file)?;
    if before.damaged {
        return Err(invalid("memory history has an incomplete or damaged tail"));
    }
    if before.current.as_deref() == Some(data) {
        return Ok(false);
    }
    file.write_all(MAGIC)?;
    file.write_all(&(data.len() as u32).to_be_bytes())?;
    file.write_all(&checksum(data).to_be_bytes())?;
    file.write_all(data)?;
    file.sync_all()?;
    let after = read_locked(&file)?;
    if after.damaged || after.current.as_deref() != Some(data) || after.previous != before.current {
        return Err(invalid("memory history verification failed"));
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    static ID: AtomicU64 = AtomicU64::new(0);
    fn path() -> std::path::PathBuf {
        std::env::temp_dir().join(format!(
            "living-journal-{}-{}",
            std::process::id(),
            ID.fetch_add(1, Ordering::Relaxed)
        ))
    }
    #[test]
    fn revisions_remain_readable_and_identical_updates_do_not_grow() {
        let p = path();
        assert!(append(&p, b"old").unwrap());
        let size = fs::metadata(&p).unwrap().len();
        assert!(!append(&p, b"old").unwrap());
        assert_eq!(fs::metadata(&p).unwrap().len(), size);
        assert!(append(&p, b"new").unwrap());
        let r = read(&p).unwrap();
        assert_eq!(r.previous.as_deref(), Some(&b"old"[..]));
        assert_eq!(r.current.as_deref(), Some(&b"new"[..]));
        assert!(!r.damaged);
        fs::remove_file(p).unwrap();
    }
    #[test]
    fn partial_tail_preserves_the_last_complete_revision_and_blocks_writes() {
        let p = path();
        append(&p, b"safe").unwrap();
        OpenOptions::new()
            .append(true)
            .open(&p)
            .unwrap()
            .write_all(b"LHRE")
            .unwrap();
        let size = fs::metadata(&p).unwrap().len();
        let r = read(&p).unwrap();
        assert_eq!(r.current.as_deref(), Some(&b"safe"[..]));
        assert!(r.damaged);
        assert!(append(&p, b"new").is_err());
        assert_eq!(fs::metadata(&p).unwrap().len(), size);
        fs::remove_file(p).unwrap();
    }
    #[test]
    fn simultaneous_writers_leave_complete_revisions() {
        let p = path();
        let mut threads = Vec::new();
        for n in 0..8u8 {
            let p = p.clone();
            threads.push(std::thread::spawn(move || append(&p, &[n]).unwrap()));
        }
        for thread in threads {
            assert!(thread.join().unwrap());
        }
        let r = read(&p).unwrap();
        assert!(!r.damaged);
        assert!(r.current.is_some());
        assert!(r.previous.is_some());
        fs::remove_file(p).unwrap();
    }
    #[test]
    fn corrupt_payload_is_never_returned_as_a_revision() {
        let p = path();
        append(&p, b"good").unwrap();
        let mut f = OpenOptions::new().append(true).open(&p).unwrap();
        f.write_all(MAGIC).unwrap();
        f.write_all(&1u32.to_be_bytes()).unwrap();
        f.write_all(&0u64.to_be_bytes()).unwrap();
        f.write_all(b"x").unwrap();
        drop(f);
        let r = read(&p).unwrap();
        assert_eq!(r.current.as_deref(), Some(&b"good"[..]));
        assert!(r.damaged);
        fs::remove_file(p).unwrap();
    }
}
