# Changelog

All notable changes to `tpt-civil-project` are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Changed

- Renamed from `civil-project` to `tpt-civil-project` (library `tpt_civil_project`). Update
  imports from `civil_project`.
- `Project::to_json_string` returns `Result<String, ProjectError>` instead of panicking. Callers must handle the error.

### Added

- Versioned project file envelope, format version 1, with schema name `tpt-civil.project`.
  It is checked on read: schema, version, known app, non-empty title, and an object of inputs.

