# TODO: tpt-civil (Rust)

Status key: [x] done, [~] partly done, [ ] not started.
Reference: spec.txt (version 2).
Note: the JavaScript prototype was deleted at the end of Phase 1 (last present at commit b8fd494).

## Doc fixes (from the platform review)
- [x] spec.txt header: "Phases 2 to 7 are not started" is wrong; TODO.md shows them done or partly done. Update the status line.
- [x] spec.txt 4.1, 6 and 12: says tpt-civil-server uses axum. It is std-only (see tpt-civil-server/src/lib.rs). Correct all three places.
- [x] spec.txt 5.5: says rates are NZD. Rates are currency-neutral now (docs/regions.md, rate keys).
- [x] spec.txt 5.7 and 5.8: groundwater and sloping backfill are modelled now (optional, default off). Update the not-checked list and known limitations to match.
- [x] README.md: add tpt-civil-server (HTTP API and web GUI) and tpt-civil-gis to the Layout list, and a Run line for the server.
- [x] README.md: the road example implied parametric use. The README now has an inputs table: only the retaining wall reads --input, bridge takes flags, tunnel takes its site file, the rest run the reference model.
- [x] LICENSE: dual MIT OR Apache-2.0, copyright TPT Solutions. LICENSE-MIT and LICENSE-APACHE added; every crate inherits `license` from the workspace; README says so.
- [x] Also corrected in spec.txt (found while doing the above): section 7 project file exists; section 4.1 layout lists tpt-civil-cli and tools/tpt-civil and no longer shows the apps as planned; the README layout lists every crate.

## Platform review 3 (done)
- [x] Pages deploy gate: the Pages workflow runs only from workflow_dispatch, so a push to master no longer publishes the site (commit 74c61a6).
- [x] Server hardening (crates/tpt-civil-server): on a loopback bind, a request whose Host is not localhost, 127.0.0.1 or [::1] gets 403 (blocks DNS rebinding); at most 32 connections at once (extra get 503); the 10 s read limit is now a deadline for the whole request, so a slow client gets 408. A public bind skips the Host check and warns at start-up. Tested in unit tests and against the binary with curl.
- [x] Report workflow: .github/workflows/reports.yml runs on push to master and on manual runs (it never ran on pull requests, which are not accepted). The PR comment step is gone; the failing step prints the diff. Checked locally: regenerating examples/output gives no diff.
- [x] Adoption: templates/client-project, a starting folder for a project (inputs, standards profile, justfile with report/status/check/clean, sign-off page, optional CI workflow). Every recipe was run in a scratch copy.
- [x] Adoption: a JSON Schema for each app's input file in `schemas/` (draft 2020-12). Bounds are copied from the code's range checks and probed against the binaries. Cross-field rules and profile limits are noted in the descriptions, not encoded (see schemas/README.md).
- [x] Dam-culvert: `weir::check_input` was never called, so the binary ran weir flow, design head and contractions outside their ranges. `weir::design` now runs it and returns a Result; `dam::check_input` gained the contraction check the weir has. Reference outputs are unchanged.
- [x] Input schemas: editor setup documented in schemas/README.md (an Even Better TOML association per app). No editor settings are committed. Not yet tested in an editor.
- [ ] Adoption, open: the template's CI workflow pins the tool to master. Pin it to a release tag once v0.1.0 exists.

## Platform review 2 (new tasks)
- [x] CONTRIBUTING.md: contributions are by issue only. Pull requests are not accepted.
- [x] TODO status hygiene: the duplicate CI item is merged into the "Verify on GitHub" item below, which is the one kept.
- [x] Re-run the unwrap/expect audit with `#[cfg(test)]` modules excluded. Result: 0 production sites (the seven are gone: panics became typed errors, see the Phase 5 to 7 notes and the CHANGELOGs).
- [x] `civil profile status`: per bundled profile, which values are reviewed, which are not, and their review dates. `--due-within DAYS` flags reviews close to the 12-month limit.
- [x] Decide the fate of `tpt-civil-project`: kept and given a user. `civil project wrap/check/run` uses it.
- [x] PDF report for every app, with the same "Not checked" page and the design-basis line.
- [x] `civil run APP` on the `civil` binary.
- [x] Better errors: TOML errors name the line, and unknown keys get a "did you mean ...?" suggestion.
- [x] Corridor view: `civil corridor` runs several apps on one chainage, with one combined BOQ, a currency check and overlap notes. Each component can name its app's length output (`length_path`, for road and bridge); the run fails if the length differs from end_m minus start_m by more than 0.5 m. A component can cost part of an app's BOQ (`total_path`): the dam-culvert JSON now splits its BOQ into culvert, weir and dam (`boq.by_asset`), so a culvert on a road is costed without its dam and weir. Limit: a component without `length_path` is not read back, and the examples are the only ones that set it.
- [x] Design-basis stamp in every report: SHA-256 of app, tool version, as-of date, flags, input and standards, shown as a "Design basis:" last line (text and PDF) and a `design_basis` key (JSON). Applied in the app binaries, so the golden files are unchanged.
- [x] Tornado chart (`civil tornado`: which inputs move the result most) and 2-D sweeps (`civil sweep` with a second axis).
- [x] Reviewer sign-off checklist: docs/reviewer-signoff.md, with name, date and profile version fields and the "Not checked" list.
- [~] Browser-only build: tpt-civil-wasm compiles to wasm32 with no imports (about 2.2 MB). tools/build-pages.sh and the Pages workflow are written. Checked locally in Node and in headless Chrome. The first Pages run (at 63569bd) failed at the build step: the script was not executable in git (mode 644), so the runner returned Permission denied. Fixed in c9b4c06 (mode 755), which is on origin/master. Not checked: whether the Pages run for that push passed. Still open: the site is not published. The Pages workflow is now manual only (workflow_dispatch), so pushes to master no longer deploy it; publishing is a manual run, which the owner decides.
- [x] MCP server `civil-mcp` (crates/tpt-civil-mcp) with `list_apps`, `get_inputs`, `list_examples`, `run_app` and `diff_reports`. Checked over stdio.
- [x] Server web page: example dropdown, field-level error highlighting, download buttons for JSON and CSV, and the "Not checked" list beside the report. Checked in headless Chrome against the server and the WebAssembly build (see the Verify item for GitHub).
- [~] README: the layout and crate index are merged into one Layout section with the crate table, and the page screenshot is in the Web page section (docs/images/web-page.png). Still open: a CLI screenshot or recording (the CLI output is in examples/output).
- [x] Glossary and a "what this is not" page: docs/glossary.md, and docs/what-this-is-not.md for non-engineers (linked from the README docs list).
- [~] Automation: weekly job (.github/workflows/review-dates.yml) opens or comments on an issue when a profile review is due within 60 days. Written and YAML-checked; not run on GitHub.
- [x] Automation: `justfile` with check, build, profiles, golden, examples, release-dry-run and pages. `just` 1.60.0 installed; `just check` and `just release-dry-run` both exit 0 on Windows.
- [x] Automation: pre-commit hook (tools/pre-commit) running `cargo fmt --check` and clippy, documented in CONTRIBUTING.md. It is not installed by default; contributors copy it into .git/hooks.
- [~] Automation: release binaries on GitHub Releases, with `cargo binstall` metadata. `just release-dry-run` builds and packages on Windows (exit 0). The release workflow itself has not run: it needs a v* tag, which publishes a release.
- [~] Adoption: three tutorials in `docs/tutorials/` (retaining wall for a real site, rural road and culvert, input to PDF and diff). Every command was run from the repo root and works; the prose still needs a read-through by someone who is not the author. The road tutorial starts from the road template (not a 2 km road).
- [x] Adoption: scenario packs in examples/scenarios/ (small rural road, single-span bridge, residential stormwater), with headline numbers in examples/scenarios/README.md.
- [x] Adoption: cookbook (`docs/cookbook.md`) with recipes for `sweep`, `diff`, `profile check` and `regenerate-examples`.
- [x] Adoption: region onboarding. `init-region` writes an `owner` line per value and prints the values still needed. docs/regions.md has an "Owners and review status" section.
- [x] Adoption: issue templates in `.github/ISSUE_TEMPLATE/` (bug, feature, data correction, new app, new region); blank issues are off.
- [x] Adoption: root `CHANGELOG.md`. `SECURITY.md` and `CODE_OF_CONDUCT.md` were added and then removed at the owner's request; contributions are by issue only, so there is no separate security or conduct file.
- [~] Adoption: five good-first-issue tasks are written in docs/good-first-issues.md. The GitHub labels and issues are not created (that needs a decision to publish).

## Review follow-ups: codework (done in this pass)
- [x] crates/tpt-civil-cli: shared flags (--format, --out, --standards, --input, --as-of, --explain), output and exit codes. All nine CLIs use it, and their duplicate argument parsers are gone.
- [x] --as-of DATE on every app. Default is today (UTC). Fixing it makes reports reproducible and sets the date the stale-rate warnings are measured from.
- [x] --input FILE on every app (TOML). Missing keys take the reference values, unknown keys are an error, and a list in the file replaces the reference list. Bridge takes flags on top of its file. Tests per app.
- [x] Starter templates in apps/tpt-civil-<app>/data/input-template.toml. Each one is tested to reproduce the reference model exactly. `civil new APP` prints them.
- [x] Linear geometry shared by road and tunnel (tpt-civil-linear::input): the same constructors and cross-checks as the reference, so a file cannot skip them.
- [x] Retaining-wall report shows the optional inputs (slope, water table, batter) on an "Options:" line when used. Reference output unchanged; golden tests pass.
- [x] tools/tpt-civil (binary `civil`): `profile check` (missing values, missing sources, placeholders, review dates, `--app`, `--as-of`, `--strict`), `new APP`, `init-region`, `diff`, `apps`.
- [x] `--explain`: lists the standards values a run read, with unit, source, clause and review date, on stderr. Only values actually read are listed (the model records its reads).
- [x] `civil diff A.json B.json`: changed, added and removed values by path; exits 1 when anything changed.
- [x] Review-date policy: a review date more than 12 months old is an error in `profile check`; no review date is a warning. CI runs the check on every bundled profile.
- [x] examples/: one input per app, retaining-wall inputs, and reference reports for all nine apps, generated with --as-of 2026-12-23. examples/README.md indexes them.
- [x] README: quick start with commands run locally, inputs table, helper tool, server, layout.
- [x] CI: lint and licence/advisory checks on Linux; tests on Linux, Windows and macOS; weekly scheduled run; bundled profiles checked. Written, not yet run on GitHub.
- [x] .github/dependabot.yml (cargo weekly, actions monthly).
- [x] .github/workflows/release.yml: on a v* tag, tests, builds the binaries for the three platforms and attaches .tar.gz files to a GitHub Release. Written, not yet run.

## Review follow-ups: still open
- [x] --explain gives the formula for each derived number, with the inputs substituted in, after the standards values. Every app names its steps (`Formula` in tpt-civil-standards); the reports and golden files are unchanged.
- [x] Server: JSON inputs for every app, and a web form built from a schema. `GET /api/inputs?app=ID` returns the app's input template as JSON (the schema). `POST /api/report` takes the same keys as `inputs`, converts them to TOML and reads them with the app's own input parser, so range checks and unknown-key errors apply. The page builds its form from the template; the hard-coded wall form is gone. A test checks that each template reproduces the reference numbers. Not yet checked in a real browser: the form was written and syntax-checked, and the endpoints were exercised with curl.
- [x] --sweep: `civil sweep` varies one scalar input (dotted TOML key) over an evenly spaced range, runs the app's binary for each value, and lists the Pareto set over the JSON-path objectives you name (min or max). Failed runs are listed and left out of the set. It lives in the `civil` tool, not in each app, so it works for all nine apps; no app's own CLI changed. The front comes from tpt-civil-core's `pareto_front`.
- [x] Audit unwrap/expect in non-test code. The first audit found 7 production sites (test modules and tests/ excluded); they were converted to typed errors, and the re-run above finds 0.
- [x] Golden-output diff (now a check on push to master, with no PR comment; see Platform review 3): tools/regenerate-examples.sh regenerates examples/output; .github/workflows/reports.yml fails when the diff is non-empty. Originally written as a PR comment and fails the check when anything changed. Written, not yet run on GitHub (see the Verify item).
- [x] CONTRIBUTING.md with checklists for adding an app and adding a region.
- [x] Sample site data for the tunnel: examples/site/tunnel-ground.csv and tunnel-survey.csv. Both reproduce the reference report exactly. Road takes no site file (it has no --ground option), so there is no road sample.
- [x] civil init-region: --tax-label is now required (the label is printed on every BOQ, so the generic placeholder must not ship by accident).
- [~] Engineering placeholder review: desk check done 2026-12-24 (docs/engineering-placeholders.md, "Review pass"). All 117 values match the profiles. Culvert inlet control is now labelled as a simplified weir/orifice model (numbers unchanged). Open: replacing it with the HDS-5 form 2 equation (HW_i/D = K (Ku Q/(A D^0.5))^M, Ku 1.811 SI, K and M per shape from Table 17) needs the table values from an engineer; drainage IDF to be replaced with HIRDS v4 or council IDF (check its CC-BY-NC licence); the clauses listed as not checked need an engineer. No value is marked reviewed.
- [x] Engineer handover: defaults stay in place; reports show "engineering values: N of M reviewed" (standards crate `review_warnings`, used by all nine apps). Engineers supply a profile with `--standards` or the web page profile box. Process in docs/engineer-review.md. Golden JSON and examples regenerated (one added line each; the design basis changed where the culvert clauses changed).
- [ ] Verify on GitHub: CI passed at 63569bd. Still not run: the weekly schedule (review-dates and CI), the Report diff workflow (now runs on push to master, see Platform review 3), and the release workflow (needs a v* tag). The Pages fix (c9b4c06) is on origin/master; whether its Pages run passed was not checked.

## Phase 0: Rust scaffold and policy
- [x] Confirm licence reading (spec 2.2): exclude Apache-2.0-only, keep MIT and dual MIT/Apache. Adopted, with Unicode-3.0 and BSL-1.0 added (needed by the tree). Owner to confirm.
- [x] Decide units approach: plain f64 with unit suffixes, no uom (spec 4.3 records the decision)
- [x] Create Cargo workspace (Cargo.toml) with members under crates/ and apps/
- [x] Add rust-toolchain.toml (pinned to 1.97.1)
- [x] Add deny.toml: allow list from spec 2.2 (plus the two additions in spec 2.2), deny unknown registries and git sources
- [x] Add .gitignore for target/ (node_modules/ was never tracked; the ignore entry stays)
- [x] Run cargo deny check and cargo audit on the workspace; both pass. cargo audit used a separate advisory DB path because the default cache under ~/.cargo was not a git repo.
- [x] Set up CI: .github/workflows/ci.yml (fmt, clippy, test, deny, audit). Ran green on GitHub at 63569bd: check, wasm, and tests on Ubuntu, Windows and macOS.
- [x] crates/tpt-civil-core: AssetModel trait, typed ValidationError (thiserror), validation helpers
- [x] crates/tpt-civil-core: ParetoFront ported from the prototype, with tests
- [x] crates/tpt-civil-standards: StandardsSet and provenance type (value, unit, source, clause, date_checked)
- [x] crates/tpt-civil-boq: BOQ line, totals, rate catalogue trait
- [x] crates/tpt-civil-output: CSV writer; golden-output test helper
- [x] Golden-output harness: reference JSON per asset, regenerated only with TPT_UPDATE_GOLDEN=1

## Phase 1: Retaining walls
- [x] JavaScript prototype: inputs, geometry rules, derived quantities, BOQ, standards, tests (reference only; now deleted)
- [x] Port RetainingWall inputs (wall_type, height_m, length_m, surcharge_kpa) to Rust with range rejection (spec 5.2). 99 m is rejected.
- [x] Port geometry rules (cantilever and gravity) with tests for minimum thicknesses
- [x] Port derived quantities with hand-calculated test values
- [x] Port BOQ (five lines, totals, cost per m² face)
- [x] nz_retaining_wall standards file (TOML) with provenance fields (apps/tpt-civil-retaining-wall/data/nz_retaining_wall.toml)
- [x] Golden comparison against the JavaScript prototype over an input grid (spec 5.9): 400 cases, all match to 1e-9
- [x] Delete the JavaScript prototype (packages/, apps/ JS, tests/, package.json, package-lock.json, node_modules). ModuleManager is in git history at b8fd494 and is not ported (spec 4.4).
- [x] apps/tpt-civil-retaining-wall binary: CLI, e.g. retaining-wall --type cantilever --height 3 --length 30 --format json
- [x] XLSX BOQ output. rust_xlsxwriter was rejected: its zip dependency enables zopfli (Apache-2.0 alone). Written by a dependency-free writer in tpt-civil-output. Checked with unzip -t; not yet opened in Excel.
- [x] PDF report with caveat and not-checked list on page 1. Dependency-free text writer in tpt-civil-output; no licence question arises.
- [x] DXF cross-section of the wall profile (schematic, metres)
- [x] nz_retaining_wall values: no engineer review is required (owner decision). Values stay marked "project assumption" with date_checked empty, and reports keep the "Not checked" list.
- [x] Retaining-wall rates: rough plausible 2026 NZD figures, used as-is (owner decision). Not a price source; date_checked stays empty, so the stale-rate warning still shows.
- [x] Stale-rate warning in report when date_checked is empty or over 12 months old
- [x] Sloping backfill (0 to 20 deg, Rankine, below the friction angle), groundwater (static water thrust from a water table depth; submerged soil weight), and cantilever front batter (0 to 10% of height). All optional, default off, so the reference results are unchanged. Not checked: seepage, uplift, wall friction, and batter effect on face area and formwork.

## Phase 2: Linear package and roads
- [x] crates/tpt-civil-linear: horizontal alignment (tangents, curves, chainage)
- [x] crates/tpt-civil-linear: vertical profile (grades, vertical curves)
- [x] crates/tpt-civil-linear: cross-section templates, variable along chainage
- [x] crates/tpt-civil-linear: quantities per chainage interval (average end area)
- [x] apps/tpt-civil-road: pavement layers (subbase, base, asphalt) with thicknesses (range-checked)
- [x] apps/tpt-civil-road: earthworks cut and fill from existing and design surfaces (level-ground sections)
- [x] apps/tpt-civil-road: drainage allowance (table drains both sides, subsoil drains); no sizing yet
- [x] apps/tpt-civil-road: BOQ, report, golden output for a 2 km rural road (synthetic reference data; text, json, csv; no pdf yet)
- [x] Decide whether linear chainage is the shared basis for bridges and tunnels: yes. tpt-civil-linear chainage is the basis; bridges and tunnels reuse it.

## Phase 3: Bridges
- [x] apps/tpt-civil-bridge: span arrangement (spans, total length, skew; per-type span ranges)
- [x] apps/tpt-civil-bridge: superstructure types (slab, beam, box girder, truss, arch, cable-stayed); concept factors only, arch ribs and pylons not quantified
- [x] apps/tpt-civil-bridge: substructure (piers, abutments, foundations: piles or pads)
- [x] apps/tpt-civil-bridge: bearings and expansion joints
- [x] Loading basis (NZTA Bridge Manual, AS 5100, Eurocode) as standards files: reference only, no values entered; loads do not yet drive quantities
- [x] Composite asset: superstructure, substructure, bearings composed in dependency order (plain functions, spec 4.4)
- [x] BOQ, report, golden output for a 3-span beam bridge (synthetic reference data)
- [x] Freeze tpt-civil-core API after this phase (owner decision, accepted): frozen at commit 17740fb; tpt-civil-core unchanged since Phase 0. Changes now need a release note.

## Phase 4: Stormwater, wastewater and water supply
- [x] crates/tpt-civil-network: nodes, links, graph model (tree routing, upstream accumulation, cycle and fall checks)
- [x] Pipe sizing: Manning full-bore for gravity; Hazen-Williams headloss, velocity and gradient for pressure mains (tpt-civil-network hydraulics)
- [x] apps/tpt-civil-drainage: catchment area, runoff (rational method), pipe network, detention pond (rational storage method)
- [x] apps/tpt-civil-water-supply: pipelines (tree from reservoir), reservoir storage, pump station (head from largest downstream deficit, power)
- [x] Share the network model between drainage and water supply: tpt-civil-network holds the converging Network (drainage) and the outward Tree (water)
- [x] BOQ, report, golden output for each app: drainage and water supply done (synthetic reference)
- [~] Water supply: built: pump selection from candidate curves (curve points in the input; synthetic in the reference), PRV reduction per node, fire flow check at one node at a time, population demand helper. Placeholder values: fire flow, minimum fire residual, per-capita use. Still open: real pump curves, pressure zone design, peak factor and demand from site data. Values are listed in docs/engineering-placeholders.md.

## Phase 5: Culverts, weirs and dams
- [x] apps/tpt-civil-dam-culvert: culvert (single barrel sized by inlet and outlet control headwater)
- [x] apps/tpt-civil-dam-culvert: weir (Francis crest length at design head)
- [x] apps/tpt-civil-dam-culvert: dam (lumped volume, trapezoidal embankment, spillway head from design flood)
- [~] Flow and headwater rules as standards files with references: coefficients are in the file but flagged as project assumptions; check against HDS-5, Francis and NZ dam guidelines. All values are listed in docs/engineering-placeholders.md (still unchecked).
- [x] BOQ, report, golden output per asset (synthetic reference)

## Phase 6: Tunnels
- [x] apps/tpt-civil-tunnel: alignment and grade line on tpt-civil-linear
- [x] Cross-section: circular and horseshoe; lining thickness from a span rule (placeholder rule)
- [x] Bored vs cut-and-cover option by cover depth, with all-bored and all-cut-and-cover comparison
- [x] Excavation volume and lining quantities: totals by method and option; per-chainage table exported in the JSON design block (stations) and covered by a test
- [x] BOQ, report, golden output (synthetic reference)

## Phase 7: Ports, wharves and airfield pavements
- [x] apps/tpt-civil-port: wharf deck, pile grid, fender units, in-situ dredging (concept)
- [x] apps/tpt-civil-airfield: runway and taxiway pavement, layers from the shared tpt-civil-pavement crate (extracted from road)
- [~] Airfield pavement design rules as a standards file: class thicknesses are PLACEHOLDERS. Each surface now takes a subgrade CBR and annual movements, which scale the thicknesses by a placeholder rule (factor 1.0 at CBR 5 and 5 000 movements). No cited design method yet (see docs/engineering-placeholders.md)
- [x] BOQ, report, golden output per app (synthetic reference)

## Cross-cutting (any phase)
- [x] crates/tpt-civil-output: PDF report writer (licence checked: no dependency). Text only, no images or tables yet.
- [x] crates/tpt-civil-output: DXF writer (hand-written R2000 subset; no dependency)
- [x] crates/tpt-civil-server: HTTP API, JSON in and out. Standard library only (no axum: its sync_wrapper dependency is Apache-2.0 only, which spec 2.2 forbids). Fixed limits: 8 KiB head, 1 MiB body, 10 s read timeout. Local by default (127.0.0.1), no login. Every app takes JSON inputs (the same keys as its input file), and the web page is built from each app's input template.
- [x] Web GUI for the server: plain HTML and JavaScript page (crates/tpt-civil-server/static), no framework, no new dependencies
- [x] crates/tpt-civil-gis: site-context adapter reading chainage and survey CSV files (no network calls); used by the tunnel CLI (--ground, --survey)
- [x] Versioned generic project file (JSON with schema; crates/tpt-civil-project, format version 1)
- [x] Rate and standards update process (docs/standards-update.md; owner names to be filled in)
- [x] Region-neutral: no app is tied to one country. Each app reads a standards profile (--standards FILE); currency and tax label come from the profile; reference-nz is one profile. See docs/regions.md
- [x] Generic placeholder profile per app (region GEN, currency CUR): apps/tpt-civil-<app>/data/generic-si.toml, same keys as the reference. Labelled not a design basis or price. Rate keys are now currency-neutral (rate_*_per_m3, no _nzd). Covered by a test that runs every app with its generic profile.
- [ ] Region profiles for a second (Australia) and third (UK) region: decided; values still need sources. US customary units not supported (SI only)
- [x] Concept-level caveat text reviewed once per release: process in docs/release-checklist.md (step 1). First review happens at the next release.
- [x] Building designer: out of scope for this repo. Done in another repo; it consumes tpt-civil-core there.
- [x] Crate naming and docs: every crate, app and tool is named tpt-civil-* (directory and package; the binaries keep their short names, so commands are unchanged). Each has README.md, CHANGELOG.md, keywords and categories. Imports changed from civil_* to tpt_civil_*; the other repo that consumes civil-core needs the same change.

## Open questions (spec 12)
- [x] Confirm licence reading (Apache-2.0-only excluded). Owner confirmed: keep Unicode-3.0 and BSL-1.0 and the Zlib allowance.
- [x] Units: uom or newtypes. Decided: plain f64 with unit suffixes (spec 4.3). Owner confirmed.
- [x] NZ rates source: rough plausible rates for now (owner decision). A dated base set with the Stats NZ construction price index can replace them later.
- [x] Second region: Australia. Third region: UK (values still to source, see cross-cutting).
- [x] CLI first: the CLI is the reference interface; the web GUI is a thin wrapper and gets no new features unless asked.
- [x] DXF only for drawings; the PDF stays a text report.
- [x] First user: estimator.
