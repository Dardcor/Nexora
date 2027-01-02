#!/usr/bin/env bash
set -euo pipefail

app="stage/Nexora.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" dist
install -m 755 "target/$TARGET/release/nexora" "$app/Contents/MacOS/nexora"
version="$(awk -F '"' '/^version = / {print $2; exit}' Cargo.toml)"
cat > "$app/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleExecutable</key><string>nexora</string>
  <key>CFBundleIdentifier</key><string>com.dardcor.nexora</string>
  <key>CFBundleName</key><string>Nexora</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>LSMinimumSystemVersion</key><string>14.0</string>
  <key>CFBundleIconFile</key><string>Nexora.icns</string>
  <key>CFBundleURLTypes</key>
  <array>
    <dict>
      <key>CFBundleURLName</key><string>Web site URL</string>
      <key>CFBundleURLSchemes</key>
      <array>
        <string>http</string>
        <string>https</string>
      </array>
    </dict>
  </array>
  <key>NSCameraUsageDescription</key><string>Websites you allow can access your camera.</string>
  <key>NSMicrophoneUsageDescription</key><string>Websites you allow can access your microphone.</string>
  <key>NSLocationWhenInUseUsageDescription</key><string>Websites you allow can access your location.</string>
</dict>
</plist>
EOF
mkdir -p 'stage-assets/Nexora.iconset'
for size in 16 32 128 256 512; do
  sips -z "$size" "$size" assets/icon-512.png --out "stage-assets/Nexora.iconset/icon_${size}x${size}.png" >/dev/null
  doubled=$((size * 2))
  sips -z "$doubled" "$doubled" assets/icon-512.png --out "stage-assets/Nexora.iconset/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns stage-assets/Nexora.iconset -o "$app/Contents/Resources/Nexora.icns"
dmg="dist/nexora-$PACKAGE.dmg"
notarize=false
if [[ "${NEXORA_STABLE_TAG:-false}" == "true" && -n "${MAC_CERT_BASE64:-}${MAC_CERT_PASSWORD:-}${MAC_SIGNING_IDENTITY:-}${MAC_NOTARY_KEY_BASE64:-}${MAC_NOTARY_KEY_ID:-}${MAC_NOTARY_ISSUER:-}" ]]; then
  notarize=true
fi

if [[ "$notarize" == "true" ]]; then
  : "${MAC_CERT_BASE64:?A Developer ID Application certificate is required for a stable DMG}"
  : "${MAC_CERT_PASSWORD:?Set the Developer ID certificate password}"
  : "${MAC_SIGNING_IDENTITY:?Set the Developer ID Application signing identity}"
  : "${MAC_NOTARY_KEY_BASE64:?Set the App Store Connect notarization API key}"
  : "${MAC_NOTARY_KEY_ID:?Set the notarization API key ID}"
  : "${MAC_NOTARY_ISSUER:?Set the notarization API issuer ID}"
  umask 077
  signing_dir="$(mktemp -d "${RUNNER_TEMP:-${TMPDIR:-/tmp}}/nexora-sign.XXXXXX")"
  keychain="$signing_dir/codesign.keychain-db"
  cert="$signing_dir/developer-id.p12"
  notary_key="$signing_dir/AuthKey.p8"
  result="$signing_dir/notary-result.json"
  cleanup_signing() {
    security delete-keychain "$keychain" >/dev/null 2>&1 || true
    rm -f "$cert" "$notary_key" "$result"
    rmdir "$signing_dir" 2>/dev/null || true
  }
  trap cleanup_signing EXIT
  keychain_password="$(openssl rand -hex 24)"
  printf '%s' "$MAC_CERT_BASE64" | base64 -D > "$cert"
  printf '%s' "$MAC_NOTARY_KEY_BASE64" | base64 -D > "$notary_key"
  security create-keychain -p "$keychain_password" "$keychain"
  security unlock-keychain -p "$keychain_password" "$keychain"
  security import "$cert" -k "$keychain" -P "$MAC_CERT_PASSWORD" -T /usr/bin/codesign
  security set-key-partition-list -S apple-tool:,apple: -s -k "$keychain_password" "$keychain"
  codesign --force --keychain "$keychain" --options runtime --timestamp --sign "$MAC_SIGNING_IDENTITY" "$app"
else
  codesign --force --sign - "$app"
fi
codesign --verify --strict "$app"
ln -s /Applications stage/Applications
hdiutil create -volname Nexora -srcfolder stage -ov -format UDZO "$dmg"
if [[ "$notarize" == "true" ]]; then
  codesign --force --keychain "$keychain" --timestamp --sign "$MAC_SIGNING_IDENTITY" "$dmg"
  xcrun notarytool submit "$dmg" --key "$notary_key" --key-id "$MAC_NOTARY_KEY_ID" \
    --issuer "$MAC_NOTARY_ISSUER" --wait --timeout 25m --output-format json > "$result"
  jq -e '.status == "Accepted"' "$result" > /dev/null
  xcrun stapler staple "$dmg"
  xcrun stapler validate "$dmg"
fi
