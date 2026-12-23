//! Versioned project file (spec cross-cutting item). A project is a JSON envelope around one
//! app's inputs. The envelope is checked on read: schema name, format version, a known app, a
//! non-empty title, and an object for the inputs. Each app reads its own inputs; this crate does
//! not interpret them.
//!
//! ```json
//! { "schema": "tpt-civil.project", "version": 1, "app": "road",
//!   "title": "Option A", "inputs": { ... } }
//! ```

use serde_json::{json, Map, Value};
use thiserror::Error;

pub const SCHEMA: &str = "tpt-civil.project";
/// The only format version this build reads and writes.
pub const VERSION: u64 = 1;

/// Apps whose inputs a project may hold. Keep in step with the workspace apps.
pub const KNOWN_APPS: [&str; 9] = [
    "retaining-wall",
    "road",
    "bridge",
    "drainage",
    "water-supply",
    "dam-culvert",
    "tunnel",
    "airfield",
    "port",
];

#[derive(Debug, Error)]
pub enum ProjectError {
    #[error("project file is not valid JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("schema must be '{SCHEMA}'; got '{0}'")]
    WrongSchema(String),
    #[error("format version {0} is not supported (this build reads version {VERSION})")]
    UnsupportedVersion(u64),
    #[error("unknown app '{0}'")]
    UnknownApp(String),
    #[error("title must not be empty")]
    EmptyTitle,
    #[error("inputs must be a JSON object")]
    InputsNotObject,
    #[error("field '{0}' is missing or has the wrong type")]
    MissingField(&'static str),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Project {
    pub app: String,
    pub title: String,
    pub inputs: Map<String, Value>,
}

impl Project {
    pub fn new(app: &str, title: &str, inputs: Map<String, Value>) -> Result<Self, ProjectError> {
        check_app(app)?;
        check_title(title)?;
        Ok(Project {
            app: app.to_string(),
            title: title.to_string(),
            inputs,
        })
    }

    /// Serialise to pretty JSON with a trailing newline. Key order is fixed by the envelope,
    /// and `inputs` keys are sorted by serde_json's map, so output is deterministic.
    pub fn to_json_string(&self) -> Result<String, ProjectError> {
        let doc = json!({
            "schema": SCHEMA,
            "version": VERSION,
            "app": self.app,
            "title": self.title,
            "inputs": self.inputs,
        });
        let mut s = serde_json::to_string_pretty(&doc).map_err(ProjectError::Json)?;
        s.push('\n');
        Ok(s)
    }

    /// Parse and check a project file.
    pub fn from_json_str(text: &str) -> Result<Self, ProjectError> {
        let doc: Value = serde_json::from_str(text)?;
        let obj = doc
            .as_object()
            .ok_or(ProjectError::MissingField("object"))?;
        let schema = obj
            .get("schema")
            .and_then(Value::as_str)
            .ok_or(ProjectError::MissingField("schema"))?;
        if schema != SCHEMA {
            return Err(ProjectError::WrongSchema(schema.to_string()));
        }
        let version = obj
            .get("version")
            .and_then(Value::as_u64)
            .ok_or(ProjectError::MissingField("version"))?;
        if version != VERSION {
            return Err(ProjectError::UnsupportedVersion(version));
        }
        let app = obj
            .get("app")
            .and_then(Value::as_str)
            .ok_or(ProjectError::MissingField("app"))?;
        let title = obj
            .get("title")
            .and_then(Value::as_str)
            .ok_or(ProjectError::MissingField("title"))?;
        let inputs = obj
            .get("inputs")
            .and_then(Value::as_object)
            .ok_or(ProjectError::InputsNotObject)?;
        Project::new(app, title, inputs.clone())
    }
}

fn check_app(app: &str) -> Result<(), ProjectError> {
    if KNOWN_APPS.contains(&app) {
        Ok(())
    } else {
        Err(ProjectError::UnknownApp(app.to_string()))
    }
}

fn check_title(title: &str) -> Result<(), ProjectError> {
    if title.trim().is_empty() {
        Err(ProjectError::EmptyTitle)
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Project {
        let mut inputs = Map::new();
        inputs.insert("height_m".into(), json!(4.5));
        inputs.insert("length_m".into(), json!(30.0));
        Project::new("retaining-wall", "Option A", inputs).unwrap()
    }

    #[test]
    fn round_trip_is_exact_and_deterministic() {
        let p = sample();
        let text = p.to_json_string().unwrap();
        let back = Project::from_json_str(&text).unwrap();
        assert_eq!(back, p);
        assert_eq!(back.to_json_string().unwrap(), text);
        assert!(text.ends_with('\n'));
    }

    #[test]
    fn writes_the_envelope_fields() {
        let v: Value = serde_json::from_str(&sample().to_json_string().unwrap()).unwrap();
        assert_eq!(v["schema"], SCHEMA);
        assert_eq!(v["version"], VERSION);
        assert_eq!(v["app"], "retaining-wall");
        assert_eq!(v["inputs"]["height_m"], 4.5);
    }

    #[test]
    fn rejects_wrong_schema_and_future_version() {
        let text = sample().to_json_string().unwrap();
        let wrong = text.replace(SCHEMA, "other.format");
        assert!(matches!(
            Project::from_json_str(&wrong),
            Err(ProjectError::WrongSchema(_))
        ));
        let future = text.replace("\"version\": 1", "\"version\": 2");
        assert!(matches!(
            Project::from_json_str(&future),
            Err(ProjectError::UnsupportedVersion(2))
        ));
    }

    #[test]
    fn rejects_unknown_app_empty_title_and_non_object_inputs() {
        assert!(matches!(
            Project::new("bridge-of-sighs", "x", Map::new()),
            Err(ProjectError::UnknownApp(_))
        ));
        assert!(matches!(
            Project::new("road", "   ", Map::new()),
            Err(ProjectError::EmptyTitle)
        ));
        let text =
            r#"{"schema":"tpt-civil.project","version":1,"app":"road","title":"t","inputs":[1,2]}"#;
        assert!(matches!(
            Project::from_json_str(text),
            Err(ProjectError::InputsNotObject)
        ));
    }

    #[test]
    fn rejects_malformed_json_and_missing_fields() {
        assert!(matches!(
            Project::from_json_str("{"),
            Err(ProjectError::Json(_))
        ));
        let text = r#"{"schema":"tpt-civil.project","version":1,"app":"road","inputs":{}}"#;
        assert!(matches!(
            Project::from_json_str(text),
            Err(ProjectError::MissingField("title"))
        ));
    }
}
