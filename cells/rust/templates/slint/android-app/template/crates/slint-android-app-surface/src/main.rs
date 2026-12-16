//! Desktop preview binary: the same `run()` the Android
//! activity enters, on the host, so the app's behaviour is
//! checkable without a device. The shipped Android artefact is
//! the surface crate's cdylib, packaged by
//! `scripts/build-android.sh`.

#![deny(unsafe_code)]

fn main() -> Result<(), slint::PlatformError> {
    slint_android_app_surface::run()
}
