#[cfg(any(target_os = "ios", target_os = "android"))]
use gpui::AppContext as _;
pub mod app;
pub mod assets;
pub use scheduli_core::{presets, schedule_logic, storage, types};
pub mod theme;
pub mod views;
pub mod widget_sync;

#[cfg(any(target_os = "ios", target_os = "android"))]
extern crate gpui_mobile;

use gpui::App;

/// Registers the bundled Google Fonts Poppins family (Regular, Medium, SemiBold, Bold).
pub fn register_bundled_fonts(cx: &mut App) {
    let _ = cx.text_system().add_fonts(vec![
        std::borrow::Cow::Borrowed(assets::POPPINS_REGULAR),
        std::borrow::Cow::Borrowed(assets::POPPINS_MEDIUM),
        std::borrow::Cow::Borrowed(assets::POPPINS_SEMIBOLD),
        std::borrow::Cow::Borrowed(assets::POPPINS_BOLD),
    ]);
}

// ============================================================================
// Android entry point (invoked by NativeActivity via android-activity)
// ============================================================================

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub fn android_main(android_app: android_activity::AndroidApp) {
    use gpui::{Application, WindowOptions};
    use gpui_mobile::android::jni;

    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag("scheduli-mobile"),
    );
    jni::install_panic_hook();

    let _platform = jni::init_platform(&android_app);
    let Some(shared) = jni::shared_platform() else {
        log::error!("android_main: shared_platform() returned None");
        return;
    };

    Application::with_platform(shared.into_rc())
        .with_assets(assets::MobileAssets)
        .run(|cx: &mut App| {
            register_bundled_fonts(cx);
            let opts = app::LaunchOptions::default();
            if let Err(err) = cx.open_window(
                WindowOptions {
                    window_bounds: None,
                    ..Default::default()
                },
                move |_, cx| cx.new(|cx| app::MobileApp::new(opts.clone(), cx)),
            ) {
                log::error!("Failed to open Scheduli Android window: {err:#}");
            }
            cx.activate(true);
        });
}

// ============================================================================
// iOS entry point (called from ios/App.swift via C FFI)
// ============================================================================

#[cfg(target_os = "ios")]
struct NsLogLogger;

#[cfg(target_os = "ios")]
impl log::Log for NsLogLogger {
    fn enabled(&self, _metadata: &log::Metadata) -> bool {
        true
    }
    fn log(&self, record: &log::Record) {
        if self.enabled(record.metadata()) {
            let msg = format!("[{}] {}: {}", record.level(), record.target(), record.args());
            nslog(&msg);
        }
    }
    fn flush(&self) {}
}

#[cfg(target_os = "ios")]
fn nslog(msg: &str) {
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};
    unsafe {
        unsafe extern "C" {
            fn NSLog(fmt: *mut AnyObject, ...);
        }
        let c_msg = std::ffi::CString::new(msg).unwrap_or_default();
        let ns_msg: *mut AnyObject = msg_send![class!(NSString), alloc];
        let ns_msg: *mut AnyObject = msg_send![ns_msg, initWithUTF8String: c_msg.as_ptr()];
        let c_fmt = std::ffi::CString::new("%@").unwrap_or_default();
        let ns_fmt: *mut AnyObject = msg_send![class!(NSString), alloc];
        let ns_fmt: *mut AnyObject = msg_send![ns_fmt, initWithUTF8String: c_fmt.as_ptr()];
        NSLog(ns_fmt, ns_msg);
    }
}

/// Registers Scheduli's root GPUI view with `gpui-mobile` before the iOS run loop starts.
#[cfg(target_os = "ios")]
#[unsafe(no_mangle)]
pub extern "C" fn gpui_ios_register_app() {
    use gpui::WindowOptions;

    let _ = log::set_logger(&NsLogLogger).map(|()| log::set_max_level(log::LevelFilter::Info));
    std::panic::set_hook(Box::new(|info| {
        nslog(&format!("SCHEDULI GPUI PANIC: {info}"));
    }));

    gpui_mobile::ios::ffi::set_app_callback(Box::new(|cx: &mut App| {
        register_bundled_fonts(cx);
        let opts = app::LaunchOptions::default();
        if let Err(err) = cx.open_window(
            WindowOptions {
                window_bounds: None,
                ..Default::default()
            },
            move |_, cx| cx.new(|cx| app::MobileApp::new(opts.clone(), cx)),
        ) {
            nslog(&format!("Failed to open Scheduli iOS window: {err:#}"));
        }
        cx.activate(true);
    }));
}

#[cfg(target_os = "ios")]
pub fn ios_main() {
    gpui_ios_register_app();
    gpui_mobile::ios::ffi::run_app();
}
