# tpt-civil-core

Shared core for every tpt-civil asset. It provides the `AssetModel` trait that each asset
implements, typed validation errors with the field name in the message, validation helpers,
and a Pareto front for comparing options.

Concept level only. Nothing in this crate is a design check.

## What it provides

- **`AssetModel`**: the pattern every asset follows. `validate` turns raw input into checked
  parameters or a typed error. `derive` is a pure function of parameters and standards: no I/O
  and no global state. An update builds a new parameter value and derives again; results are
  never changed in place.
- **`ValidationError`** (`error` module, re-exported at the crate root): a `thiserror` enum for
  rejected input. Each variant names the field, so the CLI and the web API can show the user
  what to fix.
- **`validate` module**:
  - `check_range(field, value, min, max)` returns the value if it is finite and inside
    `min..=max`, and a `ValidationError` naming `field` otherwise. This is the default. Values are
    never clamped silently.
  - `clamp_range` is opt-in, for fields whose documentation says clamping is intended. Non-finite
    input is still an error.
  - `check_choice` accepts a value only if it is one of an allowed list.
- **`pareto` module**: `Sense` (`Min` or `Max` for each objective), `dominates`, and
  `pareto_front`, which returns a mask marking the non-dominated points. The `civil sweep` tool
  uses it to list the best options from a range of inputs.

## Using it

This crate is part of the tpt-civil workspace and is not published. Depend on it by path:

```toml
[dependencies]
tpt-civil-core = { path = "../../crates/tpt-civil-core" }
```

The library name is `tpt_civil_core`:

```rust
use tpt_civil_core::validate::check_range;
use tpt_civil_core::ValidationError;
```

## Stability

The public API was frozen at commit `17740fb` (see [TODO.md](../../TODO.md)). Changes after the
freeze need a release note, as described in [docs/release-checklist.md](../../docs/release-checklist.md).

## Testing

    cargo test -p tpt-civil-core

## Related crates

- [tpt-civil-standards](../tpt-civil-standards): design values with provenance.
- [tpt-civil-boq](../tpt-civil-boq): bill of quantities built on these values.
- Every app under [apps/](../../apps/) depends on this crate.

## Licence

No licence file has been added to the repository yet. This is an owner decision (see
[TODO.md](../../TODO.md)).

See [CHANGELOG.md](CHANGELOG.md) for the history of this crate.
