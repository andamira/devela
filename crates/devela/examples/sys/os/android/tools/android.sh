# Shared by the Android examples. Source from the example's directory.
TARGET=${TARGET:-arm64-v8a}
API=${API:-21}

android_target() {
    case "$TARGET" in
        arm64-v8a|aarch64-linux-android) echo aarch64-linux-android ;;
        x86_64|x86_64-linux-android) echo x86_64-linux-android ;;
        armeabi-v7a|armv7-linux-androideabi) echo armv7-linux-androideabi ;;
        x86|i686-linux-android) echo i686-linux-android ;;
        *) echo "unknown Android ABI: $TARGET" >&2; return 2 ;;
    esac
}

# Inventory only. Build and run are the actual capability tests.
android_doctor() {
    triple=$(android_target) || return
    printf 'Android  %s  API %s  %s\n' "$TARGET" "$API" "$triple"
    for tool in rustup rustc cargo cargo-ndk cargo-ndk-runner adb; do
        printf '%-20s %s\n' "$tool" "$(command -v "$tool" || echo missing)"
    done
    if rustup target list --installed 2>/dev/null | grep -Fxq "$triple"; then
        echo "Rust target installed"
    else
        echo "Rust target unconfirmed. With rustup: rustup target add $triple"
    fi
    if [ -n "${ANDROID_NDK_HOME:-}" ]; then
        printf 'ANDROID_NDK_HOME     %s\n' "$ANDROID_NDK_HOME"
        if [ -r "$ANDROID_NDK_HOME/source.properties" ]; then
            grep '^Pkg.Revision' "$ANDROID_NDK_HOME/source.properties" || echo 'revision unknown'
        else
            echo 'missing NDK source.properties'
        fi
    else
        echo 'ANDROID_NDK_HOME unset. cargo-ndk may discover an SDK installation.'
    fi
    printf 'ANDROID_HOME         %s\n' "${ANDROID_HOME:-unset}"
    printf 'CARGO_TARGET_DIR     %s\n' "${CARGO_TARGET_DIR:-Cargo default}"
    echo 'APK tools (optional for raw)'
    for tool in java keytool sdkmanager aapt2 zipalign apksigner; do
        printf '%-20s %s\n' "$tool" "$(command -v "$tool" || echo 'off PATH')"
    done
}

android_device() {
    adb devices -l || return
    adb get-state || return
    for prop in ro.build.version.sdk ro.product.cpu.abilist; do
        printf '%s  ' "$prop"
        adb shell getprop "$prop" || return
    done
}
