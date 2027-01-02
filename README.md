# Nexora

Nexora is a local-first browser project built with Rust. Desktop windows use Tao and Wry with the operating system's WebView. Android uses Android WebView, and iPhone and iPad use WKWebView. Nexora does not include Chromium or Blink, and its browser engine, menus, and platform features are not identical to Google Chrome.

## Desktop screenshot

![Nexora desktop window showing its new tab page and browser controls](docs/baseline-desktop-smoke.png)

This is a Windows desktop smoke capture from the pre-existing release binary. It shows the Nexora interface; it is not a cross-platform screenshot comparison or proof of Chrome feature parity.

## Downloads

Get published packages from [GitHub Releases](https://github.com/Dardcor/Nexora/releases). Package availability depends on the selected release and the workflows that completed for it. Read the [release platform matrix](docs/RELEASE_PLATFORMS.md) before choosing an asset.

| Platform | Package and requirements |
| --- | --- |
| Windows | x64 and ARM64 portable EXEs and setup installers. WebView2 Runtime is required; the release packages are unsigned and can trigger SmartScreen warnings. |
| Linux | Debian packages for x64 and ARM64, plus Fedora RPMs for x64 and ARM64. GTK 3 and WebKitGTK 4.1 are required. The current Linux overlay interaction smoke check fails, so the desktop UI is not verified. |
| macOS | Intel, Apple Silicon, and universal DMGs. Signing and notarization depend on configured Apple credentials; the universal package is ad hoc signed and not notarized. |
| Android | A signed ARM64/x86_64 APK and a signed four-ABI universal APK. Install the APK from GitHub; Android may ask you to allow installs from that source. |
| iPhone and iPad | The release includes an unsigned development IPA, which is not installable by the public as-is. Device use requires Apple signing and provisioning, or App Store distribution. |

The workflow does not cover every operating system, Linux distribution, processor, or device. A successful Rust compile alone does not establish a usable browser on a target.

## Run the desktop application

Install the current stable Rust toolchain. Windows also needs Visual Studio Build Tools with the MSVC toolchain and Windows SDK. Linux needs GTK 3 and WebKitGTK 4.1 development packages. macOS needs Xcode Command Line Tools.

```sh
cargo run --locked
```

To use a separate data directory for development, set `NEXORA_DATA_DIR` to an absolute path before launching. Private mode can be started with `--incognito`.

```sh
cargo run --locked -- --incognito
```

## Build and review

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --release --locked
```

Android build instructions are in [android/README.md](android/README.md). iPhone and iPad build instructions are in [ios/README.md](ios/README.md).

## Local data and network behavior

Nexora stores browser records such as history, bookmarks, settings, profiles, and session metadata in a SQLite database in the user's application-data directory. Windows uses `%LOCALAPPDATA%\Dardcor\Nexora`; Android uses its private no-backup files directory; iOS uses the app's Application Support directory. Desktop paths for Linux and macOS follow their platform conventions. `NEXORA_DATA_DIR` overrides the desktop location for development. A portable Windows build uses a `NexoraData\User Data` directory beside the executable when `portable.flag` is present.

The WebView engine stores cookies and website storage separately from Nexora's SQLite records. These stores are local to each Nexora profile where the platform supports profile isolation. Private browsing uses in-memory Nexora records and temporary WebView storage where implemented. Downloads are files on the device, not rows inside SQLite.

Nexora has no Nexora-hosted account, sync service, or telemetry pipeline. Online address suggestions are off by default; enabling them sends the typed query to DuckDuckGo. The optional Windows SmartScreen setting can send site and download information to Microsoft. Opening websites and using their online services can also send requests to those sites and providers. Website sessions, including Google sign-in, belong to the WebView's local site storage. Nexora does not read a Google account profile, synchronize Chrome data, or guarantee that a site accepts sign-in from an embedded WebView.

On Windows, Nexora's local password records use encryption with a key protected by DPAPI. Equivalent operating-system-backed secret storage is not implemented on every platform. Do not rely on Nexora as a cross-platform password manager.

## Current limitations

- The desktop application relies on system WebViews rather than a shared Chromium engine. Rendering, APIs, and behavior can differ across Windows, Linux, macOS, Android, and iOS.
- Linux overlay input currently fails in the CI interaction smoke check. Linux package compilation is not evidence that the menu and other overlays work.
- Chrome account sync and services that depend on Google's browser backend are outside Nexora's architecture.
- Chrome Web Store installation and full Chrome extension compatibility are not available. Windows WebView2 local extension support has narrower compatibility and is documented by the platform UI.
- iOS distribution cannot be made publicly installable with an unsigned IPA.

Feature status and known gaps are tracked in [CHROME_PARITY.md](docs/CHROME_PARITY.md). Audit evidence and unfinished work are tracked in [PROGRESS.md](docs/PROGRESS.md). These records do not claim complete Chrome parity.

## Release workflows

The main package workflow is [packages.yml](.github/workflows/packages.yml). Additional architectures and packages are configured in [supplemental-packages.yml](.github/workflows/supplemental-packages.yml). A package appears on a GitHub release only after its workflow produces and uploads it. Signing, notarization, and iOS distribution also depend on platform credentials and store configuration.

## License

See [LICENSE-MIT](LICENSE-MIT) and the license metadata in [Cargo.toml](Cargo.toml).
