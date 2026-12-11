//! Sending this computer's pictures to the Immich server (phase 4 of `immich-integration.md`).
//!
//! Pictures go in batches: each file's SHA-1 is checked with the server first
//! (`upload_check`), so a picture the server has already (sent before, or uploaded by a phone)
//! is not sent again: a folder sent twice uploads nothing the second time. Each new file is
//! uploaded as it is (the original file, never re-encoded), with the pick as Immich's
//! favourite. Once Immich has read the file's own metadata (else the file's caption or rating
//! could replace AlbumCraft's), the notes follow through the write queue of a `detached`
//! engine: reject tag, rating, caption, tags with their hierarchy, the date set, the place
//! set, the edit recipe (with its turns and crop as Immich's edits) and the albums (by name,
//! made when missing). Names typed on pictures stay here (Immich's people come from its
//! faces). Pictures already on the server keep their notes as the server has them.

use super::*;
use crate::library::Meta;
use sha1::Digest;

/// One picture to send.
#[derive(Clone, Debug, Default)]
pub struct Job {
    /// The file.
    pub key: String,
    pub meta: Meta,
    /// Its tags as full paths (`immich::tag_path` with the library's hierarchy).
    pub tag_paths: Vec<String>,
    /// The names of the albums it is in.
    pub albums: Vec<String>,
}

/// What a sending did.
#[derive(Debug, Default, PartialEq)]
pub struct Report {
    pub uploaded: usize,
    /// On the server already: not sent.
    pub already: usize,
    /// "file name: why", for the files not sent and the notes the server refused.
    pub failed: Vec<String>,
    pub stopped: bool,
}

/// Pictures sent at a time: their notes are written before the next batch is uploaded.
const BATCH: usize = 20;
/// The longest wait for Immich to read an uploaded file.
const READ_WAIT: Duration = Duration::from_secs(90);

/// A file's SHA-1, in hex.
pub fn sha1_of(path: &Path) -> std::io::Result<String> {
    use std::io::Read;
    let mut f = std::fs::File::open(path)?;
    let mut h = sha1::Sha1::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(buf.get(..n).unwrap_or(&[]));
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// Send these pictures (blocking). `step(done, total)` answering false stops after the file
/// being sent. An error is returned when nothing can be done (not signed in, no network at
/// the start); failures on the way are in the report.
pub fn send(account: &Account, jobs: &[Job], step: &dyn Fn(usize, usize) -> bool) -> Result<Report, String> {
    send_with(&*Engine::detached(account)?, jobs, step)
}

fn send_with(e: &Engine, jobs: &[Job], step: &dyn Fn(usize, usize) -> bool) -> Result<Report, String> {
    // the server's albums, by name, to add to rather than make again
    let albums = e.client.albums().map_err(|e| e.to_string())?;
    {
        let mut m = e.mirror.write().unwrap_or_else(PoisonError::into_inner);
        for (id, name) in albums {
            m.albums.insert(id.clone(), api::sync::Album { id, name, ..Default::default() });
        }
    }
    let mut report = Report::default();
    let total = jobs.len();
    for (b, batch) in jobs.chunks(BATCH).enumerate() {
        if !step(b * BATCH, total) {
            report.stopped = true;
            break;
        }
        match e.send_batch(batch, &mut report, &|i| step(b * BATCH + i, total)) {
            Ok(()) => {}
            Err(api::Error::Stopped) => {
                report.stopped = true;
                break;
            }
            Err(err) => {
                // this batch and the rest can't be sent now (no network, signed out): said once
                // (sending again sends only what the server doesn't have)
                let left = jobs.len().saturating_sub(b * BATCH);
                report.failed.push(crate::msg!("immich-send-stopped", "{n} not sent: {error}", n = left, error = err.to_string()).into());
                break;
            }
        }
    }
    step(total, total);
    Ok(report)
}

impl Engine {
    fn send_batch(&self, batch: &[Job], report: &mut Report, step: &dyn Fn(usize) -> bool) -> Result<(), api::Error> {
        let name = |j: &Job| crate::files::name_of(&j.key);
        // which files the server has already
        let mut sums = vec![];
        for (i, j) in batch.iter().enumerate() {
            match sha1_of(Path::new(&j.key)) {
                Ok(s) => sums.push((i.to_string(), s)),
                Err(err) => report.failed.push(format!("{}: {err}", name(j))),
            }
        }
        if sums.is_empty() {
            return Ok(());
        }
        let known: HashMap<String, Option<String>> = self.client.upload_check(&sums)?.into_iter().collect();
        // upload the new ones
        let mut sent: Vec<(usize, String)> = vec![];
        for (i, _) in &sums {
            let Ok(i) = i.parse::<usize>() else { continue };
            let Some(j) = batch.get(i) else { continue };
            if !step(i) {
                return Err(api::Error::Stopped);
            }
            if known.get(&i.to_string()).is_some_and(|k| k.is_some()) {
                report.already += 1;
                continue;
            }
            let path = Path::new(&j.key);
            let modified = std::fs::metadata(path).ok().and_then(|m| m.modified().ok()).map(chrono::DateTime::<chrono::Utc>::from).unwrap_or_else(chrono::Utc::now);
            let stamp = modified.to_rfc3339_opts(chrono::SecondsFormat::Millis, true);
            let up = api::Upload { created: stamp.clone(), modified: stamp, favorite: j.meta.flag == Flag::Pick, ..Default::default() };
            match self.client.upload_file(path, &up, &mut |_, _| true) {
                Ok((id, false)) => sent.push((i, id)),
                Ok((_, true)) => report.already += 1,
                Err(err) if keeps_going(&err) => report.failed.push(format!("{}: {err}", name(j))),
                Err(err) => return Err(err),
            }
        }
        report.uploaded += sent.len();
        if sent.is_empty() {
            return Ok(());
        }
        // Immich reads each file's own metadata first
        let t0 = Instant::now();
        let mut waiting: Vec<&String> = sent.iter().map(|(_, id)| id).collect();
        while !waiting.is_empty() && t0.elapsed() < READ_WAIT {
            waiting.retain(|id| !self.client.metadata_read(id).unwrap_or(false));
            if !waiting.is_empty() {
                std::thread::sleep(Duration::from_millis(500));
            }
        }
        // then the notes, through the queue (one call per picture, edits after)
        {
            let mut m = self.mirror.write().unwrap_or_else(PoisonError::into_inner);
            let owner_id = m.me.clone();
            for (i, id) in &sent {
                let j = &batch[*i];
                let dims = crate::imaging::oriented_dims(&j.key);
                m.assets.insert(id.clone(), Asset { id: id.clone(), owner_id: owner_id.clone(), original_file_name: name(j), kind: "IMAGE".into(), visibility: "timeline".into(), width: dims.map(|d| d.0), height: dims.map(|d| d.1), ..Default::default() });
            }
        }
        {
            let mut writes = self.writes.lock().unwrap_or_else(PoisonError::into_inner);
            let mut next = writes.clone();
            let q = &mut next.queue;
            let mut by_album: BTreeMap<String, Vec<String>> = BTreeMap::new();
            for (i, id) in &sent {
                let j = &batch[*i];
                queue_new(q, id, j);
                for a in &j.albums {
                    by_album.entry(a.clone()).or_default().push(id.clone());
                }
            }
            {
                let m = self.mirror.read().unwrap_or_else(PoisonError::into_inner);
                for (name, assets) in by_album {
                    match m.albums.values().find(|a| a.name == name) {
                        Some(a) => q.push(Op::AlbumAdd { album: a.id.clone(), assets }),
                        None => {
                            let temp = q.temp_album();
                            q.push(Op::AlbumCreate { album: temp, name, assets });
                        }
                    }
                }
            }
            self.commit_writes(&mut writes, next).map_err(api::Error::Local)?;
        }
        let refused = Mutex::new(vec![]);
        let t0 = Instant::now();
        while self.waiting() > 0 && t0.elapsed() < Duration::from_secs(120) {
            self.send_queue(&|m| refused.lock().unwrap_or_else(PoisonError::into_inner).push(m))?;
            if self.waiting() > 0 {
                std::thread::sleep(Duration::from_millis(300));
            }
        }
        report.failed.extend(refused.into_inner().unwrap_or_else(PoisonError::into_inner));
        Ok(())
    }
}

/// The notes of a picture just uploaded, as changes to send.
fn queue_new(q: &mut write::Queue, id: &str, j: &Job) {
    let m = &j.meta;
    let id = id.to_string();
    if m.flag == Flag::Reject {
        q.push(Op::Tag { asset: id.clone(), path: REJECT_TAG.into(), on: true });
    }
    let rating = m.rating.min(crate::library::MAX_RATING);
    if rating > 0 {
        q.push(Op::Rating { asset: id.clone(), rating: Some(rating) });
    }
    if !m.caption.is_empty() {
        q.push(Op::Caption { asset: id.clone(), text: m.caption.clone() });
    }
    for p in &j.tag_paths {
        q.push(Op::Tag { asset: id.clone(), path: p.clone(), on: true });
    }
    if let Some(when) = m.taken.as_ref().and_then(local_text) {
        q.push(Op::Date { asset: id.clone(), when });
    }
    if let Some(crate::geo::Place::Set { lat, lon, .. }) = &m.place {
        q.push(Op::Place { asset: id.clone(), lat: *lat, lon: *lon });
    }
    if !m.edits.is_empty() {
        q.push(Op::Edits { asset: id, ops: m.edits.clone() });
    }
}

/// A failure of one file that doesn't stop the others (the server refused that file).
fn keeps_going(e: &api::Error) -> bool {
    matches!(e, api::Error::Http { status, .. } if (400..500).contains(status) && *status != 401 && *status != 408 && *status != 429) || matches!(e, api::Error::Invalid(_) | api::Error::Forbidden(_))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_has_the_sha1_immich_keeps() {
        let dir = std::env::temp_dir().join(format!("albumcraft-sha1-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let f = dir.join("a.txt");
        let _ = std::fs::write(&f, b"abc");
        assert_eq!(sha1_of(&f).ok().as_deref(), Some("a9993e364706816aba3e25717850c26c9cd0d89d"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Sends three new pictures with notes to a test server twice (the second time uploads
    /// nothing), checks what the server has, and removes them. Same variables as
    /// `immich_writes`. `cargo test -p albumcraft-core immich_send -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn immich_send() {
        let var = |n: &str| std::env::var(n).unwrap_or_else(|_| panic!("{n} is not set"));
        let address = var("ALBUMCRAFT_IMMICH_TEST");
        assert!(!address.contains("demo.immich.app"), "never against the public demo");
        let (account, auth) = sign_in(&address, &var("ALBUMCRAFT_IMMICH_EMAIL"), &var("ALBUMCRAFT_IMMICH_PASSWORD")).unwrap_or_else(|e| panic!("sign in: {e}"));
        let pid = std::process::id();
        let dir = std::env::temp_dir().join(format!("albumcraft-send-{pid}"));
        let _ = std::fs::create_dir_all(&dir);
        // pictures no server has: their colours are made from this run's number
        let keys: Vec<String> = (0..3u32)
            .map(|i| {
                let img = image::RgbImage::from_fn(600, 400, |x, y| image::Rgb([(x + i * 50) as u8, (y ^ pid) as u8, (pid >> (i * 3)) as u8]));
                let p = dir.join(format!("send-test-{i}.jpg"));
                img.save(&p).unwrap_or_else(|e| panic!("{e}"));
                p.to_string_lossy().into_owned()
            })
            .collect();
        let album = format!("AlbumCraft send test {pid}");
        let mut jobs: Vec<Job> = keys.iter().map(|k| Job { key: k.clone(), ..Default::default() }).collect();
        jobs[0].meta = Meta { rating: 4, caption: "Sent by AlbumCraft".into(), flag: Flag::Pick, edits: vec![crate::imaging::EditOp::Rotate(1)], ..Default::default() };
        jobs[0].tag_paths = vec!["AlbumCraft tests/Sent".into()];
        jobs[0].albums = vec![album.clone()];
        jobs[1].meta.flag = Flag::Reject;
        jobs[1].albums = vec![album.clone()];
        let t0 = Instant::now();
        let sender = || Engine::open_with(account.clone(), Some(auth.clone()), None, None).unwrap_or_else(|e| panic!("{e}"));
        let first = send_with(&sender(), &jobs, &|_, _| true).unwrap_or_else(|e| panic!("send: {e}"));
        println!("first: {first:?} in {:?}", t0.elapsed());
        assert_eq!((first.uploaded, first.already), (3, 0));
        assert!(first.failed.is_empty(), "{:?}", first.failed);
        let again = send_with(&sender(), &jobs, &|_, _| true).unwrap_or_else(|e| panic!("send again: {e}"));
        println!("again: {again:?}");
        assert_eq!((again.uploaded, again.already), (0, 3), "sent twice: nothing uploaded the second time");
        // what the server has, as its own engine reads it
        let tmp = dir.join("data");
        save_secret_in(&tmp, &auth).unwrap_or_else(|e| panic!("{e}"));
        let e = Engine::open_in(account.clone(), Some(tmp), None).unwrap_or_else(|e| panic!("{e}"));
        let stop = AtomicBool::new(false);
        e.sync(&stop).unwrap_or_else(|e| panic!("sync: {e}"));
        e.read_tags(&stop).unwrap_or_else(|e| panic!("tags: {e}"));
        let m = e.mirror.read().unwrap_or_else(PoisonError::into_inner);
        let id_of = |n: &str| m.assets.values().find(|a| a.original_file_name == n && a.deleted_at.is_none()).map(|a| a.id.clone()).unwrap_or_else(|| panic!("{n} on the server"));
        let (a, b) = (id_of("send-test-0.jpg"), id_of("send-test-1.jpg"));
        let ex = m.exif.get(&a).cloned().unwrap_or_default();
        assert_eq!((ex.rating, ex.description.as_deref()), (Some(4), Some("Sent by AlbumCraft")));
        assert!(m.assets[&a].is_favorite);
        assert!(m.tags_of(&a).iter().any(|t| t == "AlbumCraft tests/Sent"));
        assert!(m.tags_of(&b).iter().any(|t| t == REJECT_TAG));
        assert_eq!(edits::immich_of(&m, &a), vec![edits::Action::Rotate(90)]);
        assert!(matches!(edits::recipe_of(&m, &a), edits::Recipe::Ops { ops, .. } if ops == vec![crate::imaging::EditOp::Rotate(1)]));
        let al = m.albums.values().find(|x| x.name == album).map(|x| x.id.clone()).unwrap_or_else(|| panic!("album made"));
        assert!(m.album_assets.contains(&(al.clone(), a.clone())) && m.album_assets.contains(&(al.clone(), b.clone())));
        // tidy up: the test pictures to the trash, the album removed
        let ids: Vec<String> = m.assets.values().filter(|x| x.original_file_name.starts_with("send-test-")).map(|x| x.id.clone()).collect();
        drop(m);
        let _ = e.client.trash(&ids);
        let _ = e.client.delete_album(&al);
        let _ = e.client.logout();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_notes_of_a_new_picture() {
        let mut q = write::Queue::default();
        let j = Job {
            key: "/p/a.jpg".into(),
            meta: Meta { flag: Flag::Reject, rating: 3, caption: "Sea".into(), edits: vec![crate::imaging::EditOp::Rotate(1)], ..Default::default() },
            tag_paths: vec!["Places/Porto".into()],
            albums: vec![],
        };
        queue_new(&mut q, "id", &j);
        let ops: Vec<&Op> = q.ops.iter().map(|(_, o)| o).collect();
        assert!(ops.contains(&&Op::Tag { asset: "id".into(), path: REJECT_TAG.into(), on: true }));
        assert!(ops.contains(&&Op::Rating { asset: "id".into(), rating: Some(3) }));
        assert!(ops.contains(&&Op::Caption { asset: "id".into(), text: "Sea".into() }));
        assert!(ops.contains(&&Op::Tag { asset: "id".into(), path: "Places/Porto".into(), on: true }));
        assert!(ops.iter().any(|o| matches!(o, Op::Edits { .. })));
        // nothing for a picture without notes
        let mut q = write::Queue::default();
        queue_new(&mut q, "id", &Job { key: "/p/b.jpg".into(), ..Default::default() });
        assert!(q.ops.is_empty());
    }
}
