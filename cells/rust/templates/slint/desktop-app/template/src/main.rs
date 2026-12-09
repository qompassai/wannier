//! Thin shell: construct the window, run the event loop.
//! All logic lives in the library crate (see src/lib.rs).

#![forbid(unsafe_code)]

use {{ project_name | replace('-', '_') }}::create_app;

fn main() -> Result<(), slint::PlatformError> {
    let ui = create_app()?;
    ui.run()
}
