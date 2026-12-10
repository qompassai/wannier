//! Build script: compile the Slint markup of record into Rust code.
//! The generated module is pulled in by `slint::include_modules!()`
//! in src/lib.rs. Compilation failure here is a build failure, never
//! a runtime surprise.
//!
//! Debug info is emitted unconditionally (`with_debug_info(true)`):
//! the headless smoke test in tests/smoke.rs drives the surface
//! through `i-slint-backend-testing`'s ElementHandle API, which
//! finds no elements in generated code compiled without debug
//! info. Baking the choice in here — rather than depending on the
//! `SLINT_EMIT_DEBUG_INFO=1` environment variable being set at
//! application build time — means every scaffolded app inherits a
//! working smoke test with no environment discipline to remember.

fn main() {
    let config = slint_build::CompilerConfiguration::new().with_debug_info(true);
    slint_build::compile_with_config("ui/app-window.slint", config)
        .expect("slint-build: ui/app-window.slint must compile");
}
