# AEmulator-RS

## Unreleased

- The boot plan (service order, per-release gates, installd/netd handover) moved to a C++ table behind a Rust JNI core, with host tests.
- JNI classes are kept from R8 renaming, so the native paths survive minification.
- GitHub Actions builds a minified `slim` APK.
- The in-app updater and the GitHub row in settings point at this repository instead of upstream, so an update no longer offers an APK this key cannot install.
- A downloaded update is checked before the installer sees it: same package, same signer, newer versionCode.
- CI keeps one debug signing key across runs, so a new build installs over the previous one.
- `tools/check-boot-plan.sh` fails the build when the C++ table and the Kotlin fallback drift apart.
- binderd and glserverd are foreground services: as background services they were the first thing Android removed when memory ran short, and losing binderd takes the whole guest down with `ECONNREFUSED` on `/dev/binder`.
- The running VM holds a partial wake lock, so the guest's timers and sockets keep moving while the screen is off.
- A SIGKILL of a guest process reports host free memory and the app's importance, and a dead binderd is reported as the cause instead of as a cascade of service crashes.
- A guest that reboots or powers off by itself is now reported as one event (`the guest shut itself down: N processes were stopped at once`) together with the last lines of the guest's own log, instead of forty unrelated-looking crashes followed by twelve restart attempts per service.
- Services are no longer restarted after binder is gone: they only abort on `open("/dev/binder")`, and their crashes made the app rewrite the firmware's `audio_policy` for a cause that was not audio at all.
- Starting a second system no longer kills the one already running.
- Rotating the screen, switching the theme or changing the font size no longer stops the running system: the activity is recreated around it instead of tearing the guest down.
- Version 0.0.1 (versionCode 4); releases are tagged `v0.0.1-rs<build>`.
- Each boot logs where the RAM went (`app … MB, guest … MB in N processes`) and the heaviest guest processes, so a low-memory report can be attributed instead of guessed at.
- The screen view releases its mapped frame buffer and bitmap when the activity really ends, and the recording scratch bitmap is dropped: both survived configuration changes and piled up per rotation.

---

# AEmulator 0.0.0.3

**🇬🇧 English** · [🇷🇺 Русский](docs/i18n/CHANGELOG.ru.md) · [🇺🇦 Українська](docs/i18n/CHANGELOG.uk.md) · [🇩🇪 Deutsch](docs/i18n/CHANGELOG.de.md) · [🇫🇷 Français](docs/i18n/CHANGELOG.fr.md) · [🇪🇸 Español](docs/i18n/CHANGELOG.es.md) · [🇧🇷 Português](docs/i18n/CHANGELOG.pt-BR.md) · [🇮🇹 Italiano](docs/i18n/CHANGELOG.it.md) · [🇵🇱 Polski](docs/i18n/CHANGELOG.pl.md) · [🇹🇷 Türkçe](docs/i18n/CHANGELOG.tr.md) · [🇸🇦 العربية](docs/i18n/CHANGELOG.ar.md) · [🇮🇷 فارسی](docs/i18n/CHANGELOG.fa.md) · [🇮🇳 हिन्दी](docs/i18n/CHANGELOG.hi.md) · [🇮🇩 Indonesia](docs/i18n/CHANGELOG.id.md) · [🇻🇳 Tiếng Việt](docs/i18n/CHANGELOG.vi.md) · [🇨🇳 简体中文](docs/i18n/CHANGELOG.zh-CN.md) · [🇯🇵 日本語](docs/i18n/CHANGELOG.ja.md) · [🇰🇷 한국어](docs/i18n/CHANGELOG.ko.md)

### Emulation
- New native arm64 engine: Android 5.0–17 and GSIs (8–17) run directly on the phone; Android 2.3–4.4 runs through QEMU.
- 64-bit firmware support; 32-bit programs inside them run through qemu-arm.
- Full Android 8 support, including GSIs.
- zygote and mediaserver crash much less often (binder fixes, system_server deadlock fixed).
- `/system` is read-only for the guest, so precompiled framework code is no longer lost.
- Faster first boot of Dalvik firmware (Galaxy S III: 104 s → 59 s).
- Option for hardware 32-bit execution (AArch32) without a translator, with QEMU as the fallback.
- GLES 1/2/3 through SwiftShader.

### Firmware and vendors
- TouchWiz: `ro.tvout.enable=false`, `ro.SecEDS.enable=false` and binder patches.
- Qualcomm firmware: removed `qti_permissions.xml`, `com.qti.dpmframework.xml`, `com.qualcomm.location`, `qcrilmsgtunnel`, `dpmserviceapp`, `DiracAudioControlService`, `DiracManager`.
- Infinix (AOSP / XUI / XOS) and Tecno (AOSP / HiOS) detected by Android version.
- Sony: notification LED emulation.
- Fixes for MIUI, HTC Sense, TouchWiz, Xperia and AOSP. Tested on Nexus 4, Galaxy Nexus, Galaxy S II/S III, Redmi 1S, Desire HD, One M7, Nexus 5X, Phh 9, AOSP GSI 17.

### Import
- New formats: 7z, RAR, `.pac`, yaffs2, rfs, EROFS, `super.img`, APEX, `.tar.gz`.

### Features
- Internet works in more firmware.
- Sound fixed; microphone, camera, accelerometer and vibration added.
- Navigation bar: Back, Home and Recents work on every firmware.
- ADB over the local network and a built-in ADB terminal.
- Three-dot menu in a running system fixed: screenshots, screen recording, VNC, SMS, airplane mode, APK install and more.
- The menu button can be moved in a running system.
- Option to hide the LED indicator: in defaults for new systems and per system.
