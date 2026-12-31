use std::fs::{self, File};
use std::io::{self, BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};
use flate2::read::MultiGzDecoder;
use serde::{Deserialize, Serialize};
use ureq::Agent;
use ureq::tls::TlsConfig;

#[derive(Clone, Debug)]
pub struct Source {
    pub name: String,
    pub url: String,
}

impl Source {
    pub fn new(name: impl Into<String>, url: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            url: url.into(),
        }
    }

    pub fn path(&self, dir: &Path) -> PathBuf {
        dir.join(&self.name)
    }

    fn meta_path(&self, dir: &Path) -> PathBuf {
        dir.join(format!("{}.meta.json", self.name))
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Meta {
    pub url: String,
    pub etag: Option<String>,
    pub last_modified: Option<String>,
    pub fetched_at: u64,
    #[serde(default)]
    pub checked_at: u64,
    pub size: u64,
}

fn now() -> Result<u64> {
    Ok(SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs())
}

fn check_gzip(source: &Source, path: &Path) -> io::Result<()> {
    if source.name.ends_with(".gz") {
        let file = BufReader::with_capacity(1 << 20, File::open(path)?);
        io::copy(&mut MultiGzDecoder::new(file), &mut io::sink())?;
    }
    Ok(())
}

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Downloaded(u64),
    NotModified,
}

pub fn is_rate_limited(error: &anyhow::Error) -> bool {
    matches!(
        error.downcast_ref::<ureq::Error>(),
        Some(ureq::Error::StatusCode(429))
    )
}

pub fn is_not_found(error: &anyhow::Error) -> bool {
    matches!(
        error.downcast_ref::<ureq::Error>(),
        Some(ureq::Error::StatusCode(404))
    )
}

pub fn is_transient(error: &anyhow::Error) -> bool {
    match error.downcast_ref::<ureq::Error>() {
        Some(ureq::Error::StatusCode(status)) => matches!(status, 408 | 429 | 500..),
        Some(
            ureq::Error::Io(_)
            | ureq::Error::Timeout(_)
            | ureq::Error::HostNotFound
            | ureq::Error::ConnectionFailed
            | ureq::Error::Protocol(_)
            | ureq::Error::BodyStalled,
        ) => true,
        Some(_) => false,
        None => error.downcast_ref::<io::Error>().is_some(),
    }
}

#[derive(Clone, Debug)]
pub struct Options {
    pub connect_timeout: Duration,
    pub global_timeout: Option<Duration>,
    pub max_size: u64,
    pub verify_tls: bool,
    pub github_token: Option<String>,
    pub peeringdb_api_key: Option<String>,
}

fn env_secret(names: &[&str]) -> Option<String> {
    names
        .iter()
        .filter_map(|name| std::env::var(name).ok())
        .find(|value| !value.is_empty())
}

impl Default for Options {
    fn default() -> Self {
        Self {
            connect_timeout: Duration::from_secs(30),
            global_timeout: None,
            max_size: u64::MAX,
            verify_tls: true,
            // Unauthenticated calls share the 60 requests/hour limit of the runner's IP.
            github_token: env_secret(&["GH_TOKEN", "GITHUB_TOKEN"]),
            // Anonymous PeeringDB calls are rate limited per IP, and runners share theirs.
            peeringdb_api_key: env_secret(&["PEERINGDB_API_KEY"]),
        }
    }
}

pub struct Fetcher {
    agent: Agent,
    dir: PathBuf,
    max_size: u64,
    github_token: Option<String>,
    peeringdb_api_key: Option<String>,
}

impl Fetcher {
    pub fn new(dir: impl Into<PathBuf>) -> Result<Self> {
        Self::with_options(dir, Options::default())
    }

    pub fn with_options(dir: impl Into<PathBuf>, options: Options) -> Result<Self> {
        let dir = dir.into();
        fs::create_dir_all(&dir).with_context(|| format!("creating {}", dir.display()))?;
        let agent = Agent::config_builder()
            .user_agent(concat!("geoip-builder/", env!("CARGO_PKG_VERSION")))
            .timeout_connect(Some(options.connect_timeout))
            .timeout_global(options.global_timeout)
            .tls_config(
                TlsConfig::builder()
                    .disable_verification(!options.verify_tls)
                    .build(),
            )
            .build()
            .new_agent();
        Ok(Self {
            agent,
            dir,
            max_size: options.max_size,
            github_token: options.github_token,
            peeringdb_api_key: options.peeringdb_api_key,
        })
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn fetch_with_retries(
        &self,
        source: &Source,
        delays: &[Duration],
        mut on_retry: impl FnMut(&anyhow::Error, Duration),
    ) -> Result<Outcome> {
        let mut delays = delays.iter();
        loop {
            match self.fetch(source) {
                Err(error) if is_transient(&error) => match delays.next() {
                    Some(&delay) => {
                        on_retry(&error, delay);
                        thread::sleep(delay);
                    }
                    None => return Err(error),
                },
                result => return result,
            }
        }
    }

    fn meta(&self, source: &Source) -> Option<Meta> {
        source
            .path(&self.dir)
            .exists()
            .then(|| fs::read(source.meta_path(&self.dir)).ok())
            .flatten()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .filter(|meta: &Meta| meta.url == source.url)
    }

    fn write_meta(&self, source: &Source, meta: &Meta) -> Result<()> {
        let mut file = File::create(source.meta_path(&self.dir))?;
        file.write_all(&serde_json::to_vec_pretty(meta)?)?;
        Ok(())
    }

    pub fn age(&self, source: &Source) -> Option<Duration> {
        let meta = self.meta(source)?;
        let checked = meta.fetched_at.max(meta.checked_at);
        Some(Duration::from_secs(now().ok()?.saturating_sub(checked)))
    }

    pub fn fetch(&self, source: &Source) -> Result<Outcome> {
        let path = source.path(&self.dir);
        // Without this, a damaged copy stays in use for as long as the server answers 304.
        let mut previous = self
            .meta(source)
            .filter(|_| check_gzip(source, &path).is_ok());

        let mut request = self.agent.get(&source.url);
        if let Some(token) = &self.github_token
            && source.url.starts_with("https://api.github.com/")
        {
            request = request.header("Authorization", &format!("Bearer {token}"));
        }
        if let Some(key) = &self.peeringdb_api_key
            && source.url.starts_with("https://www.peeringdb.com/api/")
        {
            request = request.header("Authorization", &format!("Api-Key {key}"));
        }
        if let Some(meta) = &previous {
            if let Some(etag) = &meta.etag {
                request = request.header("If-None-Match", etag);
            }
            if let Some(last_modified) = &meta.last_modified {
                request = request.header("If-Modified-Since", last_modified);
            }
        }
        let response = request
            .call()
            .with_context(|| format!("GET {}", source.url))?;
        if response.status() == 304 {
            if let Some(meta) = &mut previous {
                meta.checked_at = now()?;
                self.write_meta(source, meta)?;
            }
            return Ok(Outcome::NotModified);
        }
        let header = |name: &str| {
            response
                .headers()
                .get(name)
                .and_then(|v| v.to_str().ok())
                .map(str::to_string)
        };
        let etag = header("etag");
        let last_modified = header("last-modified");

        let partial = self.dir.join(format!("{}.part", source.name));
        let mut reader = response
            .into_body()
            .into_with_config()
            .limit(self.max_size)
            .reader();
        let mut writer = BufWriter::new(File::create(&partial)?);
        let size = match io::copy(&mut reader, &mut writer) {
            Ok(size) => size,
            Err(error) => {
                drop(writer);
                let _ = fs::remove_file(&partial);
                return Err(error).with_context(|| format!("downloading {}", source.url));
            }
        };
        writer
            .into_inner()
            .map_err(io::IntoInnerError::into_error)?
            .sync_all()?;
        if let Err(error) = check_gzip(source, &partial) {
            let _ = fs::remove_file(&partial);
            return Err(error).with_context(|| format!("damaged gzip from {}", source.url));
        }
        fs::rename(&partial, &path)?;

        let fetched_at = now()?;
        self.write_meta(
            source,
            &Meta {
                url: source.url.clone(),
                etag,
                last_modified,
                fetched_at,
                checked_at: fetched_at,
                size,
            },
        )?;
        Ok(Outcome::Downloaded(size))
    }
}

#[cfg(test)]
mod tests {
    use std::io::Read;
    use std::net::TcpListener;

    use flate2::Compression;
    use flate2::write::GzEncoder;

    use super::*;

    #[test]
    fn transient_errors() {
        assert!(is_transient(&ureq::Error::StatusCode(429).into()));
        assert!(is_transient(&ureq::Error::StatusCode(503).into()));
        assert!(is_transient(&ureq::Error::ConnectionFailed.into()));
        assert!(is_transient(
            &anyhow::Error::from(io::Error::from(io::ErrorKind::UnexpectedEof))
                .context("downloading")
        ));
        assert!(!is_transient(&ureq::Error::StatusCode(404).into()));
        assert!(!is_transient(&anyhow::anyhow!("parse error")));
    }

    #[test]
    fn not_found_through_a_context() {
        let error = |status| anyhow::Error::from(ureq::Error::StatusCode(status)).context("GET");
        assert!(is_not_found(&error(404)));
        assert!(!is_not_found(&error(503)));
    }

    #[test]
    fn retries_until_the_delays_run_out() {
        let port = TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let dir = std::env::temp_dir().join(format!("fetch-retries-{}", std::process::id()));
        let fetcher = Fetcher::new(&dir).unwrap();
        let source = Source::new("closed", format!("http://127.0.0.1:{port}/"));
        let mut retries = 0;
        let result = fetcher.fetch_with_retries(&source, &[Duration::ZERO; 2], |_, _| retries += 1);
        let _ = fs::remove_dir_all(&dir);
        assert!(result.is_err());
        assert_eq!(retries, 2);
    }

    fn gzip(data: &[u8]) -> Vec<u8> {
        let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(data).unwrap();
        encoder.finish().unwrap()
    }

    fn serve(bodies: Vec<Vec<u8>>) -> (u16, thread::JoinHandle<Vec<String>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = thread::spawn(move || {
            let mut requests = Vec::new();
            for body in bodies {
                let (mut stream, _) = listener.accept().unwrap();
                let mut request = Vec::new();
                let mut buffer = [0; 1024];
                while !request.ends_with(b"\r\n\r\n") {
                    let read = stream.read(&mut buffer).unwrap();
                    assert!(read > 0);
                    request.extend_from_slice(&buffer[..read]);
                }
                requests.push(String::from_utf8(request).unwrap().to_lowercase());
                write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nETag: \"a\"\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                )
                .unwrap();
                stream.write_all(&body).unwrap();
            }
            requests
        });
        (port, server)
    }

    #[test]
    fn downloads_a_damaged_gzip_again() {
        let good = gzip(b"routes");
        let mut damaged = good.clone();
        let crc = damaged.len() - 8;
        damaged[crc] ^= 1;
        let (port, server) = serve(vec![damaged.clone(), good.clone(), good.clone()]);
        let dir = std::env::temp_dir().join(format!("fetch-gzip-{}", std::process::id()));
        let fetcher = Fetcher::new(&dir).unwrap();
        let source = Source::new("dump.gz", format!("http://127.0.0.1:{port}/"));

        let mut retries = 0;
        fetcher
            .fetch_with_retries(&source, &[Duration::ZERO], |_, _| retries += 1)
            .unwrap();
        assert_eq!(retries, 1);
        assert_eq!(fs::read(source.path(&dir)).unwrap(), good);

        fs::write(source.path(&dir), &damaged).unwrap();
        fetcher.fetch(&source).unwrap();
        let copy = fs::read(source.path(&dir)).unwrap();
        let _ = fs::remove_dir_all(&dir);
        assert_eq!(copy, good);
        assert!(!server.join().unwrap()[2].contains("if-none-match"));
    }

    #[test]
    fn age_counts_from_the_last_check() {
        let dir = std::env::temp_dir().join(format!("fetch-age-{}", std::process::id()));
        let fetcher = Fetcher::new(&dir).unwrap();
        let source = Source::new("copy", "http://127.0.0.1:1/");
        assert!(fetcher.age(&source).is_none());
        fs::write(source.path(&dir), "data").unwrap();
        let checked_at = now().unwrap() - 7200;
        let meta = Meta {
            url: source.url.clone(),
            fetched_at: checked_at - 86400,
            checked_at,
            ..Meta::default()
        };
        fetcher.write_meta(&source, &meta).unwrap();
        let age = fetcher.age(&source).unwrap().as_secs();
        let _ = fs::remove_dir_all(&dir);
        assert!((7200..7260).contains(&age));
    }
}
