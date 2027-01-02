# Nexora release platform matrix

This page records the assets currently published on the `v0.1.0` GitHub release. Read the release page before downloading a later version; package names and availability can change between tags.

## Published `v0.1.0` packages

| Platform | Published assets | Architecture and installation notes |
| --- | --- | --- |
| Windows | `nexora-windows-x64.exe`, `nexora-windows-x64-setup.exe`, `nexora-windows-arm64.exe`, `nexora-windows-arm64-setup.exe` | x64 and ARM64. Portable EXEs and setup installers are unsigned; Windows SmartScreen may show an unknown publisher warning. WebView2 Runtime is required and the setup package can install it when needed. |
| Debian and Ubuntu | `nexora-linux-x64.deb`, `nexora-linux-arm64.deb` | x64 and ARM64. Requires GTK 3 and WebKitGTK 4.1 runtime libraries. |
| Fedora | `nexora-linux-fedora-x64.rpm`, `nexora-linux-fedora-arm64.rpm` | x64 and ARM64. Requires GTK 3 and WebKitGTK 4.1 runtime libraries. |
| macOS | `nexora-macos-x64.dmg`, `nexora-macos-arm64.dmg`, `nexora-macos-universal.dmg` | Intel, Apple Silicon, and universal. The universal DMG is ad hoc signed and is not notarized. Per-architecture signing and notarization depend on configured Apple credentials. |
| Android | `nexora-android.apk`, `nexora-android-universal.apk` | The standard APK includes ARM64 and x86_64. The universal APK includes ARM64, ARMv7, x86_64, and x86. Both are signed; the supplemental APK uses the same signing key and version code as the standard APK. Installation is sideloaded from GitHub. |
| iOS and iPadOS | `nexora-ios-unsigned-development.ipa` | Development artifact only. It is unsigned and cannot be installed by the public as-is. Device installation requires Apple signing and provisioning. |

The release also includes source archives (`Source code (zip)` and `Source code (tar.gz)`) and `SHA256SUMS.txt`. GitHub lists 16 assets in total: 14 platform packages and two source archives.

## Current verification boundary

The release page lists the assets above. Their presence does not establish successful installation or runtime behavior on every operating system and device.

The latest main-branch workflow run recorded during this review failed its Linux overlay interaction smoke check. Linux package compilation succeeded in earlier checks, but the automation did not deliver pointer or keyboard input to the application window. The Linux desktop UI therefore remains unverified. The issue and CI evidence are tracked in [PROGRESS.md](PROGRESS.md).

Windows x64, macOS x64, macOS ARM64, Android, and the Rust source-policy job have CI build coverage. These jobs do not replace installation and interactive UI checks on user hardware. Windows ARM64, Linux ARM64/Fedora packages, macOS universal, and the four-ABI Android APK are produced by the supplemental workflow and require their own successful workflow run.

## Platform scope

The release pipeline covers Windows x64 and ARM64, Debian-family Linux x64 and ARM64, Fedora x64 and ARM64, macOS Intel and Apple Silicon, Android ARM64, ARMv7, x86_64, and x86, plus a development-only iOS artifact. It does not claim support for every operating system, processor, Linux distribution, or device.

Arch Linux, Alpine Linux, FreeBSD, OpenBSD, NetBSD, and ChromeOS do not have dedicated release packages. A Debian package may run in a compatible ChromeOS Linux container, but that is not a tested ChromeOS release. iPhone and iPad users need a signed and provisioned app or an App Store release; an unsigned IPA from GitHub is not a public installer.

## Release references

- [Nexora `v0.1.0` release and published assets](https://github.com/Dardcor/Nexora/releases/tag/v0.1.0)
- [Main package workflow](../.github/workflows/packages.yml)
- [Supplemental package workflow](../.github/workflows/supplemental-packages.yml)
- [Wry platform guide](https://docs.rs/wry/latest/wry/)
