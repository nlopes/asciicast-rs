# Changelog

All notable changes to `asciicast-rs` will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.4.4] - 2026-11-28

### Fixed
- Tolerate the non-conforming empty v2 `theme` object (`"theme": {}`, as written by
  asciinema-edit) and treat it as absent instead of failing to parse, matching upstream
  asciinema. Partial themes are still rejected.

## [0.4.3] - 2026-11-06

### Changed
- Improve v2 and v3 parsing speed and reduce temporary allocations in both
  streaming and eager parsers, including for event text containing Unicode
  escapes and surrogate pairs.
- Eager parsing can use more memory for heavily escaped event text because
  decoded strings retain spare capacity. Prefer streaming when processing large
  recordings with limited memory.

## [0.4.2] - 2026-10-04

### Changed
- Reduce temporary allocations when parsing v2 and v3 recordings and improve
  throughput for Unicode-heavy recordings. Discard oversized event-line buffers
  after parsing so streaming readers do not retain them between events.
- Reduce peak memory when detecting and parsing v1 recordings.

## [0.4.1] - 2026-10-03

### Fixed
- Read all concatenated zstd frames, including empty and skippable frames, and
  report damaged later frames instead of silently truncating the recording.
- Skip leading blank lines during version detection, matching the typed parsers.

## [0.4.0] - 2026-08-24

### Changed

> [!IMPORTANT]
> `v1::Header::duration` is now `Option<f64>` so callers can handle v1 recordings
> that omit the duration.

### Fixed
- Parse v1 and v2 `env` objects that contain null values, ignoring only the null entries.
- Parse and preserve unknown v2 and v3 events, including arbitrary JSON data in v2,
  without affecting v3 relative timing.
- Reject negative v1 frame delays, v2 event times, and v3 event intervals, including
  signed negative zero.

## [0.3.0] - 2026-06-28

### Added
- Read zstd-compressed recordings transparently through every entry point
  (`from_slice` / `from_reader` / `from_path`, `AsciicastVersioned`, and the streaming
  `Reader`). Enabled by the default `zstd` feature; opt out with `--no-default-features`.

## [0.2.0] - 2026-06-06

### Added
- Stream events from large recordings without loading them all into memory, via
  `v2::stream` / `v3::stream` (or `Reader`).
- Get each event's absolute timestamp regardless of version with `absolute_times`, on a
  parsed recording or a stream.

### Changed

> [!IMPORTANT]
> `EventCode`, `EventPayload`, `ColorError`, and `PaletteError` are now
> `#[non_exhaustive]`. If you `match` on any of them, add a wildcard (`_`) arm.

## [0.1.1] - 2026-06-05

- Improved the README content with details on how to use the library.


## [0.1.0] - 2026-06-05

- Initial release with support for all 3 formats of `asciicast` (v1, v2, v3)

[Unreleased]: https://github.com/nlopes/asciicast-rs/compare/v0.4.4...HEAD
[0.4.4]: https://github.com/nlopes/asciicast-rs/compare/v0.4.3...v0.4.4
[0.4.3]: https://github.com/nlopes/asciicast-rs/compare/v0.4.2...v0.4.3
[0.4.2]: https://github.com/nlopes/asciicast-rs/compare/v0.4.1...v0.4.2
[0.4.1]: https://github.com/nlopes/asciicast-rs/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/nlopes/asciicast-rs/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/nlopes/asciicast-rs/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/nlopes/asciicast-rs/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/nlopes/asciicast-rs/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/nlopes/asciicast-rs/releases/tag/v0.1.0
