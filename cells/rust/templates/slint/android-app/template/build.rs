//! Build script: compile the Slint markup of record into Rust code.
//! The generated module is pulled in by `slint::include_modules!()`
//! in src/lib.rs. Compilation failure here is a build failure, never
//! a runtime surprise.

fn main() {
    slint_build::compile("ui/app-window.slint")
        .expect("slint-build: ui/app-window.slint must compile");
}
