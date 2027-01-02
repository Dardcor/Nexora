# Nexora audit progress

## Stage 0 — inventory and baseline audit

Status: source inventory complete. Initial build attempts outside the Visual Studio developer environment could not find native SDK headers/libraries; the SDK is installed and the required environment can be loaded with `VsDevCmd.bat`.

Completed:

- Read all 94 tracked text files through their final line and recorded each path, line count, range, and purpose in [`READ_LOG.md`](READ_LOG.md).
- Inspected binary asset size and SHA-256; rendered the Nexora icon files and captured a desktop smoke screenshot from the pre-existing release binary.
- Identified the installed reference browser as Chrome `159.0.8154.113`.
- Started a clean Chrome `about:blank` tab for reference viewing and closed it after capture. The Chrome screenshot was 1280×672; Nexora's smoke image is 1940×1104, so the two images are not a matched comparison pair.
- Created [`CHROME_PARITY.md`](CHROME_PARITY.md) with current source evidence and `Equivalent`, `Partial`, `Missing`, or `Not feasible` status for each reviewed feature group.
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

The published `v0.1.0` release has 14 platform packages and two source archives. Packages cover Windows x64 and ARM64 EXEs and setup installers; Debian x64 and ARM64; Fedora x64 and ARM64; macOS Intel, Apple Silicon, and universal; Android ARM64/x86_64 and four-ABI universal; and an unsigned iOS development IPA. The detailed asset names and signing limits are in [`RELEASE_PLATFORMS.md`](RELEASE_PLATFORMS.md). The historical-tag scanner issue is fixed. Android packaging copies the current Gradle configuration into the tagged source before assembling the universal APK.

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

## Current review update — 2027-01-02

The latest main-branch workflow run recorded in this review is [run 93](https://github.com/Dardcor/Nexora/actions/runs/53315493302), on commit `62f701d`. The run failed in the Linux overlay interaction smoke check. Its trace confirms that the browser draw and redraw handlers complete, but pointer and keyboard input do not reach Tao or the direct GTK signal handlers after XTest and direct X11 injection. The cause has not been identified and no Linux input fix is claimed.

The current root, Android, and iOS README files are in English and include platform-specific prerequisites, local storage and network boundaries, release limitations, and build instructions. The root README embeds the existing Windows desktop capture; that image predates this source revision and is not evidence of cross-platform visual parity.

## Security and source review — 2027-01-02

The current source tree and commit history were reviewed for tracked credential files, embedded secret patterns, unsafe permission-origin assumptions, and sensitive UI event logging. Gitleaks 8.30.1 scanned all reachable Git history and refs with redaction enabled and reported no credential findings. The tracked-file name scan found no environment files, private keys, credential JSON, or database files. This result covers known secret patterns; it does not prove that every form of sensitive data is absent.

Historical commit metadata contains an author email address that is visible in the public repository. It is personal metadata, not a credential. The new root commit will use a GitHub noreply address. The existing `v0.1.0` tag will remain unchanged to preserve the release's source provenance, so commits reachable from that tag remain public.

The supplemental packaging workflow accepts a `workflow_dispatch` ref and reads repository-level Android signing secrets. GitHub documents that a manual dispatch can run against a selected branch or tag after the workflow exists on the default branch. A workflow edited on another branch could therefore expose those secrets if a repository writer dispatches that ref. The local machine does not have the GitHub CLI, and the available GitHub connection cannot inspect deployment environment policies. No server-side environment restriction was verified; this is an open release-security risk, not evidence that a secret has already leaked. Configure a GitHub Environment for the Android signing job with deployment restricted to the protected `main` branch, move the signing secrets into that environment, and remove repository-level copies before treating this path as protected. See [GitHub workflow dispatch behavior](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#workflow_dispatch) and [deployment environments](https://docs.github.com/en/actions/reference/workflows-and-actions/deployments-and-environments).

The non-Windows permission callback was changed to WebKit's default permission handling. Wry 0.58.2 provides only the permission kind to Nexora on Linux and macOS, not the requesting frame and origin. The previous handler keyed a saved decision from the top-level URL, which could grant a request from a different-origin frame. Nexora's custom per-site permission rows are now hidden on those platforms, and the unused custom prompt module was removed. The callback and native prompt behavior were not run on Linux or macOS during this review.

Native UI trace logging now records event kinds without formatting the complete keyboard event, which could include entered text. Source changes were inspected but not built or tested, following the user's instruction to focus on source changes and avoid testing. Linux overlay input remains unresolved; the recorded workflow run 93 is still the latest known failing evidence. Cross-platform behavior, visual parity, and the Android signing environment require platform or GitHub-side verification.

## Unused-file and ignore-rule review — 2027-01-02

The source reference pass found every Rust module connected through the desktop or Rust bridge module graph. Android Java entry points and resources are connected through the manifest, layouts, and activity code; iOS app files are included by the XcodeGen project; packaging scripts and release verifiers are referenced by workflows or build instructions. No unreferenced application source file was identified.

Removed 11 old UI captures that had no active link in the app, README files, or audit documents. Retained the desktop README screenshot, the linked site-settings regression image, and the linked menu smoke image. Removed nested Android and iOS ignore files after consolidating their generated-output and `.DS_Store` coverage into the root `.gitignore`. Removed generic IDE and Swift-package output patterns because this project defines neither an IntelliJ project nor a Swift package. Kept local-data, credential, signing-key, build-output, and package-artifact protections.
