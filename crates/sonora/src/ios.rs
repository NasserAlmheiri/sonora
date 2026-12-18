//! What only an iOS window is asked: to stay clear of the status bar, the home indicator and
//! the keyboard, and to colour what is left around it like the theme.

use gpui::{App, Rgba};
use gpui_platform_ios::StatusBarContentStyle;
use gpui_platform_ios::ios::{set_fits_safe_area, set_status_bar_style, set_surround_color};
use ui::{ActiveTheme as _, Theme};

/// How bright a background has to be before the status bar's clock and icons turn dark.
const BRIGHT: f32 = 0.5;

/// Keeps the window inside the safe area and its surround in step with the theme. Call it once
/// the theme exists and before the window opens.
pub fn install(cx: &mut App) {
    set_fits_safe_area(true);
    follow_theme(cx);
    cx.observe_global::<Theme>(follow_theme).detach();
}

/// Paints the surround in the page colour and picks the status bar style that reads on it.
fn follow_theme(cx: &mut App) {
    let background = Rgba::from(cx.theme().background);
    let channel = |value: f32| (value.clamp(0., 1.) * 255.).round() as u32;
    set_surround_color(
        channel(background.r) << 16 | channel(background.g) << 8 | channel(background.b),
    );
    let brightness = 0.2126 * background.r + 0.7152 * background.g + 0.0722 * background.b;
    set_status_bar_style(match brightness < BRIGHT {
        true => StatusBarContentStyle::Light,
        false => StatusBarContentStyle::Dark,
    });
}
