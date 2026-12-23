# Changelog

All notable changes to `tpt-civil-wasm` are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added

- The report routes of `tpt-civil-server` compiled to `wasm32-unknown-unknown`, with an `alloc`, `handle` and `dealloc` interface and no imports (no wasm-bindgen).
- Tests of the request-to-reply step on the host.
