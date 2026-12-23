# Changelog

All notable changes to `tpt-civil-network` are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Changed

- Renamed from `civil-network` to `tpt-civil-network` (library `tpt_civil_network`). Update
  imports from `civil_network`.

### Added

- Pipe graph with tree routing, upstream accumulation, and cycle and fall checks (Phase 4).
- Full-bore Manning sizing for gravity pipes, shared by drainage and water supply.
- Distribution tree and Hazen-Williams headloss, velocity and gradient for pressure mains
  (Phase 4, water).
