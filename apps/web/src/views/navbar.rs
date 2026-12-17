use gpui::prelude::FluentBuilder;
use crate::app::{Page, ScheduliApp};
use crate::presets::dynamic_icon_path;
use crate::theme::*;
use chrono::Datelike;
use gpui::*;

pub fn render_navbar(app: &ScheduliApp, cx: &mut Context<ScheduliApp>) -> impl IntoElement {
    let day = app.current_date().day();
    let icon_path = dynamic_icon_path(day);

    let nav_items: [(Page, &str, &str); 7] = [
        (Page::Home, "Home", "icons/home.svg"),
        (Page::About, "About", "icons/info.svg"),
        (Page::Create, "Create", "icons/calendar.svg"),
        (Page::Settings, "Settings", "icons/gear.svg"),
        (Page::Credits, "Credits", "icons/credits.svg"),
        (Page::Feedback, "Feedback", "icons/comment.svg"),
        (Page::Privacy, "Privacy", "icons/book.svg"),
    ];

    div()
        .w_full()
        .flex()
        .justify_center()
        .pt(px(20.))
        .pb(px(12.))
        .px(px(24.))
        .child(
            div()
                .w_full()
                .max_w(px(1100.))
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .id("nav-brand")
                        .flex()
                        .items_center()
                        .gap(px(14.))
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.set_page(Page::Home, cx);
                        }))
                        .child(
                            img(icon_path)
                                .w(px(62.))
                                .h(px(62.))
                                .object_fit(ObjectFit::Contain),
                        )
                        .child(
                            div()
                                .text_size(px(34.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(c(WEDGEWOOD_950))
                                .child("Scheduli"),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .children(nav_items.into_iter().map(|(target_page, label, svg_path)| {
                            let active = app.page == target_page;
                            let icon_col = if active {
                                c(WEDGEWOOD_950)
                            } else {
                                c(WEDGEWOOD_800)
                            };
                            div()
                                .id(SharedString::from(format!("nav-{}", label)))
                                .px(px(14.))
                                .py(px(8.))
                                .rounded(px(10.))
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .gap(px(7.))
                                .when(active, |d| {
                                    d.bg(c(WEDGEWOOD_200))
                                        .border_1()
                                        .border_color(c(WEDGEWOOD_400))
                                        .shadow_sm()
                                })
                                .when(!active, |d| {
                                    d.border_1()
                                        .border_color(transparent_black())
                                        .hover(|s| s.bg(ca(0xbfe0e288)))
                                })
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.set_page(target_page, cx);
                                }))
                                .child(
                                    svg()
                                        .path(svg_path)
                                        .size(px(16.))
                                        .text_color(icon_col),
                                )
                                .child(
                                    div()
                                        .text_size(px(14.))
                                        .font_weight(if active {
                                            FontWeight::BOLD
                                        } else {
                                            FontWeight::MEDIUM
                                        })
                                        .text_color(icon_col)
                                        .child(label),
                                )
                        })),
                ),
        )
}
