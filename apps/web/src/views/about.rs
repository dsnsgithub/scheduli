use crate::app::ScheduliApp;
use crate::presets::mobile_asset_path;
use crate::theme::*;
use gpui::*;

fn feature_card(
    badge_bg: u32,
    badge_fg: u32,
    svg_path: &'static str,
    title: &'static str,
    desc: &'static str,
) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .bg(c(WEDGEWOOD_50))
        .rounded(px(16.))
        .shadow_md()
        .p(px(20.))
        .border_2()
        .border_color(c(WEDGEWOOD_400))
        .flex()
        .items_start()
        .gap(px(14.))
        .child(
            div()
                .flex_shrink_0()
                .w(px(42.))
                .h(px(42.))
                .rounded(px(10.))
                .bg(c(badge_bg))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    svg()
                        .path(svg_path)
                        .size(px(22.))
                        .text_color(c(badge_fg)),
                ),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(
                    div()
                        .text_size(px(18.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(c(GRAY_900))
                        .child(title),
                )
                .child(
                    div()
                        .text_size(px(14.))
                        .line_height(px(20.))
                        .text_color(c(GRAY_600))
                        .child(desc),
                ),
        )
}

pub fn render_about_inner() -> Div {
    let liquid_glass = mobile_asset_path("scheduli-liquid-glass.png");
    let home_img = mobile_asset_path("home.png");
    let schedule_img = mobile_asset_path("schedule.png");
    let play_badge = mobile_asset_path("google-play-badge.png");

    div()
        .w_full()
        .max_w(px(1060.))
        .rounded(px(14.))
        .bg(c(WEDGEWOOD_200))
        .border_2()
        .border_color(c(WEDGEWOOD_300))
        .shadow_xl()
        .p(px(36.))
        .flex()
        .flex_col()
        .overflow_hidden()
        .child(
            // Hero row
            div()
                .w_full()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(28.))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(14.))
                        .child(
                            img(liquid_glass)
                                .w(px(136.))
                                .h(px(136.))
                                .object_fit(ObjectFit::Contain),
                        )
                        .child(
                            div()
                                .text_size(px(34.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(c(WEDGEWOOD_950))
                                .child("What is Scheduli?"),
                        )
                        .child(
                            div()
                                .text_size(px(19.))
                                .line_height(px(28.))
                                .text_color(c(WEDGEWOOD_900))
                                .child("Scheduli is an app to track complicated school schedules, even during the most chaotic days."),
                        )
                        .child(
                            div()
                                .mt(px(8.))
                                .flex()
                                .items_center()
                                .gap(px(12.))
                                .child(
                                    div()
                                        .px(px(16.))
                                        .py(px(11.))
                                        .rounded(px(10.))
                                        .bg(rgb(0x111111))
                                        .text_color(rgb(0xffffff))
                                        .text_size(px(13.))
                                        .font_weight(FontWeight::BOLD)
                                        .child("Download on the App Store"),
                                )
                                .child(
                                    img(play_badge)
                                        .w(px(155.))
                                        .h(px(48.))
                                        .object_fit(ObjectFit::Contain),
                                ),
                        ),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .gap(px(12.))
                        .child(
                            img(home_img)
                                .w(px(190.))
                                .h(px(380.))
                                .object_fit(ObjectFit::Contain),
                        )
                        .child(
                            img(schedule_img)
                                .w(px(190.))
                                .h(px(380.))
                                .object_fit(ObjectFit::Contain),
                        ),
                ),
        )
        .child(div().w_full().h(px(2.)).bg(c(WEDGEWOOD_300)).my(px(28.)))
        .child(
            // 2-column feature grid (3 rows x 2 cols) — exact SVG icons from about.tsx
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(16.))
                .child(
                    div()
                        .w_full()
                        .flex()
                        .gap(px(16.))
                        .child(feature_card(
                            INDIGO_100,
                            INDIGO_600,
                            "icons/check-circle.svg",
                            "Fully Customizable Routines",
                            "Doesn't lock you in to one schedule, completely customizable and can be used for home, work, and school.",
                        ))
                        .child(feature_card(
                            WEDGEWOOD_100,
                            WEDGEWOOD_600,
                            "icons/cross-platform.svg",
                            "Cross-Platform Support",
                            "Available on Desktop (Rust + GPUI), iOS, Android, and web to always stay on top of your schedule.",
                        )),
                )
                .child(
                    div()
                        .w_full()
                        .flex()
                        .gap(px(16.))
                        .child(feature_card(
                            GREEN_100,
                            GREEN_600,
                            "icons/check-circle.svg",
                            "Real-Time Widgets",
                            "Countdown widgets on both iOS and Android to check the time remaining from your home or lock screen.",
                        ))
                        .child(feature_card(
                            BLUE_100,
                            BLUE_600,
                            "icons/bell.svg",
                            "Live Notifications",
                            "Notifications that display current event/progress to next event (Android exclusive).",
                        )),
                )
                .child(
                    div()
                        .w_full()
                        .flex()
                        .gap(px(16.))
                        .child(feature_card(
                            YELLOW_100,
                            YELLOW_600,
                            "icons/check-circle.svg",
                            "School Presets",
                            "Schedule presets are available for schools and colleges, which are typically more accurate than competing apps.",
                        ))
                        .child(feature_card(
                            TEAL_100,
                            TEAL_600,
                            "icons/check-circle.svg",
                            "Offline-First Design",
                            "Does not require internet access to use core functionality.",
                        )),
                ),
        )
}

pub fn render_about(_app: &ScheduliApp, _cx: &mut Context<ScheduliApp>) -> Div {
    div()
        .w_full()
        .flex()
        .justify_center()
        .px(px(24.))
        .pt(px(16.))
        .child(render_about_inner())
}
