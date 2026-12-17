import UIKit
import WidgetKit

// MARK: - C FFI hooks called by Rust src/widget_sync.rs

private var cachedGroupPath: UnsafeMutablePointer<CChar>?

@_cdecl("scheduli_ios_app_group_path")
public func scheduli_ios_app_group_path() -> UnsafePointer<CChar>? {
    if let existing = cachedGroupPath {
        return UnsafePointer(existing)
    }
    guard let path = FileManager.default
        .containerURL(forSecurityApplicationGroupIdentifier: "group.scheduli")?.path
    else {
        return nil
    }
    cachedGroupPath = strdup(path)
    return UnsafePointer(cachedGroupPath)
}

@_cdecl("scheduli_ios_reload_widgets")
public func scheduli_ios_reload_widgets() {
    if #available(iOS 14.0, *) {
        WidgetCenter.shared.reloadAllTimelines()
    }
}

// MARK: - UIKit AppDelegate

@main
final class AppDelegate: UIResponder, UIApplicationDelegate {
    var window: UIWindow?
    private var gpuiApp: UnsafeMutableRawPointer?

    func application(
        _ application: UIApplication,
        didFinishLaunchingWithOptions options: [UIApplication.LaunchOptionsKey: Any]?
    ) -> Bool {
        gpui_ios_register_app()
        gpuiApp = gpui_ios_initialize()
        if let app = gpuiApp {
            gpui_ios_did_finish_launching(app)
        }
        return true
    }

    func applicationWillEnterForeground(_ application: UIApplication) {
        gpui_ios_will_enter_foreground(gpuiApp)
    }

    func applicationDidBecomeActive(_ application: UIApplication) {
        gpui_ios_did_become_active(gpuiApp)
    }

    func applicationWillResignActive(_ application: UIApplication) {
        gpui_ios_will_resign_active(gpuiApp)
    }

    func applicationDidEnterBackground(_ application: UIApplication) {
        gpui_ios_did_enter_background(gpuiApp)
        if #available(iOS 14.0, *) {
            WidgetCenter.shared.reloadAllTimelines()
        }
    }
}
