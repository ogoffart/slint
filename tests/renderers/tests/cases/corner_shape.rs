// Copyright © SixtyFPS GmbH <info@slint.dev>
// SPDX-License-Identifier: GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-4.0

use super::compile;
use slint_interpreter::{Brush, Color, ComponentHandle, Value};

/// A renderer that caches the paths of shaped corners redraws them after a property or size change.
#[test]
fn shaped_paths_follow_property_and_size_changes() {
    if !crate::init() {
        return;
    }
    let definition = compile(
        r#"
        export component TestCase inherits Window {
            width: 120px;
            height: 80px;
            background: white;
            in-out property<int> shape;
            in-out property<length> radius: 16px;
            in-out property<length> border: 4px;
            in-out property<length> size: 60px;
            in-out property<color> stroke: #203060;
            Rectangle {
                x: 10px;
                y: 10px;
                width: root.size;
                height: 60px;
                clip: true;
                background: #4f8cff;
                border-width: root.border;
                border-color: root.stroke;
                border-radius: root.radius;
                corner-shape: root.shape == 0 ? CornerShape.bevel : CornerShape.scoop;
                Rectangle {
                    width: 200px;
                    height: 200px;
                    background: #ff4400;
                }
            }
        }
        "#,
    );
    let component = definition.create().unwrap();
    component.show().unwrap();
    component.window().take_snapshot().unwrap();
    let changes: [(&str, Value); 5] = [
        ("shape", 1.into()),
        ("radius", 24.into()),
        ("border", 8.into()),
        ("size", 90.into()),
        ("stroke", Brush::from(Color::from_argb_u8(128, 32, 48, 96)).into()),
    ];
    for (i, (name, value)) in changes.iter().enumerate() {
        component.set_property(name, value.clone()).unwrap();
        let cached = component.window().take_snapshot().unwrap();
        // A new instance has its own renderer, so nothing it draws comes from a cache.
        let fresh = definition.create().unwrap();
        for (name, value) in &changes[..=i] {
            fresh.set_property(name, value.clone()).unwrap();
        }
        fresh.show().unwrap();
        assert!(
            cached.as_bytes() == fresh.window().take_snapshot().unwrap().as_bytes(),
            "a cached path is stale after changing {name}"
        );
        fresh.hide().unwrap();
    }
}

/// An inner shadow that covers its Rectangle has the Rectangle's shape when a `square`
/// corner has a radius that would overlap the round corners.
#[test]
fn inner_shadow_follows_square_corner_with_radius() {
    if !crate::init() {
        return;
    }
    let component = compile(
        r#"
        component Shape inherits Rectangle {
            y: 10px;
            width: 60px;
            height: 60px;
            border-top-left-radius: 60px;
            border-top-right-radius: 30px;
            border-bottom-right-radius: 30px;
            border-bottom-left-radius: 30px;
            corner-top-left-shape: square;
        }
        export component TestCase inherits Window {
            width: 160px;
            height: 80px;
            background: white;
            Shape {
                x: 10px;
                background: black;
            }
            Shape {
                x: 90px;
                inner-shadow-color: black;
                inner-shadow-spread: 40px;
            }
        }
        "#,
    )
    .create()
    .unwrap();
    component.show().unwrap();
    let image = component.window().take_snapshot().unwrap();
    let width = image.width() as usize;
    let pixels = image.as_slice();
    for y in 10..70 {
        for x in 10..70 {
            let (fill, shadow) = (pixels[y * width + x], pixels[y * width + x + 80]);
            assert!(fill.r.abs_diff(shadow.r) <= 16, "pixel {x},{y}: {fill:?} != {shadow:?}");
        }
    }
}
