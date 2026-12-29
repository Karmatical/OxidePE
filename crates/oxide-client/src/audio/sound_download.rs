//! Fetch the legacy sounds, music and records when no local copy exists.
//!
//! The source mirrors the bucket listing the Beta client itself downloaded from: an XML index
//! of `Key`/`Size` entries, with each file served beside it. Files land in the data folder in
//! the same `resources` layout `audio_assets` reads, so a finished download needs no network.
use anyhow::{Context, Result, ensure};
use std::{
    collections::VecDeque,
    io::Read,
    path::{Path, PathBuf},
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
};
#[cfg(not(target_os = "android"))]
use std::time::Duration;

pub const SOURCE: &str = "http://resourceproxy.pymcl.net/MinecraftResources/";
/// Written once every listed file is present, so later launches stay offline.
const COMPLETE: &str = "download-complete.txt";
const MAX_LISTING: u64 = 4 * 1024 * 1024;
const MAX_FILE: u64 = 32 * 1024 * 1024;
const MAX_ENTRIES: usize = 4096;

/// Where downloaded resources are kept: `audio/resources` in the data folder.
pub fn cache_root() -> PathBuf {
    crate::settings::root().join("audio/resources")
}

#[derive(Debug, PartialEq, Eq)]
struct Entry {
    key: String,
    size: u64,
}

/// The audio files of a bucket listing. Everything else in it is ignored.
fn parse_listing(xml: &str) -> Vec<Entry> {
    xml.split("<Contents>")
        .skip(1)
        .take(MAX_ENTRIES)
        .filter_map(|item| {
            let key = tag(item, "Key")?;
            let size = tag(item, "Size")?.trim().parse().ok()?;
            wanted(key, size).then(|| Entry {
                key: key.to_owned(),
                size,
            })
        })
        .collect()
}

fn tag<'a>(item: &'a str, name: &str) -> Option<&'a str> {
    let start = item.find(&format!("<{name}>"))? + name.len() + 2;
    let end = item[start..].find(&format!("</{name}>"))?;
    Some(&item[start..start + end])
}

/// Only Oggs in the folders the client plays from, under names that stay inside the cache.
fn wanted(key: &str, size: u64) -> bool {
    let mut parts = key.split('/');
    let folder = parts.next().unwrap_or_default();
    let mut depth = 0;
    let safe = parts.all(|part| {
        depth += 1;
        !part.is_empty()
            && !part.starts_with('.')
            && part
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '_' | '-' | '.'))
    });
    matches!(
        folder,
        "sound" | "newsound" | "music" | "newmusic" | "streaming"
    ) && safe
        && depth > 0
        && key.ends_with(".ogg")
        && (1..=MAX_FILE).contains(&size)
}

fn is_effect(key: &str) -> bool {
    key.starts_with("sound/") || key.starts_with("newsound/")
}

/// Download whatever `root` is missing on a background thread. The receiver gets a message
/// each time newly finished files are ready to play, and disconnects when the work ends.
/// Returns `None` when an earlier download already completed.
pub fn start(root: PathBuf) -> Option<mpsc::Receiver<()>> {
    if root.join(COMPLETE).is_file() {
        return None;
    }
    let (tx, rx) = mpsc::channel();
    std::thread::Builder::new()
        .name("sound-download".into())
        .spawn(move || match download(&root, &tx) {
            Ok(count) => println!(
                "Sounds and music ready: {count} files in {}",
                root.display()
            ),
            Err(error) => eprintln!(
                "Sound download failed: {error:#}. It resumes on the next launch; \
                 --sounds <resources-directory> uses a local copy instead."
            ),
        })
        .ok()?;
    Some(rx)
}

/// One read-only HTTP client. Desktop keeps ureq; Android uses a tiny HTTP/1.0
/// GET so the APK does not carry rustls and ring just for the plain-HTTP sound
/// mirror. Both fetch at most `limit` bytes and never follow redirects.
#[cfg(not(target_os = "android"))]
struct Downloader(ureq::Agent);

#[cfg(not(target_os = "android"))]
impl Downloader {
    fn new() -> Self {
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(120)))
            .max_redirects(0)
            .build()
            .into();
        Self(agent)
    }

    fn get(&self, url: &str, limit: u64) -> Result<Vec<u8>> {
        let mut response = self.0.get(url).call()?;
        let mut data = Vec::new();
        response
            .body_mut()
            .as_reader()
            .take(limit + 1)
            .read_to_end(&mut data)?;
        ensure!(data.len() as u64 <= limit, "response too large");
        Ok(data)
    }
}

#[cfg(target_os = "android")]
struct Downloader;

#[cfg(target_os = "android")]
impl Downloader {
    fn new() -> Self {
        Self
    }

    fn get(&self, url: &str, limit: u64) -> Result<Vec<u8>> {
        use std::io::Write;
        use std::net::{TcpStream, ToSocketAddrs};
        use std::time::Duration;

        let rest = url
            .strip_prefix("http://")
            .context("only plain http mirrors are supported")?;
        let (authority, path) = rest.split_once('/').map_or((rest, "/"), |(a, p)| (a, p));
        let (host, port) = authority.split_once(':').unwrap_or((authority, "80"));
        let address = format!("{host}:{port}");
        let mut last_error = None;
        let mut stream = None;
        for addr in address
            .to_socket_addrs()
            .with_context(|| format!("resolving {address}"))?
        {
            match TcpStream::connect_timeout(&addr, Duration::from_secs(10)) {
                Ok(connected) => {
                    stream = Some(connected);
                    break;
                }
                Err(error) => last_error = Some(error),
            }
        }
        let mut stream = stream.with_context(|| format!("connecting to {address}: {last_error:?}"))?;
        stream.set_read_timeout(Some(Duration::from_secs(30)))?;
        write!(
            stream,
            "GET /{path} HTTP/1.0\r\nHost: {host}\r\nConnection: close\r\n\r\n"
        )?;
        let mut raw = Vec::new();
        stream
            .take(limit + 64 * 1024 + 1)
            .read_to_end(&mut raw)?;
        let split = raw
            .windows(4)
            .position(|window| window == b"\r\n\r\n")
            .context("response has no header terminator")?;
        let status = raw[..split].split(|&byte| byte == b'\r').next().unwrap_or(&[]);
        ensure!(
            status.starts_with(b"HTTP/1.0 200") || status.starts_with(b"HTTP/1.1 200"),
            "server answered {}",
            String::from_utf8_lossy(status)
        );
        let body = &raw[split + 4..];
        ensure!(body.len() as u64 <= limit, "response too large");
        Ok(body.to_vec())
    }
}

fn download(root: &Path, ready: &mpsc::Sender<()>) -> Result<usize> {
    let listing = Downloader::new()
        .get(SOURCE, MAX_LISTING)
        .context("could not read the sound index")?;
    let entries = parse_listing(&String::from_utf8_lossy(&listing));
    ensure!(!entries.is_empty(), "the sound index lists no audio");
    println!("Downloading sounds and music from {SOURCE}");
    let count = entries.len();
    // Effects are small and needed at once; announce them together so no sound is cached
    // with only some of its variants. Music and records follow, smallest first.
    let (effects, mut music): (Vec<_>, Vec<_>) =
        entries.into_iter().partition(|entry| is_effect(&entry.key));
    music.sort_by_key(|entry| entry.size);
    fetch_all(root, effects, 8, None)?;
    if ready.send(()).is_err() {
        return Ok(count);
    }
    fetch_all(root, music, 2, Some(ready))?;
    std::fs::write(root.join(COMPLETE), format!("{SOURCE}\n{count} files\n"))?;
    Ok(count)
}

/// Fetch every entry with a few connections, reporting how many failed and the first cause.
fn fetch_all(
    root: &Path,
    entries: Vec<Entry>,
    workers: usize,
    ready: Option<&mpsc::Sender<()>>,
) -> Result<()> {
    let queue = Mutex::new(VecDeque::from(entries));
    let failures = Mutex::new((0usize, None::<anyhow::Error>));
    let stop = AtomicBool::new(false);
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                let client = Downloader::new();
                while !stop.load(Ordering::Relaxed) {
                    let Some(entry) = queue.lock().unwrap().pop_front() else {
                        break;
                    };
                    match fetch(root, &client, &entry) {
                        // Nobody is listening once the game has closed.
                        Ok(true) if ready.is_some_and(|ready| ready.send(()).is_err()) => {
                            stop.store(true, Ordering::Relaxed);
                        }
                        Ok(_) => {}
                        Err(error) => {
                            let mut failures = failures.lock().unwrap();
                            failures.0 += 1;
                            failures.1.get_or_insert(error.context(entry.key));
                        }
                    }
                }
            });
        }
    });
    match failures.into_inner().unwrap() {
        (count, Some(first)) => Err(first.context(format!("{count} files could not be fetched"))),
        _ => Ok(()),
    }
}

/// Fetch one file unless a complete copy is already there. True when it was downloaded.
fn fetch(root: &Path, client: &Downloader, entry: &Entry) -> Result<bool> {
    let path = root.join(&entry.key);
    if std::fs::metadata(&path).is_ok_and(|file| file.is_file() && file.len() == entry.size) {
        return Ok(false);
    }
    let url = url::Url::parse(SOURCE)?.join(&entry.key)?;
    let data = client.get(url.as_str(), entry.size)?;
    ensure!(
        data.len() as u64 == entry.size,
        "expected {} bytes, received {}",
        entry.size,
        data.len()
    );
    std::fs::create_dir_all(path.parent().context("no parent folder")?)?;
    // The player only reads `.ogg`, so a partly written file is never picked up.
    let partial = path.with_extension("ogg.part");
    std::fs::write(&partial, data)?;
    std::fs::rename(&partial, &path)?;
    Ok(true)
}

#[cfg(test)]
mod tests;
