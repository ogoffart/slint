// Copyright © SixtyFPS GmbH <info@slint.dev>
// SPDX-License-Identifier: GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-4.0

/*!
This module contains a cache helper for caching box shadow textures.
*/

use alloc::boxed::Box;
use alloc::vec::Vec;
use std::cell::{Cell, RefCell};

use super::boxshadow::BoxShadowOptions;
use crate::items::ItemRc;
use crate::lengths::ScaleFactor;

/// Upper bound on the number of shadow textures kept alive by a [`BoxShadowCache`].
const MAX_CACHED_SHADOWS: usize = 16;

struct CacheEntry<ImageType> {
    image: Option<ImageType>,
    /// Value of the cache's access counter when this entry was last returned, for LRU eviction.
    last_used: u64,
}

/// Cache to hold box textures for given box shadow options.
pub struct BoxShadowCache<ImageType> {
    // Brushes have no total ordering, so the cache uses equality comparisons.
    entries: RefCell<Vec<(BoxShadowOptions, CacheEntry<ImageType>)>>,
    access_counter: Cell<u64>,
    /// Track if the window scale factor changes; used to clear the cache if necessary.
    window_scale_factor_tracker: core::pin::Pin<Box<crate::properties::PropertyTracker>>,
}

impl<ImageType> Default for BoxShadowCache<ImageType> {
    fn default() -> Self {
        Self {
            entries: Default::default(),
            access_counter: Default::default(),
            window_scale_factor_tracker: Box::pin(Default::default()),
        }
    }
}

impl<ImageType> BoxShadowCache<ImageType> {
    /// Removes all cached box shadow textures.
    pub fn clear(&self) {
        self.entries.borrow_mut().clear();
    }

    /// Clears the cache if the window's scale factor has changed since the last call, as the
    /// cached textures are rendered in physical pixels.
    pub fn clear_cache_if_scale_factor_changed(&self, window: &crate::api::Window) {
        if self.window_scale_factor_tracker.is_dirty() {
            self.window_scale_factor_tracker
                .as_ref()
                .evaluate_as_dependency_root(|| window.scale_factor());
            self.clear();
        }
    }
}

impl<ImageType: Clone> BoxShadowCache<ImageType> {
    /// Look up a box shadow texture for a given box shadow item, or create a new one if needed.
    pub fn get_box_shadow(
        &self,
        item_rc: &ItemRc,
        item_cache: &crate::item_rendering::ItemCache<Option<ImageType>>,
        box_shadow: std::pin::Pin<&crate::items::BoxShadow>,
        scale_factor: ScaleFactor,
        shadow_render_fn: impl FnOnce(&BoxShadowOptions) -> Option<ImageType>,
    ) -> Option<ImageType> {
        item_cache.get_or_update_cache_entry(item_rc, || {
            self.get_or_render(
                BoxShadowOptions::new(item_rc, box_shadow, scale_factor)?,
                shadow_render_fn,
            )
        })
    }

    fn get_or_render(
        &self,
        options: BoxShadowOptions,
        render: impl FnOnce(&BoxShadowOptions) -> Option<ImageType>,
    ) -> Option<ImageType> {
        let mut entries = self.entries.borrow_mut();
        let stamp = self.access_counter.get() + 1;
        self.access_counter.set(stamp);
        let key = opaque_mask_key(&options);
        if let Some((_, entry)) =
            entries.iter_mut().find(|(k, _)| k == key.as_ref().unwrap_or(&options))
        {
            entry.last_used = stamp;
            return entry.image.clone();
        }
        if entries.len() >= MAX_CACHED_SHADOWS {
            let oldest =
                entries.iter().enumerate().min_by_key(|(_, (_, e))| e.last_used).unwrap().0;
            entries.swap_remove(oldest);
        }
        let image = render(&options);
        entries
            .push((key.unwrap_or(options), CacheEntry { image: image.clone(), last_used: stamp }));
        image
    }
}

const OPAQUE_MASK: crate::Brush =
    crate::Brush::SolidColor(crate::Color::from_rgb_u8(255, 255, 255));

/// The cache key of a drop shadow whose source background covers every pixel it paints: its
/// shadow depends only on the geometry, so the background is replaced by [`OPAQUE_MASK`].
fn opaque_mask_key(options: &BoxShadowOptions) -> Option<BoxShadowOptions> {
    let (background, _) = options.source.as_ref()?;
    has_opaque_shadow_mask(background).then(|| {
        let mut key = options.clone();
        if let Some((background, _)) = &mut key.source {
            *background = OPAQUE_MASK;
        }
        key
    })
}

fn has_opaque_shadow_mask(brush: &crate::Brush) -> bool {
    match brush {
        crate::Brush::SolidColor(color) => color.alpha() == 255,
        crate::Brush::LinearGradient(gradient) => {
            // A stop at negative infinity can resolve to transparent even when both colors are opaque.
            let mut stops = gradient.stops().peekable();
            gradient.angle().is_finite()
                && stops.peek().is_some()
                && stops
                    .all(|stop| stop.color.alpha() == 255 && (0.0..=1.0).contains(&stop.position))
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graphics::{GradientStop, LinearGradientBrush};
    use crate::item_rendering::BorderRectLayout;
    use crate::{Brush, Color};

    fn options(background: Brush) -> BoxShadowOptions {
        let rect = core::pin::pin!(crate::items::BasicBorderRectangle::default());
        let layout = BorderRectLayout::new(
            rect.as_ref(),
            euclid::size2(40, 20).cast(),
            ScaleFactor::new(1.),
        )
        .unwrap();
        BoxShadowOptions { source: Some((background, layout)), ..Default::default() }
    }

    fn shadow_with_width(width: usize) -> BoxShadowOptions {
        BoxShadowOptions { width: euclid::Length::new(width as f32), ..Default::default() }
    }

    fn gradient<const N: usize>(angle: f32, stops: [(f32, Color); N]) -> Brush {
        Brush::LinearGradient(LinearGradientBrush::new(
            angle,
            stops.map(|(position, color)| GradientStop { position, color }),
        ))
    }

    #[test]
    fn opaque_fills_share_a_shadow_but_preserve_the_original_paint_on_a_miss() {
        let cache = BoxShadowCache::default();
        let color = Color::from_rgb_u8(30, 60, 90);
        let first = (0., color);
        let last = (1., Color::from_rgb_u8(255, 255, 255));
        let translucent = Color::from_argb_u8(128, 30, 60, 90);
        let fill = gradient(45., [first, last]);
        assert_eq!(
            cache.get_or_render(options(fill.clone()), |opts| {
                assert_eq!(opts.source.as_ref().unwrap().0, fill);
                Some(1)
            }),
            Some(1)
        );
        assert_eq!(
            cache.get_or_render(options(Brush::SolidColor(color)), |_| panic!("cache miss")),
            Some(1)
        );
        for (i, fill) in [
            gradient(45., [(f32::NEG_INFINITY, color), last]),
            gradient(45., [(0., translucent), last]),
            gradient(45., [first, (1., translucent)]),
            gradient(45., []),
            gradient(f32::INFINITY, [first, last]),
            Brush::SolidColor(translucent),
        ]
        .into_iter()
        .enumerate()
        {
            let image = Some(i + 2);
            assert_eq!(cache.get_or_render(options(fill), |_| image), image);
        }
        let wider_shadow = BoxShadowOptions {
            spread: euclid::Length::new(1.),
            ..options(Brush::SolidColor(color))
        };
        assert_eq!(cache.get_or_render(wider_shadow, |_| Some(0)), Some(0));
    }

    #[test]
    fn a_full_cache_releases_the_oldest_image_before_render() {
        use alloc::rc::Rc;

        let cache = BoxShadowCache::default();
        let first = cache.get_or_render(shadow_with_width(0), |_| Some(Rc::new(()))).unwrap();
        let oldest = Rc::downgrade(&first);
        drop(first);
        for width in 1..MAX_CACHED_SHADOWS {
            cache.get_or_render(shadow_with_width(width), |_| Some(Rc::new(()))).unwrap();
        }
        assert!(
            cache
                .get_or_render(shadow_with_width(MAX_CACHED_SHADOWS), |_| {
                    assert!(oldest.upgrade().is_none());
                    None
                })
                .is_none()
        );
    }
}
