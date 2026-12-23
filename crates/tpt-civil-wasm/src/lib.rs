//! WebAssembly build of the report routes in `tpt-civil-server`, so the page runs as a static site.
//!
//! The module has no imports and no wasm-bindgen. The host (see `static/wasm-bridge.js`) does this:
//!
//! 1. `alloc(len)` returns a pointer into the module's memory; copy the request bytes there.
//! 2. `handle(ptr, len)` takes the request, and returns `(ptr << 32) | len` for the response.
//! 3. `dealloc(ptr, len)` frees the request and the response.
//!
//! A request is JSON: `{"method": "GET", "target": "/api/apps", "body": "", "today": "2026-12-23"}`.
//! The reply is JSON: `{"status": 200, "content_type": "...", "body": "...", "headers": {...}}`.
//! `today` is passed in, because the module has no clock.

use serde_json::{json, Value};
use tpt_civil_standards::Date;

/// Reserve `len` bytes in the module's memory.
#[no_mangle]
pub extern "C" fn alloc(len: usize) -> *mut u8 {
    let mut buf: Vec<u8> = Vec::with_capacity(len);
    let ptr = buf.as_mut_ptr();
    std::mem::forget(buf);
    ptr
}

/// Free memory from `alloc` or from a `handle` response.
///
/// # Safety
/// `ptr` and `len` must come from `alloc` or from `handle`, and must not be freed twice.
#[no_mangle]
pub unsafe extern "C" fn dealloc(ptr: *mut u8, len: usize) {
    drop(Vec::from_raw_parts(ptr, 0, len));
}

/// Answer one request. Returns `(ptr << 32) | len` for the reply bytes.
///
/// # Safety
/// `ptr` and `len` must describe `len` readable bytes that `alloc` reserved.
#[no_mangle]
pub unsafe extern "C" fn handle(ptr: *const u8, len: usize) -> u64 {
    let request = std::slice::from_raw_parts(ptr, len);
    let mut reply = handle_request(request).into_bytes();
    reply.shrink_to_fit();
    let (out_ptr, out_len) = (reply.as_mut_ptr(), reply.len());
    std::mem::forget(reply);
    ((out_ptr as u64) << 32) | (out_len as u64)
}

/// The request-to-reply step, without the memory handling (so it can be tested on the host).
pub fn handle_request(raw: &[u8]) -> String {
    let reply = match respond(raw) {
        Ok(v) => v,
        Err(msg) => json!({
            "status": 400,
            "content_type": "application/json; charset=utf-8",
            "body": json!({ "error": msg }).to_string(),
            "headers": {},
        }),
    };
    reply.to_string()
}

fn respond(raw: &[u8]) -> Result<Value, String> {
    let req: Value =
        serde_json::from_slice(raw).map_err(|e| format!("request is not JSON: {e}"))?;
    let field = |name: &str| -> Result<String, String> {
        req.get(name)
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| format!("request field '{name}' must be a string"))
    };
    let method = field("method")?;
    let target = field("target")?;
    let body = req
        .get("body")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let today = Date::parse(&field("today")?).map_err(|e| e.to_string())?;
    let res = tpt_civil_server::route(&method, &target, body.as_bytes(), today);
    let headers: serde_json::Map<String, Value> = res
        .extra_headers
        .iter()
        .map(|(k, v)| (k.to_lowercase(), Value::String(v.clone())))
        .collect();
    Ok(json!({
        "status": res.status,
        "content_type": res.content_type,
        "body": String::from_utf8_lossy(&res.body),
        "headers": headers,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn call(method: &str, target: &str, body: &str) -> Value {
        let req = json!({"method": method, "target": target, "body": body, "today": "2026-12-23"});
        serde_json::from_str(&handle_request(req.to_string().as_bytes())).unwrap()
    }

    #[test]
    fn lists_apps_and_serves_the_page() {
        let apps = call("GET", "/api/apps", "");
        assert_eq!(apps["status"], 200);
        let body: Value = serde_json::from_str(apps["body"].as_str().unwrap()).unwrap();
        assert_eq!(body["apps"].as_array().unwrap().len(), 9);
        let page = call("GET", "/", "");
        assert!(page["body"].as_str().unwrap().contains("<title>tpt-civil"));
    }

    #[test]
    fn runs_a_report_and_reports_bad_requests() {
        let ok = call(
            "POST",
            "/api/report",
            r#"{"app":"retaining-wall","format":"csv"}"#,
        );
        assert_eq!(ok["status"], 200);
        assert!(ok["body"].as_str().unwrap().contains(','));
        let bad = call(
            "POST",
            "/api/report",
            r#"{"app":"retaining-wall","inputs":{"height_m":99}}"#,
        );
        assert_eq!(bad["status"], 400);
        let not_json = handle_request(b"nope");
        assert!(not_json.contains("request is not JSON"));
    }

    #[test]
    fn a_bad_date_is_refused() {
        let req = json!({"method": "GET", "target": "/api/apps", "body": "", "today": "soon"});
        let out: Value = serde_json::from_str(&handle_request(req.to_string().as_bytes())).unwrap();
        assert_eq!(out["status"], 400);
    }
}
