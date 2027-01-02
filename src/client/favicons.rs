//! Owned by one viewer. A different profile, even on the same site, never
//! reuses this viewer's icons. Nothing is loaded on the GPUI render path.
use super::*;

#[derive(Default)]
pub struct Icons {
    entries: HashMap<String, Entry>,
    pending: bool,
    next: Option<Instant>,
}

#[derive(Default)]
struct Entry {
    image: Option<Texture>,
    attempts: u8,
    retry: Option<Instant>,
}

pub struct Batch {
    epoch: u64,
    urls: Vec<String>,
    images: Vec<Option<Texture>>,
}

impl Icons {
    pub fn get(&self, url: &str) -> Option<Texture> {
        self.entries.get(url)?.image.clone()
    }

    pub fn clear(&mut self, w: &mut Window) {
        for entry in self.entries.drain().map(|(_, v)| v) {
            if let Some(im) = entry.image {
                let _ = w.drop_image(im);
            }
        }
    }

    pub fn accept(&mut self, batch: Batch) {
        self.pending = false;
        for (i, url) in batch.urls.into_iter().enumerate() {
            let Some(entry) = self.entries.get_mut(&url) else {
                continue;
            };
            entry.image = batch.images.get(i).cloned().flatten();
            // Gecko writes favicons asynchronously, often after the first frame.
            entry.attempts += 1;
            entry.retry = match entry.attempts {
                1 => Some(Instant::now() + Duration::from_secs(2)),
                2 => Some(Instant::now() + Duration::from_secs(10)),
                _ => None,
            };
        }
    }
}

impl Desk {
    pub fn receive_icons(&mut self, batch: Batch) {
        if let Some(v) = self.viewer.as_mut().filter(|v| v.epoch == batch.epoch) {
            v.icons.accept(batch);
        }
    }

    pub fn tick_icons(&mut self, w: &mut Window) {
        let Some(v) = self.viewer.as_mut() else {
            return;
        };
        let now = Instant::now();
        if v.grid()
            || v.profile.external
            || v.icons.pending
            || v.icons.next.is_some_and(|t| now < t)
            || !ipc::supports_favicons()
        {
            return;
        }
        v.icons.next = Some(now + Duration::from_millis(200));
        let width = f32::from(v.strip.bounds().size.width);
        if width <= 0. {
            return;
        }
        let start = (-f32::from(v.strip.offset().x) / 172.).floor() as usize;
        let count = (width / 172.).ceil() as usize + 1;
        let shown = v
            .tabs
            .iter()
            .skip(start)
            .take(count)
            .map(|t| t.url.as_str())
            .filter(|s| s.len() <= 8192 && (s.starts_with("https://") || s.starts_with("http://")))
            .collect::<HashSet<_>>();
        v.icons.entries.retain(|url, entry| {
            if shown.contains(url.as_str()) {
                return true;
            }
            if let Some(im) = entry.image.take() {
                let _ = w.drop_image(im);
            }
            false
        });
        let mut urls = Vec::new();
        for url in shown {
            let entry = v.icons.entries.entry(url.to_owned()).or_default();
            if entry.image.is_none()
                && (entry.attempts == 0 || entry.retry.is_some_and(|t| now >= t))
            {
                urls.push(url.to_owned());
                if urls.len() == 24 {
                    break;
                }
            }
        }
        if urls.is_empty() {
            return;
        }
        v.icons.pending = true;
        let profile = v.profile.clone();
        let epoch = v.epoch;
        let tx = self.tx.clone();
        ipc::worker(move || {
            let data = ipc::call::<Vec<Option<Vec<u8>>>>(Request::Favicons(profile, urls.clone()))
                .unwrap_or_default();
            let images = data
                .into_iter()
                .map(|bytes| {
                    let raw = bytes?;
                    if raw.len() != 4096 {
                        return None;
                    }
                    ::image::RgbaImage::from_raw(32, 32, raw).map(texture)
                })
                .collect();
            let _ = tx.send(Event::Favicons(Batch {
                epoch,
                urls,
                images,
            }));
        });
    }
}
