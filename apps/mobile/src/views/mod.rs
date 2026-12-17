pub mod home;
pub mod schedule;
pub mod settings;

use gpui::{
    AnyElement, Context, FontWeight, IntoElement, ParentElement, Styled, div, img, prelude::*, px,
    rgba, svg,
};

use crate::app::{ActiveSheet, MobileApp, MobileTab, SettingsRoute};
use crate::presets;
use crate::theme::{self, MobilePalette};

/// Renders the ScheduliWrapper top brand header (dynamic calendar day icon + bold "Scheduli")
pub fn render_scheduli_header(day_of_month: u32, p: MobilePalette) -> impl IntoElement {
    let icon_path = presets::dynamic_icon_path(day_of_month);
    div()
        .mt(px(14.0))
        .mb(px(10.0))
        .ml(px(12.0))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(14.0))
        .child(img(icon_path).w(px(52.0)).h(px(52.0)))
        .child(
            div()
                .text_size(px(30.0))
                .font_weight(FontWeight::BOLD)
                .text_color(p.text_primary)
                .child("Scheduli"),
        )
}

/// Floating iOS-style liquid-glass bottom pill tab bar matching apps/mobile screenshots
pub fn render_bottom_tabs(app: &MobileApp, cx: &mut Context<MobileApp>) -> impl IntoElement {
    let p = app.palette();

    let tab_btn = |id: &'static str,
                   label: &'static str,
                   icon: &'static str,
                   target: MobileTab,
                   active: bool| {
        let icon_color = if active {
            p.tab_active
        } else {
            p.tab_inactive
        };

        div()
            .id(id)
            .flex_1()
            .py(px(7.0))
            .px(px(6.0))
            .rounded(px(999.0))
            .bg(if active {
                p.pill_active_bg
            } else {
                rgba(0x00000000).into()
            })
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(2.0))
            .cursor_pointer()
            .on_click(cx.listener(move |this, _ev, _w, cx| {
                this.tab = target;
                if target == MobileTab::Settings {
                    this.settings_route = SettingsRoute::Main;
                }
                this.sheet = ActiveSheet::None;
                cx.notify();
            }))
            .child(svg().path(icon).size(px(22.0)).text_color(icon_color))
            .child(
                div()
                    .text_size(px(10.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(icon_color)
                    .child(label),
            )
    };

    div()
        .absolute()
        .left_0()
        .right_0()
        .bottom(px(20.0))
        .px(px(38.0))
        .flex()
        .justify_center()
        .child(
            div()
                .w_full()
                .p(px(5.0))
                .rounded(px(999.0))
                .bg(p.pill_bg)
                .border_1()
                .border_color(p.pill_border)
                .shadow(theme::pill_shadow(p.dark))
                .flex()
                .flex_row()
                .items_center()
                .justify_around()
                .child(tab_btn(
                    "tab-home",
                    "Home",
                    "icons/tab-home.svg",
                    MobileTab::Home,
                    app.tab == MobileTab::Home,
                ))
                .child(tab_btn(
                    "tab-schedule",
                    "Schedule",
                    "icons/tab-calendar.svg",
                    MobileTab::Schedule,
                    app.tab == MobileTab::Schedule,
                ))
                .child(tab_btn(
                    "tab-settings",
                    "Settings",
                    "icons/tab-gear.svg",
                    MobileTab::Settings,
                    app.tab == MobileTab::Settings,
                )),
        )
}

/// Renders a native-style bottom sheet overlay with dimmed backdrop and drag handle
pub fn render_bottom_sheet(
    p: MobilePalette,
    content: AnyElement,
    cx: &mut Context<MobileApp>,
) -> AnyElement {
    div()
        .id("sheet-backdrop")
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .bottom_0()
        .bg(rgba(0x00000080))
        .flex()
        .flex_col()
        .justify_end()
        .on_click(cx.listener(|this, _ev, _w, cx| {
            this.sheet = ActiveSheet::None;
            cx.notify();
        }))
        .child(
            div()
                .id("sheet-panel")
                .w_full()
                .max_h(px(620.0))
                .bg(p.sheet_bg)
                .rounded_t(px(24.0))
                .border_t_1()
                .border_color(p.card_border)
                .px(px(18.0))
                .pt(px(10.0))
                .pb(px(24.0))
                .flex()
                .flex_col()
                .on_click(|_ev, _w, _cx| {
                    // Stop backdrop click propagation
                })
                // Drag handle
                .child(
                    div().w_full().flex().justify_center().mb(px(12.0)).child(
                        div()
                            .w(px(42.0))
                            .h(px(4.5))
                            .rounded(px(999.0))
                            .bg(p.card_border),
                    ),
                )
                .child(
                    div()
                        .id("sheet-scroll")
                        .overflow_y_scroll()
                        .flex_1()
                        .child(content),
                ),
        )
        .into_any_element()
}

pub fn render_active_sheet(app: &MobileApp, cx: &mut Context<MobileApp>) -> Option<AnyElement> {
    let p = app.palette();
    match &app.sheet {
        ActiveSheet::None => None,
        ActiveSheet::ImportantDates => Some(render_bottom_sheet(
            p,
            home::render_upcoming_sheet(app).into_any_element(),
            cx,
        )),
        ActiveSheet::Import => Some(render_bottom_sheet(
            p,
            settings::render_import_sheet(app, cx).into_any_element(),
            cx,
        )),
        ActiveSheet::EditEvent { name, period_name } => Some(render_bottom_sheet(
            p,
            schedule::render_edit_event_sheet(app, name, period_name, cx).into_any_element(),
            cx,
        )),
        ActiveSheet::DatePicker => Some(render_bottom_sheet(
            p,
            schedule::render_date_picker_sheet(app, cx).into_any_element(),
            cx,
        )),
        ActiveSheet::EditGeneral(field) => Some(render_bottom_sheet(
            p,
            settings::render_edit_general_sheet(app, field.clone(), cx).into_any_element(),
            cx,
        )),
        ActiveSheet::AddRoutine => Some(render_bottom_sheet(
            p,
            settings::render_add_routine_sheet(app, cx).into_any_element(),
            cx,
        )),
        ActiveSheet::AddInactiveDay => Some(render_bottom_sheet(
            p,
            settings::render_add_inactive_sheet(app, cx).into_any_element(),
            cx,
        )),
        ActiveSheet::AddEvent { routine_key } => Some(render_bottom_sheet(
            p,
            settings::render_add_event_sheet(app, routine_key, cx).into_any_element(),
            cx,
        )),
    }
}
