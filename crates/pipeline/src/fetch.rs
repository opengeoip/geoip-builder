use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use anyhow::Result;
use fetch::{Fetcher, Outcome};

use crate::catalog::{self, geofeed_dir, geofeed_urls};
use crate::{Log, arin_check, sources, truth};

pub struct FetchOptions<'a> {
    pub data_dir: &'a Path,
    pub collectors: &'a [String],
    pub vrps_url: &'a str,
    pub geofeeds: &'a str,
    pub geofeed_workers: usize,
    pub arin_check_sample: usize,
    pub max_stale: Duration,
}

// Registry servers drop connections from CI runners for a few minutes at a time.
pub const RETRY_DELAYS: [Duration; 3] = [
    Duration::from_secs(15),
    Duration::from_secs(60),
    Duration::from_secs(180),
];

pub fn fetch_with_retries(
    fetcher: &Fetcher,
    source: &::fetch::Source,
    log: &mut Log<'_>,
) -> Result<Outcome> {
    fetcher.fetch_with_retries(source, &RETRY_DELAYS, |error, delay| {
        log(format!(
            "{}: {error:#}, retrying in {}s",
            source.name,
            delay.as_secs()
        ))
    })
}

// A registry can refuse CI runners for days while its last copy is still good enough.
pub fn refresh(
    fetcher: &Fetcher,
    source: &::fetch::Source,
    max_stale: Duration,
    log: &mut Log<'_>,
) -> Result<()> {
    let result = fetch_with_retries(fetcher, source, log);
    settle(fetcher, source, result, max_stale, log)
}

fn settle(
    fetcher: &Fetcher,
    source: &::fetch::Source,
    result: Result<Outcome>,
    max_stale: Duration,
    log: &mut Log<'_>,
) -> Result<()> {
    match result {
        Ok(Outcome::Downloaded(size)) => log(format!("{}: downloaded {size} bytes", source.name)),
        Ok(Outcome::NotModified) => log(format!("{}: not modified", source.name)),
        Err(error) => match fetcher.age(source).filter(|age| *age <= max_stale) {
            Some(age) => log(format!(
                "{}: failed, using the copy from {} h ago: {error:#}",
                source.name,
                age.as_secs() / 3600
            )),
            None => {
                log(format!(
                    "{}: failed, keeping the previous copy: {error:#}",
                    source.name
                ));
                return Err(error);
            }
        },
    }
    Ok(())
}

// RIPE publishes the archive of a day at about 02:15 UTC the next day.
fn refresh_atlas(fetcher: &Fetcher, max_stale: Duration, log: &mut Log<'_>) -> Result<()> {
    let yesterday = sources::atlas(1);
    match fetch_with_retries(fetcher, &yesterday, log) {
        Err(error) if fetch::is_not_found(&error) => {
            log(format!(
                "{}: not published yet, using the archive of the day before",
                yesterday.name
            ));
            refresh(fetcher, &sources::atlas(2), max_stale, log)
        }
        result => settle(fetcher, &yesterday, result, max_stale, log),
    }
}

fn bulk_sources(options: &FetchOptions<'_>, fetcher: &Fetcher, log: &mut Log<'_>) -> Vec<String> {
    let mut failed: Vec<String> = sources::all(options.collectors, options.vrps_url)
        .into_iter()
        .filter(|source| refresh(fetcher, source, options.max_stale, log).is_err())
        .map(|source| source.name)
        .collect();
    if refresh_atlas(fetcher, options.max_stale, log).is_err() {
        failed.push(sources::atlas(1).name);
    }
    failed
}

pub fn geofeed_fetcher(data_dir: &Path, global_timeout: Duration) -> Result<Fetcher> {
    Fetcher::with_options(
        geofeed_dir(data_dir),
        fetch::Options {
            connect_timeout: Duration::from_secs(10),
            global_timeout: Some(global_timeout),
            max_size: 256 << 20,
            verify_tls: false,
            github_token: None,
            peeringdb_api_key: None,
        },
    )
}

// A host with hundreds of geofeeds that stops answering would hold the crawl for hours.
const GEOFEED_HOST_BUDGET: Duration = Duration::from_secs(15 * 60);

fn geofeeds(options: &FetchOptions<'_>, log: &mut Log<'_>) -> Result<()> {
    let urls = geofeed_urls(&src_geofeed::list::read(&catalog::path(
        options.data_dir,
        options.geofeeds,
    ))?);
    let fetcher = geofeed_fetcher(options.data_dir, Duration::from_secs(120))?;
    let started = Instant::now();
    let stats = src_geofeed::crawl(
        &fetcher,
        &urls,
        options.geofeed_workers,
        GEOFEED_HOST_BUDGET,
    );
    log(format!(
        "geofeeds: {} URLs, {} downloaded, {} not modified, {} failed, in {:.1?}",
        urls.len(),
        stats.downloaded,
        stats.not_modified,
        stats.failures.len(),
        started.elapsed()
    ));
    let report: String = stats
        .failures
        .iter()
        .map(|(url, error)| format!("{url}\t{error}\n"))
        .collect();
    fs::write(fetcher.dir().join("failures.tsv"), report)?;
    Ok(())
}

pub fn fetch(options: &FetchOptions<'_>, log: &mut Log<'_>) -> Result<()> {
    let fetcher = Fetcher::new(options.data_dir)?;
    let failed = bulk_sources(options, &fetcher, log);
    if let Err(error) = truth::fetch_violating(&fetcher, log) {
        log(format!("violating probes: skipped: {error:#}"));
    }
    if let Err(error) = arin_check::run(
        options.data_dir,
        options.arin_check_sample,
        Duration::from_secs(1),
        log,
    ) {
        log(format!("arin check: skipped: {error:#}"));
    }
    let mut failed = failed;
    if catalog::is_remote(options.geofeeds) {
        let source = sources::catalog(options.geofeeds);
        if refresh(&fetcher, &source, options.max_stale, log).is_err() {
            failed.push(source.name);
        }
    } else {
        catalog::refresh(options.data_dir, Path::new(options.geofeeds), &[], log)?;
    }
    geofeeds(options, log)?;
    if !failed.is_empty() {
        anyhow::bail!("{} sources failed: {}", failed.len(), failed.join(", "));
    }
    Ok(())
}
