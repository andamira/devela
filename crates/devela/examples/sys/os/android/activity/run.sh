#!/bin/sh
set -eu

cd "$(dirname "$0")"
. ../tools/android.sh

package=net.andamira.devela.activity
platform=${PLATFORM:-36}
version=${BUILD_TOOLS:-36.0.0}

build() {
    : "${ANDROID_HOME:?set ANDROID_HOME to the Android SDK directory}"
    tools=$ANDROID_HOME/build-tools/$version
    jar=$ANDROID_HOME/platforms/android-$platform/android.jar
    for file in "$jar" "$tools/aapt2" "$tools/zipalign" "$tools/apksigner"; do
        [ -f "$file" ] || { echo "missing $file" >&2; exit 1; }
    done
    triple=$(android_target)
    out=${CARGO_TARGET_DIR:-target}/android_activity/$triple
    mkdir -p "$out"
    out=$(cd "$out" && pwd)
    apk=$out/devela.apk
    stage=$(mktemp -d "$out/build.XXXXXX")
    trap 'rm -rf "$stage"' EXIT

    cargo ndk -t "$TARGET" -P "$API" -o "$stage/lib" build --release
    "$tools/aapt2" link -I "$jar" --manifest AndroidManifest.xml \
        --min-sdk-version "$API" --target-sdk-version "$platform" -o "$stage/base.apk"
    (cd "$stage" && zip -q -0 base.apk lib/*/libandroid_activity.so)
    "$tools/zipalign" -P 16 4 "$stage/base.apk" "$stage/aligned.apk"

    # A local signing identity for development builds only.
    key=${ANDROID_USER_HOME:-$HOME/.android}/devela-debug.p12
    if [ ! -f "$key" ]; then
        mkdir -p "$(dirname "$key")"
        (umask 077
         keytool -genkeypair -storetype PKCS12 -keystore "$key" -alias devela \
             -storepass android -keypass android -keyalg RSA -keysize 2048 \
             -validity 10000 -dname "CN=devela debug")
    fi
    "$tools/apksigner" sign --ks "$key" --ks-pass pass:android --ks-key-alias devela \
        --v4-signing-enabled false --out "$stage/signed.apk" "$stage/aligned.apk"
    "$tools/apksigner" verify --verbose "$stage/signed.apk"
    mv "$stage/signed.apk" "$apk"
    echo "$apk"
}

start() {
    adb shell am start -W -S -n "$package/android.app.NativeActivity"
}

case "${1:-run}" in
    check) triple=$(android_target); cargo check --target "$triple" ;;
    build) build ;;
    run) build; adb install -r "$apk"; start ;;
    start) start ;;
    device) android_device ;;
    log) adb logcat -d -s devela:I AndroidRuntime:E linker:E ;;
    *) echo "usage: $0 [check|build|run|start|device|log]" >&2; exit 2 ;;
esac
