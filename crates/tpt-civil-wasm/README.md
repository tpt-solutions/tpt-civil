# tpt-civil-wasm

WebAssembly build of the report routes in [tpt-civil-server](../tpt-civil-server/README.md). It
lets the web page run as a static site (for example on GitHub Pages) with no server and no Rust
install.

Build it:

    rustup target add wasm32-unknown-unknown
    cargo build -p tpt-civil-wasm --target wasm32-unknown-unknown --release

The module is `target/wasm32-unknown-unknown/release/tpt_civil_wasm.wasm`. `tools/build-pages.sh`
copies it next to the page with the static files (see the Pages workflow).

The module has no imports and no wasm-bindgen. Its interface is `alloc`, `handle` and `dealloc`
(see the crate's `lib.rs`). `static/wasm-bridge.js` makes the page's `/api/` calls go to it.

Limits: the module has no clock, so the host passes the report date. The model runs in the
browser, so it is as fast as the device. The output is the same as the server's, because it is the
same route table.
