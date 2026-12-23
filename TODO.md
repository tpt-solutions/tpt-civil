# TODO: tpt-civil (Rust)

Status key: [x] done, [~] partly done, [ ] not started.
Reference: spec.txt (version 2).
Note: the JavaScript prototype was deleted at the end of Phase 1 (last present at commit b8fd494).

## Phase 0: Rust scaffold and policy
- [x] Confirm licence reading (spec 2.2): exclude Apache-2.0-only, keep MIT and dual MIT/Apache. Adopted, with Unicode-3.0 and BSL-1.0 added (needed by the tree). Owner to confirm.
- [x] Decide units approach: plain f64 with unit suffixes, no uom (spec 4.3 records the decision)
- [x] Create Cargo workspace (Cargo.toml) with members under crates/ and apps/
- [x] Add rust-toolchain.toml (pinned to 1.97.1)
- [x] Add deny.toml: allow list from spec 2.2 (plus the two additions in spec 2.2), deny unknown registries and git sources
- [x] Add .gitignore for target/ (node_modules/ was never tracked; the ignore entry stays)
- [x] Run cargo deny check and cargo audit on the workspace; both pass. cargo audit used a separate advisory DB path because the default cache under ~/.cargo was not a git repo.
- [~] Set up CI: .github/workflows/ci.yml written (fmt, clippy, test, deny, audit). Not yet run on GitHub; the commands pass locally.
- [x] crates/civil-core: AssetModel trait, typed ValidationError (thiserror), validation helpers
- [x] crates/civil-core: ParetoFront ported from the prototype, with tests
- [x] crates/civil-standards: StandardsSet and provenance type (value, unit, source, clause, date_checked)
- [x] crates/civil-boq: BOQ line, totals, rate catalogue trait
- [x] crates/civil-output: CSV writer; golden-output test helper
- [x] Golden-output harness: reference JSON per asset, regenerated only with TPT_UPDATE_GOLDEN=1

## Phase 1: Retaining walls
- [x] JavaScript prototype: inputs, geometry rules, derived quantities, BOQ, standards, tests (reference only; now deleted)
- [x] Port RetainingWall inputs (wall_type, height_m, length_m, surcharge_kpa) to Rust with range rejection (spec 5.2). 99 m is rejected.
- [x] Port geometry rules (cantilever and gravity) with tests for minimum thicknesses
- [x] Port derived quantities with hand-calculated test values
- [x] Port BOQ (five lines, totals, cost per m² face)
- [x] nz_retaining_wall standards file (TOML) with provenance fields (apps/retaining-wall/data/nz_retaining_wall.toml)
- [x] Golden comparison against the JavaScript prototype over an input grid (spec 5.9): 400 cases, all match to 1e-9
- [x] Delete the JavaScript prototype (packages/, apps/ JS, tests/, package.json, package-lock.json, node_modules). ModuleManager is in git history at b8fd494 and is not ported (spec 4.4).
- [x] apps/retaining-wall binary: CLI, e.g. retaining-wall --type cantilever --height 3 --length 30 --format json
- [x] XLSX BOQ output. rust_xlsxwriter was rejected: its zip dependency enables zopfli (Apache-2.0 alone). Written by a dependency-free writer in civil-output. Checked with unzip -t; not yet opened in Excel.
- [x] PDF report with caveat and not-checked list on page 1. Dependency-free text writer in civil-output; no licence question arises.
- [x] DXF cross-section of the wall profile (schematic, metres)
- [ ] Review nz_retaining_wall values against NZS 3101, AS/NZS 1170, NZS 4203; set date_checked. Needs the codes and an engineer's review; not done here.
- [ ] Replace placeholder rates with a dated source; set date_checked. Source decided: escalate a dated base set with a public cost index (Stats NZ construction price index). Base rates still to be entered and checked.
- [x] Stale-rate warning in report when date_checked is empty or over 12 months old
- [x] Sloping backfill (0 to 20 deg, Rankine, below the friction angle), groundwater (static water thrust from a water table depth; submerged soil weight), and cantilever front batter (0 to 10% of height). All optional, default off, so the reference results are unchanged. Not checked: seepage, uplift, wall friction, and batter effect on face area and formwork.

## Phase 2: Linear package and roads
- [x] crates/civil-linear: horizontal alignment (tangents, curves, chainage)
- [x] crates/civil-linear: vertical profile (grades, vertical curves)
- [x] crates/civil-linear: cross-section templates, variable along chainage
- [x] crates/civil-linear: quantities per chainage interval (average end area)
- [x] apps/road: pavement layers (subbase, base, asphalt) with thicknesses (range-checked)
- [x] apps/road: earthworks cut and fill from existing and design surfaces (level-ground sections)
- [x] apps/road: drainage allowance (table drains both sides, subsoil drains); no sizing yet
- [x] apps/road: BOQ, report, golden output for a 2 km rural road (synthetic reference data; text, json, csv; no pdf yet)
- [x] Decide whether linear chainage is the shared basis for bridges and tunnels: yes. civil-linear chainage is the basis; bridges and tunnels reuse it.

## Phase 3: Bridges
- [x] apps/bridge: span arrangement (spans, total length, skew; per-type span ranges)
- [x] apps/bridge: superstructure types (slab, beam, box girder, truss, arch, cable-stayed); concept factors only, arch ribs and pylons not quantified
- [x] apps/bridge: substructure (piers, abutments, foundations: piles or pads)
- [x] apps/bridge: bearings and expansion joints
- [x] Loading basis (NZTA Bridge Manual, AS 5100, Eurocode) as standards files: reference only, no values entered; loads do not yet drive quantities
- [x] Composite asset: superstructure, substructure, bearings composed in dependency order (plain functions, spec 4.4)
- [x] BOQ, report, golden output for a 3-span beam bridge (synthetic reference data)
- [x] Freeze civil-core API after this phase (owner decision, accepted): frozen at commit 17740fb; civil-core unchanged since Phase 0. Changes now need a release note.

## Phase 4: Stormwater, wastewater and water supply
- [x] crates/civil-network: nodes, links, graph model (tree routing, upstream accumulation, cycle and fall checks)
- [x] Pipe sizing: Manning full-bore for gravity; Hazen-Williams headloss, velocity and gradient for pressure mains (civil-network hydraulics)
- [x] apps/drainage: catchment area, runoff (rational method), pipe network, detention pond (rational storage method)
- [x] apps/water-supply: pipelines (tree from reservoir), reservoir storage, pump station (head from largest downstream deficit, power)
- [x] Share the network model between drainage and water supply: civil-network holds the converging Network (drainage) and the outward Tree (water)
- [x] BOQ, report, golden output for each app: drainage and water supply done (synthetic reference)
- [~] Water supply: built: pump selection from candidate curves (curve points in the input; synthetic in the reference), PRV reduction per node, fire flow check at one node at a time, population demand helper. Placeholder values: fire flow, minimum fire residual, per-capita use. Still open: real pump curves, pressure zone design, peak factor and demand from site data.

## Phase 5: Culverts, weirs and dams
- [x] apps/dam-culvert: culvert (single barrel sized by inlet and outlet control headwater)
- [x] apps/dam-culvert: weir (Francis crest length at design head)
- [x] apps/dam-culvert: dam (lumped volume, trapezoidal embankment, spillway head from design flood)
- [~] Flow and headwater rules as standards files with references: coefficients are in the file but flagged as project assumptions; check against HDS-5, Francis and NZ dam guidelines
- [x] BOQ, report, golden output per asset (synthetic reference)

## Phase 6: Tunnels
- [x] apps/tunnel: alignment and grade line on civil-linear
- [x] Cross-section: circular and horseshoe; lining thickness from a span rule (placeholder rule)
- [x] Bored vs cut-and-cover option by cover depth, with all-bored and all-cut-and-cover comparison
- [x] Excavation volume and lining quantities: totals by method and option; per-chainage table exported in the JSON design block (stations) and covered by a test
- [x] BOQ, report, golden output (synthetic reference)

## Phase 7: Ports, wharves and airfield pavements
- [x] apps/port: wharf deck, pile grid, fender units, in-situ dredging (concept)
- [x] apps/airfield: runway and taxiway pavement, layers from the shared civil-pavement crate (extracted from road)
- [~] Airfield pavement design rules as a standards file: class thicknesses are PLACEHOLDERS, no CBR, traffic or cited design method yet
- [x] BOQ, report, golden output per app (synthetic reference)

## Cross-cutting (any phase)
- [x] crates/civil-output: PDF report writer (licence checked: no dependency). Text only, no images or tables yet.
- [x] crates/civil-output: DXF writer (hand-written R2000 subset; no dependency)
- [x] crates/civil-server: HTTP API, JSON in and out. Standard library only (no axum: its sync_wrapper dependency is Apache-2.0 only, which spec 2.2 forbids). Fixed limits: 8 KiB head, 1 MiB body, 10 s read timeout. Local by default (127.0.0.1), no login. Only the retaining wall takes JSON inputs today; other apps run their reference model.
- [x] Web GUI for the server: plain HTML and JavaScript page (crates/civil-server/static), no framework, no new dependencies
- [x] crates/civil-gis: site-context adapter reading chainage and survey CSV files (no network calls); used by the tunnel CLI (--ground, --survey)
- [x] Versioned generic project file (JSON with schema; crates/civil-project, format version 1)
- [x] Rate and standards update process (docs/standards-update.md; owner names to be filled in)
- [x] Region-neutral: no app is tied to one country. Each app reads a standards profile (--standards FILE); currency and tax label come from the profile; reference-nz is one profile. See docs/regions.md
- [x] Generic placeholder profile per app (region GEN, currency CUR): apps/<app>/data/generic-si.toml, same keys as the reference. Labelled not a design basis or price. Rate keys are now currency-neutral (rate_*_per_m3, no _nzd). Covered by a test that runs every app with its generic profile.
- [ ] Region profiles for a second (Australia) and third (UK) region: decided; values still need sources. US customary units not supported (SI only)
- [x] Concept-level caveat text reviewed once per release: process in docs/release-checklist.md (step 1). First review happens at the next release.
- [x] Building designer: out of scope for this repo. Done in another repo; it consumes civil-core there.

## Open questions (spec 12)
- [x] Confirm licence reading (Apache-2.0-only excluded). Owner confirmed: keep Unicode-3.0 and BSL-1.0 and the Zlib allowance.
- [x] Units: uom or newtypes. Decided: plain f64 with unit suffixes (spec 4.3). Owner confirmed.
- [x] NZ rates source: public cost index (Stats NZ construction price index) for escalation of a dated base set. Base rates still to enter (Phase 1).
- [x] Second region: Australia. Third region: UK (values still to source, see cross-cutting).
- [x] CLI first: the CLI is the reference interface; the web GUI is a thin wrapper and gets no new features unless asked.
- [x] DXF only for drawings; the PDF stays a text report.
- [x] First user: estimator.
