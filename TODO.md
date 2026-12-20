# TODO: tpt-civil

Status key: [x] done, [~] partly done, [ ] not started.
Reference: spec.txt.

## Phase 0: Scaffold and core extraction
- [x] npm workspaces layout (packages/*, apps/*)
- [x] Root package.json, .gitignore, README.md
- [x] Git repository initialised
- [x] packages/core: AssetModel base (validation, clamping, update, context)
- [x] packages/core: ModuleManager carried over, tests passing
- [x] packages/core: ParetoFront carried over, tests passing
- [ ] packages/core: MaterialsRegistry, pluggable rate catalogue (replaces building-specific version)
- [ ] packages/core: StandardsRegistry, generic structure (region, standards object, provenance)
- [ ] packages/core: RequestValidation generalised for asset types
- [ ] packages/output: BOQ generator (generic line items, totals)
- [ ] packages/output: ReportGenerator (PDF and Excel) with "concept-level" caveat block
- [ ] packages/output: TabularExport (CSV and XLSX)
- [ ] Golden-fixture harness (reference asset per domain, expected outputs)
- [ ] Decide: rewrite project file format around AssetModel (versioned JSON + schema)

## Phase 1: Retaining walls
- [x] RetainingWallModel: inputs, validation, geometry rules (cantilever, gravity)
- [x] Derived quantities: concrete, rebar, formwork, excavation, drainage, earth thrust
- [x] Indicative NZ BOQ (five lines, total, cost per m² face)
- [x] standards-nz.js with clause references to check against
- [x] Unit tests (26 passing across core and retaining wall)
- [ ] Review standards-nz.js values against NZS 3101 / AS/NZS 1170 / NZS 4203
- [ ] Replace placeholder rates with a dated source (BCI or company data)
- [ ] Add sloping backfill and batter option
- [ ] Add groundwater (hydrostatic) load option
- [ ] Golden fixture for a reference wall
- [ ] CLI: `npm run retaining-wall -- --height 3 --length 30 --type cantilever`
- [ ] DXF cross-section export of the wall profile
- [ ] Report: PDF with caveats and "not checked" list
- [ ] Minimal web GUI (after server-kit exists) or defer

## Phase 2: Linear package and roads
- [ ] packages/linear: horizontal alignment (tangents, curves, chainage)
- [ ] packages/linear: vertical profile (grades, vertical curves)
- [ ] packages/linear: cross-section templates, variable along chainage
- [ ] packages/linear: quantities per chainage interval
- [ ] apps/road: pavement layers (subbase, base, asphalt) with thicknesses
- [ ] apps/road: earthworks cut and fill from existing and design surfaces
- [ ] apps/road: drainage allowance (kerb, channel, subsoil)
- [ ] apps/road: BOQ, report, and golden fixture for a 2 km rural road
- [ ] Decide: is the linear package's chainage the shared basis for bridges and tunnels?

## Phase 3: Bridges
- [ ] apps/bridge: span arrangement (spans[], total length, skew)
- [ ] apps/bridge: superstructure types (slab, beam, box girder, truss, arch, cable-stayed)
- [ ] apps/bridge: substructure (piers, abutments, foundations: piles or pads)
- [ ] apps/bridge: bearings and expansion joints
- [ ] Loading basis (NZTA Bridge Manual, AS 5100, Eurocode) as standards objects
- [ ] Sub-asset use of ModuleManager (superstructure, substructure, bearings)
- [ ] BOQ, report, golden fixture for a 3-span beam bridge
- [ ] Freeze core API after this phase (see spec 10, Premature abstraction)

## Phase 4: Stormwater, wastewater and water supply
- [ ] packages/network: nodes, links, graph model
- [ ] Pipe sizing (Manning's equation for gravity, Hazen-Williams for pressure)
- [ ] apps/drainage: catchment area, runoff (rational method), pipe network, detention pond
- [ ] apps/water-supply: pipelines, reservoir, pump station
- [ ] Share the network model between drainage and water supply
- [ ] BOQ, report, golden fixture for each app

## Phase 5: Culverts, weirs and dams
- [ ] apps/dam-culvert: culvert (linear, sized by flow and headwater)
- [ ] apps/dam-culvert: weir (crest length, height, freeboard)
- [ ] apps/dam-culvert: dam (lumped volume, embankment profile, spillway)
- [ ] Flow and headwater rules as standards objects with references
- [ ] BOQ, report, golden fixture per asset

## Phase 6: Tunnels
- [ ] apps/tunnel: alignment on packages/linear
- [ ] Cross-section: circular and horseshoe, lining thickness
- [ ] Bored vs cut-and-cover option
- [ ] Excavation volume and lining quantities per chainage
- [ ] BOQ, report, golden fixture

## Phase 7: Ports, wharves and airfield pavements
- [ ] apps/port: wharf deck, piles, fenders, dredging volume
- [ ] apps/airfield: runway and taxiway pavement (reuse road pavement layers)
- [ ] Airfield pavement design rule set as a standards object
- [ ] BOQ, report, golden fixture per app

## Cross-cutting (any phase)
- [ ] server-kit: HTTP API for asset models (JSON in, JSON out)
- [ ] server-kit: GUI shell with per-domain panels
- [ ] viewer: 3D viewer for linear and vertical assets
- [ ] GIS context loader (adapter, optional, no network in core)
- [ ] Rate and standards update process (dates, sources, owner)
- [ ] Caveat text on every output, reviewed once per release
- [ ] Optional: building designer consumes packages/core (low priority)

## Open questions (from spec 11)
- [ ] Choose the NZ rates source
- [ ] Choose the second region (Australia or UK)
- [ ] Decide web GUI first or CLI first
- [ ] Decide DXF only or also PDF drawing sheets
- [ ] Identify the first real user (designer, estimator or student)
