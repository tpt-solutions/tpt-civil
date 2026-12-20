# TODO: tpt-civil (Rust)

Status key: [x] done, [~] partly done, [ ] not started.
Reference: spec.txt (version 2).
Note: the JavaScript prototype in this repo is reference material for the port and is deleted at the end of Phase 1.

## Phase 0: Rust scaffold and policy
- [ ] Confirm licence reading (spec 2.2): exclude Apache-2.0-only, keep MIT and dual MIT/Apache
- [ ] Decide units approach: uom or newtypes (spec 4.3); record the decision in spec
- [ ] Create Cargo workspace (Cargo.toml) with members under crates/ and apps/
- [ ] Add rust-toolchain.toml (pin the stable version in use: 1.97.1)
- [ ] Add deny.toml: allow list from spec 2.2, deny unknown registries and git sources
- [ ] Add .gitignore for target/ (remove node_modules/ from tracking)
- [ ] Run cargo deny check and cargo audit on an empty workspace; both pass
- [ ] Set up CI: cargo fmt --check, cargo clippy -D warnings, cargo test, cargo deny check, cargo audit
- [ ] crates/civil-core: AssetModel trait, typed ValidationError (thiserror), validation helpers
- [ ] crates/civil-core: ParetoFront ported from the prototype, with tests
- [ ] crates/civil-standards: StandardsSet and provenance type (value, unit, source, clause, date_checked)
- [ ] crates/civil-boq: BOQ line, totals, rate catalogue trait
- [ ] crates/civil-output: CSV writer; golden-output test helper
- [ ] Golden-output harness: reference JSON per asset, regenerated only by explicit command

## Phase 1: Retaining walls
- [x] JavaScript prototype: inputs, geometry rules, derived quantities, BOQ, standards, tests (reference only)
- [ ] Port RetainingWall inputs (wall_type, height_m, length_m, surcharge_kpa) to Rust with range rejection (spec 5.2)
- [ ] Port geometry rules (cantilever and gravity) with tests for minimum thicknesses
- [ ] Port derived quantities with hand-calculated test values
- [ ] Port BOQ (five lines, totals, cost per m² face)
- [ ] nz_retaining_wall standards file (TOML) with provenance fields
- [ ] Golden comparison against the JavaScript prototype over an input grid (spec 5.9); must match
- [ ] Delete the JavaScript prototype (packages/, apps/, tests/, package.json, package-lock.json, node_modules)
- [ ] apps/retaining-wall binary: CLI, e.g. retaining-wall --type cantilever --height 3 --length 30 --format json
- [ ] XLSX BOQ output (rust_xlsxwriter; confirm licence passes cargo-deny first)
- [ ] PDF report with caveat and not-checked list on page 1 (confirm crate licence first)
- [ ] DXF cross-section of the wall profile
- [ ] Review nz_retaining_wall values against NZS 3101, AS/NZS 1170, NZS 4203; set date_checked
- [ ] Replace placeholder rates with a dated source; set date_checked
- [ ] Stale-rate warning in report when date_checked is over 12 months old
- [ ] Optional later: sloping backfill and batter; groundwater load option

## Phase 2: Linear package and roads
- [ ] crates/civil-linear: horizontal alignment (tangents, curves, chainage)
- [ ] crates/civil-linear: vertical profile (grades, vertical curves)
- [ ] crates/civil-linear: cross-section templates, variable along chainage
- [ ] crates/civil-linear: quantities per chainage interval
- [ ] apps/road: pavement layers (subbase, base, asphalt) with thicknesses
- [ ] apps/road: earthworks cut and fill from existing and design surfaces
- [ ] apps/road: drainage allowance (kerb, channel, subsoil)
- [ ] apps/road: BOQ, report, golden output for a 2 km rural road
- [ ] Decide whether linear chainage is the shared basis for bridges and tunnels

## Phase 3: Bridges
- [ ] apps/bridge: span arrangement (spans, total length, skew)
- [ ] apps/bridge: superstructure types (slab, beam, box girder, truss, arch, cable-stayed)
- [ ] apps/bridge: substructure (piers, abutments, foundations: piles or pads)
- [ ] apps/bridge: bearings and expansion joints
- [ ] Loading basis (NZTA Bridge Manual, AS 5100, Eurocode) as standards files
- [ ] Composite asset: superstructure, substructure, bearings composed in dependency order
- [ ] BOQ, report, golden output for a 3-span beam bridge
- [ ] Freeze civil-core API after this phase

## Phase 4: Stormwater, wastewater and water supply
- [ ] crates/civil-network: nodes, links, graph model
- [ ] Pipe sizing: Manning's equation (gravity), Hazen-Williams (pressure)
- [ ] apps/drainage: catchment area, runoff (rational method), pipe network, detention pond
- [ ] apps/water-supply: pipelines, reservoir, pump station
- [ ] Share the network model between drainage and water supply
- [ ] BOQ, report, golden output for each app

## Phase 5: Culverts, weirs and dams
- [ ] apps/dam-culvert: culvert (linear, sized by flow and headwater)
- [ ] apps/dam-culvert: weir (crest length, height, freeboard)
- [ ] apps/dam-culvert: dam (lumped volume, embankment profile, spillway)
- [ ] Flow and headwater rules as standards files with references
- [ ] BOQ, report, golden output per asset

## Phase 6: Tunnels
- [ ] apps/tunnel: alignment on civil-linear
- [ ] Cross-section: circular and horseshoe, lining thickness
- [ ] Bored vs cut-and-cover option
- [ ] Excavation volume and lining quantities per chainage
- [ ] BOQ, report, golden output

## Phase 7: Ports, wharves and airfield pavements
- [ ] apps/port: wharf deck, piles, fenders, dredging volume
- [ ] apps/airfield: runway and taxiway pavement (reuse road pavement layers)
- [ ] Airfield pavement design rules as a standards file
- [ ] BOQ, report, golden output per app

## Cross-cutting (any phase)
- [ ] crates/civil-output: PDF report writer (licence checked)
- [ ] crates/civil-output: DXF writer (licence checked or hand-written)
- [ ] crates/civil-server: HTTP API (axum), JSON in and out
- [ ] Web GUI for the server (decide framework; licence checked)
- [ ] crates/civil-gis: optional site-context adapter (no network calls in core crates)
- [ ] Versioned generic project file (JSON with schema)
- [ ] Rate and standards update process (owner, sources, date_checked)
- [ ] Concept-level caveat text reviewed once per release
- [ ] Optional: building designer consumes civil-core (low priority)

## Open questions (spec 12)
- [ ] Confirm licence reading (Apache-2.0-only excluded)
- [ ] Units: uom or newtypes
- [ ] NZ rates source
- [ ] Second region: Australia or UK
- [ ] CLI first or web GUI first
- [ ] DXF only or also PDF drawing sheets
- [ ] First user: designer, estimator or student
