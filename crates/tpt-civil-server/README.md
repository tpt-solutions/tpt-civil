# tpt-civil-server

An HTTP API and a web page for the asset models. The server is part of the workspace, and it
runs the same apps as the command line tools: the same inputs, the same range checks and the
same reports.

It is local by default. It binds `127.0.0.1` and has no login, so do not expose it to a network
unless you have put your own access control in front of it.

The binary is named `civil-server`. The package is `tpt-civil-server`.

## Running it

    cargo run -p tpt-civil-server -- --addr 127.0.0.1:8080

Then open http://127.0.0.1:8080. `civil-server -h` prints the usage.

## Endpoints

| Method and path | What it does |
|---|---|
| `GET /` | The web page. |
| `GET /app.js` | The page's script. |
| `GET /wasm-bridge.js` | The script that runs the page with the WebAssembly model instead of this server (used by the static build, see below). |
| `GET /api/apps` | The list of apps. |
| `GET /api/inputs?app=ID` | The app's input template as JSON. The web form is built from it, and it shows the keys a request can send back. |
| `GET /api/examples?app=ID` | The examples shipped with the app (from `examples/`), as `{name, title, inputs}` objects. The page's "Start from" list is built from it. An unknown app is a 404. |
| `POST /api/report` | Runs one app and returns its report. |

The body of `POST /api/report` is a JSON object:

```json
{ "app": "road", "format": "json", "standards": "<profile TOML, optional>", "inputs": { } }
```

- `app` is one of the nine apps (`retaining-wall`, `road`, `bridge`, `drainage`,
  `water-supply`, `dam-culvert`, `tunnel`, `airfield`, `port`).
- `format` is `json`, `text` or `csv`.
- `standards` is an optional region profile, as TOML text. Without it, the reference profile is
  used.
- `inputs` is optional. Its keys are the same as the app's input file (see `civil new APP`). It
  is converted to TOML and read by the app's own parser, so the same range checks and unknown-key
  errors apply. Without `inputs`, the reference model runs.

The response header `X-Inputs` is `json` when the request's inputs were used, and `reference`
when the reference model ran.

Errors return `{"error": "..."}` with a 4xx status. Nothing is written to disk.

## The page

- **Start from**: an example's inputs, laid over the template.
- **Outlined fields**: a run that fails names the field it means, and that field is outlined in red.
- **Download JSON** and **Download CSV** fetch the report in that format, whatever the output
  selector shows. **Download output** saves the text currently shown.
- **Not checked** panel: for a text report, the "Not checked" block sits beside the report.

## Static build (no server)

The same page and the same route table run in the browser: [tpt-civil-wasm](../tpt-civil-wasm)
compiles the routes to WebAssembly, and `static/wasm-bridge.js` sends the page's `/api/` calls to it.
`tools/build-pages.sh` writes `dist/pages/`, which any static file server can serve.

## Limits

| Limit | Value |
|---|---|
| Request head (request line and headers) | 8 KiB |
| Request body | 1 MiB |
| Read timeout | 10 s |

These are the constants `MAX_HEAD_BYTES`, `MAX_BODY_BYTES` and `READ_TIMEOUT` in the library.

## Using the library

The library (`tpt_civil_server`) exposes `route`, `run`, `serve` and `handle_connection`, so a
test or another binary can drive the server without a socket. `INDEX_HTML` and `APP_JS` are the
embedded page assets, from [static/](static/).

    [dependencies]
    tpt-civil-server = { path = "../../crates/tpt-civil-server" }

## Design notes

- Standard library only for HTTP: a small HTTP/1.1 server with fixed limits. Common HTTP stacks
  bring dependencies that the licence policy does not allow (see [TODO.md](../../TODO.md)).
- The page is plain HTML and JavaScript, with no framework and no added dependencies.

## Testing

    cargo test -p tpt-civil-server

## Related crates

- Every app under [apps/](../../apps/) is served by this crate.
- [tpt-civil-project](../tpt-civil-project) holds the same kind of input object in a project file.

## Licence

No licence file has been added to the repository yet (see [TODO.md](../../TODO.md)).

See [CHANGELOG.md](CHANGELOG.md) for the history of this crate.
