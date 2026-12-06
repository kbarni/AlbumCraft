//! A server's file read in parts, as a video player needs them (`remote::Source::stream`):
//! parts of `CHUNK` bytes asked for with HTTP ranges, the last ones read kept for every reader
//! of the file (the filmstrip and the thumbnail frame open it again and again, and a
//! video's index is often at its end).

use std::collections::VecDeque;
use std::io::{Read, Seek, SeekFrom};
use std::sync::{Arc, Mutex, PoisonError};

use albumcraft_immich as api;

/// The size of one part.
pub const CHUNK: u64 = 1 << 20;
/// Parts kept, for all files together (64 MB).
const KEPT: usize = 64;

/// A part kept: (asset, part number), its bytes, the file's size.
type Kept = ((String, u64), Arc<Vec<u8>>, u64);

/// The parts read lately, oldest first.
#[derive(Default)]
pub struct Chunks {
    kept: Mutex<VecDeque<Kept>>,
}

impl Chunks {
    /// Part `index` of the asset's original and the file's size: kept, or read now.
    pub fn get(&self, client: &api::Client, asset: &str, index: u64) -> Result<(Arc<Vec<u8>>, u64), api::Error> {
        {
            let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some(i) = kept.iter().position(|(k, _, _)| k.0 == asset && k.1 == index) {
                // used again: the newest
                if let Some(e) = kept.remove(i) {
                    let out = (e.1.clone(), e.2);
                    kept.push_back(e);
                    return Ok(out);
                }
            }
        }
        let (bytes, total) = client.original_range(asset, index * CHUNK, CHUNK)?;
        let bytes = Arc::new(bytes);
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        kept.push_back(((asset.to_string(), index), bytes.clone(), total));
        while kept.len() > KEPT {
            kept.pop_front();
        }
        Ok((bytes, total))
    }
}

/// One reader of a server's file.
pub struct RemoteFile {
    client: api::Client,
    asset: String,
    len: u64,
    pos: u64,
    chunks: Arc<Chunks>,
    /// The part being read, to spare the lookup for each small read.
    current: Option<(u64, Arc<Vec<u8>>)>,
}

impl RemoteFile {
    pub fn new(client: api::Client, asset: String, len: u64, chunks: Arc<Chunks>) -> RemoteFile {
        RemoteFile { client, asset, len, pos: 0, chunks, current: None }
    }
}

impl Read for RemoteFile {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if self.pos >= self.len || buf.is_empty() {
            return Ok(0);
        }
        let index = self.pos / CHUNK;
        let part = match &self.current {
            Some((i, p)) if *i == index => p.clone(),
            _ => {
                let (p, _) = self.chunks.get(&self.client, &self.asset, index).map_err(|e| std::io::Error::other(e.to_string()))?;
                self.current = Some((index, p.clone()));
                p
            }
        };
        let at = (self.pos - index * CHUNK) as usize;
        let rest = part.get(at..).unwrap_or(&[]);
        if rest.is_empty() {
            // the server sent less than it said the file holds
            return Ok(0);
        }
        let n = rest.len().min(buf.len());
        buf[..n].copy_from_slice(&rest[..n]);
        self.pos += n as u64;
        Ok(n)
    }
}

impl Seek for RemoteFile {
    fn seek(&mut self, to: SeekFrom) -> std::io::Result<u64> {
        let at = match to {
            SeekFrom::Start(n) => Some(n),
            SeekFrom::End(d) => self.len.checked_add_signed(d),
            SeekFrom::Current(d) => self.pos.checked_add_signed(d),
        };
        let at = at.ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidInput, "before the start"))?;
        self.pos = at;
        Ok(at)
    }
}
