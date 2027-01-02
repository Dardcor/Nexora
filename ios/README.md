# Nexora for iPhone and iPad

The iOS and iPadOS application uses SwiftUI for browser controls, WKWebView for websites, and a Rust static library for navigation and SQLite-backed browser records. The minimum deployment target is iOS and iPadOS 17. Website cookies and storage remain in the system WebKit data store; Nexora does not provide Chrome account sync.

Nexora stores its SQLite database in the app's Application Support directory and excludes that directory from device backup. Downloaded files are stored in Nexora's Application Support `Downloads` directory.

## Distribution

Use [GitHub Releases](https://github.com/Dardcor/Nexora/releases) to check whether an iOS link is available. An unsigned development IPA is not installable by the public as-is. Device installation requires Apple signing and valid provisioning. Ad hoc distribution is limited to registered devices; broad beta or public distribution uses TestFlight or the App Store.

The GitHub release workflow can show an App Store link when the repository variable `NEXORA_APP_STORE_URL` points to a published app. A simulator build is for Xcode Simulator and is not an iPhone or iPad installer.

## Build prerequisites

- macOS with Xcode and Xcode Command Line Tools
- XcodeGen
- Current stable Rust toolchain
- Rust target for the selected simulator or device architecture
- Apple signing and provisioning for a device build

## Build for the simulator

Run these commands from the `ios` directory:

```sh
bash build-rust.sh simulator
xcodegen generate
xcodebuild -project Nexora.xcodeproj -scheme Nexora -configuration Release \
  -sdk iphonesimulator -destination 'generic/platform=iOS Simulator' \
  ARCHS="$(uname -m)" ONLY_ACTIVE_ARCH=YES CODE_SIGNING_ALLOWED=NO \
  -derivedDataPath build build
```

The app bundle is written to `build/Build/Products/Release-iphonesimulator/Nexora.app`.

## Build for a device

Run `bash build-rust.sh device`, then run `xcodegen generate`. Open the generated `Nexora.xcodeproj` in Xcode, choose your development team and provisioning profile, and build for a connected device. To distribute through TestFlight, archive and sign the app with an Apple Developer account that has access to the App Store Connect app record.

## Rust bridge ownership

Requests passed to the Rust bridge must be valid UTF-8 and remain alive for the duration of the call. Release each non-null response exactly once with `nexora_ios_release`. Website content in WKWebView does not receive direct access to the bridge.
