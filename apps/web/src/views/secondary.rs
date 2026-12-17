use crate::theme::*;
use gpui::*;

pub fn render_credits() -> Div {
    div()
        .w_full()
        .flex()
        .justify_center()
        .px(px(24.))
        .pt(px(24.))
        .child(
            div()
                .w_full()
                .max_w(px(900.))
                .rounded(px(16.))
                .bg(c(WEDGEWOOD_200))
                .border_2()
                .border_color(c(WEDGEWOOD_300))
                .shadow_xl()
                .p(px(40.))
                .flex()
                .flex_col()
                .items_center()
                .child(
                    div()
                        .text_size(px(40.))
                        .font_weight(FontWeight::EXTRA_BOLD)
                        .text_color(c(WEDGEWOOD_950))
                        .mb(px(10.))
                        .child("Credits"),
                )
                .child(
                    div()
                        .text_size(px(16.))
                        .text_color(c(WEDGEWOOD_900))
                        .mb(px(24.))
                        .child("Thanks to the creators and services that make Scheduli possible."),
                )
                .child(
                    div()
                        .w_full()
                        .max_w(px(640.))
                        .flex()
                        .flex_col()
                        .gap(px(14.))
                        .child(
                            div()
                                .rounded(px(12.))
                                .border_1()
                                .border_color(c(WEDGEWOOD_300))
                                .bg(c(WEDGEWOOD_100))
                                .p(px(18.))
                                .flex()
                                .flex_col()
                                .gap(px(4.))
                                .child(
                                    div()
                                        .text_size(px(17.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child("Schedule Icon"),
                                )
                                .child(
                                    div()
                                        .text_size(px(15.))
                                        .text_color(c(WEDGEWOOD_900))
                                        .child("Shannon E Thomas/toicon.com, CC BY 4.0, via Wikimedia Commons"),
                                ),
                        )
                        .child(
                            div()
                                .rounded(px(12.))
                                .border_1()
                                .border_color(c(WEDGEWOOD_300))
                                .bg(c(WEDGEWOOD_100))
                                .p(px(18.))
                                .flex()
                                .flex_col()
                                .gap(px(4.))
                                .child(
                                    div()
                                        .text_size(px(17.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child("UCI Schedule Data"),
                                )
                                .child(
                                    div()
                                        .text_size(px(15.))
                                        .text_color(c(WEDGEWOOD_900))
                                        .child("Data from Anteater API (icssc.link/about-anteaterapi)"),
                                ),
                        ),
                )
                .child(
                    div()
                        .mt(px(28.))
                        .text_size(px(15.))
                        .text_color(c(WEDGEWOOD_900))
                        .child("Created by Dominic Seung  •  Native GPUI + Rust Desktop Edition"),
                ),
        )
}

pub fn render_feedback() -> Div {
    div()
        .w_full()
        .flex()
        .justify_center()
        .px(px(24.))
        .pt(px(24.))
        .child(
            div()
                .w_full()
                .max_w(px(900.))
                .rounded(px(14.))
                .bg(c(WEDGEWOOD_200))
                .border_2()
                .border_color(c(WEDGEWOOD_300))
                .shadow_xl()
                .p(px(40.))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(24.))
                .child(
                    div()
                        .text_size(px(34.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(c(WEDGEWOOD_950))
                        .child("Feedback - Request Schedule"),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .text_size(px(18.))
                        .child("Have feedback? Send feedback to")
                        .child(
                            div()
                                .text_color(c(BLUE_800))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child("scheduli@dsns.dev"),
                        )
                        .child("."),
                ),
        )
}

fn privacy_section(title: &'static str, paragraphs: &[&'static str]) -> Div {
    let mut s = div()
        .mb(px(22.))
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(
            div()
                .text_size(px(19.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(c(WEDGEWOOD_950))
                .child(title),
        );
    for p in paragraphs {
        s = s.child(
            div()
                .text_size(px(14.))
                .line_height(px(21.))
                .text_color(c(WEDGEWOOD_900))
                .child(*p),
        );
    }
    s
}

pub fn render_privacy() -> Div {
    div()
        .w_full()
        .flex()
        .justify_center()
        .px(px(24.))
        .pt(px(20.))
        .child(
            div()
                .w_full()
                .max_w(px(820.))
                .rounded(px(14.))
                .bg(c(WEDGEWOOD_200))
                .border_2()
                .border_color(c(WEDGEWOOD_300))
                .shadow_xl()
                .p(px(36.))
                .flex()
                .flex_col()
                .child(
                    div()
                        .text_size(px(30.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(c(WEDGEWOOD_950))
                        .mb(px(4.))
                        .child("Privacy Policy"),
                )
                .child(
                    div()
                        .text_size(px(13.))
                        .text_color(c(GRAY_600))
                        .mb(px(24.))
                        .child("Last updated: March 28, 2026"),
                )
                .child(privacy_section(
                    "1. Overview",
                    &[
                        "Scheduli (\"we,\" \"our,\" or \"us\") is a school schedule tracking app. This Privacy Policy explains what information we collect, how we use it, and your rights regarding that information.",
                    ],
                ))
                .child(privacy_section(
                    "2. Information We Collect",
                    &[
                        "2.1 Information You Provide: Scheduli does not require you to create an account or provide personal information such as your name, email address, or phone number. Custom period names are stored locally on your device.",
                        "2.2 Schedule Data: Imported schedule data (including from UC Irvine's WebReg system via Anteater API) is stored locally on your device.",
                        "2.3 Local-First Desktop App: This native Rust + GPUI desktop build stores all schedules and custom period names locally on your machine with no telemetry or session replay.",
                    ],
                ))
                .child(privacy_section(
                    "3. How We Use Your Information",
                    &[
                        "We use schedule data solely to display your daily countdown, schedule tables, and exported .ics calendar files. We never sell or trade your personal information.",
                    ],
                ))
                .child(privacy_section(
                    "4. Third-Party Services",
                    &[
                        "Anteater API (anteaterapi.com) — Provides UC Irvine course and schedule data when you explicitly import a UCI WebReg Study List.",
                    ],
                ))
                .child(privacy_section(
                    "5. Data Retention & Contact",
                    &[
                        "All schedule and preference data is stored locally on your device and can be reset or deleted at any time. Questions? Contact scheduli-support@dsns.dev.",
                    ],
                )),
        )
}
