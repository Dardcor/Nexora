# Chrome parity baseline

## Reference and evidence boundary

Reference browser: Google Chrome `159.0.8154.113`, installed on the Windows 11 laptop. A blank `about:blank` page was used to avoid comparing website content. The visible Chrome window was 1280×672 logical pixels with a dark browser theme. The Nexora smoke image is 1940×1104 and came from a pre-existing release executable; no exact-size side-by-side screenshot comparison was made. Therefore visual ratings below are source-level audit ratings, not pixel measurements.

Source-only review update, 2026-12-31: popup routing and denial policy, profile site-data deletion ordering, overlay input/focus handling, mobile crash recovery, Android download prompt ownership, and release DevTools policy were reviewed and changed in the working tree. No build, test suite, or UI run was performed during that review. Later CI runs built the Windows, macOS, and Android targets; the Linux overlay interaction smoke check still fails. See the current evidence in [PROGRESS.md](PROGRESS.md).

`Equivalent` means observed equivalent behavior and appearance. `Partial` means an implementation exists but has a known behavioral, platform, or visual gap. `Missing` means no implementation was found in the audited source. `Not feasible` means the requirement conflicts with the current architecture or depends on an unavailable external Chrome/Google service. “Evidence” refers to source paths or an observed limitation; test status is explicitly marked `Not tested` unless a specific baseline action is recorded.

## Window and navigation UI

| Feature or UI element | Chrome reference behavior | Nexora status | Evidence and next verification |
|---|---|---|---|
| Windows title bar and caption controls | Native title bar, correctly hit-tested minimize, maximize/restore, and close controls | Partial | `src/window.rs`, `src/native_ui.rs`; screenshot exists but sizes differ. Compare matched window dimensions and DPI. |
| Tab strip base geometry | Chrome tabs use flexible widths, clipped labels, active-tab surface, separators, and a new-tab button | Partial | `src/native_ui.rs`; user screenshots show truncated labels and generic favicon placeholders. Measure at matching DPI. |
| Tab favicon and title updates | Page icon and title update from the active WebView | Partial | `src/browser.rs`, `src/favicon.rs`, `src/native_ui.rs`; validate delayed title/favicon and missing icons. |
| Tab close and new-tab actions | Close buttons, middle-click close, and new-tab button/shortcut | Partial | `src/native_ui.rs`, `src/shortcuts.rs`; test mouse and keyboard input. |
| Tab overflow and many-tab sizing | Chrome reduces tab widths and provides tab search/overflow controls | Partial | `src/native_ui.rs`, `src/engine/tabs.rs`; many-tab layout needs matched screenshot and interaction testing. |
| Tab drag reorder | Dragging tabs changes their order | Partial | `src/native_ui.rs`, `src/engine/tabs.rs`; source supports tab order operations, UI parity not proven. |
| Pinned tabs | Pinned tabs use compact icon-only treatment and persist | Partial | `src/engine/tabs.rs`, `src/native_ui.rs`; compare persistence and width. |
| Tab groups | Named, colored groups can be collapsed and restored | Partial | `src/engine/tabs.rs`, `src/native_ui.rs`; named, colored groups, collapse, and edit controls exist. Chrome parity and persistence need interaction testing. |
| Tab search | Search open tabs from Chrome's tab search control | Partial | `src/native_ui.rs`, `src/shortcuts.rs`; the menu and `Ctrl+Shift+A` open a title/URL filter for current tabs. Placement and interaction parity are unverified. |
| Tab context menu | Chrome offers close, pin, duplicate, mute, move, and group actions | Partial | `src/native_ui.rs`; available actions differ and need item-by-item inventory. |
| Omnibox shape, placement, and focus | Address/search bar combines URL display, search, and edit behavior | Partial | `src/native_ui.rs`; current bar is custom egui UI, not Chrome UI. Pixel parity is unmeasured. |
| Omnibox suggestions | Suggestions combine local history, bookmarks, and search completion | Partial | `src/vault/db.rs`, `src/native_ui.rs`; current result limits and ranking differ. |
| URL classification and search routing | Input recognizes URLs, searches, and browser internal routes | Partial | `src/navigation.rs`; test URL edge cases and keyboard submission. |
| Site information and connection details | Chrome provides a site identity/security popover and per-site permissions | Partial | `src/native_ui.rs`, `src/security/permissions.rs`; the site panel is positioned from the address-bar identity control and its permission rows wrap in the responsive layout test. [`p0-site-panel-before.png`](p0-site-panel-before.png) records the pre-fix clipping. Matched Chrome geometry and post-fix screenshot are still needed. |
| Back and forward controls | Navigate through WebView history, disabled at history boundaries | Partial | `src/browser.rs`, `src/native_ui.rs`; verify native history synchronization. |
| Reload and stop loading | Reload control changes to stop during navigation | Partial | `src/native_ui.rs`, `src/tab_webview.rs`; dynamic icon/state parity needs testing. |
| Home button | Optional toolbar home control navigates to configured home page | Partial | `src/native_ui.rs`, `src/vault/db.rs`; compare settings and behavior. |
| Bookmark star | Toggle bookmark and expose saved state | Partial | `src/native_ui.rs`, `src/vault/db.rs`; persistence exists, visuals and dialog differ. |
| Bookmarks bar | Chrome can show/hide a bar with folders and overflow | Partial | `src/native_ui.rs`, `src/vault/db.rs`; compare drag, folders, and overflow. |
| Browser menu | Chrome menu groups common actions, settings, history, downloads, and help | Partial | `src/native_ui.rs`; Help and feedback now opens a local Nexora help page with user-triggered documentation and issue links. Menu layout and item coverage still differ. |
| Menu popover position | Menus float over page content without changing its layout | Partial | `src/native_ui.rs`, `src/native_graphics.rs`, `src/native_windows.rs`; Windows panels use an owned foreground surface, and Linux uses a GTK input region. Linux Xvfb interaction smoke fails before the menu opens: no Tao or GTK input event is observed after xdotool pointer and keyboard input. IME, physical DPI transitions, multimonitor, outside-click delivery, and matched screenshot behavior remain unverified. |
| Toolbar extensions control | Chrome exposes installed extensions and per-site access | Partial | `src/native_extensions.rs`, `src/native_ui.rs`; native Windows extension support only, not Chrome Web Store parity. |
| Profile button and profile picker | Chrome shows profile identity and lets users switch/create profiles | Partial | `src/vault/db.rs`, `src/native_ui.rs`; local profile flows exist but differ in controls and lifecycle. |
| Window sharing/QR/cast controls | Chrome exposes page sharing and supported device integrations | Missing | No equivalent complete surface found. |
| Responsive narrow-window layout | Controls rearrange or overflow while remaining reachable | Partial | `src/native_ui.rs`; a geometry test covers six viewport sizes, four scale factors, and 1–100 tabs for menu and Windows site-settings panels. Full interaction and matched visual comparison remain unverified. |

## Browser workflows and pages

| Feature or page | Chrome reference behavior | Nexora status | Evidence and next verification |
|---|---|---|---|
| New tab page | Search, shortcuts, background, and customization controls | Partial | `src/native_ui.rs`, `src/landscape.rs`; custom page exists; layout and responsive behavior differ. |
| History page | Individual visits, search, date grouping, and deletion | Partial | `src/native_ui.rs`, `src/vault/db.rs`; local history exists; user requested separate visits, test duplicates and ordering. |
| Bookmarks manager | Tree/folders, search, editing, import/export, and drag operations | Partial | `src/native_ui.rs`, `src/vault/db.rs`; local bookmark operations exist; import/export parity not found. |
| Downloads page and shelf | Progress, open/show in folder, cancel, retry, and remove actions | Partial | `src/downloads.rs`, `src/native_windows.rs`, platform download files; completed entries open only after the user selects Open. Potentially executable extensions require a second confirmation. Windows writes an Internet-zone `Zone.Identifier` containing validated origins without URL paths or query tokens and exposes a write failure on the download record. Pause/resume and cross-platform download controls remain incomplete. |
| Clear browsing data | Time range and data-type selection, including cookies and cache | Partial | `src/native_ui.rs`, `src/vault/db.rs`, `src/tab_webview.rs`; verify engine cookies/cache deletion and date ranges. |
| Settings navigation and search | Searchable settings with stable categories and deep links | Partial | `src/native_ui.rs`; settings exist but are not Chrome-complete. |
| Startup and home page options | Restore previous session, open configured pages, or new tab | Partial | `src/vault/db.rs`, `src/native_ui.rs`; validate across crash, normal close, and profile switch. |
| Reader mode | Extract and render a readable article view | Partial | `src/engine/nano_reader.rs`; compare site support, accessibility, and exit behavior. |
| Keyboard shortcuts | Chrome shortcuts for tabs, navigation, history, downloads, and search | Partial | `src/shortcuts.rs`; audit the full Chrome shortcut catalogue and platform differences. |
| Context menu on web content | Page-specific link, image, selection, save, and inspect operations | Partial | `src/native_ui.rs`, `src/tab_webview.rs`; item coverage depends on WebView platform hooks. |
| Popup windows and OAuth | Open requested windows/popups with correct opener lifecycle | Partial | Desktop requests are routed to Nexora-managed tabs after URL, Shield, HTTPS-only, and rate-limit checks; Windows checks WebView2 `IsUserInitiated`, and Linux checks WebKitGTK `NavigationAction::is_user_gesture`. Desktop routing does not preserve `window.opener`. macOS popup requests are denied because the locked Wry callback does not expose a trustworthy gesture flag. iOS creates a WKWebView linked to its opener. OAuth behavior remains unverified. |
| Find in page | Find text with match count, next/previous, and close | Partial | `src/native_ui.rs`, `src/native_windows.rs`; platform support and match feedback require verification. |
| Print and save page | Native print, PDF, and page save workflows | Partial | Platform WebView support is limited; audit actual UI entry points and behavior by OS. |
| Translate | Offer page translation and preserve language preferences | Missing | No translation pipeline or service integration found. |
| Reading list | Save pages for later, mark read, and remove | Missing | No dedicated reading-list model/UI found. |
| Tab restore and recently closed | Restore recently closed tabs/windows and session state | Partial | `src/engine/tabs.rs`, `src/vault/db.rs`; verify crash recovery and closed-tab history. |
| Multiple windows | Create and manage independent browser windows | Partial | `src/browser.rs`, `src/desktop.rs`; popup flow and cross-window state need verification. |

## Profiles, privacy, and site data

| Feature | Chrome reference behavior | Nexora status | Evidence and next verification |
|---|---|---|---|
| Local browser profiles | Separate history, settings, bookmarks, sessions, and site data | Partial | `src/vault/db.rs`, `src/vault/storage.rs`; desktop profile storage uses a per-profile lease, and deletion refuses while another window holds it. macOS also requests WebKit to remove the profile's persistent store. Cross-platform isolation and deletion behavior remain unverified. |
| Google website sign-in persistence | Site cookies and storage persist per normal profile | Partial | `src/tab_webview.rs` and profile storage; desktop profile stores have a lease and isolation path. Google login across restart and multiple profiles remains unverified. A website account does not automatically rename the Nexora local profile. |
| Chrome browser account sign-in | Chrome account identity can unlock Google sync and connected services | Not feasible | Nexora explicitly has no cloud account or sync server; website sign-in is a separate local WebView cookie flow. |
| Chrome Sync | Sync bookmarks, passwords, history, settings, and tabs through Google | Not feasible | Conflicts with the accepted local-only/no-cloud Nexora data model. |
| Private/incognito windows | Separate ephemeral cookies/storage and no persisted history after close | Partial | `src/vault/storage.rs`, `src/tab_webview.rs`; verify engine profile creation, cleanup ownership, and crash recovery. |
| Site cookies and local storage | Engine-managed site state isolated by profile and private mode | Partial | System WebView owns site storage; it is not represented in Nexora SQLite. Desktop profile stores are isolated by per-profile WebView context or WebKit store identifier; mobile and per-engine isolation still need verification. |
| SQLite browser metadata | Local structured profile, bookmark, history, and settings data | Partial | `src/vault/db.rs`; inspect schema version 2 and migration safety before changes. |
| Secret encryption | Password secrets encrypted with OS-protected key material | Partial | `src/vault/crypto.rs`, `src/vault/windows_key.rs`; Windows DPAPI code exists; cross-platform key-store parity needs proof. |
| Password manager UI | Save, search, reveal, edit, and remove credentials | Partial | `src/vault/credentials.rs`, Windows-only UI paths; coverage differs by platform. |
| Password autofill | Detect and fill credentials using safe origin/form association | Partial | Credential records exist; full form detection and engine/autofill behavior are incomplete or unproven. |
| Address and payment autofill | Save and securely fill addresses/payment details | Missing | No complete encrypted address/card model and end-to-end UI found. |
| Permission prompts and controls | Per-origin camera, microphone, location, notifications, and clipboard controls | Partial | Windows uses Nexora's per-origin WebView2 handler in `src/native_windows.rs`. Linux and macOS use WebKit's native prompt because locked Wry 0.58.2 does not pass the requesting origin or frame to Nexora's permission callback. Nexora hides its custom per-origin controls on those platforms rather than applying a top-level site's saved decision to a request from an unknown frame. Runtime prompt behavior remains not tested. |
| Tracking protection | Block known tracking requests and show per-site counters/exceptions | Partial | `src/security/shield.rs`, `src/tab_webview.rs`, `src/native_windows.rs`; top-level navigation uses host-only rules, and Windows resource requests retain site context. Other platform subresource filtering and maintained EasyList-compatible matching remain absent. |
| Safe Browsing / malicious-site reputation | Detect phishing and malware using maintained reputation data | Missing | No browser-grade local database or trusted reputation integration found. |
| HTTPS and certificate validation | Engine validates TLS certificates and warns on insecure pages | Partial | Delegated to OS WebView; verify that all custom networking preserves certificate validation. |
| Content settings | Per-site JavaScript, popups, downloads, and media controls | Partial | `src/security/permissions.rs`, `src/native_ui.rs`; complete Chrome settings coverage not found. |
| Extensions permissions | Per-extension and per-site access controls | Partial | Windows native extension integration is present; cross-platform and Web Store support absent. |
| DevTools availability | Developer tools accessible on demand, restricted in production as designed | Partial | DevTools are enabled only in debug builds and the production menu and shortcuts omit them. Release behavior remains unverified. |
| Private-session cleanup | Private data removed when its owning session ends | Partial | `src/vault/storage.rs` now keeps an exclusive `.active` handle per live Windows private WebView directory and skips locked stale paths. Windows execution and crash cleanup remain unverified. |
| New tab shortcut contrast | Shortcut and appearance controls remain readable over any background | Partial | `src/native_ui.rs` gives both controls an opaque dark fill and white labels. Screenshot verification across themes and custom images remains unverified. |
| New tab search affordance | Search field includes a visible icon and placeholder | Partial | `src/native_ui.rs` draws a search icon and provides the “Search the web” hint. Screenshot and keyboard focus behavior remain unverified. |
| Settings value labels | Theme and accent choices use readable labels | Partial | `src/native_ui.rs` maps stored values to title labels; UI rendering remains unverified. |
| Settings checkbox contrast | Checked and unchecked states remain visible in both themes | Partial | `src/native_ui.rs` sets explicit inactive and hovered outlines; screenshot verification remains unverified. |
| Local-only application behavior | Chrome can browse with a local profile without signing in, while Google account sync is optional | Partial | Nexora has local profiles and no app account/sync server; it intentionally omits Chrome's optional sync. |

## Runtime, rendering, and distribution

| Feature | Chrome reference behavior | Nexora status | Evidence and next verification |
|---|---|---|---|
| HTML/CSS/JavaScript engine | Chrome uses its Chromium/Blink engine and matching browser services | Not feasible | Nexora deliberately uses system WebViews; WebView2, WebKitGTK, WKWebView, Android WebView, and iOS WKWebView can differ. |
| Web compatibility across OS | Chrome aims for consistent behavior across platforms | Partial | Wry/system WebViews differ by OS and engine version. Maintain an OS/browser-engine compatibility matrix. |
| GPU rendering and compositing | Chrome uses accelerated rendering with resource scheduling | Partial | Nexora's native UI and platform WebView paths differ; no matched performance evidence recorded. |
| Memory saver/tab discard | Suspend or discard background tabs and restore on demand | Partial | `src/engine/tab_freezer.rs`, `src/browser.rs`; Windows can suspend then discard inactive tabs after 30 minutes. Unknown audio state blocks freezing. Linux/macOS retain WebViews until reliable audio-state tracking exists. No runtime memory measurements were made. |
| Task manager | Per-tab/process resource and network diagnostics | Missing | No equivalent user-facing task manager found. |
| Crash reporting/recovery | Browser and tab crash handling with restore | Partial | Session persistence exists; crash classification, recovery UI, and process isolation differ. |
| Site isolation/process sandbox | Chromium process isolation and sandbox boundaries | Not feasible | System WebView process model and sandbox are owned by the OS engine and not equivalent to Chrome's implementation. |
| Desktop Windows packaging | Signed installer and portable package with runtime prerequisites | Partial | `.github/workflows/packages.yml`, `packaging/windows.iss`; current packages unsigned, so SmartScreen reputation warning remains possible. |
| Linux packages | Native packages and desktop registration for target distributions | Partial | `.deb`, RPM, and desktop metadata exist; target matrix and runtime dependencies need per-distro installation proof. |
| macOS packaging | Universal signed/notarized app and DMG | Partial | `packaging/macos.sh`; universal DMG is ad-hoc signed and not notarized. |
| Android packaging | Installable APK for supported phone/tablet ABIs | Partial | Android workflow and Gradle config exist; phone/tablet responsive matrix and real install evidence not captured here. |
| iOS packaging | Signed App Store/TestFlight package | Partial | iOS project and Rust bridge exist; workflow artifact is unsigned and requires Apple signing/provisioning. |
| Cross-device responsive layout | Browser controls adapt to touch, screen size, orientation, and safe areas | Partial | Separate mobile layouts exist, but no recorded viewport/orientation test matrix. |
| Release checksums/provenance | Downloads have verifiable checksums and build provenance | Partial | Workflows generate digests/provenance; validate each artifact against package verification script. |

## Evidence still required before claiming parity

1. Capture Nexora and Chrome at the same physical resolution, DPI, theme, window state, and URL, with toolbars fully visible.
2. Measure tab width rules, toolbar height, icon box sizes, gaps, font size/weight, colors, focus rings, and menu geometry from screenshots.
3. Exercise each menu item and keyboard shortcut, then verify the resulting browser action and persisted state.
4. Verify history entries, bookmarks, profile isolation, Google site login persistence, and private-session deletion through app restart.
5. Run the same website and permission/popup/download scenarios on Windows WebView2, Linux WebKitGTK, macOS WKWebView, Android WebView, and iOS WKWebView.
6. Measure memory for idle, active, 5-tab, and 20-tab workloads on the same laptop. Record Nexora process tree and WebView child processes; compare against the Chrome task manager under the same pages.
7. Treat Chrome account Sync, Chrome Safe Browsing services, and Blink-only behavior as explicit architectural constraints unless the product policy is changed.
