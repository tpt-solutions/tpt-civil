# tpt-civil-cli

Shared command-line handling for the tpt-civil apps. Every app parses its command line with
this crate, so the common flags behave the same everywhere, and no app has its own argument
parser for them.

## Common flags

| Flag | Meaning |
|---|---|
| `--format FMT` | Output format. Each app lists its own in `--help`. |
| `--out FILE` | Write to a file instead of standard output. |
| `--standards FILE` | Region profile to use. Default: the app's reference profile. |
| `--input FILE` | Inputs from a TOML file, for apps that support it. Flags override the file. |
| `--as-of DATE` | The report's date, `YYYY-MM-DD`. Default: today (UTC). Fix it to make output reproducible. |
| `--explain` | Write the standards values the run used, and the formulas behind the derived numbers, to standard error. |
| `-h`, `--help` | Show help. |

## What it provides

- **`split(args)`** takes the common flags out of the argument list and returns a `Parsed`:
  `Help`, or `Run(Common)`. `Common` holds the parsed values and `rest`, the arguments the app
  must parse itself. A flag's value stays with the flag.
- **`main_with(usage, run)`** parses the command line, prints the usage and the common flags for
  `--help`, calls `run` with the parsed `Common` and the arguments the app must parse, and returns
  an `ExitCode`. `exit_code(result)` maps a `Result` to an `ExitCode` on its own.
- **Input helpers**: `read_text`, `parse_toml` (typed, unknown keys are errors), `parse_num`
  (names the flag in the error) and `reject_extra` (errors on arguments the app does not take).
- **Output helpers**: `write_output` (to a file or standard output), `json_bytes` and
  `explain(common, set)`.
- **`COMMON_USAGE`**: the usage text for the common flags, shared by every app's `--help`.

Errors are returned as strings for the app to print. `main_with` returns an `ExitCode` rather
than exiting the process, so the app's `main` decides.

## Using it

    [dependencies]
    tpt-civil-cli = { path = "../../crates/tpt-civil-cli" }

The library name is `tpt_civil_cli`.

## Testing

    cargo test -p tpt-civil-cli

## Related crates

- [tpt-civil-standards](../tpt-civil-standards) provides the profile that `--standards` loads.
- Every app under [apps/](../../apps/) uses this crate.

## Licence

No licence file has been added to the repository yet (see [TODO.md](../../TODO.md)).

See [CHANGELOG.md](CHANGELOG.md) for the history of this crate.
