# AEmulator-RS

Run Android firmware from 2.3 to 17, including vendor skins and GSIs, inside a normal app on an unrooted arm64 phone.

[Latest release](https://github.com/Knox-0x1-cmd/AEmulator-RS/releases/latest) · Android 8.0+ · arm64-v8a · GPL-3.0

No root, no `su`, no unlocked bootloader and no custom kernel. Firmware and app data stay on the device. This is an independent fork, not affiliated with Google or any vendor.

[![build](https://github.com/Knox-0x1-cmd/AEmulator-RS/actions/workflows/build-apk.yml/badge.svg)](https://github.com/Knox-0x1-cmd/AEmulator-RS/actions/workflows/build-apk.yml)

## Status

This is a fork of [uxazu/AEmulator](https://github.com/uxazu/AEmulator) that moves part of the emulator's orchestration from Kotlin into a Rust and C++ core. The Android UI is unchanged.

| Component | Implementation | State |
|---|---|---|
| Boot plan: service order, per-API gates, waits, installd/netd exceptions | C++ table behind Rust JNI | ported, tested on the host |
| Firmware import, analyzer, tree fixer, host HALs, UI | Kotlin | unchanged, port pending |

Kotlin keeps a copy of the boot plan as a fallback for the case where the native library cannot load. `tools/check-boot-plan.sh` fails the build if the two tables differ.

## Install

1. Download the APK from [Releases](https://github.com/Knox-0x1-cmd/AEmulator-RS/releases/latest).
2. Import firmware: ZIP, TWRP backup, Odin `.tar.md5`, Google `.tgz`, sparse or super image, payload/OTA, 7z, RAR 4, or a GSI.
3. Start the system.

The importer builds the guest tree from the archive itself, so there are no per-device profiles to select.

<p align="center">
  <img src="docs/assets/screen-library.png" alt="Library screen" width="300">
</p>

## Build

Requirements: JDK 17, Android SDK 36, NDK 27.2.12479018, and a Rust toolchain with the `aarch64-linux-android` target.

```sh
# Core and host tests. The C++ table and the Kotlin fallback must agree.
sh tools/check-boot-plan.sh
cargo test --manifest-path native/rustcore/Cargo.toml

# Core for the device
NDK="$ANDROID_HOME/ndk/27.2.12479018"
TC="$NDK/toolchains/llvm/prebuilt/linux-x86_64"
CC_aarch64_linux_android="$TC/bin/aarch64-linux-android26-clang" \
CXX_aarch64_linux_android="$TC/bin/aarch64-linux-android26-clang++" \
AR_aarch64_linux_android="$TC/bin/llvm-ar" \
CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$TC/bin/aarch64-linux-android26-clang" \
cargo build --manifest-path native/rustcore/Cargo.toml --release --target aarch64-linux-android

cp native/rustcore/target/aarch64-linux-android/release/libaemu_core.so \
   app/src/main/jniLibs/arm64-v8a/

# APK
./gradlew :app:assembleStandardSlim
```

The APK is written to `app/build/outputs/apk/standard/slim/`. `assembleStandardDebug` also works and is easier to debug, but it is not minified and is considerably larger.

[`.github/workflows/build-apk.yml`](.github/workflows/build-apk.yml) runs the same steps on every push to `main`, checks the boot-plan tables, and publishes a release tagged `v0.0.1-rs<run>`.

## Pipeline

1. **Import** extracts the guest tree, records symlinks and permissions, and runs the archive's updater script if one is present.
2. **Analyze** derives the API level, brand, skin, ABI, bootclasspath and service plan from the firmware.
3. **Fix** prepares `/dev`, `/sys`, properties, linker configuration, CA certificates, audio policy and the vendor HAL layout.
4. **Run** starts the host stand-ins (property service, logd, vold, rild, netd, input, sound, camera, sensors, ADB, VNC), then the guest services in `InitPlan` order.

arm64 images run natively through one kernel per API level (`libaemu64_<api>.so`); 32-bit images run under the bundled QEMU engines. Graphics go through the phone GPU bridge or SwiftShader.

## Layout

```
app/                      Android app (Kotlin, Compose)
  src/main/java/app/aemu/  core, importer, ui, update
  src/main/assets/engines/ guest files per engine, deduplicated at build time
native/rustcore/          C++ boot plan and Rust JNI core
native/guest64/           per-API arm64 kernel sources
native/*                  HALs, GL bridge, shims for the 32-bit engines
tools/                    guest test harness
docs/                     artwork, translations, project page
```

## Known limitations

- The native port covers the boot plan only; import, tree fixing, HALs and UI are still Kotlin.
- One system runs at a time. Switching images restarts the VM process, because the GL bridge cannot be re-initialised in place.
- An Android 17 GSI (LineageOS 24) currently stops during boot. The failure is reported in the app log; the cause is still under investigation.
- CI signs builds with a debug key kept in the Actions cache. A build signed by a different key cannot be installed over an existing one; uninstall once.
- 32-bit firmware runs through the bundled engines, but the app itself needs a 64-bit device.

## Translations

[`docs/i18n`](docs/i18n) holds the README and changelog in 17 languages. Those files still describe upstream AEmulator; native-core and build changes are documented here.

## Credits and license

A fork of [uxazu/AEmulator](https://github.com/uxazu/AEmulator), itself a continuation of the SENSES emulator. The QEMU engines, the per-API kernels and the original interface come from that work; this repository changes the orchestration and the build.

GPL-3.0. See [LICENSE](LICENSE).
