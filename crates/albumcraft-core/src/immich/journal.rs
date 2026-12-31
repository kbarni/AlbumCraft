//! The write journal: small records appended to `writes.journal` between two full checkpoints
//! (`writes.json`).
//!
//! The checkpoint holds the queue, the record of what was agreed with the server and the
//! window's server notes: several MB on a large server. Writing it whole before and after each
//! request made sending a thousand edits write gigabytes. What changes per request is small (a
//! sequence number done, a request about to be sent, an id the server gave), so each of those is
//! one line appended here instead; the next full checkpoint (a save of the window's notes, the
//! changes taken from the server, or a journal grown past `COMPACT_AFTER`) folds them in and
//! starts an empty journal.
//!
//! The file is a header line naming the checkpoint it follows (`epoch`) and one line per record:
//! a checksum, a space, the record as JSON. A record counts only when its whole line is there: a
//! last line cut short (the program stopped while writing it) is dropped when the journal is
//! opened again, and the request it was about is treated as not recorded. A damaged line before
//! the last one, or a journal newer than its checkpoint, is refused and kept as it is.
//! Applying a record is idempotent, and records only describe what the checkpoint says can
//! happen next, so the state after a restart is the checkpoint with the records applied in order.

use super::write::{Op, Queue};
use super::{write_state_error, WriteState};
use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};
use std::collections::HashSet;
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::path::Path;

/// The journal is folded into a new checkpoint once it is larger than this.
pub(super) const COMPACT_AFTER: u64 = 4 << 20;
/// The longest record line read back (a recipe is at most `edits::MAX_RECIPE`).
const MAX_LINE: u64 = 4 << 20;

/// One change to the write state.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "r", rename_all = "snake_case")]
pub(super) enum Record {
    /// A request that is not safe to send twice (an album or a person made) is being sent.
    /// `known`: what had its name on the server before (`Engine::recover`), `at`: Unix seconds.
    Begin {
        seq: u64,
        #[serde(default)]
        known: Vec<String>,
        #[serde(default)]
        at: i64,
    },
    /// The request was not received (the server said so): it may be sent again.
    Release { seqs: Vec<u64> },
    /// The server took (or refused) these changes. `readback`: the window waits for a sync.
    Done {
        seqs: Vec<u64>,
        #[serde(default)]
        readback: bool,
    },
    /// The server made the album or person of `seq` and gave it `id`. `found`: it was found on
    /// the server after an interruption rather than answered (an album's pictures are then
    /// added again).
    Made {
        seq: u64,
        id: String,
        #[serde(default)]
        found: bool,
        #[serde(default)]
        readback: bool,
    },
    /// An interrupted change is dropped with what depends on it (`Engine::resolve_interrupted`).
    Discard { seq: u64 },
    /// A sync read back what was sent.
    ReadBack,
    /// Changes queued by the window outside a save (people), with the names they give to the
    /// record of what the server has (`Sent`), picture key → names.
    Queued {
        ops: Vec<Op>,
        #[serde(default)]
        people: Vec<(String, Vec<String>)>,
    },
}

impl Record {
    /// Losing this record after a crash would be unsafe or confusing (not just a change sent
    /// once more): it is flushed to the disk before anything else happens.
    pub(super) fn durable(&self) -> bool {
        !matches!(self, Record::Done { .. } | Record::ReadBack)
    }
}

/// When the request of an in-flight change was sent, and what the server had before.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub(super) struct Begun {
    pub at: i64,
    pub known: Vec<String>,
}

impl WriteState {
    /// Apply one record (the same code at the time and when the journal is read again).
    pub(super) fn apply(&mut self, record: &Record) {
        match record {
            Record::Begin { seq, known, at } => {
                if self.queue.ops.binary_search_by_key(seq, |(s, _)| *s).is_ok() {
                    if !self.in_flight.contains(seq) {
                        self.in_flight.push(*seq);
                    }
                    self.begun.insert(*seq, Begun { at: *at, known: known.clone() });
                }
            }
            Record::Release { seqs } => {
                self.in_flight.retain(|s| !seqs.contains(s));
                self.begun.retain(|s, _| !seqs.contains(s));
            }
            Record::Done { seqs, readback } => {
                let done: HashSet<u64> = seqs.iter().copied().collect();
                self.queue.ops.retain(|(s, _)| !done.contains(s));
                self.in_flight.retain(|s| !done.contains(s));
                self.begun.retain(|s, _| !done.contains(s));
                self.awaiting_readback |= *readback;
            }
            Record::Made { seq, id, found, readback } => {
                let Ok(at) = self.queue.ops.binary_search_by_key(seq, |(s, _)| *s) else { return };
                let op = self.queue.ops.get(at).map(|(_, op)| op.clone());
                match op {
                    Some(Op::AlbumCreate { album: temp, assets, .. }) => {
                        for (_, op) in &mut self.queue.ops {
                            match op {
                                Op::AlbumAdd { album, .. } | Op::AlbumRemove { album, .. } | Op::AlbumRename { album, .. } | Op::AlbumDelete { album } if *album == temp => album.clone_from(id),
                                _ => {}
                            }
                        }
                        if let Some(entry) = self.sent.albums.remove(&temp) {
                            self.sent.albums.insert(id.clone(), entry);
                        }
                        if *found && !assets.is_empty() {
                            // made before the interruption, perhaps without its pictures
                            if let Some(slot) = self.queue.ops.get_mut(at) {
                                slot.1 = Op::AlbumAdd { album: id.clone(), assets };
                            }
                        } else {
                            self.queue.ops.remove(at);
                        }
                    }
                    Some(Op::FaceNewPerson { face, .. }) => {
                        // the person exists from here: giving them the face is safe to repeat
                        if let Some(slot) = self.queue.ops.get_mut(at) {
                            slot.1 = Op::FaceMove { face, person: id.clone() };
                        }
                    }
                    _ => {}
                }
                self.awaiting_readback |= *readback;
                self.in_flight.retain(|s| s != seq);
                self.begun.remove(seq);
            }
            Record::Discard { seq } => {
                let albums: HashSet<String> = self.queue.ops.iter().filter(|(s, _)| s == seq).filter_map(|(_, op)| op.album().map(str::to_string)).collect();
                self.queue.ops.retain(|(s, op)| s != seq && !op.album().is_some_and(|a| albums.contains(a)));
                self.in_flight.retain(|s| s != seq);
                self.begun.remove(seq);
            }
            Record::ReadBack => self.awaiting_readback = false,
            Record::Queued { ops, people } => {
                for op in ops {
                    self.queue.push(op.clone());
                }
                for (key, names) in people {
                    if let Some(note) = self.sent.notes.get_mut(key) {
                        note.people.clone_from(names);
                    }
                }
            }
        }
        self.queue.protected.clone_from(&self.in_flight);
    }
}

impl Queue {
    pub(super) fn contains(&self, seq: u64) -> bool {
        self.ops.binary_search_by_key(&seq, |(s, _)| *s).is_ok()
    }
}

#[derive(Serialize, Deserialize)]
struct Header {
    epoch: u64,
}

fn checksum(json: &[u8]) -> String {
    let digest = Sha1::digest(json);
    digest.iter().take(4).map(|b| format!("{b:02x}")).collect()
}

/// The line written for a record.
fn line_of(record: &Record) -> Result<Vec<u8>, String> {
    let json = serde_json::to_vec(record).map_err(write_state_error)?;
    let mut line = checksum(&json).into_bytes();
    line.push(b' ');
    line.extend_from_slice(&json);
    line.push(b'\n');
    Ok(line)
}

/// What reading a journal found.
pub(super) struct Replay {
    pub records: Vec<Record>,
    /// The end of the last whole record (where the next one is written).
    pub end: u64,
    /// The journal belongs to this checkpoint (else it is an older one, already folded in).
    pub current: bool,
}

/// Read the journal written after the checkpoint of `epoch` (`None`: there is none).
pub(super) fn read(path: &Path, epoch: u64) -> Result<Option<Replay>, String> {
    let error = |e: &dyn std::fmt::Display| write_state_error(format!("{}: {e}", path.display()));
    let file = match std::fs::File::open(path) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(error(&e)),
    };
    if !file.metadata().map_err(|e| error(&e))?.is_file() {
        return Err(error(&"expected a regular file"));
    }
    let mut reader = BufReader::new(file);
    let mut lines: Vec<(Vec<u8>, bool)> = vec![];
    loop {
        let mut line = vec![];
        let n = (&mut reader).take(MAX_LINE).read_until(b'\n', &mut line).map_err(|e| error(&e))?;
        if n == 0 {
            break;
        }
        let whole = line.last() == Some(&b'\n');
        if !whole && n as u64 == MAX_LINE {
            return Err(error(&"a record is too long"));
        }
        if whole {
            line.pop();
        }
        lines.push((line, whole));
        if !whole {
            break;
        }
    }
    // the header: a journal cut short before its header was written is empty
    let Some((head, whole)) = lines.first() else { return Ok(Some(Replay { records: vec![], end: 0, current: false })) };
    let header: Header = match serde_json::from_slice(head) {
        Ok(h) if *whole => h,
        _ if lines.len() == 1 => return Ok(Some(Replay { records: vec![], end: 0, current: false })),
        Err(e) => return Err(error(&e)),
        Ok(_) => return Err(error(&"damaged header")),
    };
    if header.epoch < epoch {
        return Ok(Some(Replay { records: vec![], end: 0, current: false }));
    }
    if header.epoch > epoch {
        return Err(error(&"the journal is newer than writes.json"));
    }
    let mut end = head.len() as u64 + 1;
    let mut records = vec![];
    let count = lines.len();
    for (i, (line, whole)) in lines.iter().enumerate().skip(1) {
        let record = (|| {
            let text = std::str::from_utf8(line).ok()?;
            let (sum, json) = text.split_once(' ')?;
            (*whole && checksum(json.as_bytes()) == sum).then_some(())?;
            serde_json::from_str::<Record>(json).ok()
        })();
        match record {
            Some(r) => {
                records.push(r);
                end += line.len() as u64 + 1;
            }
            // the last line, cut short by a crash: never acted on
            None if i + 1 == count => break,
            None => return Err(error(&format!("damaged record {i}"))),
        }
    }
    Ok(Some(Replay { records, end, current: true }))
}

/// The journal open for appending, past its last whole record.
pub(super) struct Journal {
    file: std::fs::File,
    len: u64,
    #[cfg(test)]
    pub fault: Option<Fault>,
}

/// A failure made on purpose (tests).
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Fault {
    /// Half of the line is written, then the disk is full.
    DiskFull,
    /// The line is written but flushing it fails.
    Flush,
}

impl Journal {
    /// A new, empty journal for the checkpoint of `epoch`, replacing any other.
    pub(super) fn create(path: &Path, epoch: u64) -> Result<Journal, String> {
        let mut header = serde_json::to_vec(&Header { epoch }).map_err(write_state_error)?;
        header.push(b'\n');
        crate::library::write_library(path, &header).map_err(write_state_error)?;
        Self::open(path, header.len() as u64)
    }

    /// The journal as read (`read`), with a last line cut short removed.
    pub(super) fn open(path: &Path, end: u64) -> Result<Journal, String> {
        let error = |e: std::io::Error| write_state_error(format!("{}: {e}", path.display()));
        let file = std::fs::OpenOptions::new().read(true).write(true).open(path).map_err(error)?;
        if file.metadata().map_err(error)?.len() != end {
            file.set_len(end).map_err(error)?;
            file.sync_all().map_err(error)?;
        }
        Ok(Journal {
            file,
            len: end,
            #[cfg(test)]
            fault: None,
        })
    }

    pub(super) fn len(&self) -> u64 {
        self.len
    }

    /// Append a record, flushed to the disk when it must not be lost; false when it is too long
    /// for a journal (a checkpoint holds it instead). On failure nothing of it stays in the file
    /// (or, if even that fails, the journal must not be used again: `Err` with `true`).
    pub(super) fn append(&mut self, record: &Record) -> Result<bool, (String, bool)> {
        let line = line_of(record).map_err(|e| (e, false))?;
        if line.len() as u64 > MAX_LINE {
            return Ok(false);
        }
        let written = self.write_line(&line, record.durable());
        if let Err(e) = written {
            // take back what may have reached the file, so the next record follows a whole one
            let undone = self.file.set_len(self.len).and_then(|()| self.file.sync_all());
            return Err((write_state_error(e), undone.is_err()));
        }
        self.len += line.len() as u64;
        Ok(true)
    }

    fn write_line(&mut self, line: &[u8], durable: bool) -> std::io::Result<()> {
        self.file.seek(SeekFrom::Start(self.len))?;
        #[cfg(test)]
        if self.fault == Some(Fault::DiskFull) {
            self.fault = None;
            let half = line.get(..line.len() / 2).unwrap_or_default();
            self.file.write_all(half)?;
            return Err(std::io::Error::from_raw_os_error(28));
        }
        self.file.write_all(line)?;
        #[cfg(test)]
        if self.fault == Some(Fault::Flush) {
            self.fault = None;
            return Err(std::io::Error::other("flush failed"));
        }
        if durable {
            self.file.sync_data()?;
        }
        Ok(())
    }

    /// Flush the records appended without flushing (the end of a round of requests).
    pub(super) fn flush(&mut self) -> Result<(), String> {
        self.file.sync_data().map_err(write_state_error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn done(seq: u64) -> Record {
        Record::Done { seqs: vec![seq], readback: true }
    }

    #[test]
    fn a_cut_last_record_is_dropped_and_others_are_kept() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("writes.journal");
        let mut j = Journal::create(&path, 3).unwrap();
        j.append(&done(1)).unwrap();
        j.append(&Record::Begin { seq: 2, known: vec!["x".into()], at: 5 }).unwrap();
        let whole = std::fs::read(&path).unwrap();
        // a crash in the middle of the next line
        let mut cut = whole.clone();
        cut.extend_from_slice(&line_of(&done(3)).unwrap()[..10]);
        std::fs::write(&path, &cut).unwrap();
        let r = read(&path, 3).unwrap().unwrap();
        assert!(r.current);
        assert_eq!(r.records, vec![done(1), Record::Begin { seq: 2, known: vec!["x".into()], at: 5 }]);
        assert_eq!(r.end, whole.len() as u64);
        // opened again, the cut line is gone and the next record follows the whole ones
        let mut j = Journal::open(&path, r.end).unwrap();
        j.append(&done(4)).unwrap();
        assert_eq!(read(&path, 3).unwrap().unwrap().records.len(), 3);
    }

    #[test]
    fn a_damaged_record_before_the_last_is_refused_and_kept() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("writes.journal");
        let mut j = Journal::create(&path, 1).unwrap();
        j.append(&done(1)).unwrap();
        j.append(&done(2)).unwrap();
        let mut bytes = std::fs::read(&path).unwrap();
        let at = bytes.iter().position(|b| *b == b'\n').unwrap() + 3;
        bytes[at] ^= 1;
        std::fs::write(&path, &bytes).unwrap();
        assert!(read(&path, 1).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
    }

    #[test]
    fn an_older_journal_is_folded_in_already_and_a_newer_one_refused() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("writes.journal");
        let mut j = Journal::create(&path, 4).unwrap();
        j.append(&done(1)).unwrap();
        let old = read(&path, 5).unwrap().unwrap();
        assert!(!old.current && old.records.is_empty());
        assert!(read(&path, 3).is_err());
        assert!(read(&dir.path().join("none"), 3).unwrap().is_none());
    }

    #[test]
    fn a_failed_append_leaves_no_trace() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("writes.journal");
        let mut j = Journal::create(&path, 0).unwrap();
        j.append(&done(1)).unwrap();
        let before = std::fs::read(&path).unwrap();
        for fault in [Fault::DiskFull, Fault::Flush] {
            j.fault = Some(fault);
            let (e, broken) = j.append(&Record::Begin { seq: 9, known: vec![], at: 1 }).unwrap_err();
            assert!(!broken, "{e}");
            assert_eq!(std::fs::read(&path).unwrap(), before, "{fault:?}");
        }
        j.append(&done(2)).unwrap();
        assert_eq!(read(&path, 0).unwrap().unwrap().records, vec![done(1), done(2)]);
    }

    #[test]
    fn records_from_a_newer_version_keep_their_meaning() {
        // fields added later are ignored; the record still applies
        let json = br#"{"r":"done","seqs":[1],"readback":true,"future":{"x":1}}"#;
        let r: Record = serde_json::from_slice(json).unwrap();
        assert_eq!(r, done(1));
    }
}
