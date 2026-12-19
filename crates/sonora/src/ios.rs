//! What only an iOS window is asked: to stay clear of the status bar, the home indicator and
//! the keyboard, and to colour what is left around it like the theme.

use gpui::{App, Hsla, Rgba};
use gpui_platform_ios::StatusBarContentStyle;
use gpui_platform_ios::ios::{
    set_fits_safe_area, set_status_bar_style, set_surround_color, set_surround_foot_color,
};
use state::{SessionState, Sonora};
use ui::{ActiveTheme as _, Theme};

/// How bright a background has to be before the status bar's clock and icons turn dark.
const BRIGHT: f32 = 0.5;

/// Keeps the window inside the safe area and its surround in step with the theme and with
/// what stands at the window's foot. Call it once the theme and the session exist and before
/// the window opens.
pub fn install(cx: &mut App) {
    set_fits_safe_area(true);
    paint(cx);
    cx.observe_global::<Theme>(paint).detach();
    let session = Sonora::global(cx).session.clone();
    cx.observe(&session, |_, cx| paint(cx)).detach();
}

/// Paints the surround in the page colour, with the player bar's colour under the window while
/// the bar stands at its foot, and picks the status bar style that reads on the page.
fn paint(cx: &mut App) {
    let theme = *cx.theme();
    // The sign-in page runs to the foot of the window. Every other page ends in the player bar.
    let barred = !matches!(
        Sonora::global(cx).session.read(cx).state(),
        SessionState::SignedOut | SessionState::Failed(_) | SessionState::Authorizing(_)
    );
    set_surround_color(packed(theme.background));
    set_surround_foot_color(packed(match barred {
        true => theme.sidebar,
        false => theme.background,
    }));
    let background = Rgba::from(theme.background);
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
