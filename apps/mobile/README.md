# Scheduli Mobile (Rust + GPUI)

Native Rust + GPUI rewrite of `apps/mobile` (`com.scheduli.schedulimobile`) with:
- **Desktop preview** (`gpui 0.2.2` on Linux, macOS, Windows) in a `393×852` mobile viewport
- **iOS & Android native builds** via [`gpui-mobile`](https://github.com/itsbalamurali/gpui-mobile) (Metal + CoreText on iOS, Vulkan/GLES via `wgpu` on Android)
- **Bundled Poppins fonts** (`Regular`, `Medium`, `SemiBold`, `Bold`), normalized SVG icons, calibrated Wedgewood Light/Dark themes, and floating iOS pill tab bar
- **GitHub Actions CI** producing downloadable `.apk`, `.aab`, and `.ipa` artifacts

## Local Desktop Preview & Tests

```bash
cargo test
cargo run -- --tab home
# Optional flags: --tab home|schedule|settings --sheet upcoming|import|datepicker --dark --demo-time 2026-09-08T10:42:15
```

## Building Android APK / AAB Locally

```bash
rustup target add aarch64-linux-android armv7-linux-androideabi
cargo install cargo-ndk
cargo ndk -t arm64-v8a -t armeabi-v7a -P 26 -o android/app/src/main/jniLibs build --lib --release
cd android && gradle assembleRelease bundleRelease
```

Outputs:
- `android/app/build/outputs/apk/release/app-release.apk`
- `android/app/build/outputs/bundle/release/app-release.aab`

## Building iOS IPA Locally (macOS + Xcode 16)

```bash
rustup target add aarch64-apple-ios
brew install xcodegen
cargo build --lib --target aarch64-apple-ios --release
cd ios && xcodegen generate --spec project.yml
xcodebuild archive -project Scheduli.xcodeproj -scheme Scheduli -configuration Release -destination "generic/platform=iOS" -archivePath build/Scheduli.xcarchive
xcodebuild -exportArchive -archivePath build/Scheduli.xcarchive -exportPath build/ipa -exportOptionsPlist ExportOptions.plist
```

## GitHub Actions CI Workflows

- `.github/workflows/ci.yml`: Runs `cargo test` and desktop `cargo build` on every push/PR.
- `.github/workflows/build-android.yml`: Cross-compiles `libscheduli_mobile_gpui.so` (`arm64-v8a` + `armeabi-v7a`) and uploads `Scheduli-android-apk` and `Scheduli-android-aab`. Optional release signing secrets: `ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS`, `ANDROID_KEY_PASSWORD`.
- `.github/workflows/build-ios.yml`: Cross-compiles `libscheduli_mobile_gpui.a` (`aarch64-apple-ios`), generates `Scheduli.xcodeproj` via XcodeGen, and uploads `Scheduli-ios-ipa` (signed via `IOS_CERTIFICATE_BASE64`, `IOS_CERTIFICATE_PASSWORD`, `IOS_PROVISIONING_PROFILE_BASE64`, `APPLE_TEAM_ID`, or unsigned fallback `Scheduli-unsigned.ipa` if secrets aren't set).
