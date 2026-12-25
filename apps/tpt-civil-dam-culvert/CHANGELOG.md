# Changelog

All notable changes to `tpt-civil-dam-culvert` are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Fixed

- The weir's range checks (flow, design head, contracted ends) were written but never run, so the
  binary accepted out-of-range weir inputs. They now run before the weir is designed, and the
  error is returned as a validation error.
- The dam rejects more than two contracted ends, as the weir does.

### Changed

- Renamed from `dam-culvert` to `tpt-civil-dam-culvert` (library `tpt_civil_dam_culvert`). The
  binary is still named `dam-culvert`.
- Region-neutral standards profiles and currency-neutral output keys.
- Shared command-line handling through `tpt-civil-cli`, with `--as-of` and `--input`.
- The BOQ is split by asset in the JSON (`boq.by_asset`: culvert, weir, dam) and in the text report
  ("By asset:" line). The parts sum to the total.
- The JSON `culvert` block has the barrel `length_m`, so a corridor can check it.
- A check that should always hold (a sized pipe, an outfall, a catalogue size) returns an error instead of panicking. Output is unchanged.

### Added

- Concept-level culvert, weir and small dam, in one report and one BOQ (Phase 5).
- Input file with a template that reproduces the reference model.
- Example input for a larger design flood.
- `--format pdf --out FILE`: the text report as a PDF, with the same design basis.
- Every text report ends with a `Design basis:` line, and the JSON has a `design_basis` key. The basis is a SHA-256 over the inputs, the standards, the report date and the tool version (see `tpt-civil-cli`).

