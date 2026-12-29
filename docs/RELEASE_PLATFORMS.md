# Nexora release platform matrix

Nexora can publish only targets supported by its Rust UI, Wry, the system WebView, and a tested package workflow. A claim of support requires a successful build and a usable package for that target.

## Published `v0.1.0` assets

The GitHub release currently contains five install assets:

| Platform | Published package | Coverage |
| --- | --- | --- |
| Windows | `nexora-windows-x64.exe` | x64 portable build; WebView2 Runtime required |
| Debian and Ubuntu | `nexora-linux-x64.deb` | x86_64, GTK 3 and WebKitGTK 4.1 required |
| macOS | `nexora-macos-x64.dmg` | Intel |
| macOS | `nexora-macos-arm64.dmg` | Apple Silicon |
| Android | `nexora-android.apk` | ARM64 and x86_64 |

The release does not currently publish Windows ARM64, setup installers, Linux ARM64, Fedora packages, a universal macOS image, a four-ABI Android APK, or an installable iOS/iPadOS app.

## Additional builds in the repository

The supplemental release workflow is configured to build these extra assets:

| Platform | Extra package | Coverage and limitation |
| --- | --- | --- |
| Windows | `nexora-windows-x64-setup.exe`, `nexora-windows-arm64-setup.exe` | Inno Setup installers; unsigned builds still trigger Windows reputation warnings |
| Windows | `nexora-windows-arm64.exe` | ARM64 portable build |
| Debian and Ubuntu | `nexora-linux-arm64.deb` | ARM64, GTK 3 and WebKitGTK 4.1 required |
| Fedora | `nexora-linux-fedora-x64.rpm`, `nexora-linux-fedora-arm64.rpm` | x86_64 and ARM64 |
| macOS | `nexora-macos-universal.dmg` | Intel and Apple Silicon; signing/notarization depends on Apple credentials |
| Android | `nexora-android-universal.apk` | ARM64, ARMv7, x86_64, and x86; installation is sideloaded from GitHub |
| iOS and iPadOS | `nexora-ios-unsigned-development.ipa` | Development artifact only; cannot be installed by the public as-is |

The supplemental workflow must complete successfully before these assets appear in the release. The current `v0.1.0` release has not received them.

## Support boundary

The supported target families are Windows, Linux, macOS, Android, and iOS/iPadOS. Nexora does not claim support for every operating system, CPU, Linux distribution, or device in existence. A browser package also depends on a compatible system WebView and native toolchain; a Rust target alone is not proof that a browser works on that platform.

For Linux, the current package coverage is x86_64 and ARM64 for Debian-family systems, plus x86_64 and ARM64 RPMs for Fedora. Arch Linux, Alpine Linux, FreeBSD, OpenBSD, NetBSD, ChromeOS, and other distributions are not covered by release CI. A Debian package may work in a compatible ChromeOS Linux container, but that is not a tested ChromeOS release.

For iPhone and iPad, a general-purpose download from GitHub is not equivalent to Android APK sideloading. Apple requires a signed build and valid provisioning. Ad hoc installation is limited to registered devices; public or beta distribution uses App Store Connect or TestFlight. Nexora's current unsigned IPA is not a usable public download.

## Reference

Brave's public release page illustrates the practical release pattern: separate platform packages, Debian and RPM for Linux, APK architecture variants for Android, and Apple platform builds distributed through their supported channel. See [Brave Browser Releases](https://github.com/brave/brave-browser/releases). Wry documents the WebView host platforms and their different system-engine requirements in its [platform guide](https://docs.rs/wry/latest/wry/).
