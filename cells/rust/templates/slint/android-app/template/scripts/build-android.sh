#!/usr/bin/env bash
# Build the Android APK for this app: cargo compiles the
# surface cdylib for aarch64-linux-android with the NDK
# clang, aapt2 packages it with the template's
# AndroidManifest.xml, and the result is zipaligned and
# signed with the standard Android debug key. No Gradle and
# no cargo-ndk anywhere on this route (see step 1 for why
# cargo-ndk is excluded).
#
# Environment (all optional; defaults match the estate's
# primo layout):
#   ANDROID_HOME       SDK root            (default /opt/android-sdk)
#   ANDROID_NDK_ROOT   NDK root            (default $ANDROID_HOME/ndk/30.0.16248370)
#   PACKAGE_ID         application id      (default ai.qompass.slintandroidapp)
#   APP_LABEL          launcher label      (default "Slint Android App")
# Output: target/android/<package-id>.apk (debug-signed).
set -euo pipefail

cd "$(dirname "$0")/.."

ANDROID_HOME="${ANDROID_HOME:-/opt/android-sdk}"
ANDROID_NDK_ROOT="${ANDROID_NDK_ROOT:-$ANDROID_HOME/ndk/30.0.16248370}"
# Inherited Android variables are not trusted: a desktop
# session can export roots that no longer exist (primo's
# systemd environment carried ANDROID_NDK_ROOT=/opt/android-ndk
# after the NDK moved into the SDK tree, and the android-build
# discovery then found no platforms at all). A root that does
# not hold what it must hold falls back to the default.
if [ ! -d "$ANDROID_HOME/platforms" ]; then
    ANDROID_HOME=/opt/android-sdk
fi
if [ ! -f "$ANDROID_NDK_ROOT/source.properties" ]; then
    ANDROID_NDK_ROOT="$ANDROID_HOME/ndk/30.0.16248370"
fi
PACKAGE_ID="${PACKAGE_ID:-ai.qompass.slintandroidapp}"
APP_LABEL="${APP_LABEL:-Slint Android App}"
TARGET="aarch64-linux-android"
LIB_NAME="slint_android_app_surface"
OUT_DIR="target/android"
BUILD_TOOLS="$(ls -d "$ANDROID_HOME"/build-tools/* | sort -V | tail -1)"

export ANDROID_HOME ANDROID_NDK_ROOT

# 1. Compile the cdylib for the Android target with the
# NDK's own clang as linker and C compiler. Deliberately NOT
# cargo-ndk: its injected environment breaks the Slint
# backend build script's SDK discovery ("No Android
# platforms found" from android-build, reproduced 2026-12-15
# against cargo-ndk 4.1.2 + slint 1.19.1; plain cargo with
# the same ANDROID_HOME builds clean). ONTrack never hit
# this because its packaging route is Gradle.
API_LEVEL=24
NDK_BIN="$ANDROID_NDK_ROOT/toolchains/llvm/prebuilt/linux-x86_64/bin"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$NDK_BIN/aarch64-linux-android$API_LEVEL-clang"
export CC_aarch64_linux_android="$NDK_BIN/aarch64-linux-android$API_LEVEL-clang"
export CXX_aarch64_linux_android="$NDK_BIN/aarch64-linux-android$API_LEVEL-clang++"
export AR_aarch64_linux_android="$NDK_BIN/llvm-ar"
cargo build --release --lib -p slint-android-app-surface --target aarch64-linux-android

SO="target/$TARGET/release/lib${LIB_NAME}.so"
test -f "$SO"

# 2. Stage the APK contents: manifest (package id + label
# substituted) and the library under lib/arm64-v8a/.
mkdir -p "$OUT_DIR/stage/lib/arm64-v8a"
sed -e "s/ai.qompass.slintandroidapp/$PACKAGE_ID/g" \
    -e "s/Slint Android App/$APP_LABEL/g" \
    crates/slint-android-app-surface/AndroidManifest.xml \
    > "$OUT_DIR/stage/AndroidManifest.xml"
cp "$SO" "$OUT_DIR/stage/lib/arm64-v8a/"

# 3. Package, align, sign. aapt2 links the manifest into an
# empty APK; the library is then added at lib/arm64-v8a/ with
# zip (stored, so zipalign -p can page-align it), and only
# then is the APK aligned and signed.
APK_UNSIGNED="$OUT_DIR/app-unsigned.apk"
APK_ALIGNED="$OUT_DIR/app-aligned.apk"
APK="$OUT_DIR/$PACKAGE_ID.apk"
(cd "$OUT_DIR/stage" && "$BUILD_TOOLS/aapt2" link \
    -o "../app-unsigned.apk" \
    -I "$ANDROID_HOME/platforms/android-34/android.jar" \
    --manifest AndroidManifest.xml)
(cd "$OUT_DIR/stage" && zip -q -r -0 "../app-unsigned.apk" lib)
"$BUILD_TOOLS/zipalign" -f -p 4 "$APK_UNSIGNED" "$APK_ALIGNED"

KEYSTORE="${DEBUG_KEYSTORE:-$HOME/.android/debug.keystore}"
if [ ! -f "$KEYSTORE" ]; then
    mkdir -p "$(dirname "$KEYSTORE")"
    keytool -genkeypair -v -keystore "$KEYSTORE" \
        -storepass android -keypass android \
        -alias androiddebugkey -keyalg RSA -keysize 2048 -validity 10000 \
        -dname "CN=Android Debug,O=Android,C=US"
fi
"$BUILD_TOOLS/apksigner" sign --ks "$KEYSTORE" --ks-pass pass:android \
    --key-pass pass:android --out "$APK" "$APK_ALIGNED"
"$BUILD_TOOLS/apksigner" verify --print-certs "$APK" >/dev/null
echo "APK: $APK"
