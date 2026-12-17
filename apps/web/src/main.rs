use gpui::*;
use scheduli_web_gpui::app::ScheduliApp;
use scheduli_web_gpui::assets::{ScheduliAssets, register_bundled_fonts};

fn main() {
    Application::new()
        .with_assets(ScheduliAssets)
        .run(|cx: &mut App| {
            register_bundled_fonts(cx);

            let bounds = Bounds::centered(None, size(px(1280.), px(840.)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(TitlebarOptions {
                        title: Some("Scheduli".into()),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                |_, cx| cx.new(ScheduliApp::new),
            )
            .expect("Failed to open Scheduli window");
            cx.activate(true);
        });
}
