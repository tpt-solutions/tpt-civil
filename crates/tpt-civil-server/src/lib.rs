//! HTTP API and web page for the asset models (spec cross-cutting item).
//!
//! Standard library only: a small HTTP/1.1 server with fixed limits. No third-party HTTP stack,
//! because the common ones bring dependencies that the licence policy does not allow (see
//! TODO.md, Cross-cutting).
//!
//! Endpoints:
//! - `GET /` the web page; `GET /app.js` its script.
//! - `GET /api/apps` the list of apps.
//! - `GET /api/inputs?app=ID` the app's input template as JSON: the schema the web form is built
//!   from, and the values a request can send back.
//! - `POST /api/report` runs one app. Body (JSON):
//!   `{"app": "road", "format": "json"|"text"|"csv", "standards": "<profile TOML, optional>",
//!     "inputs": {...optional}}`.
//!
//! Inputs: `inputs` is the app's input file as a JSON object, with the same keys as its TOML input
//! file (see `civil new APP`). It is converted to TOML and read by the app's own input parser, so
//! the same range checks and unknown-key errors apply. Without `inputs` the reference model runs.
//! The response states which (`X-Inputs: json` or `reference`).
//!
//! Errors return `{"error": "..."}` with a 4xx status. Nothing is written to disk.
//! Bind to 127.0.0.1 unless you need network access: there is no login.

use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use tpt_civil_standards::{Date, StandardsSet};

pub const INDEX_HTML: &str = include_str!("../static/index.html");
pub const APP_JS: &str = include_str!("../static/app.js");
pub const WASM_BRIDGE_JS: &str = include_str!("../static/wasm-bridge.js");

/// Largest request head (request line and headers) accepted, bytes.
pub const MAX_HEAD_BYTES: usize = 8 * 1024;
/// Largest request body accepted, bytes. A profile file is far below this.
pub const MAX_BODY_BYTES: usize = 1024 * 1024;
/// How long a request may take to arrive, in total, before it is dropped with 408. This is a
/// deadline for the whole request, not a per-read timeout, so a client that sends one byte at a
/// time cannot hold a connection open.
pub const READ_TIMEOUT: Duration = Duration::from_secs(10);
/// Most connections served at once. Further connections get 503 until one finishes.
pub const MAX_CONNECTIONS: usize = 32;

/// Apps the server can run, in display order.
pub const APPS: [(&str, &str); 9] = [
    ("retaining-wall", "Retaining wall"),
    ("road", "Rural road"),
    ("bridge", "Road bridge"),
    ("drainage", "Stormwater"),
    ("water-supply", "Water supply"),
    ("dam-culvert", "Culvert, weir and dam"),
    ("tunnel", "Tunnel"),
    ("airfield", "Airfield pavement"),
    ("port", "Wharf"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Json,
    Text,
    Csv,
}

impl Format {
    pub fn parse(s: &str) -> Result<Self, String> {
        match s {
            "json" => Ok(Format::Json),
            "text" => Ok(Format::Text),
            "csv" => Ok(Format::Csv),
            other => Err(format!("unknown format '{other}'; use json, text or csv")),
        }
    }

    fn content_type(self) -> &'static str {
        match self {
            Format::Json => "application/json; charset=utf-8",
            Format::Text => "text/plain; charset=utf-8",
            Format::Csv => "text/csv; charset=utf-8",
        }
    }
}

/// A parsed report request.
#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub app: String,
    pub format: Format,
    pub standards: Option<String>,
    pub inputs: Option<Value>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Output {
    pub content_type: &'static str,
    pub body: String,
    /// "reference" or "json".
    pub inputs: &'static str,
}

fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

fn profile(
    text: Option<&str>,
    reference: fn() -> Result<StandardsSet, tpt_civil_standards::StandardsError>,
) -> Result<StandardsSet, String> {
    match text {
        Some(t) if !t.trim().is_empty() => StandardsSet::from_toml_str(t).map_err(err),
        _ => reference().map_err(err),
    }
}

fn wall_raw(inputs: Option<&Value>) -> Result<tpt_civil_retaining_wall::RawParams, String> {
    let Some(obj) = inputs else {
        return Ok(tpt_civil_retaining_wall::RawParams::default());
    };
    let map = obj.as_object().ok_or("inputs must be a JSON object")?;
    let num = |key: &str| -> Result<Option<f64>, String> {
        match map.get(key) {
            None | Some(Value::Null) => Ok(None),
            Some(v) => v
                .as_f64()
                .map(Some)
                .ok_or_else(|| format!("inputs.{key} must be a number")),
        }
    };
    let wall_type = match map.get("wall_type") {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) => Some(s.clone()),
        Some(_) => return Err("inputs.wall_type must be a string".into()),
    };
    Ok(tpt_civil_retaining_wall::RawParams {
        wall_type,
        height_m: num("height_m")?,
        length_m: num("length_m")?,
        surcharge_kpa: num("surcharge_kpa")?,
        backfill_slope_deg: num("backfill_slope_deg")?,
        water_table_depth_m: num("water_table_depth_m")?,
        batter_m: num("batter_m")?,
    })
}

/// The app's input template, as JSON. The web form is built from this, and it is a valid request
/// body (a template reproduces the reference model).
pub fn input_template(app: &str) -> Result<Value, String> {
    let text = match app {
        "retaining-wall" => {
            include_str!("../../../apps/tpt-civil-retaining-wall/data/input-template.toml")
        }
        "road" => include_str!("../../../apps/tpt-civil-road/data/input-template.toml"),
        "bridge" => include_str!("../../../apps/tpt-civil-bridge/data/input-template.toml"),
        "drainage" => include_str!("../../../apps/tpt-civil-drainage/data/input-template.toml"),
        "water-supply" => {
            include_str!("../../../apps/tpt-civil-water-supply/data/input-template.toml")
        }
        "dam-culvert" => {
            include_str!("../../../apps/tpt-civil-dam-culvert/data/input-template.toml")
        }
        "tunnel" => include_str!("../../../apps/tpt-civil-tunnel/data/input-template.toml"),
        "airfield" => include_str!("../../../apps/tpt-civil-airfield/data/input-template.toml"),
        "port" => include_str!("../../../apps/tpt-civil-port/data/input-template.toml"),
        other => return Err(format!("unknown app '{other}'")),
    };
    let table: toml::Table = toml::from_str(text).map_err(err)?;
    serde_json::to_value(table).map_err(err)
}

/// The example inputs shipped in `examples/`, by app: (app, example name, TOML text). Each one is
/// an input file for that app, so the page can load it into the form.
const EXAMPLES: [(&str, &str, &str); 11] = [
    (
        "retaining-wall",
        "tall-cantilever",
        include_str!("../../../examples/retaining-wall/tall-cantilever.toml"),
    ),
    (
        "retaining-wall",
        "short-gravity",
        include_str!("../../../examples/retaining-wall/short-gravity.toml"),
    ),
    (
        "retaining-wall",
        "sloping-groundwater",
        include_str!("../../../examples/retaining-wall/sloping-groundwater.toml"),
    ),
    (
        "road",
        "thicker-pavement",
        include_str!("../../../examples/road/thicker-pavement.toml"),
    ),
    (
        "bridge",
        "box-girder",
        include_str!("../../../examples/bridge/box-girder.toml"),
    ),
    (
        "drainage",
        "no-detention",
        include_str!("../../../examples/drainage/no-detention.toml"),
    ),
    (
        "water-supply",
        "higher-reservoir",
        include_str!("../../../examples/water-supply/higher-reservoir.toml"),
    ),
    (
        "dam-culvert",
        "larger-flood",
        include_str!("../../../examples/dam-culvert/larger-flood.toml"),
    ),
    (
        "tunnel",
        "circular-bore",
        include_str!("../../../examples/tunnel/circular-bore.toml"),
    ),
    (
        "airfield",
        "longer-runway",
        include_str!("../../../examples/airfield/longer-runway.toml"),
    ),
    (
        "port",
        "deeper-berth",
        include_str!("../../../examples/port/deeper-berth.toml"),
    ),
];

/// The examples for one app, as `{name, title, inputs}` objects.
pub fn examples_for(app: &str) -> Result<Value, String> {
    if !APPS.iter().any(|(id, _)| *id == app) {
        return Err(format!("unknown app '{app}'"));
    }
    let mut out = Vec::new();
    for (a, name, text) in EXAMPLES {
        if a != app {
            continue;
        }
        let table: toml::Table = toml::from_str(text).map_err(err)?;
        let title = name
            .split('-')
            .enumerate()
            .map(|(i, w)| if i == 0 { capitalise(w) } else { w.to_string() })
            .collect::<Vec<_>>()
            .join(" ");
        out.push(json!({"name": name, "title": title, "inputs": serde_json::to_value(table).map_err(err)?}));
    }
    Ok(Value::Array(out))
}

fn capitalise(word: &str) -> String {
    let mut chars = word.chars();
    match chars.next() {
        Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

/// Drop nulls (a JSON null means "not given") and turn the object into TOML text.
fn inputs_as_toml(v: &Value) -> Result<String, String> {
    fn strip(v: &Value) -> Value {
        match v {
            Value::Object(m) => Value::Object(
                m.iter()
                    .filter(|(_, x)| !x.is_null())
                    .map(|(k, x)| (k.clone(), strip(x)))
                    .collect(),
            ),
            Value::Array(a) => Value::Array(a.iter().filter(|x| !x.is_null()).map(strip).collect()),
            other => other.clone(),
        }
    }
    if !v.is_object() {
        return Err("inputs must be a JSON object".into());
    }
    toml::to_string(&strip(v)).map_err(err)
}

/// The app's inputs: the request's JSON read by the app's own input parser, or its reference
/// inputs when the request gives none.
fn model_inputs<T>(
    given: Option<&Value>,
    parse: fn(&str) -> Result<T, String>,
    reference: impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
    match given {
        None => reference(),
        Some(v) => parse(&inputs_as_toml(v)?),
    }
}

/// Run one app and render it in the requested format.
pub fn run(req: &Request, today: Date) -> Result<Output, String> {
    let fmt = req.format;
    let text = req.standards.as_deref();
    let inputs = if req.inputs.is_some() {
        "json"
    } else {
        "reference"
    };
    let given = req.inputs.as_ref();
    let body: String = match req.app.as_str() {
        "retaining-wall" => {
            let set = profile(text, tpt_civil_retaining_wall::reference_standards)?;
            let raw = wall_raw(given)?;
            let r =
                tpt_civil_retaining_wall::report::build_report(raw, &set, today).map_err(err)?;
            match fmt {
                Format::Json => json_text(&tpt_civil_retaining_wall::report::to_json(&r))?,
                Format::Text => tpt_civil_retaining_wall::report::to_text(&r),
                Format::Csv => tpt_civil_retaining_wall::report::boq_csv(&r).map_err(err)?,
            }
        }
        "road" => {
            let set = profile(text, tpt_civil_road::reference_standards)?;
            let model = model_inputs(given, tpt_civil_road::input_file::from_toml_str, || {
                tpt_civil_road::RoadInputs::reference_rural_2km().map_err(err)
            })?;
            let r = tpt_civil_road::build_report(&model, &set, today).map_err(err)?;
            match fmt {
                Format::Json => json_text(&tpt_civil_road::to_json(&r))?,
                Format::Text => tpt_civil_road::to_text(&r),
                Format::Csv => tpt_civil_road::boq_csv(&r).map_err(err)?,
            }
        }
        "bridge" => {
            let set = profile(text, tpt_civil_bridge::reference_standards)?;
            let model = model_inputs(given, tpt_civil_bridge::input_file::from_toml_str, || {
                Ok(tpt_civil_bridge::BridgeInputs::reference_three_span_beam())
            })?;
            let m = tpt_civil_bridge::build(&model, &set, today).map_err(err)?;
            match fmt {
                Format::Json => json_text(&tpt_civil_bridge::to_json(&m))?,
                Format::Text => tpt_civil_bridge::to_text(&m),
                Format::Csv => tpt_civil_bridge::boq_csv(&m).map_err(err)?,
            }
        }
        "drainage" => {
            let set = profile(text, tpt_civil_drainage::reference_standards)?;
            let model = model_inputs(given, tpt_civil_drainage::input_file::from_toml_str, || {
                Ok(tpt_civil_drainage::DrainageInputs::reference())
            })?;
            let r = tpt_civil_drainage::build(&model, &set, today).map_err(err)?;
            match fmt {
                Format::Json => json_text(&tpt_civil_drainage::to_json(&r))?,
                Format::Text => tpt_civil_drainage::to_text(&r),
                Format::Csv => tpt_civil_drainage::boq_csv(&r).map_err(err)?,
            }
        }
        "water-supply" => {
            let set = profile(text, tpt_civil_water_supply::reference_standards)?;
            let model = model_inputs(
                given,
                tpt_civil_water_supply::input_file::from_toml_str,
                || Ok(tpt_civil_water_supply::WaterInputs::reference()),
            )?;
            let r = tpt_civil_water_supply::build(&model, &set, today).map_err(err)?;
            match fmt {
                Format::Json => json_text(&tpt_civil_water_supply::to_json(&r))?,
                Format::Text => tpt_civil_water_supply::to_text(&r),
                Format::Csv => tpt_civil_water_supply::boq_csv(&r).map_err(err)?,
            }
        }
        "dam-culvert" => {
            let set = profile(text, tpt_civil_dam_culvert::reference_standards)?;
            let model = model_inputs(
                given,
                tpt_civil_dam_culvert::input_file::from_toml_str,
                || Ok(tpt_civil_dam_culvert::AssetInputs::reference()),
            )?;
            let r = tpt_civil_dam_culvert::build(&model, &set, today).map_err(err)?;
            match fmt {
                Format::Json => json_text(&tpt_civil_dam_culvert::to_json(&r))?,
                Format::Text => tpt_civil_dam_culvert::to_text(&r),
                Format::Csv => tpt_civil_dam_culvert::boq_csv(&r).map_err(err)?,
            }
        }
        "tunnel" => {
            let set = profile(text, tpt_civil_tunnel::reference_standards)?;
            let model = model_inputs(given, tpt_civil_tunnel::input_file::from_toml_str, || {
                tpt_civil_tunnel::TunnelInputs::reference().map_err(err)
            })?;
            let r = tpt_civil_tunnel::build(&model, &set, today).map_err(err)?;
            match fmt {
                Format::Json => json_text(&tpt_civil_tunnel::to_json(&r))?,
                Format::Text => tpt_civil_tunnel::to_text(&r),
                Format::Csv => tpt_civil_tunnel::boq_csv(&r).map_err(err)?,
            }
        }
        "airfield" => {
            let set = profile(text, tpt_civil_airfield::reference_standards)?;
            let model = model_inputs(given, tpt_civil_airfield::input_file::from_toml_str, || {
                Ok(tpt_civil_airfield::AirfieldInputs::reference())
            })?;
            let r = tpt_civil_airfield::build(&model, &set, today).map_err(err)?;
            match fmt {
                Format::Json => json_text(&tpt_civil_airfield::to_json(&r))?,
                Format::Text => tpt_civil_airfield::to_text(&r),
                Format::Csv => tpt_civil_airfield::boq_csv(&r).map_err(err)?,
            }
        }
        "port" => {
            let set = profile(text, tpt_civil_port::reference_standards)?;
            let model = model_inputs(given, tpt_civil_port::input_file::from_toml_str, || {
                Ok(tpt_civil_port::WharfInputs::reference())
            })?;
            let r = tpt_civil_port::build(&model, &set, today).map_err(err)?;
            match fmt {
                Format::Json => json_text(&tpt_civil_port::to_json(&r))?,
                Format::Text => tpt_civil_port::to_text(&r),
                Format::Csv => tpt_civil_port::boq_csv(&r).map_err(err)?,
            }
        }
        other => return Err(format!("unknown app '{other}'")),
    };
    Ok(Output {
        content_type: fmt.content_type(),
        body,
        inputs,
    })
}

fn json_text(v: &Value) -> Result<String, String> {
    let mut s = serde_json::to_string_pretty(v).map_err(err)?;
    s.push('\n');
    Ok(s)
}

/// Parse the body of `POST /api/report`.
pub fn parse_request(body: &Value) -> Result<Request, String> {
    let obj = body
        .as_object()
        .ok_or("request body must be a JSON object")?;
    let app = obj
        .get("app")
        .and_then(Value::as_str)
        .ok_or("field 'app' is required")?
        .to_string();
    let format = Format::parse(obj.get("format").and_then(Value::as_str).unwrap_or("json"))?;
    let standards = match obj.get("standards") {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) => Some(s.clone()),
        Some(_) => {
            return Err("field 'standards' must be a string holding the profile TOML".into())
        }
    };
    Ok(Request {
        app,
        format,
        standards,
        inputs: obj.get("inputs").cloned().filter(|v| !v.is_null()),
    })
}

/// An HTTP response ready to write.
#[derive(Debug, Clone, PartialEq)]
pub struct HttpResponse {
    pub status: u16,
    pub content_type: String,
    pub extra_headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        408 => "Request Timeout",
        413 => "Payload Too Large",
        431 => "Request Header Fields Too Large",
        503 => "Service Unavailable",
        _ => "Internal Server Error",
    }
}

fn respond(status: u16, content_type: &str, body: impl Into<Vec<u8>>) -> HttpResponse {
    HttpResponse {
        status,
        content_type: content_type.to_string(),
        extra_headers: Vec::new(),
        body: body.into(),
    }
}

fn json_error(status: u16, msg: &str) -> HttpResponse {
    respond(
        status,
        "application/json; charset=utf-8",
        json!({ "error": msg }).to_string(),
    )
}

/// Route one request. Pure: no I/O, so it is tested directly.
pub fn route(method: &str, target: &str, body: &[u8], today: Date) -> HttpResponse {
    let path = target.split('?').next().unwrap_or("");
    match (method, path) {
        ("GET", "/") => respond(200, "text/html; charset=utf-8", INDEX_HTML),
        ("GET", "/app.js") => respond(200, "text/javascript; charset=utf-8", APP_JS),
        ("GET", "/wasm-bridge.js") => respond(200, "text/javascript; charset=utf-8", WASM_BRIDGE_JS),
        ("GET", "/api/apps") => respond(
            200,
            "application/json; charset=utf-8",
            json!({
                "apps": APPS.iter().map(|(id, title)| json!({"id": id, "title": title})).collect::<Vec<_>>(),
            })
            .to_string(),
        ),
        ("GET", "/api/inputs") => inputs_schema(target),
        ("GET", "/api/examples") => examples_route(target),
        ("POST", "/api/report") => report(body, today),
        (_, "/" | "/app.js" | "/wasm-bridge.js" | "/api/apps" | "/api/inputs" | "/api/examples" | "/api/report") => {
            json_error(405, "method not allowed for this path")
        }
        _ => json_error(404, "not found"),
    }
}

/// `GET /api/inputs?app=ID`: the app's input template as JSON.
fn inputs_schema(target: &str) -> HttpResponse {
    let query = target.split_once('?').map_or("", |(_, q)| q);
    let app = query
        .split('&')
        .find_map(|kv| kv.strip_prefix("app="))
        .unwrap_or("");
    match input_template(app) {
        Ok(v) => respond(200, "application/json; charset=utf-8", v.to_string()),
        Err(e) => json_error(404, &e),
    }
}

/// `GET /api/examples?app=ID`: the example inputs shipped with the app.
fn examples_route(target: &str) -> HttpResponse {
    let query = target.split_once('?').map_or("", |(_, q)| q);
    let app = query
        .split('&')
        .find_map(|kv| kv.strip_prefix("app="))
        .unwrap_or("");
    match examples_for(app) {
        Ok(v) => respond(200, "application/json; charset=utf-8", v.to_string()),
        Err(e) => json_error(404, &e),
    }
}

fn report(body: &[u8], today: Date) -> HttpResponse {
    let parsed: Value = match serde_json::from_slice(body) {
        Ok(v) => v,
        Err(e) => return json_error(400, &format!("body is not valid JSON: {e}")),
    };
    let req = match parse_request(&parsed) {
        Ok(r) => r,
        Err(e) => return json_error(400, &e),
    };
    match run(&req, today) {
        Ok(out) => {
            let mut resp = respond(200, out.content_type, out.body);
            resp.extra_headers
                .push(("X-Inputs".to_string(), out.inputs.to_string()));
            resp
        }
        Err(e) => json_error(400, &e),
    }
}

/// Read one request from the stream, enforcing the head and body limits.
/// Read up to one chunk, waiting no longer than the time left before the request deadline.
fn read_within_deadline(
    stream: &mut TcpStream,
    chunk: &mut [u8],
    started: Instant,
) -> Result<usize, HttpResponse> {
    let left = READ_TIMEOUT
        .checked_sub(started.elapsed())
        .filter(|d| !d.is_zero())
        .ok_or_else(|| json_error(408, "request took too long to arrive"))?;
    stream
        .set_read_timeout(Some(left))
        .map_err(|_| json_error(400, "cannot set timeout"))?;
    stream.read(chunk).map_err(|e| match e.kind() {
        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut => {
            json_error(408, "request took too long to arrive")
        }
        _ => json_error(400, "could not read request"),
    })
}

/// True when a `Host` header value names this machine's loopback address (with or without a
/// port). Anything else is refused on a loopback server, which blocks DNS rebinding: a web page
/// cannot reach 127.0.0.1 under its own hostname.
pub fn is_loopback_host(value: &str) -> bool {
    let name = match value.strip_prefix('[') {
        Some(rest) => match rest.split_once(']') {
            Some((ip, _)) => format!("[{ip}]"),
            None => return false,
        },
        None => value.split(':').next().unwrap_or("").to_string(),
    };
    matches!(
        name.to_ascii_lowercase().as_str(),
        "localhost" | "127.0.0.1" | "[::1]"
    )
}

fn read_request(
    stream: &mut TcpStream,
    loopback_only: bool,
) -> Result<(String, String, Vec<u8>), HttpResponse> {
    let bad = |status, msg| json_error(status, msg);
    let started = Instant::now();
    let mut buf: Vec<u8> = Vec::new();
    let mut chunk = [0u8; 4096];
    let head_end = loop {
        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            if pos > MAX_HEAD_BYTES {
                return Err(bad(431, "request head too large"));
            }
            break pos;
        }
        if buf.len() > MAX_HEAD_BYTES {
            return Err(bad(431, "request head too large"));
        }
        let n = read_within_deadline(stream, &mut chunk, started)?;
        if n == 0 {
            return Err(bad(
                400,
                "connection closed before the request was complete",
            ));
        }
        buf.extend_from_slice(&chunk[..n]);
    };
    let head =
        std::str::from_utf8(&buf[..head_end]).map_err(|_| bad(400, "request head is not UTF-8"))?;
    let mut lines = head.split("\r\n");
    let request_line = lines.next().unwrap_or("");
    let mut parts = request_line.split(' ');
    let (method, target, version) = (parts.next(), parts.next(), parts.next());
    let (Some(method), Some(target), Some(version)) = (method, target, version) else {
        return Err(bad(400, "malformed request line"));
    };
    if !version.starts_with("HTTP/1.") {
        return Err(bad(400, "only HTTP/1.x is supported"));
    }
    let mut content_length = 0usize;
    let mut host: Option<&str> = None;
    for line in lines {
        if let Some((name, value)) = line.split_once(':') {
            if name.trim().eq_ignore_ascii_case("host") {
                host = Some(value.trim());
            }
            if name.trim().eq_ignore_ascii_case("content-length") {
                content_length = value
                    .trim()
                    .parse()
                    .map_err(|_| bad(400, "invalid Content-Length"))?;
            }
            if name.trim().eq_ignore_ascii_case("transfer-encoding") {
                return Err(bad(
                    400,
                    "chunked bodies are not supported; send Content-Length",
                ));
            }
        }
    }
    if loopback_only {
        if let Some(h) = host {
            if !is_loopback_host(h) {
                return Err(bad(
                    403,
                    "this server answers only on localhost; the Host header is not allowed",
                ));
            }
        }
    }
    if content_length > MAX_BODY_BYTES {
        return Err(bad(413, "request body too large"));
    }
    let mut body: Vec<u8> = buf[head_end + 4..].to_vec();
    while body.len() < content_length {
        let n = read_within_deadline(stream, &mut chunk, started)?;
        if n == 0 {
            return Err(bad(400, "connection closed before the body was complete"));
        }
        body.extend_from_slice(&chunk[..n]);
    }
    body.truncate(content_length);
    Ok((method.to_string(), target.to_string(), body))
}

fn write_response(stream: &mut TcpStream, resp: &HttpResponse) -> io::Result<()> {
    let mut head = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\n",
        resp.status,
        reason(resp.status),
        resp.content_type,
        resp.body.len()
    );
    for (name, value) in &resp.extra_headers {
        head.push_str(&format!("{name}: {value}\r\n"));
    }
    head.push_str("\r\n");
    stream.write_all(head.as_bytes())?;
    stream.write_all(&resp.body)?;
    stream.flush()
}

/// Handle one connection: read, route, respond, close. Refuses non-loopback `Host` values
/// (see [`is_loopback_host`]).
pub fn handle_connection(stream: TcpStream, today: Date) -> io::Result<()> {
    handle_connection_with(stream, today, true)
}

/// As [`handle_connection`], with the `Host` check set by the caller. `serve` passes `false` when
/// the listener is bound to a public address, because a remote client's `Host` is then the
/// machine's own name.
pub fn handle_connection_with(
    mut stream: TcpStream,
    today: Date,
    loopback_only: bool,
) -> io::Result<()> {
    let resp = match read_request(&mut stream, loopback_only) {
        Ok((method, target, body)) => route(&method, &target, &body, today),
        Err(resp) => resp,
    };
    write_response(&mut stream, &resp)
}

/// Caps the number of connections served at once. A slot is held for as long as its
/// [`ConnectionSlot`] lives.
pub struct ConnectionLimit {
    active: Arc<AtomicUsize>,
    max: usize,
}

/// One connection's place under a [`ConnectionLimit`]; released when dropped.
pub struct ConnectionSlot {
    active: Arc<AtomicUsize>,
}

impl ConnectionLimit {
    pub fn new(max: usize) -> Self {
        Self {
            active: Arc::new(AtomicUsize::new(0)),
            max,
        }
    }

    /// A slot, or `None` when `max` connections are already being served.
    pub fn try_acquire(&self) -> Option<ConnectionSlot> {
        if self.active.fetch_add(1, Ordering::SeqCst) >= self.max {
            self.active.fetch_sub(1, Ordering::SeqCst);
            None
        } else {
            Some(ConnectionSlot {
                active: Arc::clone(&self.active),
            })
        }
    }
}

impl Drop for ConnectionSlot {
    fn drop(&mut self) {
        self.active.fetch_sub(1, Ordering::SeqCst);
    }
}

/// Accept connections forever, one thread each, at most [`MAX_CONNECTIONS`] at a time. Extra
/// connections get a 503 at once. The `Host` check is on when the listener is bound to loopback.
/// Errors on single connections are dropped.
pub fn serve(listener: TcpListener) -> io::Result<()> {
    let loopback_only = listener.local_addr().map_or(true, |a| a.ip().is_loopback());
    let limit = ConnectionLimit::new(MAX_CONNECTIONS);
    for accepted in listener.incoming() {
        let mut stream = match accepted {
            Ok(s) => s,
            Err(_) => continue,
        };
        match limit.try_acquire() {
            Some(slot) => {
                std::thread::spawn(move || {
                    let _slot = slot;
                    let _ = handle_connection_with(stream, Date::today_utc(), loopback_only);
                });
            }
            None => {
                let _ = stream.set_write_timeout(Some(READ_TIMEOUT));
                let _ = write_response(
                    &mut stream,
                    &json_error(503, "server busy; try again in a moment"),
                );
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    fn today() -> Date {
        Date::parse("2026-12-23").unwrap()
    }

    fn req(app: &str, format: Format) -> Request {
        Request {
            app: app.into(),
            format,
            standards: None,
            inputs: None,
        }
    }

    #[test]
    fn every_app_runs_in_every_format_with_its_reference_model() {
        for (id, _) in APPS {
            for f in [Format::Json, Format::Text, Format::Csv] {
                let out = run(&req(id, f), today()).unwrap_or_else(|e| panic!("{id} {f:?}: {e}"));
                assert!(!out.body.is_empty(), "{id} {f:?} empty");
                assert_eq!(out.inputs, "reference");
            }
        }
    }

    #[test]
    fn every_app_takes_its_template_as_json_inputs_and_matches_the_reference() {
        for (id, _) in APPS {
            let reference = run(&req(id, Format::Json), today()).unwrap();
            let template = input_template(id).unwrap();
            let mut r = req(id, Format::Json);
            r.inputs = Some(template);
            let out = run(&r, today()).unwrap_or_else(|e| panic!("{id}: {e}"));
            assert_eq!(out.inputs, "json", "{id}");
            // The templates give the project its own name, so the report's name differs from
            // the reference's. Compare the computed sections, which hold every number.
            let want: Value = serde_json::from_str(&reference.body).unwrap();
            let got: Value = serde_json::from_str(&out.body).unwrap();
            for section in ["boq", "derived"] {
                assert_eq!(
                    got.get(section),
                    want.get(section),
                    "{id}: template {section} differs from reference"
                );
            }
        }
    }

    #[test]
    fn json_inputs_get_the_apps_own_checks() {
        let mut r = req("road", Format::Json);
        let mut bad = input_template("road").unwrap();
        bad["nonsense_key"] = json!(1);
        r.inputs = Some(bad);
        let e = run(&r, today()).unwrap_err();
        assert!(e.contains("nonsense_key"), "{e}");

        let mut r = req("tunnel", Format::Json);
        let mut bad = input_template("tunnel").unwrap();
        bad["shape"]["diameter_m"] = json!("eight");
        r.inputs = Some(bad);
        assert!(run(&r, today()).is_err());

        let mut r = req("retaining-wall", Format::Json);
        r.inputs = Some(json!({"height_m": 99.0}));
        assert!(run(&r, today()).is_err());
    }

    #[test]
    fn inputs_must_be_an_object() {
        let mut r = req("road", Format::Json);
        r.inputs = Some(json!([1, 2]));
        assert!(run(&r, today()).unwrap_err().contains("JSON object"));
    }

    #[test]
    fn inputs_schema_route_serves_each_template() {
        for (id, _) in APPS {
            let res = route("GET", &format!("/api/inputs?app={id}"), &[], today());
            assert_eq!(res.status, 200, "{id}");
            let v: Value = serde_json::from_slice(&res.body).unwrap();
            assert!(v.is_object(), "{id}");
        }
        assert_eq!(
            route("GET", "/api/inputs?app=nope", &[], today()).status,
            404
        );
        assert_eq!(route("GET", "/api/inputs", &[], today()).status, 404);
    }

    #[test]
    fn unknown_app_and_format_are_errors() {
        assert!(run(&req("bridge-of-sighs", Format::Json), today()).is_err());
        assert!(Format::parse("xml").is_err());
    }

    #[test]
    fn retaining_wall_takes_json_inputs() {
        let mut r = req("retaining-wall", Format::Json);
        r.inputs = Some(
            json!({"wall_type": "cantilever", "height_m": 3.0, "length_m": 30.0, "surcharge_kpa": 10.0}),
        );
        let out = run(&r, today()).unwrap();
        assert_eq!(out.inputs, "json");
        let v: Value = serde_json::from_str(&out.body).unwrap();
        assert!(v.is_object());
    }

    #[test]
    fn bad_inputs_are_typed_errors_not_panics() {
        let mut r = req("retaining-wall", Format::Json);
        r.inputs = Some(json!({"height_m": "tall"}));
        assert_eq!(
            run(&r, today()).unwrap_err(),
            "inputs.height_m must be a number"
        );
        r.inputs = Some(json!({"height_m": -1.0, "length_m": 30.0, "wall_type": "cantilever"}));
        assert!(run(&r, today()).is_err());
    }

    #[test]
    fn a_profile_in_the_request_is_used_and_bad_ones_are_rejected() {
        let mut r = req("road", Format::Csv);
        let profile =
            tpt_civil_road::REFERENCE_NZ_TOML.replace("currency = \"NZD\"", "currency = \"USD\"");
        r.standards = Some(profile);
        assert!(run(&r, today())
            .unwrap()
            .body
            .contains("Total (USD ex GST)"));
        r.standards = Some("x = 1".into());
        assert!(run(&r, today()).is_err());
    }

    #[test]
    fn parse_request_validates_the_body() {
        assert!(parse_request(&json!({"format": "json"})).is_err());
        assert!(parse_request(&json!({"app": "road", "standards": 5})).is_err());
        let ok = parse_request(&json!({"app": "road"})).unwrap();
        assert_eq!(ok.format, Format::Json);
    }

    #[test]
    fn routes_and_status_codes() {
        assert_eq!(route("GET", "/", &[], today()).status, 200);
        assert_eq!(route("GET", "/app.js", &[], today()).status, 200);
        assert_eq!(route("GET", "/api/apps?x=1", &[], today()).status, 200);
        assert_eq!(route("GET", "/nope", &[], today()).status, 404);
        assert_eq!(route("POST", "/api/apps", &[], today()).status, 405);
        assert_eq!(
            route("POST", "/api/report", b"not json", today()).status,
            400
        );
        let ok = route(
            "POST",
            "/api/report",
            br#"{"app":"tunnel","format":"csv"}"#,
            today(),
        );
        assert_eq!(ok.status, 200);
        assert!(String::from_utf8_lossy(&ok.body).contains("Total ("));
        assert!(ok
            .extra_headers
            .iter()
            .any(|(k, v)| k == "X-Inputs" && v == "reference"));
        let bad = route("POST", "/api/report", br#"{"app":"nope"}"#, today());
        assert_eq!(bad.status, 400);
    }

    /// Send raw bytes to the connection handler over a real socket and return the response.
    fn exchange(raw: &[u8]) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let payload = raw.to_vec();
        let client = std::thread::spawn(move || {
            use std::io::{Read as _, Write as _};
            let mut s = TcpStream::connect(addr).unwrap();
            s.write_all(&payload).unwrap();
            let mut out = String::new();
            s.read_to_string(&mut out).unwrap();
            out
        });
        let (stream, _) = listener.accept().unwrap();
        handle_connection(stream, today()).unwrap();
        client.join().unwrap()
    }

    #[test]
    fn http_request_round_trip_over_a_socket() {
        let body = r#"{"app":"port","format":"text"}"#;
        let raw = format!(
            "POST /api/report HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            body.len(),
            body
        );
        let resp = exchange(raw.as_bytes());
        assert!(resp.starts_with("HTTP/1.1 200 OK\r\n"), "{resp}");
        assert!(resp.contains("Content-Type: text/plain; charset=utf-8"));
        assert!(resp.contains("WHARF: CONCEPT-LEVEL ESTIMATE"));
    }

    #[test]
    fn limits_and_malformed_requests_get_4xx_not_a_hang() {
        assert!(exchange(b"GET / HTTP/2.0\r\n\r\n").starts_with("HTTP/1.1 400"));
        assert!(exchange(b"garbage\r\n\r\n").starts_with("HTTP/1.1 400"));
        let big = format!(
            "POST /api/report HTTP/1.1\r\nContent-Length: {}\r\n\r\n",
            MAX_BODY_BYTES + 1
        );
        assert!(exchange(big.as_bytes()).starts_with("HTTP/1.1 413"));
        let chunked = b"POST /api/report HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n";
        assert!(exchange(chunked).starts_with("HTTP/1.1 400"));
        let huge_head = format!(
            "GET / HTTP/1.1\r\nX: {}\r\n\r\n",
            "a".repeat(MAX_HEAD_BYTES + 10)
        );
        assert!(exchange(huge_head.as_bytes()).starts_with("HTTP/1.1 431"));
    }

    /// Like `exchange`, with the `Host` policy set by the caller.
    fn exchange_with(raw: &[u8], loopback_only: bool) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let payload = raw.to_vec();
        let client = std::thread::spawn(move || {
            use std::io::{Read as _, Write as _};
            let mut s = TcpStream::connect(addr).unwrap();
            s.write_all(&payload).unwrap();
            let mut out = String::new();
            s.read_to_string(&mut out).unwrap();
            out
        });
        let (stream, _) = listener.accept().unwrap();
        handle_connection_with(stream, today(), loopback_only).unwrap();
        client.join().unwrap()
    }

    fn get_with_host(host: &str) -> Vec<u8> {
        format!("GET /api/apps HTTP/1.1\r\nHost: {host}\r\n\r\n").into_bytes()
    }

    #[test]
    fn loopback_host_names_are_recognised() {
        for ok in [
            "localhost",
            "localhost:8080",
            "LOCALHOST",
            "127.0.0.1",
            "127.0.0.1:8080",
            "[::1]",
            "[::1]:8080",
        ] {
            assert!(is_loopback_host(ok), "{ok} should be allowed");
        }
        for bad in [
            "evil.example",
            "evil.example:8080",
            "localhost.evil.example",
            "127.0.0.1.evil.example",
            "192.168.1.5:8080",
            "[::1",
            "",
        ] {
            assert!(!is_loopback_host(bad), "{bad} should be refused");
        }
    }

    #[test]
    fn a_loopback_server_refuses_other_host_names() {
        // DNS rebinding sends the attacker's name in Host; that must get 403.
        assert!(exchange(&get_with_host("evil.example:8080")).starts_with("HTTP/1.1 403"));
        assert!(exchange(&get_with_host("localhost:8080")).starts_with("HTTP/1.1 200"));
        assert!(exchange(&get_with_host("127.0.0.1:8080")).starts_with("HTTP/1.1 200"));
    }

    #[test]
    fn a_public_bind_does_not_check_the_host_name() {
        let resp = exchange_with(&get_with_host("machine.local:8080"), false);
        assert!(resp.starts_with("HTTP/1.1 200"), "{resp}");
    }

    #[test]
    fn a_request_with_no_host_header_is_still_served() {
        // Only the name is checked; HTTP/1.0 clients may omit Host.
        assert!(exchange(b"GET /api/apps HTTP/1.1\r\n\r\n").starts_with("HTTP/1.1 200"));
    }

    #[test]
    fn connection_limit_refuses_past_the_maximum_and_frees_slots() {
        let limit = ConnectionLimit::new(2);
        let a = limit.try_acquire().expect("first slot");
        let b = limit.try_acquire().expect("second slot");
        assert!(limit.try_acquire().is_none(), "third must be refused");
        drop(a);
        let c = limit.try_acquire().expect("a freed slot can be reused");
        assert!(limit.try_acquire().is_none());
        drop((b, c));
        assert!(limit.try_acquire().is_some());
    }

    #[test]
    fn a_request_past_its_deadline_gets_408_without_waiting() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let _client = TcpStream::connect(addr).unwrap();
        let (mut stream, _) = listener.accept().unwrap();
        let started = Instant::now().checked_sub(READ_TIMEOUT + Duration::from_secs(1));
        let started = started.unwrap_or_else(Instant::now);
        let mut chunk = [0u8; 16];
        if let Err(resp) = read_within_deadline(&mut stream, &mut chunk, started) {
            assert_eq!(resp.status, 408);
        } else {
            panic!("a read after the deadline must not succeed");
        }
    }
}

#[cfg(test)]
mod generic_profile_tests {
    use super::*;

    /// Every app runs with its generic placeholder profile, and the output names the generic
    /// currency. A missing key or bad [meta] in any generic profile fails here.
    #[test]
    fn every_app_runs_with_its_generic_profile() {
        let generic: [(&str, &str); 9] = [
            (
                "retaining-wall",
                include_str!("../../../apps/tpt-civil-retaining-wall/data/generic-si.toml"),
            ),
            (
                "road",
                include_str!("../../../apps/tpt-civil-road/data/generic-si.toml"),
            ),
            (
                "bridge",
                include_str!("../../../apps/tpt-civil-bridge/data/generic-si.toml"),
            ),
            (
                "drainage",
                include_str!("../../../apps/tpt-civil-drainage/data/generic-si.toml"),
            ),
            (
                "water-supply",
                include_str!("../../../apps/tpt-civil-water-supply/data/generic-si.toml"),
            ),
            (
                "dam-culvert",
                include_str!("../../../apps/tpt-civil-dam-culvert/data/generic-si.toml"),
            ),
            (
                "tunnel",
                include_str!("../../../apps/tpt-civil-tunnel/data/generic-si.toml"),
            ),
            (
                "airfield",
                include_str!("../../../apps/tpt-civil-airfield/data/generic-si.toml"),
            ),
            (
                "port",
                include_str!("../../../apps/tpt-civil-port/data/generic-si.toml"),
            ),
        ];
        let today = Date::parse("2026-12-23").unwrap();
        for (app, text) in generic {
            let req = Request {
                app: app.into(),
                format: Format::Text,
                standards: Some(text.into()),
                inputs: None,
            };
            let out =
                run(&req, today).unwrap_or_else(|e| panic!("{app} with generic profile: {e}"));
            assert!(
                out.body.contains("CUR placeholder"),
                "{app} does not show the generic currency"
            );
            assert!(!out.body.contains("NZD"), "{app} output still mentions NZD");
        }
    }
}

#[cfg(test)]
mod example_tests {
    use super::*;

    fn today() -> Date {
        Date::parse("2026-12-23").unwrap()
    }

    #[test]
    fn every_example_runs_through_the_report_route() {
        for (app, name, _) in EXAMPLES {
            let list = examples_for(app).unwrap();
            let entry = list
                .as_array()
                .unwrap()
                .iter()
                .find(|e| e["name"] == name)
                .unwrap_or_else(|| panic!("{app}/{name} is listed"));
            let body = json!({"app": app, "format": "json", "inputs": entry["inputs"]}).to_string();
            let res = route("POST", "/api/report", body.as_bytes(), today());
            assert_eq!(
                res.status,
                200,
                "{app}/{name}: {}",
                String::from_utf8_lossy(&res.body)
            );
        }
    }

    #[test]
    fn examples_route_lists_by_app_and_rejects_unknown_apps() {
        let ok = route("GET", "/api/examples?app=retaining-wall", &[], today());
        assert_eq!(ok.status, 200);
        let list: Value = serde_json::from_slice(&ok.body).unwrap();
        assert_eq!(list.as_array().unwrap().len(), 3);
        assert_eq!(list[0]["title"], "Tall cantilever");
        assert_eq!(
            route("GET", "/api/examples?app=nope", &[], today()).status,
            404
        );
    }
}
