# Nexora audit progress

## Stage 0 — inventory and baseline audit

Status: source inventory complete. Initial build attempts outside the Visual Studio developer environment could not find native SDK headers/libraries; the SDK is installed and the required environment can be loaded with `VsDevCmd.bat`.

Completed:

- Read all 94 tracked text files through their final line and recorded each path, line count, range, and purpose in [`READ_LOG.md`](READ_LOG.md).
- Inspected binary asset size and SHA-256; rendered the Nexora icon files and captured a desktop smoke screenshot from the pre-existing release binary.
- Identified the installed reference browser as Chrome `159.0.8154.113`.
- Started a clean Chrome `about:blank` tab for reference viewing and closed it after capture. The Chrome screenshot was 1280×672; Nexora's smoke image is 1940×1104, so the two images are not a matched comparison pair.
- Created [`CHROME_PARITY.md`](CHROME_PARITY.md) with current source evidence and `Sama`, `Sebagian`, `Belum`, or `Tidak bisa` status for each reviewed feature group.
- Scanned source comment markers. No Rust, Java, Swift, C-header, or XML comments were found. A token-aware CI checker is not present.
- Recorded the baseline before implementation; source changes are tracked below in Stage 1.

Validation record:

- An initial `cargo run --locked -- --smoke-test` outside the Visual Studio developer environment failed during native dependency compilation because `stddef.h` was not on the compiler include path.
- `target/release/nexora.exe --smoke-test`: succeeded using the pre-existing binary. It is not evidence of a successful build from the audited source revision.
- The Windows SDK headers and libraries were later found installed. Loading `VsDevCmd.bat` provided the correct compiler environment for Stage 1 validation.

Stage 0 findings to prioritize after approval:

1. Menus and popovers on web pages use a layout panel and shift the WebView instead of floating above it.
2. SQLite-backed reads occur in render paths and can block frames.
3. WebView new-window requests are denied after being converted to a regular tab, which can disrupt popup flows such as OAuth.
4. Shield matching is limited compared with Chrome Safe Browsing and full filter lists; cross-platform subresource filtering remains incomplete.
5. DevTools are enabled through the common WebView builder.
6. Private directory cleanup needs process ownership/locking so it cannot remove an active session.
7. Memory freezing is Windows-only and has not been measured against a documented low-RAM baseline.
8. Desktop, Android, and iOS use distinct UI layers and platform WebViews; identical rendering behavior cannot be assumed across operating systems.
9. The package pipeline includes unsigned Windows and iOS artifacts and an ad-hoc-signed, unnotarized macOS image.
10. Several Chrome services depend on Google account/cloud infrastructure and cannot be made equivalent while keeping Nexora's no-account, local-only data model.

## Stage 1 — confirmed defects and targeted fixes

Status: in progress. The user approved implementation of all stages, so work continues without another approval gate.

Implemented in the working tree:

- Changed the Windows permission prompt, find bar, and browser control popovers to foreground areas so they no longer consume page layout height.
- Made the permission prompt and find bar width respond to narrow windows.
- Added explicit unchecked checkbox outlines and readable labels for theme, accent, and zoom settings.
- Added contrast treatment to new tab shortcut and appearance controls. The new tab search field already has a painted search icon and placeholder in source; no duplicate control was added.
- Added a 200 ms SQLite settings cache and invalidation on writes and profile switches. Cache keys include profile identity to avoid cross-profile value reuse.
- Escaped SQL `LIKE` metacharacters in history and omnibox searches.
- Added an exclusive Windows file handle for each active private WebView directory. Stale cleanup skips a directory while another process holds that handle.
- Added an extra confirmation before opening downloads with executable or script extensions. Successful Windows downloads receive a Zone.Identifier stream with the internet zone and only the validated origins, excluding paths, query tokens, and fragments; a stream-write failure appears on the download record. Download completion itself does not launch files.
- Separated top-level navigation filtering from third-party resource filtering. Navigating to a known tracker host is blocked unless its site exception is disabled; generic path patterns are not used to block direct user navigation.
- Added a Rust token-aware comment scanner with tests for URLs, raw strings, character literals, lifetimes, attributes, and shebangs, and wired it into package and supplemental release workflows.
- Added focused tests for literal search matching, settings cache mutations/profile switches, display-value labels, and executable download extensions. Added a Windows-only lock test.

Validation:

- `cargo fmt --check`: passed after formatting.
- `cargo test --locked`: passed, 61 Windows tests, 0 failures after the navigation-filter and Mark of the Web regressions were added.
- `cargo clippy --all-targets --locked -- -D warnings`: passed.
- `cargo build --locked --release`: passed; the first clean release build took 8m 40s and the latest incremental build took 26.89s.
- The token-aware comment scanner passed 3 tests and scanned `src`, `android/native/src`, `ios/native/src`, `tools`, and `build.rs` without finding Rust comments.
- `target/release/nexora.exe --smoke-test` with the main menu open: passed. Captured [`smoke-1280x672-menu.png`](smoke-1280x672-menu.png) at 1280×672, matching the logical dimensions recorded for the Chrome baseline. It shows the menu floating above the new tab page without pushing the page down.
- The smoke screenshot contains the new tab page rather than a live WebView page. Popup positioning over third-party web content, multi-DPI behavior, IME, and multimonitor behavior remain unverified.
- GitHub Actions run 36 exposed one non-Windows code path that still read the Windows-only permission field. Replaced that read with the cross-platform `pending_permission_space` method.
- GitHub Actions run 37 exposed two Windows-only download-origin helpers as dead code on Linux. Restricted those helpers and their URL import to Windows builds and tests. Local Windows validation passed after the fix; run 38 later passed Linux, both macOS targets, Android, and Windows.
- GitHub Actions run 38 passed all source, Android, Windows, Linux, and macOS checks. The supplemental v0.1.0 dispatch then exposed that the historical tag does not contain the comment scanner added later. The workflow now checks out its own current revision separately and applies that scanner to the tagged source before packaging.

Open work in Stage 1:

- Reproduce and fix new-window/OAuth opener behavior without weakening popup controls.
- Review dangerous download opening, pause/resume/cancel lifecycle, origin markers, and warning behavior.
- Implement or narrow any further changes only with evidence and a focused regression check.

## Release platform audit

The published `v0.1.0` release currently has five assets: Windows x64 EXE, Debian x64 package, Intel and Apple Silicon DMGs, and an Android APK for ARM64 and x86_64. The repository has a separate supplemental workflow that can add Windows ARM64 and setup installers, Debian ARM64, Fedora x64 and ARM64 RPMs, a universal macOS DMG, a four-ABI Android APK, and an unsigned iOS development IPA. The historical-tag scanner issue is fixed. Android packaging also needs current AGP configuration: the workflow now copies current `settings.gradle`, root `build.gradle`, and app `build.gradle` into the tagged source before universal APK assembly.

The unsigned iOS IPA is not a public install package. An installable iOS/iPadOS build needs Apple signing and provisioning; ad hoc distribution is restricted to registered devices, while broad distribution uses App Store Connect or TestFlight. The release matrix is documented in [`RELEASE_PLATFORMS.md`](RELEASE_PLATFORMS.md).

## Later stages

Stages 2–7 remain open: architecture and UI/database boundary, visual and responsive comparison, menu/settings coverage, browser workflows, security review, and measured performance/distribution. No Chrome parity or performance target is claimed until evidence is recorded. The system WebView engine and lack of Chrome/Google cloud services remain architectural boundaries.

## Current implementation update — 2026-12-30

The current Windows pass addressed the site-settings placement defect and the native popup interaction path. The site-settings area now takes its horizontal position from the site identity control in the address bar. Permission rows wrap when the viewport cannot fit all controls on one line. The pre-fix narrow-window capture is [`p0-site-panel-before.png`](p0-site-panel-before.png); it records the clipped, right-aligned state that the regression check covers.

Other working-tree changes in this pass add a Windows-owned foreground surface for menus and popovers, dismiss panels on Escape and outside/page focus, make responsive controls wrap, keep the active tab in view, update history deletion to target one visit, and preserve the current window's stored profile when the default profile changes. These changes are local working-tree edits; release state has not been changed.

Validation on Windows, 2026-12-30:

- `cargo fmt --check`: passed.
- `cargo test --locked`: passed, 49 library tests and 14 desktop tests.
- `cargo clippy --all-targets --locked -- -D warnings`: passed.
- `cargo build --locked`: passed.
- Comment-checker tests: 3 passed; the checker scanned `src`, `android/native/src`, `ios/native/src`, `tools`, and `build.rs` without reporting Rust comments.
- `native_ui::tests::menu_fits_responsive_windows`: passed for menu and Windows site settings at 360×480, 500×600, 800×600, 1280×720, 1920×1080, and 2560×1440; 100%, 125%, 150%, and 200% scale; and 1, 10, 26, 50, and 100 tabs. It verifies panel bounds and the site panel's relationship to its toolbar anchor.

The responsive geometry test does not prove visual parity with Chrome. Matching screenshots, keyboard focus and IME, monitor transitions, actual high-DPI hardware, other desktop OSs, Android/iOS builds, and memory measurements remain unverified. Windows UI interaction was not recorded as a post-fix screenshot, so the pre-fix image is evidence of the reproduced bug, not evidence of a pixel-identical final design.
