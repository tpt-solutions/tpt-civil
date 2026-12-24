# Client project template

A starting point for a project that uses tpt-civil: a folder of inputs, a standards profile,
reports made by one command, a sign-off page, and a CI job that makes the reports for you.

Written for: an estimator or engineer starting their first project, with no Rust experience.

## Start a project

1. Copy this folder to a new project, or use it as a GitHub template.
2. Install the tool (once). Either download the release archive and unpack it, or build it from
   the tool repository:

       git clone https://github.com/tpt-solutions/tpt-civil
       cd tpt-civil
       cargo build --release

   Put the built binaries on your PATH, or run `just` from a shell where they are. `civil` runs
   the models, and the models must sit next to it. From the tool repository, the folder is
   `target/release`.
3. Edit `inputs/wall.toml` with your site's numbers. Every key is optional; a missing key takes
   its default. A value outside its range is rejected, and the error names the field.
4. Run `just`. The reports appear in `reports/`: a text report, a JSON file and a PDF.
5. Read the **Not checked** list in each report. The numbers are concept-level and only as good as
   the standards profile they use.
6. Put your region's values in a profile (see `standards/README.md`), run
   `just profile=standards/my-region.toml report`, and review the values with
   `just profile=standards/my-region.toml status`.
7. Fill in `signoff.md` when someone has reviewed the reports.

## Files

| Path | What it is |
|---|---|
| `inputs/wall.toml` | The retaining wall's inputs. Add one file per model you use. |
| `justfile` | The commands: `report`, `status`, `check`, `clean`. |
| `standards/` | Your region's standards profile, and how to make one. |
| `reports/` | The output. Made by `just report`; keep the files you issue. |
| `signoff.md` | The record of who reviewed what, and when. |
| `github/workflows/reports.yml` | Optional CI job: builds the tool and makes the reports on each push. Move it to `.github/workflows/`. |

## Other models

To add a model, copy its starter file with `civil new APP --out inputs/APP.toml`, then add a
recipe to the justfile. The cookbook (docs/cookbook.md in the tool repository) has recipes for
sweeps, comparisons and diffs.

## Limits

These are concept-level models. They are not for construction use, and no report is a design
basis until a qualified reviewer has checked the inputs, the profile and the Not checked list.
See the tool repository's docs/what-this-is-not.md.
