#[cfg(not(any(target_os = "ios", target_os = "android")))]
fn parse_launch_options() -> scheduli_mobile_gpui::app::LaunchOptions {
    use chrono::{NaiveDate, NaiveDateTime};
    use scheduli_mobile_gpui::app::{ActiveSheet, LaunchOptions, MobileTab, SettingsRoute};

    let mut opts = LaunchOptions::default();
    let args: Vec<String> = std::env::args().collect();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--tab" => {
                if let Some(val) = args.get(i + 1) {
                    opts.initial_tab = match val.as_str() {
                        "home" => Some(MobileTab::Home),
                        "schedule" => Some(MobileTab::Schedule),
                        "settings" => Some(MobileTab::Settings),
                        _ => None,
                    };
                    i += 1;
                }
            }
            "--sub" => {
                if let Some(val) = args.get(i + 1) {
                    opts.initial_settings_route = match val.as_str() {
                        "general" => Some(SettingsRoute::General),
                        "routines" => Some(SettingsRoute::Routines),
                        "inactive" => Some(SettingsRoute::InactiveDays),
                        other => Some(SettingsRoute::RoutineDetail(other.to_string())),
                    };
                    i += 1;
                }
            }
            "--sheet" => {
                if let Some(val) = args.get(i + 1) {
                    opts.initial_sheet = match val.as_str() {
                        "upcoming" => Some(ActiveSheet::ImportantDates),
                        "import" => Some(ActiveSheet::Import),
                        "datepicker" => Some(ActiveSheet::DatePicker),
                        _ => None,
                    };
                    i += 1;
                }
            }
            "--dark" => {
                opts.dark_mode = true;
            }
            "--empty" => {
                opts.empty_schedule = true;
            }
            "--demo-time" => {
                if let Some(val) = args.get(i + 1) {
                    if let Ok(dt) = NaiveDateTime::parse_from_str(val, "%Y-%m-%dT%H:%M:%S") {
                        opts.demo_time = Some(dt);
                    }
                    i += 1;
                }
            }
            "--date" => {
                if let Some(val) = args.get(i + 1) {
                    if let Ok(d) = NaiveDate::parse_from_str(val, "%Y-%m-%d") {
                        opts.selected_date = Some(d);
                    }
                    i += 1;
                }
            }
            _ => {}
        }
        i += 1;
    }
    opts
}

#[cfg(not(any(target_os = "ios", target_os = "android")))]
fn main() {
    use gpui::{AppContext, Application, Bounds, WindowBounds, WindowOptions, px, size};
    use scheduli_mobile_gpui::app::MobileApp;
    use scheduli_mobile_gpui::assets::MobileAssets;

    let opts = parse_launch_options();

    Application::new()
        .with_assets(MobileAssets)
        .run(move |cx| {
            scheduli_mobile_gpui::register_bundled_fonts(cx);
            // Mobile phone viewport (iPhone 15 Pro logical points: 393 x 852)
            let bounds = Bounds::centered(None, size(px(393.0), px(852.0)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                move |_, cx| cx.new(|cx| MobileApp::new(opts.clone(), cx)),
            )
            .expect("Failed to open Scheduli Mobile GPUI window");
            cx.activate(true);
        });
}

#[cfg(target_os = "ios")]
fn main() {
    scheduli_mobile_gpui::ios_main();
}

#[cfg(target_os = "android")]
fn main() {
    eprintln!("On Android, Scheduli launches via android_main() in libscheduli_mobile_gpui.so.");
}
