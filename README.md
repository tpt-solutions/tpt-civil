# tpt-civil

Rust workspace of parametric civil asset designers sharing one core.

Status: Phase 1 done (retaining walls, concept level). Not for construction use. Every output is concept-level / pre-design and lists what was not checked.

Layout: `crates/` shared libraries (core, standards, BOQ, output); `apps/` one folder per asset domain (library plus CLI).

Run:

    cargo test --workspace
    cargo run -p retaining-wall -- --type cantilever --height 3 --length 30 --format text

Policy: `rust-toolchain.toml` pins the toolchain; `deny.toml` holds the licence and source policy (see spec.txt 2.2). Run `cargo deny check` and `cargo audit`.

Planning: spec.txt (design), TODO.md (phased plan).
