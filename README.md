# Scheduli — Rust + GPUI Monorepo (Website + Mobile App)

Full rewrite of **Scheduli** in **Rust + GPUI**, organized as a single Cargo workspace containing both the website/desktop app and the native mobile app with iOS/Android home screen widgets, E2E tests, and GitHub Actions CI.

## Workspace Layout

```text
scheduli-rust-gpui/
├── Cargo.toml                 # Cargo workspace root (apps/web + apps/mobile)
├── apps/
│   ├── web/                   # scheduli-web-gpui (Website / Desktop GPUI + WASM host)
│   │   ├── assets/fonts/      # Bundled Poppins (Regular, Medium, SemiBold, Bold)
│   │   ├── src/               # GPUI views (Home, Create, Settings, About, Credits, Feedback, Privacy)
│   │   ├── tests/e2e_web.rs   # Headless #[gpui::test] E2E suite (mirrors editRoutine.spec.ts)
│   │   ├── web/index.html     # WebAssembly / Trunk static host page
│   │   └── Trunk.toml
│   └── mobile/                # scheduli-mobile-gpui (iOS + Android via gpui-mobile)
│       ├── android/           # Gradle host + Kotlin StatusWidgetProvider & ScheduleWidgetProvider
│       ├── ios/               # XcodeGen host + SwiftUI WidgetKit (StatusWidget & ScheduleWidget)
│       ├── .maestro/          # 7 Maestro mobile E2E flows
│       ├── src/               # Mobile GPUI UI, floating liquid-glass tab bar, widget_sync.rs
│       └── tests/e2e_flows.rs # 8 headless #[gpui::test] mobile E2E flows
└── .github/workflows/
    ├── ci.yml                 # Workspace cargo test + cargo build
    ├── test-e2e.yml           # Web + Mobile GPUI E2E + iOS Simulator Maestro E2E
    ├── build-web.yml          # Linux/macOS/Windows binaries + Trunk WASM static bundle
    ├── build-android.yml      # cargo-ndk + Gradle .apk & .aab
    └── build-ios.yml          # aarch64-apple-ios + XcodeGen + WidgetKit .ipa
```

## Running Locally

```bash
# Run all unit tests + headless GPUI E2E tests for both apps
cargo test --workspace

# Run the Website / Desktop GPUI app
cargo run -p scheduli-web-gpui

# Run the Mobile GPUI desktop preview
cargo run -p scheduli-mobile-gpui
```

## Browser / WebAssembly Note

`gpui 0.2.2` targets native GPU backends (Metal, Vulkan, DirectX/Wayland/X11) for desktop releases (`build-web-desktop`), while `apps/web/web/index.html`, `Trunk.toml`, and `#[cfg(target_arch = "wasm32")]` in `apps/web/src/lib.rs` wire the browser `wasm32-unknown-unknown` static bundle (`trunk build --release`) ready for WebGPU-enabled GPUI web targets (e.g. `gpui-pre` / `gpui-wgpu`) and static deployment to GitHub Pages, Vercel, or Cloudflare Pages.

## Home Screen Widgets (iOS & Android)

Both platforms share the exact iOS WidgetKit visual design:
- **Light mode**: outer `#bfe0e2`, inner cards `#92cace` (`10pt`/`10dp` radius), text `#000000`
- **Dark mode**: outer `#1a2c32`, inner cards `#356169` (`10pt`/`10dp` radius), text `#ddeff0`
- **Live Sync**: `apps/mobile/src/widget_sync.rs` writes `widget_snapshot.json` into the iOS App Group (`group.scheduli`) and Android app storage whenever schedules or settings change, updating both the **Status** (live countdown) and **Schedule** widgets.
