//! Snippet (Android): the `android_main` entry point.
//!
//! The crate is a `cdylib`; the Android backend
//! (`backend-android-activity-06`) calls `android_main` with the
//! activity handle. `slint::android::init` installs the backend
//! before any window exists. Checked with
//! `cargo check --target aarch64-linux-android` against
//! slint = "=1.19.1".

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    slint::android::init(app).expect("android backend initialises");
    // Construct the generated window type here and call .run().
}
