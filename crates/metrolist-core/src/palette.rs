use std::collections::HashMap;

use image::imageops::FilterType;
use material_colors::color::Rgb;
use material_colors::dynamic_color::Variant;
use material_colors::hct::Hct;
use material_colors::scheme::Scheme;
use material_colors::theme::ThemeBuilder;
use metrolist_settings::{SettingsStore, ThemeMode, ThemePaletteStyle};
use metrolist_win::accent::{MatugenColorScheme, MatugenPalette};

pub const DEFAULT_SEED_ARGB: u32 = 0xff67_50a4;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaterialScheme {
    pub primary: u32,
    pub on_primary: u32,
    pub primary_container: u32,
    pub on_primary_container: u32,
    pub inverse_primary: u32,
    pub secondary: u32,
    pub on_secondary: u32,
    pub secondary_container: u32,
    pub on_secondary_container: u32,
    pub tertiary: u32,
    pub on_tertiary: u32,
    pub tertiary_container: u32,
    pub on_tertiary_container: u32,
    pub background: u32,
    pub on_background: u32,
    pub surface: u32,
    pub on_surface: u32,
    pub surface_variant: u32,
    pub on_surface_variant: u32,
    pub surface_container_lowest: u32,
    pub surface_container_low: u32,
    pub surface_container: u32,
    pub surface_container_high: u32,
    pub surface_container_highest: u32,
    pub outline: u32,
    pub outline_variant: u32,
    pub error: u32,
    pub on_error: u32,
    pub is_dark: bool,
    pub pure_black: bool,
    pub source_color: u32,
}

#[inline]
pub fn rgb_to_argb(c: Rgb) -> u32 {
    0xff00_0000 | (u32::from(c.red) << 16) | (u32::from(c.green) << 8) | u32::from(c.blue)
}

#[inline]
pub fn argb_to_rgba_f32(argb: u32) -> [f32; 4] {
    [
        ((argb >> 16) & 0xff) as f32 / 255.0,
        ((argb >> 8) & 0xff) as f32 / 255.0,
        (argb & 0xff) as f32 / 255.0,
        ((argb >> 24) & 0xff) as f32 / 255.0,
    ]
}

#[inline]
pub fn with_alpha(argb: u32, alpha: u8) -> u32 {
    (argb & 0x00ff_ffff) | (u32::from(alpha) << 24)
}

#[inline]
pub fn blend_argb(a: u32, b: u32, t: f32) -> u32 {
    let t = t.clamp(0.0, 1.0);
    let inv = 1.0 - t;
    let chan = |shift: u32| -> u32 {
        let ca = ((a >> shift) & 0xff) as f32;
        let cb = ((b >> shift) & 0xff) as f32;
        ((ca * inv + cb * t).round().clamp(0.0, 255.0)) as u32
    };
    (chan(24) << 24) | (chan(16) << 16) | (chan(8) << 8) | chan(0)
}

fn to_variant(style: ThemePaletteStyle) -> Variant {
    match style {
        ThemePaletteStyle::TONAL_SPOT => Variant::TonalSpot,
        ThemePaletteStyle::VIBRANT => Variant::Vibrant,
        ThemePaletteStyle::EXPRESSIVE => Variant::Expressive,
        ThemePaletteStyle::RAINBOW => Variant::Rainbow,
        ThemePaletteStyle::FRUIT_SALAD => Variant::FruitSalad,
        ThemePaletteStyle::MONOCHROME => Variant::Monochrome,
        ThemePaletteStyle::NEUTRAL => Variant::Neutral,
        ThemePaletteStyle::CONTENT => Variant::Content,
    }
}

/// Matches Metrolist's `selectArtworkSeedColor`: samples bounded 96x96 opaque pixels,
/// preserves saturated accent hues without Celebi neutralization, and scores candidates
/// using Material HCT chroma + hue population (just like `Score.score`).
pub fn extract_seed_color_from_image_bytes(bytes: &[u8]) -> Option<u32> {
    let img = image::load_from_memory(bytes).ok()?;
    let small = if img.width() > 96 || img.height() > 96 {
        img.resize(96, 96, FilterType::Triangle)
    } else {
        img
    };
    let rgba = small.to_rgba8();
    let mut counts: HashMap<Rgb, u32> = HashMap::with_capacity(2048);

    for p in rgba.pixels() {
        if p[3] < 128 {
            continue;
        }
        // Slight 3-bit bucketing keeps exact vibrant accents while grouping JPEG noise.
        let r = p[0] & 0xf8;
        let g = p[1] & 0xf8;
        let b = p[2] & 0xf8;
        *counts.entry(Rgb::new(r, g, b)).or_insert(0) += 1;
    }
    if counts.is_empty() {
        return None;
    }

    let mut hue_population = [0f64; 360];
    let mut population_sum = 0.0f64;
    let mut candidates: Vec<(Hct, Rgb)> = Vec::with_capacity(counts.len());
    for (rgb, pop) in counts {
        let hct: Hct = rgb.into();
        let hue = (hct.get_hue().floor() as isize).rem_euclid(360) as usize;
        hue_population[hue] += f64::from(pop);
        population_sum += f64::from(pop);
        if hct.get_chroma() >= 5.0 {
            candidates.push((hct, rgb));
        }
    }
    if population_sum <= 0.0 || candidates.is_empty() {
        return Some(DEFAULT_SEED_ARGB);
    }

    let mut best_rgb = Rgb::from_u32(DEFAULT_SEED_ARGB);
    let mut best_score = f64::NEG_INFINITY;
    for (hct, rgb) in candidates {
        let hue = (hct.get_hue().floor() as isize).rem_euclid(360) as usize;
        let mut excited = 0.0f64;
        for delta in -14isize..=14isize {
            let neighbor = (hue as isize + delta).rem_euclid(360) as usize;
            excited += hue_population[neighbor] / population_sum;
        }
        let prop_score = excited * 100.0 * 0.7;
        let chroma_weight = if hct.get_chroma() < 48.0 { 0.1 } else { 0.3 };
        let chroma_score = (hct.get_chroma() - 48.0) * chroma_weight;
        let score = prop_score + chroma_score;
        if score > best_score {
            best_score = score;
            best_rgb = rgb;
        }
    }
    Some(rgb_to_argb(best_rgb))
}

/// Smoothly interpolates all colors between two `MaterialScheme` values for Metrolist-style
/// animated artwork theme transitions.
pub fn lerp_material_scheme(a: &MaterialScheme, b: &MaterialScheme, t: f32) -> MaterialScheme {
    let t = t.clamp(0.0, 1.0);
    if t <= 0.001 {
        return a.clone();
    }
    if t >= 0.999 {
        return b.clone();
    }
    MaterialScheme {
        primary: blend_argb(a.primary, b.primary, t),
        on_primary: blend_argb(a.on_primary, b.on_primary, t),
        primary_container: blend_argb(a.primary_container, b.primary_container, t),
        on_primary_container: blend_argb(a.on_primary_container, b.on_primary_container, t),
        inverse_primary: blend_argb(a.inverse_primary, b.inverse_primary, t),
        secondary: blend_argb(a.secondary, b.secondary, t),
        on_secondary: blend_argb(a.on_secondary, b.on_secondary, t),
        secondary_container: blend_argb(a.secondary_container, b.secondary_container, t),
        on_secondary_container: blend_argb(a.on_secondary_container, b.on_secondary_container, t),
        tertiary: blend_argb(a.tertiary, b.tertiary, t),
        on_tertiary: blend_argb(a.on_tertiary, b.on_tertiary, t),
        tertiary_container: blend_argb(a.tertiary_container, b.tertiary_container, t),
        on_tertiary_container: blend_argb(a.on_tertiary_container, b.on_tertiary_container, t),
        background: blend_argb(a.background, b.background, t),
        on_background: blend_argb(a.on_background, b.on_background, t),
        surface: blend_argb(a.surface, b.surface, t),
        on_surface: blend_argb(a.on_surface, b.on_surface, t),
        surface_variant: blend_argb(a.surface_variant, b.surface_variant, t),
        on_surface_variant: blend_argb(a.on_surface_variant, b.on_surface_variant, t),
        surface_container_lowest: blend_argb(
            a.surface_container_lowest,
            b.surface_container_lowest,
            t,
        ),
        surface_container_low: blend_argb(a.surface_container_low, b.surface_container_low, t),
        surface_container: blend_argb(a.surface_container, b.surface_container, t),
        surface_container_high: blend_argb(a.surface_container_high, b.surface_container_high, t),
        surface_container_highest: blend_argb(
            a.surface_container_highest,
            b.surface_container_highest,
            t,
        ),
        outline: blend_argb(a.outline, b.outline, t),
        outline_variant: blend_argb(a.outline_variant, b.outline_variant, t),
        error: blend_argb(a.error, b.error, t),
        on_error: blend_argb(a.on_error, b.on_error, t),
        is_dark: b.is_dark,
        pure_black: b.pure_black,
        source_color: b.source_color,
    }
}

/// Harmoniously blends neutral smoky-graphite dark surfaces with a gentle whisper
/// of the song artwork seed color, matching Metrolist Desktop's cozy palette.
fn tint_dark_surfaces(scheme: &mut MaterialScheme, seed_argb: u32, style: ThemePaletteStyle) {
    if style == ThemePaletteStyle::MONOCHROME {
        return;
    }
    let scale = |v: u32, mult: f32| -> u32 {
        let ch = |shift: u32| -> u32 {
            ((((v >> shift) & 0xff) as f32) * mult)
                .round()
                .clamp(0.0, 255.0) as u32
        };
        0xff00_0000 | (ch(16) << 16) | (ch(8) << 8) | ch(0)
    };
    let strength = match style {
        ThemePaletteStyle::VIBRANT | ThemePaletteStyle::EXPRESSIVE | ThemePaletteStyle::RAINBOW => {
            1.15
        }
        ThemePaletteStyle::NEUTRAL => 0.45,
        _ => 0.90,
    };

    // Cozy neutral smoky-graphite base layers (no harsh muddy brown/orange cast).
    let base_lowest = 0xff10_1012;
    let base_inner = 0xff12_1214;
    let base_outer = 0xff1c_1c1f;
    let base_card = 0xff26_262a;
    let base_high = 0xff30_3035;
    let base_highest = 0xff3a_3a40;
    let base_outline = 0xff3e_3e45;

    let tint_outer = scale(seed_argb, 0.16 * strength);
    let tint_inner = scale(seed_argb, 0.08 * strength);
    let tint_card = scale(seed_argb, 0.22 * strength);
    let tint_high = scale(seed_argb, 0.29 * strength);

    scheme.surface_container_lowest = blend_argb(
        blend_argb(base_lowest, scheme.surface_container_lowest, 0.48),
        tint_inner,
        0.52,
    );
    scheme.background = blend_argb(
        blend_argb(base_inner, scheme.background, 0.42),
        tint_inner,
        0.58,
    );
    scheme.surface = blend_argb(
        blend_argb(base_inner, scheme.surface, 0.42),
        tint_inner,
        0.58,
    );
    scheme.surface_container_low = blend_argb(
        blend_argb(base_outer, scheme.surface_container_low, 0.38),
        tint_outer,
        0.62,
    );
    scheme.surface_container = blend_argb(
        blend_argb(base_card, scheme.surface_container, 0.40),
        tint_card,
        0.56,
    );
    scheme.surface_container_high = blend_argb(
        blend_argb(base_high, scheme.surface_container_high, 0.42),
        tint_high,
        0.54,
    );
    scheme.surface_container_highest = blend_argb(
        blend_argb(base_highest, scheme.surface_container_highest, 0.42),
        tint_high,
        0.54,
    );
    scheme.primary_container = blend_argb(scheme.primary_container, scale(seed_argb, 0.50), 0.30);
    scheme.secondary_container =
        blend_argb(scheme.secondary_container, scale(seed_argb, 0.46), 0.32);
    scheme.outline_variant = blend_argb(base_outline, scale(seed_argb, 0.45), 0.28);
}

pub fn generate_material_scheme(
    seed_argb: u32,
    dark: bool,
    pure_black: bool,
    style: ThemePaletteStyle,
) -> MaterialScheme {
    let seed = Rgb::from_u32(seed_argb);
    let theme = ThemeBuilder::with_source(seed)
        .variant(to_variant(style))
        .build();
    let s: &Scheme = if dark {
        &theme.schemes.dark
    } else {
        &theme.schemes.light
    };

    let mut out = MaterialScheme {
        primary: rgb_to_argb(s.primary),
        on_primary: rgb_to_argb(s.on_primary),
        primary_container: rgb_to_argb(s.primary_container),
        on_primary_container: rgb_to_argb(s.on_primary_container),
        inverse_primary: rgb_to_argb(s.inverse_primary),
        secondary: rgb_to_argb(s.secondary),
        on_secondary: rgb_to_argb(s.on_secondary),
        secondary_container: rgb_to_argb(s.secondary_container),
        on_secondary_container: rgb_to_argb(s.on_secondary_container),
        tertiary: rgb_to_argb(s.tertiary),
        on_tertiary: rgb_to_argb(s.on_tertiary),
        tertiary_container: rgb_to_argb(s.tertiary_container),
        on_tertiary_container: rgb_to_argb(s.on_tertiary_container),
        background: rgb_to_argb(s.background),
        on_background: rgb_to_argb(s.on_background),
        surface: rgb_to_argb(s.surface),
        on_surface: rgb_to_argb(s.on_surface),
        surface_variant: rgb_to_argb(s.surface_variant),
        on_surface_variant: rgb_to_argb(s.on_surface_variant),
        surface_container_lowest: rgb_to_argb(s.surface_container_lowest),
        surface_container_low: rgb_to_argb(s.surface_container_low),
        surface_container: rgb_to_argb(s.surface_container),
        surface_container_high: rgb_to_argb(s.surface_container_high),
        surface_container_highest: rgb_to_argb(s.surface_container_highest),
        outline: rgb_to_argb(s.outline),
        outline_variant: rgb_to_argb(s.outline_variant),
        error: rgb_to_argb(s.error),
        on_error: rgb_to_argb(s.on_error),
        is_dark: dark,
        pure_black: dark && pure_black,
        source_color: 0xff00_0000 | (seed_argb & 0x00ff_ffff),
    };

    if dark && pure_black {
        apply_pure_black(&mut out);
    } else if dark {
        tint_dark_surfaces(&mut out, seed_argb, style);
    }
    out
}

pub fn scheme_from_matugen(
    matugen: &MatugenPalette,
    dark: bool,
    pure_black: bool,
) -> MaterialScheme {
    let m: &MatugenColorScheme = if dark { &matugen.dark } else { &matugen.light };
    let mut out = MaterialScheme {
        primary: m.primary,
        on_primary: m.on_primary,
        primary_container: m.primary_container,
        on_primary_container: m.on_primary_container,
        inverse_primary: m.inverse_primary,
        secondary: m.secondary,
        on_secondary: m.on_secondary,
        secondary_container: m.secondary_container,
        on_secondary_container: m.on_secondary_container,
        tertiary: m.tertiary,
        on_tertiary: m.on_tertiary,
        tertiary_container: m.tertiary_container,
        on_tertiary_container: m.on_tertiary_container,
        background: m.background,
        on_background: m.on_background,
        surface: m.surface,
        on_surface: m.on_surface,
        surface_variant: m.surface_variant,
        on_surface_variant: m.on_surface_variant,
        surface_container_lowest: m.surface,
        surface_container_low: m.surface,
        surface_container: m.surface_variant,
        surface_container_high: blend_argb(m.surface_variant, m.on_surface, 0.08),
        surface_container_highest: blend_argb(m.surface_variant, m.on_surface, 0.14),
        outline: m.outline,
        outline_variant: m.outline_variant,
        error: m.error,
        on_error: m.on_error,
        is_dark: dark,
        pure_black: dark && pure_black,
        source_color: matugen.source_color,
    };
    if dark && pure_black {
        apply_pure_black(&mut out);
    } else if dark {
        tint_dark_surfaces(
            &mut out,
            matugen.source_color,
            ThemePaletteStyle::TONAL_SPOT,
        );
    }
    out
}

fn apply_pure_black(scheme: &mut MaterialScheme) {
    scheme.background = 0xff00_0000;
    scheme.surface = 0xff00_0000;
    scheme.surface_container_lowest = 0xff00_0000;
    scheme.surface_container_low = 0xff0a_0a0a;
    scheme.surface_container = 0xff10_1010;
    scheme.surface_container_high = 0xff16_1616;
    scheme.surface_container_highest = 0xff1e_1e1e;
}

fn apply_dark_slate(scheme: &mut MaterialScheme) {
    scheme.background = 0xff0f_141b;
    scheme.surface = 0xff0f_141b;
    scheme.surface_container_lowest = 0xff0a_0e14;
    scheme.surface_container_low = 0xff14_1a23;
    scheme.surface_container = 0xff19_202b;
    scheme.surface_container_high = 0xff20_2836;
    scheme.surface_container_highest = 0xff28_3243;
}

pub fn resolve_active_palette(
    settings: &SettingsStore,
    dynamic_cover_seed: Option<u32>,
    matugen_palette: Option<&MatugenPalette>,
    windows_accent: Option<u32>,
    windows_prefers_dark: bool,
) -> MaterialScheme {
    let mode = settings.theme_mode();
    let dark = match mode {
        ThemeMode::LIGHT => false,
        ThemeMode::DARK | ThemeMode::PURE_BLACK => true,
        ThemeMode::AUTO => windows_prefers_dark,
    };
    let pure_black = mode == ThemeMode::PURE_BLACK
        || (mode == ThemeMode::AUTO && dark && settings.auto_pure_black());
    let preset = settings.get_string(metrolist_settings::keys::THEME_PRESET, "");

    if settings.matugen_theme()
        && let Some(mat) = matugen_palette
    {
        return scheme_from_matugen(mat, dark, pure_black);
    }

    let seed = if settings.dynamic_theme() {
        dynamic_cover_seed
    } else {
        None
    }
    .or_else(|| {
        let custom = settings.selected_theme_color();
        (custom != 0).then_some((custom as u32) | 0xff00_0000)
    })
    .or_else(|| {
        settings
            .material_you_enabled()
            .then_some(windows_accent)
            .flatten()
    })
    .unwrap_or(DEFAULT_SEED_ARGB);

    let mut scheme =
        generate_material_scheme(seed, dark, pure_black, settings.theme_palette_style());
    if dark && !pure_black && preset == "dark_slate" {
        apply_dark_slate(&mut scheme);
    }
    scheme
}
