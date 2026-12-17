use gpui::{BoxShadow, Hsla, point, px, rgb, rgba};

// Calibrated Wedgewood palette sampled directly from apps/mobile iOS screenshots
pub fn w100() -> Hsla { rgb(0xe0eef0).into() }
pub fn w200() -> Hsla { rgb(0xc4e0e3).into() }
pub fn w300() -> Hsla { rgb(0x9ec8cd).into() }
pub fn w400() -> Hsla { rgb(0x6aa3aa).into() }
pub fn w500() -> Hsla { rgb(0x438e96).into() }
pub fn w600() -> Hsla { rgb(0x3b757f).into() }
pub fn w700() -> Hsla { rgb(0x356169).into() }
pub fn w800() -> Hsla { rgb(0x325158).into() }
pub fn w900() -> Hsla { rgb(0x2d464c).into() }
pub fn w950() -> Hsla { rgb(0x1a2c32).into() }

pub fn black() -> Hsla { rgb(0x000000).into() }
pub fn white() -> Hsla { rgb(0xffffff).into() }
pub fn ios_blue() -> Hsla { rgb(0x007aff).into() }
pub fn charcoal() -> Hsla { rgb(0x111827).into() }

// Accent icon colors from apps/mobile/src/app/settings/index.tsx & index.tsx
pub fn blue_600() -> Hsla { rgb(0x2563eb).into() }
pub fn fuchsia_600() -> Hsla { rgb(0xc026d3).into() }
pub fn lime_600() -> Hsla { rgb(0x65a30d).into() }
pub fn red_600() -> Hsla { rgb(0xdc2626).into() }
pub fn violet_600() -> Hsla { rgb(0x7c3aed).into() }
pub fn orange_200() -> Hsla { rgb(0xfed7aa).into() }
pub fn orange_300() -> Hsla { rgb(0xfdba74).into() }
pub fn orange_400() -> Hsla { rgb(0xfb923c).into() }
pub fn orange_500() -> Hsla { rgb(0xf97316).into() }
pub fn purple_300() -> Hsla { rgb(0xd8b4fe).into() }
pub fn purple_400() -> Hsla { rgb(0xc084fc).into() }
pub fn purple_950() -> Hsla { rgb(0x3b0764).into() }
pub fn blue_300() -> Hsla { rgb(0x93c5fd).into() }
pub fn blue_400() -> Hsla { rgb(0x60a5fa).into() }
pub fn blue_950() -> Hsla { rgb(0x172554).into() }
pub fn red_300() -> Hsla { rgb(0xfca5a5).into() }
pub fn red_400() -> Hsla { rgb(0xf87171).into() }
pub fn red_950() -> Hsla { rgb(0x450a0a).into() }
pub fn gray_400() -> Hsla { rgb(0x9ca3af).into() }
pub fn gray_600() -> Hsla { rgb(0x4b5563).into() }

pub fn card_shadow() -> Vec<BoxShadow> {
    vec![BoxShadow {
        color: rgba(0x1a2c321c).into(),
        offset: point(px(0.0), px(3.0)),
        blur_radius: px(8.0),
        spread_radius: px(0.0),
        #[cfg(any(target_os = "ios", target_os = "android"))]
        inset: false,
    }]
}

pub fn pill_shadow(dark: bool) -> Vec<BoxShadow> {
    vec![BoxShadow {
        color: if dark {
            rgba(0x00000088).into()
        } else {
            rgba(0x1a2c3228).into()
        },
        offset: point(px(0.0), px(8.0)),
        blur_radius: px(24.0),
        spread_radius: px(0.0),
        #[cfg(any(target_os = "ios", target_os = "android"))]
        inset: false,
    }]
}

#[derive(Clone, Copy)]
pub struct MobilePalette {
    pub dark: bool,
    pub screen_bg: Hsla,
    pub card_bg: Hsla,
    pub card_border: Hsla,
    pub card_hover: Hsla,
    pub text_primary: Hsla,
    pub text_muted: Hsla,
    pub pill_bg: Hsla,
    pub pill_border: Hsla,
    pub pill_active_bg: Hsla,
    pub tab_active: Hsla,
    pub tab_inactive: Hsla,
    pub sheet_bg: Hsla,
    pub input_bg: Hsla,
    pub progress_track: Hsla,
    pub progress_fill: Hsla,
    pub btn_bg: Hsla,
    pub btn_border: Hsla,
}

impl MobilePalette {
    pub fn for_mode(dark: bool) -> Self {
        if dark {
            Self {
                dark: true,
                screen_bg: black(),
                card_bg: w950(),
                card_border: w600(),
                card_hover: w800(),
                text_primary: w300(),
                text_muted: w400(),
                pill_bg: rgba(0x162226ee).into(),
                pill_border: rgba(0x3b757f66).into(),
                pill_active_bg: rgba(0x92cace28).into(),
                tab_active: w300(),
                tab_inactive: rgb(0xcbd5e1).into(),
                sheet_bg: w950(),
                input_bg: w900(),
                progress_track: w800(),
                progress_fill: w500(),
                btn_bg: w950(),
                btn_border: w600(),
            }
        } else {
            Self {
                dark: false,
                screen_bg: w100(),
                card_bg: w300(),
                card_border: w400(),
                card_hover: rgb(0x8ebec4).into(),
                text_primary: w950(),
                text_muted: w800(),
                pill_bg: rgba(0xedfcfef2).into(),
                pill_border: rgba(0xffffffcc).into(),
                pill_active_bg: rgb(0xd8eaeb).into(),
                tab_active: ios_blue(),
                tab_inactive: charcoal(),
                sheet_bg: w200(),
                input_bg: w100(),
                progress_track: w200(),
                progress_fill: w500(),
                btn_bg: w400(),
                btn_border: w500(),
            }
        }
    }
}
