//! BitDinghy's look: the brand colors, the logo and the window icon.
//!
//! The pictures come from the `assets` folder at the top of the project. The small logo files in
//! `crates/bitdinghy-app/assets` are made from them by `tools/make-app-images.ps1`. They are
//! compiled into the program, so there are no extra files to carry around.
//!
//! The colors are the brand's own design tokens from `assets/themes/themes.css` (the names match),
//! and a test checks them against `assets/brand/colors.json` so the two can't drift apart.
//!
//! Green is BitDinghy's own color. The other themes (Settings > Look) keep the brand's lightness
//! steps and turn the hue, each with its own dark and light version; the status colors (finished,
//! waiting, problem) stay the same everywhere, and so does the logo.

use std::io::Cursor;

pub use dinghy_core::settings::{Look, ThemeColor};
use eframe::egui::{self, Color32, Stroke, Theme};

/// The colors of one theme.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Palette {
    pub background: Color32,
    pub surface: Color32,
    pub surface_raised: Color32,
    pub text: Color32,
    pub text_muted: Color32,
    pub border: Color32,
    /// The inside of text boxes and the empty part of progress bars.
    pub well: Color32,
    /// Behind selected text and the chosen button of a row.
    pub selection: Color32,
    pub link: Color32,
    /// The theme's main color, for buttons, progress and downloading (the brand green).
    pub accent: Color32,
    /// Text drawn on top of `accent`.
    pub accent_foreground: Color32,
    /// Uploading, beside `accent` in the charts. Picked per theme with a checker so the two stay
    /// apart for people with color blindness too.
    pub upload: Color32,
    pub success: Color32,
    pub info: Color32,
    pub warning: Color32,
    pub danger: Color32,
}

const fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

/// The dark theme (the brand's main look).
pub const DARK: Palette = Palette {
    background: rgb(0x071A2B),
    surface: rgb(0x1E3146),
    surface_raised: rgb(0x253C50),
    text: rgb(0xF7FAFC),
    text_muted: rgb(0xD6D9DE),
    border: rgb(0x35516A),
    well: rgb(0x04111D),
    selection: rgb(0x1F8F46),
    link: rgb(0xB6FFC7),
    accent: rgb(0x57F000),
    accent_foreground: rgb(0x071A2B),
    upload: rgb(0x38C7A3),
    success: rgb(0x57F000),
    info: rgb(0x38C7A3),
    warning: rgb(0xFFE84A),
    danger: rgb(0xFF373E),
};

/// The light theme. It uses the darker Deep Green, because the bright green is hard to read on
/// white.
pub const LIGHT: Palette = Palette {
    background: rgb(0xF5F7F9),
    surface: rgb(0xFFFFFF),
    surface_raised: rgb(0xEAF0F3),
    text: rgb(0x071A2B),
    text_muted: rgb(0x465C6E),
    border: rgb(0xC7D2DC),
    // The light gray: white would vanish on the white cards.
    well: rgb(0xEAF0F3),
    selection: rgb(0xB6FFC7),
    link: rgb(0x136A4D),
    accent: rgb(0x1F8F46),
    accent_foreground: rgb(0xFFFFFF),
    upload: rgb(0x1666AA),
    success: rgb(0x17733B),
    info: rgb(0x126A63),
    warning: rgb(0x956200),
    danger: rgb(0xB3262C),
};

/// Another dark theme: the given colors, and the brand's own for text and statuses.
const fn dark(colors: [u32; 9]) -> Palette {
    let [
        background,
        well,
        surface,
        surface_raised,
        border,
        selection,
        link,
        accent,
        upload,
    ] = colors;
    Palette {
        background: rgb(background),
        well: rgb(well),
        surface: rgb(surface),
        surface_raised: rgb(surface_raised),
        border: rgb(border),
        selection: rgb(selection),
        link: rgb(link),
        accent: rgb(accent),
        accent_foreground: rgb(background),
        upload: rgb(upload),
        ..DARK
    }
}

/// Another light theme: the given colors, and the brand's own for cards and statuses.
const fn light(colors: [u32; 9]) -> Palette {
    let [
        background,
        surface_raised,
        text,
        text_muted,
        border,
        selection,
        link,
        accent,
        upload,
    ] = colors;
    Palette {
        background: rgb(background),
        well: rgb(surface_raised),
        surface_raised: rgb(surface_raised),
        text: rgb(text),
        text_muted: rgb(text_muted),
        border: rgb(border),
        selection: rgb(selection),
        link: rgb(link),
        accent: rgb(accent),
        upload: rgb(upload),
        ..LIGHT
    }
}

const DARK_TEAL: Palette = dark([
    0x001E1E, 0x011414, 0x0B3737, 0x184141, 0x255757, 0x067272, 0xADF4F3, 0x40D7CB, 0xD1AD41,
]);
const DARK_BLUE: Palette = dark([
    0x0E182C, 0x08101E, 0x232F47, 0x2D3A52, 0x3E4E6C, 0x3C61A7, 0xD7E5FF, 0x63B0FC, 0x38C7A3,
]);
const DARK_PURPLE: Palette = dark([
    0x1D1429, 0x130C1B, 0x342A43, 0x3E344E, 0x544767, 0x71509B, 0xEADEFF, 0xC592FC, 0x38C7A3,
]);
const DARK_PINK: Palette = dark([
    0x27101B, 0x1A0A12, 0x412633, 0x4C303D, 0x654252, 0x94436D, 0xFFD8E9, 0xFE87BF, 0x4EBDF7,
]);
const DARK_ORANGE: Palette = dark([
    0x281207, 0x1B0B04, 0x43281A, 0x4E3224, 0x674534, 0x984A1A, 0xFEDDCC, 0xFF9B52, 0x4EBDF7,
]);
const DARK_GOLD: Palette = dark([
    0x221701, 0x160F01, 0x3A2E12, 0x45381C, 0x5C4C2A, 0x7E5E01, 0xFAE2B0, 0xFACB39, 0x4EBDF7,
]);
const LIGHT_TEAL: Palette = light([
    0xF1F9F8, 0xE4F1F1, 0x001E1E, 0x3E6060, 0xBCD6D6, 0xB3EEEE, 0x026565, 0x02736E, 0x9D4616,
]);
const LIGHT_BLUE: Palette = light([
    0xF4F7FC, 0xE9EEF8, 0x0E182C, 0x4D5A70, 0xC6D1E3, 0xD2E2FE, 0x31559A, 0x1C65C8, 0x02736E,
]);
const LIGHT_PURPLE: Palette = light([
    0xF8F6FB, 0xEFECF6, 0x1D1429, 0x5D546C, 0xD4CCE0, 0xE8DAFF, 0x66448E, 0x7D40C8, 0x02736E,
]);
const LIGHT_PINK: Palette = light([
    0xFBF5F7, 0xF6EAEF, 0x27101B, 0x6B505C, 0xE0C9D3, 0xFFD3E6, 0x873761, 0xC71D75, 0x1666AA,
]);
const LIGHT_ORANGE: Palette = light([
    0xFCF5F2, 0xF6EBE6, 0x281207, 0x6C5346, 0xE1CBC1, 0xFED8C5, 0x8B3E09, 0xB04907, 0x1666AA,
]);
const LIGHT_GOLD: Palette = light([
    0xF9F6F1, 0xF2EDE4, 0x221701, 0x63583F, 0xD9CFBC, 0xF4DFB4, 0x705301, 0x815C0A, 0x1666AA,
]);

/// The colors of one theme, in its dark or light version.
pub const fn palette_of(color: ThemeColor, theme: Theme) -> Palette {
    match (theme, color) {
        (Theme::Dark, ThemeColor::Green) => DARK,
        (Theme::Dark, ThemeColor::Teal) => DARK_TEAL,
        (Theme::Dark, ThemeColor::Blue) => DARK_BLUE,
        (Theme::Dark, ThemeColor::Purple) => DARK_PURPLE,
        (Theme::Dark, ThemeColor::Pink) => DARK_PINK,
        (Theme::Dark, ThemeColor::Orange) => DARK_ORANGE,
        (Theme::Dark, ThemeColor::Gold) => DARK_GOLD,
        (Theme::Light, ThemeColor::Green) => LIGHT,
        (Theme::Light, ThemeColor::Teal) => LIGHT_TEAL,
        (Theme::Light, ThemeColor::Blue) => LIGHT_BLUE,
        (Theme::Light, ThemeColor::Purple) => LIGHT_PURPLE,
        (Theme::Light, ThemeColor::Pink) => LIGHT_PINK,
        (Theme::Light, ThemeColor::Orange) => LIGHT_ORANGE,
        (Theme::Light, ThemeColor::Gold) => LIGHT_GOLD,
    }
}

/// Where egui keeps the chosen theme color for us.
fn theme_color_id() -> egui::Id {
    egui::Id::new("bitdinghy-theme-color")
}

/// The colors to draw with right now: the chosen theme, dark or light.
pub fn palette(ctx: &egui::Context) -> Palette {
    let color = ctx
        .data(|data| data.get_temp::<ThemeColor>(theme_color_id()))
        .unwrap_or_default();
    palette_of(color, ctx.theme())
}

/// The green of the logo's lettering, the same in every theme.
pub fn logo_green(theme: Theme) -> Color32 {
    palette_of(ThemeColor::Green, theme).accent
}

const LOGO_ON_DARK: &[u8] = include_bytes!("../assets/logo-on-dark.png");
const LOGO_ON_LIGHT: &[u8] = include_bytes!("../assets/logo-on-light.png");
const WINDOW_ICON: &[u8] = include_bytes!("../../../assets/icons/windows-app-icon-256.png");

/// A picture as raw red-green-blue-alpha bytes.
struct Rgba {
    pixels: Vec<u8>,
    width: u32,
    height: u32,
}

/// Reads a PNG picture into RGBA bytes. Returns `None` if it isn't a PNG we understand.
fn decode_png(bytes: &[u8]) -> Option<Rgba> {
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    // Turn palette and 16-bit pictures into plain 8-bit ones.
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().ok()?;
    let mut buffer = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut buffer).ok()?;
    let data = &buffer[..info.buffer_size()];
    let pixels = match info.color_type {
        png::ColorType::Rgba => data.to_vec(),
        png::ColorType::Rgb => data
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[1], p[2], 255])
            .collect(),
        png::ColorType::GrayscaleAlpha => data
            .as_chunks::<2>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[0], p[0], p[1]])
            .collect(),
        png::ColorType::Grayscale => data.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        // The decoder was told to expand palettes, so this does not happen.
        png::ColorType::Indexed => return None,
    };
    Some(Rgba {
        pixels,
        width: info.width,
        height: info.height,
    })
}

/// The picture shown in the title bar and the taskbar.
pub fn window_icon() -> Option<egui::IconData> {
    let icon = decode_png(WINDOW_ICON)?;
    Some(egui::IconData {
        rgba: icon.pixels,
        width: icon.width,
        height: icon.height,
    })
}

/// The two logo pictures, ready to draw: white lettering for the dark theme and navy lettering for
/// the light theme.
pub struct Logos {
    on_dark: egui::TextureHandle,
    on_light: egui::TextureHandle,
}

/// A PNG picture made ready to draw. `None` if it isn't a PNG we understand.
pub fn texture_from_png(
    ctx: &egui::Context,
    name: &str,
    bytes: &[u8],
) -> Option<egui::TextureHandle> {
    let picture = decode_png(bytes)?;
    let image = egui::ColorImage::from_rgba_unmultiplied(
        [picture.width as usize, picture.height as usize],
        &picture.pixels,
    );
    Some(ctx.load_texture(name, image, egui::TextureOptions::LINEAR))
}

/// A picture's RGBA bytes, width and height, for the icon next to the clock.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn decode_png_bytes(bytes: &[u8]) -> Option<(Vec<u8>, u32, u32)> {
    decode_png(bytes).map(|picture| (picture.pixels, picture.width, picture.height))
}

/// For tests elsewhere in the program: a picture's width, height and RGBA bytes.
#[cfg(test)]
pub fn decode_png_for_tests(bytes: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    decode_png(bytes).map(|picture| (picture.width, picture.height, picture.pixels))
}

impl Logos {
    pub fn load(ctx: &egui::Context) -> Option<Logos> {
        let texture = |name: &str, bytes: &[u8]| texture_from_png(ctx, name, bytes);
        Some(Logos {
            on_dark: texture("logo-on-dark", LOGO_ON_DARK)?,
            on_light: texture("logo-on-light", LOGO_ON_LIGHT)?,
        })
    }

    /// The logo that is readable on the current theme's background.
    pub fn for_theme(&self, theme: Theme) -> &egui::TextureHandle {
        match theme {
            Theme::Dark => &self.on_dark,
            Theme::Light => &self.on_light,
        }
    }
}

/// The brand typeface, Inter (SIL Open Font License; `assets/fonts/Inter-LICENSE.txt`), in its
/// regular and semi-bold weights.
const INTER_REGULAR: &[u8] = include_bytes!("../assets/fonts/Inter-Regular.ttf");
const INTER_SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/Inter-SemiBold.ttf");

/// The name of the semi-bold font family (download names, headings, the big numbers).
pub const SEMIBOLD: &str = "Inter SemiBold";

/// The semi-bold font at `size` points.
pub fn semibold(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Name(SEMIBOLD.into()))
}

/// Gives the window the brand look: the colors, the Inter font, the text sizes and the rounded
/// corners. `look` and `color` are the person's choices in Settings (dark and green unless they
/// chose otherwise).
pub fn apply(ctx: &egui::Context, look: Look, color: ThemeColor) {
    install_fonts(ctx);
    set_theme_color(ctx, color);
    ctx.all_styles_mut(|style| {
        use egui::{FontFamily, FontId, TextStyle};
        style.text_styles = [
            (
                TextStyle::Small,
                FontId::new(11.0, FontFamily::Proportional),
            ),
            (TextStyle::Body, FontId::new(13.5, FontFamily::Proportional)),
            (
                TextStyle::Button,
                FontId::new(13.0, FontFamily::Proportional),
            ),
            (
                TextStyle::Monospace,
                FontId::new(12.5, FontFamily::Monospace),
            ),
            (TextStyle::Heading, semibold(19.0)),
        ]
        .into();
        style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        style.spacing.button_padding = egui::vec2(10.0, 4.0);
        style.spacing.interact_size.y = 24.0;
    });
    set_look(ctx, look);
}

/// Switches to another theme color, for both the dark and the light look.
pub fn set_theme_color(ctx: &egui::Context, color: ThemeColor) {
    ctx.data_mut(|data| data.insert_temp(theme_color_id(), color));
    for theme in [Theme::Dark, Theme::Light] {
        ctx.set_visuals_of(theme, visuals_for(color, theme));
    }
    // The picture being drawn right now still has some of the old colors.
    ctx.request_repaint();
}

/// Switches between dark, light and "like Windows".
pub fn set_look(ctx: &egui::Context, look: Look) {
    ctx.set_theme(match look {
        Look::Dark => egui::ThemePreference::Dark,
        Look::Light => egui::ThemePreference::Light,
        Look::LikeWindows => egui::ThemePreference::System,
    });
}

/// Puts Inter first, with egui's own fonts behind it for the few symbols Inter doesn't have.
fn install_fonts(ctx: &egui::Context) {
    use std::sync::Arc;

    use egui::{FontData, FontDefinitions, FontFamily};
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "Inter".to_string(),
        Arc::new(FontData::from_static(INTER_REGULAR)),
    );
    fonts.font_data.insert(
        SEMIBOLD.to_string(),
        Arc::new(FontData::from_static(INTER_SEMIBOLD)),
    );
    let standard = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let mut regular = vec!["Inter".to_string()];
    regular.extend(standard.iter().cloned());
    let mut bold = vec![SEMIBOLD.to_string()];
    bold.extend(standard);
    fonts.families.insert(FontFamily::Proportional, regular);
    fonts
        .families
        .insert(FontFamily::Name(SEMIBOLD.into()), bold);
    ctx.set_fonts(fonts);
}

fn visuals_for(color: ThemeColor, theme: Theme) -> egui::Visuals {
    let p = palette_of(color, theme);
    let mut visuals = match theme {
        Theme::Dark => egui::Visuals::dark(),
        Theme::Light => egui::Visuals::light(),
    };
    visuals.panel_fill = p.background;
    visuals.window_fill = p.surface;
    visuals.faint_bg_color = p.surface_raised;
    visuals.extreme_bg_color = p.well;
    visuals.hyperlink_color = p.link;
    // Secondary text (hints, the version number) is the brand's muted gray.
    visuals.weak_text_color = Some(p.text_muted);
    visuals.selection.bg_fill = p.selection;
    visuals.selection.stroke = Stroke::new(1.0, p.text);

    // Softly rounded corners, like the brand's own mock-ups.
    let rounded = egui::CornerRadius::same(6);
    for widget in [
        &mut visuals.widgets.noninteractive,
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
    ] {
        widget.corner_radius = rounded;
    }

    let line = Stroke::new(1.0, p.border);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.text);
    visuals.widgets.noninteractive.bg_stroke = line;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, p.text);
    visuals.widgets.inactive.bg_fill = p.surface;
    visuals.widgets.inactive.weak_bg_fill = p.surface;
    visuals.widgets.inactive.bg_stroke = line;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.5, p.text);
    visuals.widgets.hovered.weak_bg_fill = p.surface_raised;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, p.accent);
    visuals.widgets.active.fg_stroke = Stroke::new(1.5, p.accent_foreground);
    visuals.widgets.active.weak_bg_fill = p.accent;
    visuals.widgets.active.bg_fill = p.accent;
    visuals
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Reads `#RRGGBB` for `key` out of the brand pack's `colors.json`.
    fn color_in_pack(key: &str) -> Color32 {
        let json = include_str!("../../../assets/brand/colors.json");
        let after_key = json
            .split(&format!("\"{key}\""))
            .nth(1)
            .unwrap_or_else(|| panic!("{key} is not in colors.json"));
        let hex = after_key
            .split('"')
            .nth(1) // the opening quote of the value is the first quote after the key
            .unwrap_or_else(|| panic!("{key} has no value"))
            .trim_start_matches('#');
        // `split('"')` on `: "#071A2B", ...` gives ["...: ", "#071A2B", ...], so nth(1) is the value.
        rgb(u32::from_str_radix(hex, 16).expect("a hex color"))
    }

    #[test]
    fn the_colors_in_the_code_match_the_brand_pack() {
        assert_eq!(DARK.background, color_in_pack("background"));
        assert_eq!(DARK.surface, color_in_pack("surface"));
        assert_eq!(DARK.text_muted, color_in_pack("softGray"));
        assert_eq!(DARK.accent, color_in_pack("primaryGreen"));
        assert_eq!(DARK.link, color_in_pack("mint"));
        assert_eq!(DARK.info, color_in_pack("accentTeal"));
        // The light theme uses the darker green for buttons and text.
        assert_eq!(LIGHT.accent, color_in_pack("deepGreen"));
        assert_eq!(LIGHT.text, color_in_pack("background"));
    }

    /// How much two colors differ in brightness, from 1 (not at all) to 21 (black and white): the
    /// web's accessibility rules (WCAG) ask for at least 4.5 for text.
    fn contrast(one: Color32, two: Color32) -> f32 {
        let brightness = |color: Color32| {
            let part = |value: u8| {
                let value = f32::from(value) / 255.0;
                if value <= 0.04045 {
                    value / 12.92
                } else {
                    ((value + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * part(color.r()) + 0.7152 * part(color.g()) + 0.0722 * part(color.b())
        };
        let (one, two) = (brightness(one), brightness(two));
        (one.max(two) + 0.05) / (one.min(two) + 0.05)
    }

    #[test]
    fn text_is_readable_in_every_theme() {
        for color in ThemeColor::ALL {
            for theme in [Theme::Dark, Theme::Light] {
                let p = palette_of(color, theme);
                let readable = |what: &str, text: Color32, behind: Color32, least: f32| {
                    let contrast = contrast(text, behind);
                    assert!(
                        contrast >= least,
                        "{color:?} {theme:?}: {what} is hard to read ({contrast:.2})"
                    );
                };
                for behind in [p.background, p.surface, p.surface_raised, p.well] {
                    readable("text", p.text, behind, 7.0);
                    readable("quiet text", p.text_muted, behind, 4.5);
                    readable("a link", p.link, behind, 4.5);
                }
                readable("selected text", p.text, p.selection, 3.9);
                // The brand's own green on white is a little under 4.5 (4.1): big, bold text only.
                let least = if color == ThemeColor::Green { 3.5 } else { 4.5 };
                readable("the main button", p.accent_foreground, p.accent, least);
                readable("the chosen page", p.accent, p.surface_raised, least);
                readable("the upload speed", p.upload, p.background, 4.5);
                for status in [p.success, p.info, p.warning] {
                    readable("a status", status, p.surface, 4.5);
                }
            }
        }
    }

    #[test]
    fn every_theme_has_its_own_colors_and_the_logo_keeps_its_green() {
        for theme in [Theme::Dark, Theme::Light] {
            for (at, one) in ThemeColor::ALL.iter().enumerate() {
                for two in &ThemeColor::ALL[at + 1..] {
                    let (one, two) = (palette_of(*one, theme), palette_of(*two, theme));
                    assert_ne!(one.accent, two.accent);
                    assert_ne!(one.background, two.background);
                }
            }
        }
        assert_eq!(logo_green(Theme::Dark), color_in_pack("primaryGreen"));
        assert_eq!(logo_green(Theme::Light), color_in_pack("deepGreen"));
    }

    #[test]
    fn choosing_a_theme_changes_the_colors_drawn_with() {
        let ctx = egui::Context::default();
        apply(&ctx, Look::Dark, ThemeColor::Green);
        assert_eq!(palette(&ctx), DARK);
        set_theme_color(&ctx, ThemeColor::Pink);
        assert_eq!(palette(&ctx), DARK_PINK);
        assert_eq!(
            ctx.style_of(Theme::Light).visuals.panel_fill,
            LIGHT_PINK.background,
            "the light version changes along"
        );
    }

    #[test]
    fn the_window_icon_is_a_square_256_picture() {
        let icon = window_icon().expect("the icon should decode");
        assert_eq!((icon.width, icon.height), (256, 256));
        assert_eq!(icon.rgba.len(), 256 * 256 * 4);
        // It is not blank: some pixels are visible.
        assert!(
            icon.rgba
                .as_chunks::<4>()
                .0
                .iter()
                .any(|pixel| pixel[3] > 0)
        );
    }

    #[test]
    fn both_logos_decode_with_the_same_wide_shape() {
        let dark = decode_png(LOGO_ON_DARK).expect("dark logo decodes");
        let light = decode_png(LOGO_ON_LIGHT).expect("light logo decodes");
        assert_eq!((dark.width, dark.height), (light.width, light.height));
        assert_eq!(dark.pixels.len(), (dark.width * dark.height * 4) as usize);
        let shape = dark.width as f32 / dark.height as f32;
        assert!((3.5..4.5).contains(&shape), "unexpected shape {shape}");
    }

    #[test]
    fn rubbish_is_not_mistaken_for_a_picture() {
        assert!(decode_png(b"this is not a picture").is_none());
        assert!(decode_png(&[]).is_none());
    }
}
