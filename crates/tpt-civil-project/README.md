# tpt-civil-project

A versioned project file. A project is a JSON envelope around one app's inputs, so a set of
inputs can be saved, shared and reloaded with its app and format version recorded.

This crate checks the envelope only. Each app reads its own inputs. The crate does not
interpret them.

## File format

```json
{ "schema": "tpt-civil.project", "version": 1, "app": "road",
  "title": "Option A", "inputs": { } }
```

- `schema` must be `tpt-civil.project` (`SCHEMA`).
- `version` must be `1` (`VERSION`), the only format version this build reads and writes.
- `app` must be one of the nine apps (`KNOWN_APPS`). Keep this list in step with the workspace.
- `title` must not be empty.
- `inputs` must be a JSON object.

## What it provides

- **`Project`**: the app, title and inputs. `Project::new(app, title, inputs)` checks the app and
  title. `to_json_string()` writes the file and `from_json_str(text)` reads and checks one.
- **`ProjectError`**: `WrongSchema`, `UnsupportedVersion`, `UnknownApp`, `EmptyTitle`,
  `InputsNotObject`, and `Json` for text that is not JSON.

The crate does not read or write files. The caller does that, which keeps it free of I/O.

## Using it

    [dependencies]
    tpt-civil-project = { path = "../../crates/tpt-civil-project" }

The library name is `tpt_civil_project`.

## Testing

    cargo test -p tpt-civil-project

## Related crates

- [tpt-civil-server](../tpt-civil-server) accepts the same kind of JSON input object for each app.
- [tpt-civil-core](../tpt-civil-core) is the shared core of the apps.

## Licence

No licence file has been added to the repository yet (see [TODO.md](../../TODO.md)).

See [CHANGELOG.md](CHANGELOG.md) for the history of this crate.
