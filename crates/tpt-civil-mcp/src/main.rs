//! civil-mcp: a Model Context Protocol server over stdio, for tpt-civil.
//!
//! It speaks JSON-RPC 2.0, one message per line, as the MCP stdio transport does. Four tools:
//!
//! - `list_apps`: the apps, with their ids and titles.
//! - `get_inputs` (app): the app's input template, the same keys as its input file.
//! - `list_examples` (app): the example inputs shipped with the app.
//! - `run_app` (app, inputs, format, standards): run the model and return the report.
//! - `diff_reports` (a, b): what changed between two saved `json` reports.
//!
//! The tools call the same route table as the web page (`tpt-civil-server`), so a result here is
//! the result the page and the CLI would give for the same inputs.

use std::io::{self, BufRead, Write};

use serde_json::{json, Value};
use tpt_civil_output::json_diff;
use tpt_civil_standards::Date;

const PROTOCOL_VERSION: &str = "2024-11-05";

fn main() -> io::Result<()> {
    let stdin = io::stdin();
    let mut stdout = io::stdout().lock();
    for line in stdin.lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        if let Some(reply) = handle_line(&line, Date::today_utc()) {
            writeln!(stdout, "{reply}")?;
            stdout.flush()?;
        }
    }
    Ok(())
}

/// Handle one JSON-RPC message. Returns the reply line, or None for a notification (no `id`).
pub fn handle_line(line: &str, today: Date) -> Option<String> {
    let msg: Value = match serde_json::from_str(line) {
        Ok(v) => v,
        Err(e) => {
            return Some(error_reply(
                Value::Null,
                -32700,
                &format!("parse error: {e}"),
            ))
        }
    };
    let id = msg.get("id")?.clone();
    let method = msg.get("method").and_then(Value::as_str).unwrap_or("");
    let params = msg.get("params").cloned().unwrap_or(Value::Null);
    let result = match method {
        "initialize" => Ok(json!({
            "protocolVersion": PROTOCOL_VERSION,
            "capabilities": { "tools": {} },
            "serverInfo": { "name": "tpt-civil", "version": env!("CARGO_PKG_VERSION") },
        })),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({ "tools": tools() })),
        "tools/call" => Ok(call_tool(&params, today)),
        other => Err((-32601, format!("method not found: {other}"))),
    };
    Some(match result {
        Ok(r) => json!({ "jsonrpc": "2.0", "id": id, "result": r }).to_string(),
        Err((code, message)) => error_reply(id, code, &message),
    })
}

fn error_reply(id: Value, code: i64, message: &str) -> String {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } }).to_string()
}

fn tools() -> Value {
    let app_prop = json!({
        "type": "string",
        "description": "App id, e.g. retaining-wall, road, bridge, drainage, water-supply, dam-culvert, tunnel, airfield, port.",
    });
    json!([
        {
            "name": "list_apps",
            "description": "List the tpt-civil asset models (concept-level estimators).",
            "inputSchema": { "type": "object", "properties": {} },
        },
        {
            "name": "get_inputs",
            "description": "The input template for an app: every key and its reference value. Edit these keys in run_app.",
            "inputSchema": { "type": "object", "properties": { "app": app_prop }, "required": ["app"] },
        },
        {
            "name": "list_examples",
            "description": "The example inputs shipped with an app (each is a complete set of inputs for run_app).",
            "inputSchema": { "type": "object", "properties": { "app": app_prop }, "required": ["app"] },
        },
        {
            "name": "run_app",
            "description": "Run an app's model with the given inputs and return the report. Inputs not given take the reference values. Outputs are concept-level and list what was not checked. Values outside the documented ranges are rejected with a message naming the field.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "app": app_prop,
                    "inputs": { "type": "object", "description": "Keys as in get_inputs. Optional." },
                    "format": { "type": "string", "enum": ["text", "json", "csv"], "description": "Default text." },
                    "standards": { "type": "string", "description": "A region profile as TOML text. Optional; default is the reference profile." },
                },
                "required": ["app"],
            },
        },
        {
            "name": "diff_reports",
            "description": "List the values that changed between two JSON reports (from run_app with format json): changed, added and removed, by path.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "a": { "type": "string", "description": "The first report, as JSON text." },
                    "b": { "type": "string", "description": "The second report, as JSON text." },
                },
                "required": ["a", "b"],
            },
        },
    ])
}

/// Run a tool. The result is MCP's `{content, isError}`.
fn call_tool(params: &Value, today: Date) -> Value {
    let name = params.get("name").and_then(Value::as_str).unwrap_or("");
    let args = params
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| json!({}));
    match run_tool(name, &args, today) {
        Ok(text) => tool_result(text, false),
        Err(message) => tool_result(message, true),
    }
}

fn tool_result(text: String, is_error: bool) -> Value {
    json!({ "content": [{ "type": "text", "text": text }], "isError": is_error })
}

fn run_tool(name: &str, args: &Value, today: Date) -> Result<String, String> {
    match name {
        "list_apps" => route_text("GET", "/api/apps", &[], today),
        "get_inputs" => {
            let app = app_arg(args)?;
            route_text("GET", &format!("/api/inputs?app={app}"), &[], today)
        }
        "list_examples" => {
            let app = app_arg(args)?;
            route_text("GET", &format!("/api/examples?app={app}"), &[], today)
        }
        "run_app" => {
            let app = app_arg(args)?;
            let mut body = json!({ "app": app, "format": args.get("format").and_then(Value::as_str).unwrap_or("text") });
            if let Some(inputs) = args.get("inputs").filter(|v| !v.is_null()) {
                body["inputs"] = inputs.clone();
            }
            if let Some(standards) = args.get("standards").filter(|v| !v.is_null()) {
                body["standards"] = standards.clone();
            }
            route_text("POST", "/api/report", body.to_string().as_bytes(), today)
        }
        "diff_reports" => {
            let a = report_arg(args, "a")?;
            let b = report_arg(args, "b")?;
            let changes = json_diff::diff(&a, &b);
            let mut text = String::new();
            for c in &changes {
                text.push_str(&format!("{c}\n"));
            }
            text.push_str(&format!("\n{} change(s)\n", changes.len()));
            Ok(text)
        }
        other => Err(format!("unknown tool '{other}'")),
    }
}

fn app_arg(args: &Value) -> Result<String, String> {
    let app = args
        .get("app")
        .and_then(Value::as_str)
        .ok_or("the argument 'app' is required (see list_apps)")?;
    if app.is_empty() || !app.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return Err(format!("'{app}' is not an app id (see list_apps)"));
    }
    Ok(app.to_string())
}

fn report_arg(args: &Value, name: &str) -> Result<Value, String> {
    let text = args
        .get(name)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("the argument '{name}' is required and must be a string"))?;
    serde_json::from_str(text).map_err(|e| format!("'{name}' is not JSON: {e}"))
}

/// Call the route table and return the body, or the route's error message.
fn route_text(method: &str, target: &str, body: &[u8], today: Date) -> Result<String, String> {
    let res = tpt_civil_server::route(method, target, body, today);
    let text = String::from_utf8_lossy(&res.body).into_owned();
    if res.status == 200 {
        Ok(text)
    } else {
        let message = serde_json::from_str::<Value>(&text)
            .ok()
            .and_then(|v| v.get("error").and_then(Value::as_str).map(str::to_string))
            .unwrap_or(text);
        Err(message)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn today() -> Date {
        Date::parse("2026-12-23").unwrap()
    }

    fn reply(line: &str) -> Value {
        serde_json::from_str(&handle_line(line, today()).expect("a reply")).unwrap()
    }

    fn call(name: &str, args: Value) -> Value {
        let line = json!({"jsonrpc": "2.0", "id": 7, "method": "tools/call",
            "params": {"name": name, "arguments": args}})
        .to_string();
        reply(&line)["result"].clone()
    }

    #[test]
    fn initialize_announces_tools_and_the_protocol() {
        let r = reply(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#);
        assert_eq!(r["id"], 1);
        assert_eq!(r["result"]["protocolVersion"], PROTOCOL_VERSION);
        assert!(r["result"]["capabilities"]["tools"].is_object());
    }

    #[test]
    fn notifications_get_no_reply_and_unknown_methods_get_an_error() {
        assert!(handle_line(
            r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
            today()
        )
        .is_none());
        let r = reply(r#"{"jsonrpc":"2.0","id":2,"method":"nope"}"#);
        assert_eq!(r["error"]["code"], -32601);
        let bad = reply("{not json");
        assert_eq!(bad["error"]["code"], -32700);
    }

    #[test]
    fn lists_five_tools() {
        let r = reply(r#"{"jsonrpc":"2.0","id":3,"method":"tools/list"}"#);
        let names: Vec<&str> = r["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["name"].as_str().unwrap())
            .collect();
        assert_eq!(
            names,
            [
                "list_apps",
                "get_inputs",
                "list_examples",
                "run_app",
                "diff_reports"
            ]
        );
    }

    #[test]
    fn run_app_returns_the_report_and_names_bad_fields() {
        let ok = call("run_app", json!({"app": "road", "format": "text"}));
        assert_eq!(ok["isError"], false);
        assert!(ok["content"][0]["text"]
            .as_str()
            .unwrap()
            .starts_with("ROAD"));
        let bad = call(
            "run_app",
            json!({"app": "retaining-wall", "inputs": {"height_m": 99}}),
        );
        assert_eq!(bad["isError"], true);
        assert!(bad["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("height_m"));
    }

    #[test]
    fn apps_inputs_and_examples_come_from_the_route_table() {
        assert!(call("list_apps", json!({}))["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("retaining-wall"));
        let inputs = call("get_inputs", json!({"app": "road"}));
        assert_eq!(inputs["isError"], false);
        let examples = call("list_examples", json!({"app": "retaining-wall"}));
        assert!(examples["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("tall-cantilever"));
        assert_eq!(call("get_inputs", json!({"app": "a&b"}))["isError"], true);
        assert_eq!(call("get_inputs", json!({}))["isError"], true);
    }

    #[test]
    fn diff_reports_finds_the_changed_value() {
        let a = r#"{"boq": {"total": 1.0}}"#;
        let b = r#"{"boq": {"total": 2.0}}"#;
        let r = call("diff_reports", json!({"a": a, "b": b}));
        let text = r["content"][0]["text"].as_str().unwrap();
        assert!(
            text.contains("boq.total") || text.contains("boq/total"),
            "{text}"
        );
        assert!(text.contains("1 change(s)"));
        assert_eq!(
            call("diff_reports", json!({"a": "nope", "b": "{}"}))["isError"],
            true
        );
    }
}
