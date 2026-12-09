//! Snippet (Android): shared UI core, platform entry points.
//!
//! One `.slint` surface serves desktop and Android. The platform
//! difference lives only in the entry point: `main` on desktop,
//! `android_main` on Android. This file is the Android half of that
//! split, factored so the window-construction call is identical on
//! both platforms.
//! Checked with `cargo check --target aarch64-linux-android`
//! against slint = "=1.19.1".

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    slint::android::init(app).expect("android backend initialises");
    // e.g. crate::create_app().expect("window").run().expect("loop");
}
