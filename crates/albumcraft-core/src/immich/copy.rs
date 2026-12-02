//! Copying pictures of the server into a folder of this computer (pictures dragged from the
//! server onto a folder): each original is downloaded (into the originals cache, once) and
//! copied into the folder, never over a file there (`import::copy_one`: a taken name gets
//! " (2)", the same picture already there is not copied again). The window then gives each
//! new file the notes of the server picture it came from. Nothing changes on the server.

use std::path::{Path, PathBuf};

use super::Engine;

/// One picture to copy: its server key and the date to give the file (seconds; 0: leave it).
pub struct Job {
    pub key: String,
    pub modified: i64,
}

/// What a copy did.
#[derive(Debug, Default)]
pub struct Report {
    /// (server key, new file) for each picture copied.
    pub copied: Vec<(String, PathBuf)>,
    /// Pictures already in the folder (the same content): not copied again.
    pub already: usize,
    /// "name: why" for each picture that could not be copied.
    pub failed: Vec<String>,
    pub stopped: bool,
}

impl Engine {
    /// Copy these server pictures' originals into `dest`. `step(done, total)` is called before
    /// each picture and after the last; false stops the copy.
    pub fn copy_originals(&self, jobs: &[Job], dest: &Path, step: &dyn Fn(usize, usize) -> bool) -> Report {
        let mut r = Report::default();
        for (i, job) in jobs.iter().enumerate() {
            if !step(i, jobs.len()) {
                r.stopped = true;
                return r;
            }
            let name = job.key.rsplit('/').next().unwrap_or(&job.key).to_string();
            let Some(src) = self.original(&job.key) else {
                r.failed.push(format!("{name}: {}", crate::msg!("immich-no-original", "the original could not be downloaded")));
                continue;
            };
            match crate::import::copy_one(&src, dest) {
                Ok(Some(path)) => {
                    // the date the server has for it, not the day of the download
                    if job.modified > 0
                        && let Ok(f) = std::fs::OpenOptions::new().write(true).open(&path)
                    {
                        let _ = f.set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(job.modified as u64));
                    }
                    r.copied.push((job.key.clone(), path));
                }
                Ok(None) => r.already += 1,
                Err(e) => r.failed.push(format!("{name}: {e}")),
            }
        }
        step(jobs.len(), jobs.len());
        r
    }
}
