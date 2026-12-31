# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.4.22](https://github.com/opengeoip/geoip-builder/compare/v0.4.21...v0.4.22) - 2026-12-31

### Fixed

- *(fetch)* refuse damaged gzip dumps ([#121](https://github.com/opengeoip/geoip-builder/pull/121))

## [0.4.21](https://github.com/opengeoip/geoip-builder/compare/v0.4.20...v0.4.21) - 2026-12-29

### Fixed

- *(discover)* drop the ARIN records that differ from RDAP ([#122](https://github.com/opengeoip/geoip-builder/pull/122))

## [0.4.20](https://github.com/opengeoip/geoip-builder/compare/v0.4.19...v0.4.20) - 2026-12-29

### Fixed

- *(fetch)* use the previous Atlas archive until the new one is published ([#120](https://github.com/opengeoip/geoip-builder/pull/120))
- *(fetch)* limit the time spent on one geofeed host ([#128](https://github.com/opengeoip/geoip-builder/pull/128))

### Other

- update Cargo.lock dependencies

## [0.4.19](https://github.com/opengeoip/geoip-builder/compare/v0.4.18...v0.4.19) - 2026-12-12

### Added

- *(fetch)* go on with a recent copy when a bulk source fails ([#111](https://github.com/opengeoip/geoip-builder/pull/111))

## [0.4.18](https://github.com/opengeoip/geoip-builder/compare/v0.4.17...v0.4.18) - 2026-12-12

### Fixed

- *(fetch)* retry bulk downloads and authenticate to PeeringDB ([#109](https://github.com/opengeoip/geoip-builder/pull/109))

## [0.4.17](https://github.com/opengeoip/geoip-builder/compare/v0.4.16...v0.4.17) - 2026-12-07

### Other

- update Cargo.lock dependencies

## [0.4.16](https://github.com/opengeoip/geoip-builder/compare/v0.4.15...v0.4.16) - 2026-11-30

### Other

- update Cargo.lock dependencies
- update Cargo.toml dependencies

## [0.4.15](https://github.com/opengeoip/geoip-builder/compare/v0.4.14...v0.4.15) - 2026-11-23

### Other

- update Cargo.lock dependencies

## [0.4.14](https://github.com/opengeoip/geoip-builder/compare/v0.4.13...v0.4.14) - 2026-11-16

### Fixed

- authenticate requests to the GitHub API ([#92](https://github.com/opengeoip/geoip-builder/pull/92))

### Other

- update Cargo.toml dependencies

## [0.4.13](https://github.com/opengeoip/geoip-builder/compare/v0.4.12...v0.4.13) - 2026-11-10

### Other

- update Cargo.lock dependencies
- update Cargo.toml dependencies

## [0.4.12](https://github.com/opengeoip/geoip-builder/compare/v0.4.11...v0.4.12) - 2026-11-02

### Added

- add country names, continent and EU membership to the location databases ([#75](https://github.com/opengeoip/geoip-builder/pull/75))

### Fixed

- keep only ISO 3166-1 country codes from every source ([#68](https://github.com/opengeoip/geoip-builder/pull/68))

### Other

- update Cargo.lock dependencies
- add a Country type for the codes of the location databases ([#70](https://github.com/opengeoip/geoip-builder/pull/70))

## [0.4.11](https://github.com/opengeoip/geoip-builder/compare/v0.4.10...v0.4.11) - 2026-10-29

### Added

- export the databases as GeoLite2 CSV files ([#69](https://github.com/opengeoip/geoip-builder/pull/69))

## [0.4.10](https://github.com/opengeoip/geoip-builder/compare/v0.4.9...v0.4.10) - 2026-10-29

### Added

- merge contiguous networks pointing at the same geofeed ([#66](https://github.com/opengeoip/geoip-builder/pull/66))

## [0.4.9](https://github.com/opengeoip/geoip-builder/compare/v0.4.8...v0.4.9) - 2026-10-28

### Fixed

- drop ARIN references that RDAP no longer has ([#64](https://github.com/opengeoip/geoip-builder/pull/64))

## [0.4.8](https://github.com/opengeoip/geoip-builder/compare/v0.4.7...v0.4.8) - 2026-10-26

### Other

- update Cargo.lock dependencies

## [0.4.7](https://github.com/opengeoip/geoip-builder/compare/v0.4.6...v0.4.7) - 2026-10-20

### Other

- update Cargo.lock dependencies
- update Cargo.toml dependencies

## [0.4.6](https://github.com/opengeoip/geoip-builder/compare/v0.4.5...v0.4.6) - 2026-10-17

### Fixed

- detect gzip by content when reading sources ([#50](https://github.com/opengeoip/geoip-builder/pull/50))

## [0.4.5](https://github.com/opengeoip/geoip-builder/compare/v0.4.4...v0.4.5) - 2026-10-17

### Fixed

- fetch the anycast census from manycast.net ([#48](https://github.com/opengeoip/geoip-builder/pull/48))

## [0.4.4](https://github.com/opengeoip/geoip-builder/compare/v0.4.3...v0.4.4) - 2026-10-13

### Other

- update Cargo.lock dependencies

## [0.4.3](https://github.com/opengeoip/geoip-builder/compare/v0.4.2...v0.4.3) - 2026-10-11

### Fixed

- check the sampled ARIN network itself in RDAP ([#41](https://github.com/opengeoip/geoip-builder/pull/41))

## [0.4.2](https://github.com/opengeoip/geoip-builder/compare/v0.4.1...v0.4.2) - 2026-10-09

### Fixed

- bound the text geofeeds put in the databases ([#39](https://github.com/opengeoip/geoip-builder/pull/39))
- keep only ISO 3166-1 countries from geofeeds ([#38](https://github.com/opengeoip/geoip-builder/pull/38))
- read quoted geofeed fields ([#37](https://github.com/opengeoip/geoip-builder/pull/37))

## [0.4.1](https://github.com/opengeoip/geoip-builder/compare/v0.4.0...v0.4.1) - 2026-10-08

### Fixed

- keep geofeed anchors inside their registry and check ARIN references in discover ([#35](https://github.com/opengeoip/geoip-builder/pull/35))

## [0.4.0](https://github.com/opengeoip/geoip-builder/compare/v0.3.2...v0.4.0) - 2026-10-08

### Fixed

- [**breaking**] manual geofeeds take only a url and their ASes ([#28](https://github.com/opengeoip/geoip-builder/pull/28))

## [0.3.2](https://github.com/opengeoip/geoip-builder/compare/v0.3.1...v0.3.2) - 2026-10-08

### Added

- leave out probe addresses without an AS from the evaluation ([#32](https://github.com/opengeoip/geoip-builder/pull/32))

## [0.3.1](https://github.com/opengeoip/geoip-builder/compare/v0.3.0...v0.3.1) - 2026-10-08

### Added

- leave out auto-located probes and break the evaluation down by network and continent ([#29](https://github.com/opengeoip/geoip-builder/pull/29))

## [0.3.0](https://github.com/opengeoip/geoip-builder/compare/v0.2.2...v0.3.0) - 2026-10-08

### Added

- [**breaking**] trust unanchored geofeeds only for their declared ASes ([#26](https://github.com/opengeoip/geoip-builder/pull/26))

## [0.2.2](https://github.com/opengeoip/geoip-builder/compare/v0.2.1...v0.2.2) - 2026-10-07

### Other

- drop the latency module left unused since WHEREIS was removed ([#20](https://github.com/opengeoip/geoip-builder/pull/20))

## [0.2.1](https://github.com/opengeoip/geoip-builder/compare/v0.2.0...v0.2.1) - 2026-10-07

### Fixed

- apply the country of inetnum objects covering a whole delegation ([#16](https://github.com/opengeoip/geoip-builder/pull/16))
- accept listed geofeed entries announced only as more-specifics ([#15](https://github.com/opengeoip/geoip-builder/pull/15))

## [0.2.0](https://github.com/opengeoip/geoip-builder/compare/v0.1.2...v0.2.0) - 2026-10-07

### Added

- [**breaking**] fetch the geofeed catalog from the opengeoip/geofeeds releases ([#13](https://github.com/opengeoip/geoip-builder/pull/13))

## [0.1.2](https://github.com/opengeoip/geoip-builder/compare/v0.1.1...v0.1.2) - 2026-10-07

### Fixed

- name the command geoip-builder in its help and version output ([#11](https://github.com/opengeoip/geoip-builder/pull/11))

## [0.1.1](https://github.com/opengeoip/geoip-builder/compare/v0.1.0...v0.1.1) - 2026-10-06

### Other

- move command logic into analysis and pipeline crates, and tighten the documentation ([#6](https://github.com/opengeoip/geoip-builder/pull/6))

## [0.1.0](https://github.com/opengeoip/geoip-builder/releases/tag/v0.1.0) - 2026-10-06

### Added

- build GeoLite2-compatible country and ASN databases from RIR, RIS and RPKI data
- keep routes without ROA in the ASN database, still excluding RPKI-invalid ones
- keep special-purpose ranges empty and show the largest ranges behind each disagreement
- locate prefixes from RFC 8805 geofeeds authorized per RFC 9632, and build a city database
- restrict compare to one country or AS with --only
- refine countries with the country of RPSL sub-allocations and assignments
- evaluate databases against RIPE Atlas probes, and keep fetching when one source fails
- [**breaking**] take ARIN geofeed references from geofeed-finder, spot-checked over RDAP, instead of a hard-coded list of cloud feeds
- [**breaking**] split geofeed discovery into a versioned CSV catalog, with hand-added feeds whose publisher is inferred from BGP; accept HTTP and unverified TLS for geofeeds
- list per AS the announced space no geofeed covers
- clean the Atlas ground truth of misplaced probes and anycast and score anchors apart
- rank the ASes behind misplaced Atlas probes and probe their websites for unreferenced geofeeds

### Other

- license under GPL-3.0-or-later and move technical documentation out of the README
- add CI, release-plz releases with static binaries and a container image, and Renovate
