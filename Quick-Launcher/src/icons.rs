use crate::icon::{icon_cache_dir, load_icon_cached, IconKey};
use cpui::{Bitmap, Waker};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};

pub struct IconJob {
    pub key: IconKey,
    pub raw_path: String,
}

pub struct IconResult {
    pub key: IconKey,
    pub bitmap: Option<Bitmap>,
}

enum EntryState {
    Loading,
    Ready(Option<Bitmap>),
}

struct CacheEntry {
    state: EntryState,
    last_used: u64,
    bytes: usize,
}

pub struct IconCache {
    entries: HashMap<IconKey, CacheEntry>,
    cache_dir: PathBuf,
    max_bytes: usize,
    max_entries: usize,
}

impl IconCache {
    pub fn new(data_dir: &std::path::Path) -> Self {
        Self {
            entries: HashMap::new(),
            cache_dir: icon_cache_dir(data_dir),
            max_bytes: 12 * 1024 * 1024,
            max_entries: 512,
        }
    }

    pub fn cache_dir(&self) -> &std::path::Path {
        &self.cache_dir
    }

    /// Returns a cached bitmap immediately or schedules extraction on a worker. The caller only
    /// passes icon paths it actually drew this frame, so extraction is demand-driven.
    pub fn request(
        &mut self,
        raw_path: &str,
        size: u32,
        frame: u64,
        jobs: Option<&Sender<IconJob>>,
    ) -> Option<Bitmap> {
        let key = IconKey {
            path: raw_path.to_string(),
            size,
        };
        if let Some(entry) = self.entries.get_mut(&key) {
            entry.last_used = frame;
            return match &entry.state {
                EntryState::Ready(bitmap) => bitmap.clone(),
                EntryState::Loading => None,
            };
        }
        let Some(sender) = jobs else {
            return None;
        };
        self.entries.insert(
            key.clone(),
            CacheEntry {
                state: EntryState::Loading,
                last_used: frame,
                bytes: 0,
            },
        );
        if sender
            .send(IconJob {
                key,
                raw_path: raw_path.to_string(),
            })
            .is_err()
        {
            // The worker is gone. Leave the entry as a cached miss instead of retrying each frame.
        }
        None
    }

    pub fn complete(&mut self, result: IconResult) {
        let bytes = result
            .bitmap
            .as_ref()
            .map(|b| {
                let (w, h) = b.size();
                (w as usize).saturating_mul(h as usize).saturating_mul(4)
            })
            .unwrap_or(0);
        self.entries.insert(
            result.key,
            CacheEntry {
                state: EntryState::Ready(result.bitmap),
                last_used: 0,
                bytes,
            },
        );
        self.evict();
    }

    fn evict(&mut self) {
        let total: usize = self.entries.values().map(|e| e.bytes).sum();
        if total <= self.max_bytes && self.entries.len() <= self.max_entries {
            return;
        }
        let mut ready: Vec<(IconKey, u64, usize)> = self
            .entries
            .iter()
            .filter(|(_, entry)| matches!(entry.state, EntryState::Ready(_)))
            .map(|(key, entry)| (key.clone(), entry.last_used, entry.bytes))
            .collect();
        ready.sort_by_key(|(_, used, _)| *used);
        let mut total = total;
        for (key, _, bytes) in ready {
            if total <= self.max_bytes && self.entries.len() <= self.max_entries {
                break;
            }
            if self.entries.remove(&key).is_some() {
                total = total.saturating_sub(bytes);
            }
        }
    }
}

pub fn icon_worker_shared(
    jobs: Arc<Mutex<Receiver<IconJob>>>,
    results: Sender<IconResult>,
    cache_dir: PathBuf,
    waker: Waker,
) {
    loop {
        let job = {
            let Ok(guard) = jobs.lock() else {
                return;
            };
            guard.recv()
        };
        let Ok(job) = job else {
            return;
        };
        let bitmap = load_icon_cached(&cache_dir, &job.raw_path, job.key.size);
        if results
            .send(IconResult {
                key: job.key,
                bitmap,
            })
            .is_err()
        {
            break;
        }
        waker.wake();
    }
}
