# Nexora source review log

## Scope

This log records the complete tracked-file inventory at commit `f2b17ce27f89dcd3150eaf227f88bb9756037d01`. Every text file was read from its first through last line. Binary files were checked by file size, SHA-256, and image rendering where applicable. Generated or untracked build output was not counted as project source. The audit did not edit source code.

| Path | Lines | Read range | Purpose and review notes |
|---|---:|---|---|
| `.github/workflows/packages.yml` | 215 | 1–215 | Main desktop and Android CI/release matrix, package build steps, asset naming, and upload flow. |
| `.github/workflows/supplemental-packages.yml` | 467 | 1–467 | Supplemental Windows/Linux/macOS/mobile packages, artifact reuse, release notes, and digest generation. |
| `.gitignore` | 49 | 1–49 | Excludes build output, local app data, and generated packaging files. |
| `Cargo.lock` | 4143 | 1–4143 | Locked desktop dependency graph and exact resolved crate versions. |
| `Cargo.toml` | 58 | 1–58 | Rust package metadata, features, dependencies, and target-specific configuration. |
| `LICENSE-MIT` | 21 | 1–21 | Project license text. |
| `README.md` | 70 | 1–70 | Project overview, build entry points, supported targets, and current limitations. |
| `android/.gitignore` | 11 | 1–11 | Android generated build and local files exclusions. |
| `android/README.md` | 34 | 1–34 | Android build prerequisites, commands, package output, and known distribution constraints. |
| `android/app/build.gradle` | 63 | 1–63 | Android app ID, SDK levels, dependencies, signing, and Rust build integration. |
| `android/app/src/main/AndroidManifest.xml` | 34 | 1–34 | Android permissions, exported activity, app metadata, and network policy binding. |
| `android/app/src/main/java/com/dardcor/nexora/BrowserActivity.java` | 565 | 1–565 | Android browser UI, WebView lifecycle, profile/data handling, navigation, and native bridge calls. |
| `android/app/src/main/java/com/dardcor/nexora/DownloadOrigin.java` | 28 | 1–28 | Download origin validation and normalization. |
| `android/app/src/main/java/com/dardcor/nexora/Downloads.java` | 188 | 1–188 | Android download request handling, storage destination, and completion state. |
| `android/app/src/main/res/drawable-nodpi/nexora.png` | Binary, 101632 bytes | Full binary; SHA-256 recorded | Android launcher artwork; visually inspected and compared with desktop icon source. |
| `android/app/src/main/res/drawable/add.xml` | 7 | 1–7 | Android vector add icon. |
| `android/app/src/main/res/drawable/back.xml` | 7 | 1–7 | Android vector back icon. |
| `android/app/src/main/res/drawable/bookmark.xml` | 7 | 1–7 | Android vector bookmark icon. |
| `android/app/src/main/res/drawable/close.xml` | 7 | 1–7 | Android vector close icon. |
| `android/app/src/main/res/drawable/field.xml` | 5 | 1–5 | Android address/search field background shape. |
| `android/app/src/main/res/drawable/forward.xml` | 7 | 1–7 | Android vector forward icon. |
| `android/app/src/main/res/drawable/menu.xml` | 7 | 1–7 | Android vector menu icon. |
| `android/app/src/main/res/drawable/reload.xml` | 7 | 1–7 | Android vector reload icon. |
| `android/app/src/main/res/drawable/saved.xml` | 7 | 1–7 | Android vector saved/bookmark state icon. |
| `android/app/src/main/res/drawable/search.xml` | 7 | 1–7 | Android vector search icon. |
| `android/app/src/main/res/layout/browser.xml` | 73 | 1–73 | Android browser control and WebView layout. |
| `android/app/src/main/res/layout/entry.xml` | 12 | 1–12 | Android history/bookmark/download entry layout. |
| `android/app/src/main/res/values-in/strings.xml` | 42 | 1–42 | Indonesian Android UI strings. |
| `android/app/src/main/res/values-night/palette.xml` | 12 | 1–12 | Android night palette. |
| `android/app/src/main/res/values/palette.xml` | 12 | 1–12 | Android default palette. |
| `android/app/src/main/res/values/strings.xml` | 42 | 1–42 | Default Android UI strings. |
| `android/app/src/main/res/values/styles.xml` | 12 | 1–12 | Android application theme and widget styles. |
| `android/app/src/main/res/xml/data_extraction_rules.xml` | 17 | 1–17 | Android backup and device-transfer rules. |
| `android/app/src/main/res/xml/network_security_config.xml` | 13 | 1–13 | Android cleartext and certificate trust policy. |
| `android/build.gradle` | 3 | 1–3 | Android root plugin configuration. |
| `android/native/Cargo.lock` | 1471 | 1–1471 | Locked Android native Rust dependency graph. |
| `android/native/Cargo.toml` | 20 | 1–20 | Android native Rust crate metadata, features, and dependencies. |
| `android/native/src/lib.rs` | 283 | 1–283 | Android JNI bridge to browser core, database lifecycle, and exported operations. |
| `android/settings.gradle` | 15 | 1–15 | Android project and module configuration. |
| `android/tests/DownloadOriginTest.java` | 21 | 1–21 | Existing Android download-origin unit tests. |
| `assets/icon-256.png` | Binary, 101632 bytes | Full binary; SHA-256 recorded | Desktop artwork; visually inspected. |
| `assets/icon-32.rgba` | Binary, 4096 bytes | Full binary; SHA-256 recorded | 32×32 RGBA window icon pixel buffer. |
| `assets/icon-512.png` | Binary, 355939 bytes | Full binary; SHA-256 recorded | High-resolution desktop artwork; visually inspected. |
| `assets/icon.ico` | Binary, 145058 bytes | Full binary; SHA-256 recorded | Windows multi-resolution icon container. |
| `build.rs` | 23 | 1–23 | Windows resource setup and non-Windows build behavior. |
| `ios/.gitattributes` | 1 | 1–1 | iOS project file attributes. |
| `ios/.gitignore` | 4 | 1–4 | iOS generated project and build output exclusions. |
| `ios/App/Browser.swift` | 330 | 1–330 | iOS browser view, tabs, WebKit navigation, local persistence, and private mode. |
| `ios/App/DownloadShelf.swift` | 134 | 1–134 | iOS download presentation and file handling. |
| `ios/App/NexoraApp.swift` | 304 | 1–304 | iOS app shell, profile/settings views, navigation, and Rust bridge lifecycle. |
| `ios/App/NexoraBridge.h` | 4 | 1–4 | C declarations for the iOS Rust bridge. |
| `ios/README.md` | 31 | 1–31 | iOS generation, Rust framework, build, and distribution instructions. |
| `ios/build-rust.sh` | 26 | 1–26 | Rust target selection and static-library build script for simulator/device. |
| `ios/native/Cargo.lock` | 1386 | 1–1386 | Locked iOS native Rust dependency graph. |
| `ios/native/Cargo.toml` | 15 | 1–15 | iOS native Rust crate metadata, dependency features, and target setup. |
| `ios/native/src/lib.rs` | 200 | 1–200 | iOS Rust FFI bridge, local database and profile operations. |
| `ios/project.yml` | 40 | 1–40 | Xcode project generation settings, targets, signing, and resources. |
| `packaging/macos.sh` | 91 | 1–91 | macOS app bundle and DMG assembly. |
| `packaging/nexora.desktop` | 8 | 1–8 | Linux desktop entry metadata. |
| `packaging/nexora.spec` | 31 | 1–31 | Fedora RPM package metadata and install paths. |
| `packaging/verify-release-assets.py` | 62 | 1–62 | Release asset set and checksum verification. |
| `packaging/windows.iss` | 74 | 1–74 | Windows installer architecture, files, shortcuts, and install options. |
| `src/app.rs` | 113 | 1–113 | Browser app state initialization, action routing, and local state transitions. |
| `src/browser.rs` | 2004 | 1–2004 | Core browser/tab state, navigation, storage integration, downloads, permissions, and lifecycle. |
| `src/commands.rs` | 256 | 1–256 | UI-to-browser action types and command payloads. |
| `src/desktop.rs` | 520 | 1–520 | Desktop window, event loop, native graphics/WebView integration, and platform behavior. |
| `src/downloads.rs` | 85 | 1–85 | Shared download state and metadata operations. |
| `src/engine/mod.rs` | 6 | 1–6 | Browser engine module exports. |
| `src/engine/nano_reader.rs` | 119 | 1–119 | Built-in reader-mode extraction and view state. |
| `src/engine/tab_freezer.rs` | 57 | 1–57 | Tab activity policy and freeze scheduling. |
| `src/engine/tabs.rs` | 369 | 1–369 | Tab model, creation, selection, restore, and related state operations. |
| `src/favicon.rs` | 83 | 1–83 | Favicon extraction, caching, and rendering data. |
| `src/file_dialog.rs` | 124 | 1–124 | Platform file picker and save/open path handling. |
| `src/landscape.rs` | 97 | 1–97 | Built-in new-tab landscape background generation and drawing. |
| `src/lib.rs` | 8 | 1–8 | Rust crate public modules and exports. |
| `src/main.rs` | 219 | 1–219 | Desktop entry point, window/WebView setup, event loop, and smoke mode. |
| `src/native_extensions.rs` | 160 | 1–160 | Windows extension metadata and native WebView2 extension integration. |
| `src/native_graphics.rs` | 323 | 1–323 | Desktop graphics context and native rendering setup. |
| `src/native_ui.rs` | 4371 | 1–4371 | Desktop browser chrome, internal pages, menus, settings, dialogs, and action rendering. |
| `src/native_windows.rs` | 716 | 1–716 | Windows WebView2 permissions, download, profile, and native event handlers. |
| `src/navigation.rs` | 191 | 1–191 | URL classification, search routing, and navigation validation. |
| `src/security/headers.rs` | 112 | 1–112 | URL cleanup and request-level security filtering. |
| `src/security/mod.rs` | 38 | 1–38 | Security module wiring and manager setup. |
| `src/security/permissions.rs` | 279 | 1–279 | Site permission state, origin handling, and persistence behavior. |
| `src/security/shield.rs` | 370 | 1–370 | Nexora Shield rules, domain/path matching, counters, and exceptions. |
| `src/shortcuts.rs` | 114 | 1–114 | Keyboard shortcut mapping and action dispatch. |
| `src/tab_webview.rs` | 259 | 1–259 | WebView construction, navigation hooks, popup decisions, request filtering, and site data. |
| `src/vault/credentials.rs` | 240 | 1–240 | Credential records, origin checks, and encrypted credential operations. |
| `src/vault/crypto.rs` | 144 | 1–144 | Secret encryption/key derivation and credential cryptographic helpers. |
| `src/vault/db.rs` | 1855 | 1–1855 | SQLite schema, migrations, profiles, history, bookmarks, downloads, settings, and persistence queries. |
| `src/vault/mod.rs` | 13 | 1–13 | Vault module exports and platform key setup. |
| `src/vault/storage.rs` | 227 | 1–227 | OS data paths, profile directories, private data lifecycle, and filesystem permissions. |
| `src/vault/windows_key.rs` | 109 | 1–109 | Windows DPAPI key wrapping and key storage. |
| `src/window.rs` | 58 | 1–58 | Native window configuration and platform window integration. |

## Comment scan

At the baseline commit, the source review found no Rust, Java, Swift, C header, XML, Python, or shell line/block comments. Rust attributes such as `#[cfg]` and `#[derive]`, C and Inno Setup preprocessor directives, and shell shebangs are directives rather than source comments. Cargo lockfiles retain Cargo-generated header notices. A token-aware Rust checker was added later and is enforced by both package workflows.

## Baseline observations

- `src/native_ui.rs` renders web-page menus as a top panel, so opening the panel reduces the WebView area and shifts page content.
- UI rendering calls SQLite-backed helpers synchronously in several paths, including bookmark, history, setting, and favicon lookups.
- `src/tab_webview.rs` denies the WebView new-window request after routing the URL to an ordinary tab; popup-based sign-in may lose expected popup behavior.
- Navigation filtering passes the navigation URL as both the site and request URL. The separate resource-request path has more context.
- Shield matching is a small domain and path rule implementation, not a full browser-grade filter-list engine.
- DevTools are enabled in the shared WebView builder.
- Private-profile cleanup uses age-based directory removal at startup; a second process can overlap a long-lived private session.
- The memory-freezing path is Windows-specific; cross-platform behavior needs separate measurement.
- Android and iOS UI are Java and Swift around native system WebViews; the Rust bridge currently supplies shared browser data operations.
- Build workflows cover multiple targets, but iOS output remains unsigned and macOS packages are not notarized; SmartScreen trust requires Authenticode signing.

## Commands and evidence

- Source/build attempt: `cargo run --locked -- --smoke-test` failed while compiling native dependencies because the local MSVC toolchain could not find `stddef.h` from the Windows SDK/include environment.
- Existing binary baseline: `target/release/nexora.exe --smoke-test` exited successfully and wrote [`baseline-desktop-smoke.png`](baseline-desktop-smoke.png). This binary predates this audit and is not proof that current source builds.
- Chrome reference: installed Chrome `159.0.8154.113`; a blank `about:blank` tab was viewed at 1280×672 logical pixels. Its screenshot is not stored in the repository. The Nexora smoke image is 1940×1104, so pixel-for-pixel comparison is not claimed.
- No test suite was run during Stage 0.

## Follow-up review on 2026-12-29

| Path | Lines | Read range | Purpose and review notes |
|---|---:|---|---|
| `README.md` | 70 | 1–70 | Re-read the release and platform section; added a link to the release platform matrix. |
| `docs/PROGRESS.md` | 80 | 1–80 | Recorded the Linux/macOS CI regressions, current published asset gap, and iOS signing boundary. |
| `docs/RELEASE_PLATFORMS.md` | 45 | 1–45 | New observed-release inventory, supplemental package matrix, and platform support boundary. |
| `src/native_ui.rs` | 4462 | 206–220, 1360–1390 | Replaced an unguarded Windows-only permission field read with the existing cfg-aware layout helper. |
| `src/downloads.rs` | 202 | 1–55 | Limited Windows Zone.Identifier content helpers to Windows builds and test builds after Linux CI reported dead-code warnings. |

The GitHub Releases API for `v0.1.0` returned five install assets. The supplemental package workflow defines additional Windows, Linux, macOS, Android, and development-only iOS outputs. GitHub Actions run 38 passed source-policy, Android, Windows, Linux, and both macOS jobs. Supplemental run 13 passed source validation, Windows ARM64, Windows installers, Linux ARM64, both Fedora RPMs, and macOS universal/iOS development. Android failed because the tagged Android root `build.gradle` selected AGP 8.11.1, which is incompatible with Gradle 9.9.4. Updated the workflow to copy current `android/settings.gradle`, `android/build.gradle`, and `android/app/build.gradle` before assembly. The iOS limitation is supported by Apple's distribution documentation: registered-device IPA distribution requires signing and provisioning, while general beta/public distribution uses TestFlight or App Store Connect.

## Working-tree review on 2026-12-30

Re-read the changed files listed here after the browser UI, profile/history, security-event, and cross-platform bridge edits. The repository inventory count at this review is 101 tracked paths; generated target output and the untracked screenshot evidence are excluded.

| Path | Lines | Review scope |
|---|---:|---|
| `Cargo.toml` | 56 | Release build profile. |
| `android/native/src/lib.rs` | 265 | Visit deletion bridge and profile-scoped persistence. |
| `ios/App/Browser.swift` | 296 | iOS history interaction and local persistence boundary. |
| `ios/native/src/lib.rs` | 190 | iOS visit deletion bridge. |
| `src/browser.rs` | 2053 | Owned browser windows, panel dismissal, profile routing, and browser actions. |
| `src/commands.rs` | 258 | New browser actions and event payloads. |
| `src/main.rs` | 238 | Windows overlay window and event routing. |
| `src/native_graphics.rs` | 402 | Foreground surface lifecycle and repaint. |
| `src/native_ui.rs` | 4575 | Site panel anchor, wrapped permission controls, menu/settings layout, and responsive geometry test. |
| `src/native_windows.rs` | 776 | WebView focus and Escape handling, plus foreground overlay region. |
| `src/tab_webview.rs` | 274 | WebView event hookup for panel dismissal. |
| `src/vault/db.rs` | 1852 | Individual visit deletion and active/default profile semantics. |
| `tools/check_rust_comments.rs` | 191 | Token-aware Rust comment scan and scanner tests. |

Windows validation on this review: `cargo fmt --check`, `cargo test --locked` (63 tests), `cargo clippy --all-targets --locked -- -D warnings`, `cargo build --locked`, and the three comment-scanner tests passed. The scanner reported no Rust comments in the CI-scanned source paths. The UI test covers menu and site panels across the viewport/DPI/tab matrix recorded in `PROGRESS.md`; it does not establish pixel parity or validate mobile runtime behavior.

## Documentation review on 2027-01-02

| Path | Review scope |
|---|---|
| `README.md` | Rewrote the project overview, desktop screenshot caption, release asset coverage, build commands, local data boundaries, online requests, platform limitations, and workflow references in English. |
| `android/README.md` | Rewrote APK installation, ABI coverage, pinned CI toolchain prerequisites, build commands, and signing guidance in English. |
| `ios/README.md` | Rewrote iOS and iPadOS architecture, storage, distribution, simulator/device build instructions, and bridge ownership in English. |
| `docs/RELEASE_PLATFORMS.md` | Replaced the stale five-package inventory with the 14 platform packages and two source archives currently listed on the `v0.1.0` release. |
| `docs/PROGRESS.md` | Updated the release inventory and recorded the unresolved Linux input smoke failure from CI run 93. |
| `docs/CHROME_PARITY.md` | Changed status labels to English and linked the later CI evidence for the Linux input issue. |

Checked all relative links referenced by the README files and the desktop screenshot path. `git diff --check` reported no whitespace errors. No source code was changed in this documentation pass.

## Security review extension on 2027-01-02

The pre-squash `main` snapshot reviewed for this extension was `cb0edee5472ee256245bda6964034e389f4c38c3`, with 69 first-parent commits and 115 tracked paths. Gitleaks 8.30.1 scanned all reachable history and refs with redaction enabled. The scan reported no credential findings. The project was also reviewed for tracked credential-like filenames and for permission-origin and UI event logging paths.

| Path | Review scope |
|---|---|
| `src/main.rs` | Replaced raw native keyboard-event debug output with event-kind-only diagnostics. |
| `src/tab_webview.rs` | Removed the non-Windows permission callback that derived requester origin from the top-level URL; retained WebKit default handling. |
| `src/native_ui.rs` | Limited custom per-origin permission controls to WebView2 and stated the WebKit-native permission behavior on Linux/macOS. |
| `src/native_permissions.rs` | Removed the custom non-Windows permission prompt after its unsafe origin fallback became unused. |
| `docs/CHROME_PARITY.md` | Updated the cross-platform permission behavior and marked runtime behavior not tested. |
| `docs/PROGRESS.md` | Recorded the history scan, privacy finding, dispatch-secrets risk, permission fix, and untested platform limitations. |

No build, test suite, or app run was performed for this extension. GitHub deployment environment policies could not be inspected from this machine; the Android signing workflow risk remains open until the repository is configured as described in `PROGRESS.md`.

The source and ignore-rule usage pass then removed 11 unreferenced historical UI captures and the now-redundant nested `android/.gitignore` and `ios/.gitignore` files. Root `.gitignore` retains the active build-output, local-data, signing-material, secret-file, and release-package exclusions. The final working-tree index contains 101 tracked paths, including 77 files under `src`, `android`, `ios`, and `tools`.
