# Changelog

All notable changes to `tpt-civil-server` are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Changed

- On a loopback address, a request whose `Host` header is not `localhost`, `127.0.0.1` or `[::1]`
  gets 403. This blocks DNS rebinding. A server bound to a public address does not check `Host`,
  and the binary warns at start-up when it is bound that way.
- At most 32 connections are served at once (`MAX_CONNECTIONS`). Further connections get 503.
- The 10 s read limit is a deadline for the whole request, not for each read, so a slow client
  gets 408.
- Renamed from `civil-server` to `tpt-civil-server` (library `tpt_civil_server`). The binary is
  still named `civil-server`, so existing commands work.
- `GET /api/examples` returns 404 for an unknown app.

### Added

- HTTP API and web page: `GET /`, `GET /app.js`, `GET /api/apps`, `GET /api/inputs?app=ID`,
  `POST /api/report` (commit `0a6c7cf`).
- Standard library HTTP server with fixed limits: 8 KiB head, 1 MiB body, 10 s read timeout.
- Local by default, bound to `127.0.0.1`, with no login.
- Web page in plain HTML and JavaScript, with no framework.
- Input forms built from each app's input template.
- `GET /api/examples?app=ID`: the examples shipped with an app (from `examples/`), with the `examples_for` function behind it. Every example is tested to run through `POST /api/report`.
- `GET /wasm-bridge.js`: the script that runs the page with the WebAssembly build.
- Page: "Start from" an example; Download JSON and Download CSV; the "Not checked" panel beside the text report; fields named in an error are outlined in red.

