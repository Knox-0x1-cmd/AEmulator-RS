<p align="center">
  <img src="docs/banner.svg" alt="AEmulator-RS" width="100%">
</p>

<p align="center">
  <a href="https://github.com/Knox-0x1-cmd/AEmulator-RS/actions/workflows/build-apk.yml">
    <img alt="build" src="https://github.com/Knox-0x1-cmd/AEmulator-RS/actions/workflows/build-apk.yml/badge.svg">
  </a>
  <img alt="Android 8.0+" src="https://img.shields.io/badge/Android-8.0%2B-3ddc84?logo=android&logoColor=white">
  <img alt="arm64-v8a" src="https://img.shields.io/badge/ABI-arm64--v8a-4b5563">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-core-000000?logo=rust">
  <img alt="C++" src="https://img.shields.io/badge/C%2B%2B-core-00599C?logo=cplusplus&logoColor=white">
  <img alt="GPL-3.0" src="https://img.shields.io/badge/License-GPL--3.0-2563eb">
</p>

**AEmulator-RS** boots real Android firmware, from 2.3 through 17, inside a normal unrooted app. Vendor skins and GSIs both work, with the library, guest screen and settings of AEmulator. The difference is underneath: the orchestration is being moved out of Kotlin into a Rust and C++ core.

No root, no `su`, no unlocked bootloader, no custom kernel.

## Download

[**Latest APK**](https://github.com/Knox-0x1-cmd/AEmulator-RS/releases/latest) · `arm64-v8a` · Android 8.0+

Install it, then import a firmware archive (ZIP, TWRP, Odin `.tar.md5`, Google `.tgz`, sparse image, super image, payload/OTA, 7z, RAR 4 or a GSI). The importer builds a private tree from the files themselves, so there are no per-device profiles to pick.

<p align="center">
  <img src="docs/assets/screen-library.png" alt="Library screen" width="300">
</p>

## What is native today

The port is incremental and the GUI is untouched.

| Layer | Where it lives |
|---|---|
| Boot plan: service order, per-release gates, waits, installd/netd exceptions | **C++** table, **Rust** JNI, tested on the host |
| Firmware import, analyzer, tree fixer, host HALs, UI | Kotlin, next in line |

The boot plan is no longer duplicated logic: Kotlin asks the native core for the order and only keeps its old table as a fallback when the library cannot load. `cargo test` checks the order, the 64-bit-only zygote rule, Treble managers, the installd/netd handover and the media alias before any APK is built.

## Build

Requirements: JDK 17, Android SDK 36, NDK 27.2.12479018, and a Rust toolchain with the `aarch64-linux-android` target.

```sh
# 1. Core: the C++ table and its Kotlin fallback must agree, then the host tests
sh tools/check-boot-plan.sh
cargo test --manifest-path native/rustcore/Cargo.toml

# 2. Android build of the core
NDK="$ANDROID_HOME/ndk/27.2.12479018"
TC="$NDK/toolchains/llvm/prebuilt/linux-x86_64"
CC_aarch64_linux_android="$TC/bin/aarch64-linux-android26-clang" \
CXX_aarch64_linux_android="$TC/bin/aarch64-linux-android26-clang++" \
AR_aarch64_linux_android="$TC/bin/llvm-ar" \
CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$TC/bin/aarch64-linux-android26-clang" \
cargo build --manifest-path native/rustcore/Cargo.toml --release --target aarch64-linux-android

cp native/rustcore/target/aarch64-linux-android/release/libaemu_core.so \
   app/src/main/jniLibs/arm64-v8a/

# 3. APK
./gradlew :app:assembleStandardSlim
```

The APK lands in `app/build/outputs/apk/standard/slim/`.

`assembleStandardDebug` also works and is easier to debug, but it is not minified, so it carries every Material icon and is noticeably larger.

GitHub Actions runs the same three steps on every push to `main`, or from the **Run workflow** button, and publishes the APK as a release.

## How it works, briefly

1. **Import** reads the archive, extracts the guest tree, captures symlinks and permissions, and runs the updater script when one is present.
2. **Analyze** derives the API level, brand, skin, ABI, bootclasspath and a service plan from the firmware itself.
3. **Fix** prepares `/dev`, `/sys`, properties, linker configuration, CA certificates, audio policy and the vendor HAL layout.
4. **Run** starts the host stand-ins (property service, logd, vold, rild, netd, input, sound, camera, sensors, ADB, VNC), then the guest services in `InitPlan` order.

arm64 firmware runs natively through one kernel per API level (`libaemu64_<api>.so`); older 32-bit firmware runs under the bundled qemu engines. Graphics go through the phone GPU bridge or SwiftShader.

## Layout

```
app/                      Android app (Kotlin, Compose)
  src/main/java/app/aemu/  core, importer, ui, update
  src/main/assets/engines/ guest files for every engine, deduplicated at build time
native/rustcore/           C++ boot plan + Rust JNI core
native/guest64/            per-API arm64 kernel sources
native/*                   HALs, GL bridge, shims for 32-bit engines
tools/                     guest test harness
site/, docs/               project page and artwork
```

## Translations

The upstream README exists in [Русский](docs/i18n/README.ru.md) · [Українська](docs/i18n/README.uk.md) · [Deutsch](docs/i18n/README.de.md) · [Français](docs/i18n/README.fr.md) · [Español](docs/i18n/README.es.md) · [Português](docs/i18n/README.pt-BR.md) · [Italiano](docs/i18n/README.it.md) · [Polski](docs/i18n/README.pl.md) · [Türkçe](docs/i18n/README.tr.md) · [العربية](docs/i18n/README.ar.md) · [فارسی](docs/i18n/README.fa.md) · [हिन्दी](docs/i18n/README.hi.md) · [Indonesia](docs/i18n/README.id.md) · [Tiếng Việt](docs/i18n/README.vi.md) · [简体中文](docs/i18n/README.zh-CN.md) · [日本語](docs/i18n/README.ja.md) · [한국어](docs/i18n/README.ko.md). They still describe the original AEmulator; the native core and the build changes are documented here.

## Credits

A fork of [uxazu/AEmulator](https://github.com/uxazu/AEmulator), which is itself a continuation of the SENSES emulator. The qemu engines, per-API kernels and the original interface come from that work; this repository changes the orchestration and the build.

## License

GPL-3.0. See [LICENSE](LICENSE).
