# Release checklist

Run these steps in order before tagging a release. Owner: the project owner (see TODO.md, open questions).

1. **Caveat review.** Read the `CAVEAT` text in each app (`apps/tpt-civil-*/src/lib.rs`) and the not-checked list in each report. Check that the wording still matches what the model does and does not check. Record the reviewer and date in the release notes. The caveats are engineering judgement: do not change them without that review.
2. **Standards dates.** Check every `date_checked` in the profiles under `apps/tpt-civil-*/data/`. Any date over 12 months old must be re-checked or the report will show a stale-rate warning (see `docs/standards-update.md`).
3. **Golden outputs.** Run `cargo test --workspace`. Golden files change only through `TPT_UPDATE_GOLDEN=1`, and each diff must be explained in the release notes.
4. **Checks.** `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo deny check`, and `cargo audit` (use the advisory DB path given in TODO.md if the default cache is not a git repo).
5. **Region profiles.** Confirm each shipped profile still sets `region` and `currency` and that `cargo run -p tpt-civil-retaining-wall -- --standards <file>` runs with it.
6. **tpt-civil-core.** Confirm `crates/tpt-civil-core` is unchanged since the API freeze, or that the release notes record the change and why.
7. **Tag** the release and write the release notes: changed outputs, changed profiles, caveat review record.
