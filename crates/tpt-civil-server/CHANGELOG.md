# Changelog

All notable changes to `tpt-civil-server` are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Changed

- Renamed from `civil-server` to `tpt-civil-server` (library `tpt_civil_server`). The binary is
  still named `civil-server`, so existing commands work.


### Added

- HTTP API and web page: `GET /`, `GET /app.js`, `GET /api/apps`, `GET /api/inputs?app=ID`,
  `POST /api/report` (commit `0a6c7cf`).
- Standard library HTTP server with fixed limits: 8 KiB head, 1 MiB body, 10 s read timeout.
- Local by default, bound to `127.0.0.1`, with no login.
- Web page in plain HTML and JavaScript, with no framework.
- Input forms built from each app's input template.
