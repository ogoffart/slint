// Copyright © SixtyFPS GmbH <info@slint.dev>
// SPDX-License-Identifier: MIT

use material_color_utilities_rust::{DynamicScheme, Hct};
use slint::Color;

/// Maps a `DynamicScheme` from `material-color-utilities-rust` to Slint's `MaterialScheme`.
fn dynamic_to_slint_scheme(scheme: &DynamicScheme) -> crate::MaterialScheme {
    crate::MaterialScheme {
        background: Color::from_argb_encoded(scheme.background()),
        error: Color::from_argb_encoded(scheme.error()),
        errorContainer: Color::from_argb_encoded(scheme.error_container()),
        inverseOnSurface: Color::from_argb_encoded(scheme.inverse_on_surface()),
        inversePrimary: Color::from_argb_encoded(scheme.inverse_primary()),
        inverseSurface: Color::from_argb_encoded(scheme.inverse_surface()),
        onBackground: Color::from_argb_encoded(scheme.on_background()),
        onError: Color::from_argb_encoded(scheme.on_error()),
        onErrorContainer: Color::from_argb_encoded(scheme.on_error_container()),
        onPrimary: Color::from_argb_encoded(scheme.on_primary()),
        onPrimaryContainer: Color::from_argb_encoded(scheme.on_primary_container()),
        onPrimaryFixed: Color::from_argb_encoded(scheme.on_primary_fixed()),
        onPrimaryFixedVariant: Color::from_argb_encoded(scheme.on_primary_fixed_variant()),
        onSecondary: Color::from_argb_encoded(scheme.on_secondary()),
        onSecondaryContainer: Color::from_argb_encoded(scheme.on_secondary_container()),
        onSecondaryFixed: Color::from_argb_encoded(scheme.on_secondary_fixed()),
        onSecondaryFixedVariant: Color::from_argb_encoded(scheme.on_secondary_fixed_variant()),
        onSurface: Color::from_argb_encoded(scheme.on_surface()),
        onSurfaceVariant: Color::from_argb_encoded(scheme.on_surface_variant()),
        onTertiary: Color::from_argb_encoded(scheme.on_tertiary()),
        onTertiaryContainer: Color::from_argb_encoded(scheme.on_tertiary_container()),
        onTertiaryFixed: Color::from_argb_encoded(scheme.on_tertiary_fixed()),
        onTertiaryFixedVariant: Color::from_argb_encoded(scheme.on_tertiary_fixed_variant()),
        outline: Color::from_argb_encoded(scheme.outline()),
        outlineVariant: Color::from_argb_encoded(scheme.outline_variant()),
        primary: Color::from_argb_encoded(scheme.primary()),
        primaryContainer: Color::from_argb_encoded(scheme.primary_container()),
        primaryFixed: Color::from_argb_encoded(scheme.primary_fixed()),
        primaryFixedDim: Color::from_argb_encoded(scheme.primary_fixed_dim()),
        scrim: Color::from_argb_encoded(scheme.scrim()),
        secondary: Color::from_argb_encoded(scheme.secondary()),
        secondaryContainer: Color::from_argb_encoded(scheme.secondary_container()),
        secondaryFixed: Color::from_argb_encoded(scheme.secondary_fixed()),
        secondaryFixedDim: Color::from_argb_encoded(scheme.secondary_fixed_dim()),
        shadow: Color::from_argb_encoded(scheme.shadow()),
        surface: Color::from_argb_encoded(scheme.surface()),
        surfaceBright: Color::from_argb_encoded(scheme.surface_bright()),
        surfaceContainer: Color::from_argb_encoded(scheme.surface_container()),
        surfaceContainerHigh: Color::from_argb_encoded(scheme.surface_container_high()),
        surfaceContainerHighest: Color::from_argb_encoded(scheme.surface_container_highest()),
        surfaceContainerLow: Color::from_argb_encoded(scheme.surface_container_low()),
        surfaceContainerLowest: Color::from_argb_encoded(scheme.surface_container_lowest()),
        surfaceDim: Color::from_argb_encoded(scheme.surface_dim()),
        surfaceTint: Color::from_argb_encoded(scheme.surface_tint()),
        surfaceVariant: Color::from_argb_encoded(scheme.surface_variant()),
        tertiary: Color::from_argb_encoded(scheme.tertiary()),
        tertiaryContainer: Color::from_argb_encoded(scheme.tertiary_container()),
        tertiaryFixed: Color::from_argb_encoded(scheme.tertiary_fixed()),
        tertiaryFixedDim: Color::from_argb_encoded(scheme.tertiary_fixed_dim()),
    }
}

/// Generates light and dark `MaterialSchemes` from an ARGB seed color using M3 DynamicScheme.
pub fn generate_slint_schemes(seed_argb: u32) -> crate::MaterialSchemes {
    let seed = Hct::from_int(seed_argb);
    let light_dynamic = DynamicScheme::tonal_spot(seed, false, 0.0);
    let dark_dynamic = DynamicScheme::tonal_spot(seed, true, 0.0);

    crate::MaterialSchemes {
        light: dynamic_to_slint_scheme(&light_dynamic),
        dark: dynamic_to_slint_scheme(&dark_dynamic),
    }
}
