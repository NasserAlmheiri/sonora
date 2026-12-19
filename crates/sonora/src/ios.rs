//! What only an iOS window is asked: to stay clear of the keyboard, to run from the head of
//! the screen to its foot, and to colour what is left around it like the theme.

use gpui::{App, Hsla, Rgba};
use gpui_platform_ios::StatusBarContentStyle;
use gpui_platform_ios::ios::{
    set_fits_safe_area, set_reaches_foot, set_reaches_head, set_status_bar_style,
    set_surround_color,
};
use ui::{ActiveTheme as _, Theme};

/// How bright a background has to be before the status bar's clock and icons turn dark.
const BRIGHT: f32 = 0.5;

/// Keeps the window clear of the status bar and the keyboard, lets it reach the foot of the
/// screen so the player bar does, and keeps its surround in step with the theme. Call it once
/// the theme exists and before the window opens.
pub fn install(cx: &mut App) {
    set_fits_safe_area(true);
    set_reaches_foot(true);
    set_reaches_head(true);
    paint(cx);
    cx.observe_global::<Theme>(paint).detach();
    cx.observe_global::<ui::Head>(paint).detach();
}

/// Paints the surround in the colour standing along the window's top, the title bar's until the
/// root says otherwise, and picks the status bar style that reads on it.
fn paint(cx: &mut App) {
    let background = ui::Head::get(cx).unwrap_or(cx.theme().sidebar);
    set_surround_color(packed(background));
    let background = Rgba::from(background);
    let brightness = 0.2126 * background.r + 0.7152 * background.g + 0.0722 * background.b;
    set_status_bar_style(match brightness < BRIGHT {
        true => StatusBarContentStyle::Light,
        false => StatusBarContentStyle::Dark,
    });
}

/// `color` as `0x00RRGGBB`, leaving out how see-through it is.
fn packed(color: Hsla) -> u32 {
    let color = Rgba::from(color);
    let channel = |value: f32| (value.clamp(0., 1.) * 255.).round() as u32;
    channel(color.r) << 16 | channel(color.g) << 8 | channel(color.b)
}
