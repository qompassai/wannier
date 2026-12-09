# Architecture — rendered android-app project

```mermaid
flowchart TD
    subgraph app["cdylib crate (src/lib.rs)"]
        AM[android_main<br/>cfg target_os = android<br/>unsafe no_mangle]
        INIT[slint::android::init<br/>backend-android-activity-06]
        CA[create_app<br/>construct + wire callbacks]
        AM --> INIT --> CA
    end
    subgraph surface["Surface (ui/app-window.slint)"]
        AW[AppWindow<br/>same hello surface as desktop]
    end
    CA --> AW
    subgraph route["Estate Android route (cells/android-template)"]
        SH[scripts/build-android.sh<br/>detects cargo-apk layout]
        APK[cargo apk build --release<br/>NativeActivity APK]
        SH --> APK
    end
    APK -.->|loads cdylib| AM
    META["Cargo.toml [package.metadata.android]<br/>NativeActivity declaration"] -.-> SH
```

## Notes

- **Ownership:** identical split to the desktop cell — the surface
  holds view state, the Rust core owns transitions. Only the entry
  point differs by platform.
- **Entry:** Android's `NativeActivity` loads the cdylib and calls
  `android_main`; `slint::android::init` must run before any window
  construction (it installs the platform backend).
- **Packaging:** cargo-apk reads `[package.metadata.android]`,
  builds the cdylib for the target ABI, and assembles the APK.
  The estate script is the driver of record; Gradle is not
  involved in this layout.
- **Host tests:** pure-core unit tests only — no window is
  constructed off-device; on-device behaviour is proven by the
  APK build and (where run) an emulator/device install, each
  recorded separately.
