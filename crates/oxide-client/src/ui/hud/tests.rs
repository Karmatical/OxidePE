#[test]
fn centered_text_snaps_to_pixels() {
    let widths = [6; 256];
    let mut b = super::Builder {
        mesh: super::Mesh::default(),
        scale: 2.,
        glyph_widths: &widths,
    };
    b.center("Menu", 160.5, 10.5, [1.; 3]);
    assert!(
        b.mesh
            .vertices
            .iter()
            .all(|v| v.position[0] % 2. == 0. && v.position[1] % 2. == 0.)
    );
}
#[test]
fn grass_icons_share_side_overlay() {
    let widths = [6; 256];
    let mut builder = super::Builder {
        mesh: super::Mesh::default(),
        scale: 1.,
        glyph_widths: &widths,
    };
    builder.item(
        super::ItemStack {
            id: 2,
            count: 1,
            damage: 0,
        },
        0.,
        0.,
    );
    let mut held = super::Mesh::default();
    crate::object_mesh::block_cube(&mut held, 2, 0, glam::Mat4::IDENTITY, 1.);
    for mesh in [&builder.mesh, &held] {
        let top = mesh.vertices.iter().find(|v| v.tile == 0).unwrap().tint;
        assert!(top[1] > top[0] && top[0] > top[2]);
        let sides: Vec<_> = mesh.vertices.iter().filter(|v| v.mode == 1.).collect();
        assert!(!sides.is_empty());
        assert!(sides.iter().all(|v| v.tint == top));
        assert!(
            mesh.vertices
                .iter()
                .filter(|v| v.tile == 2)
                .all(|v| v.tint == [1.; 3])
        );
    }
}
#[test]
fn font_colors_match_retromcp() {
    let palette = [
        0x000000_u32,
        0x0000aa,
        0x00aa00,
        0x00aaaa,
        0xaa0000,
        0xaa00aa,
        0xffaa00,
        0xaaaaaa,
        0x555555,
        0x5555ff,
        0x55ff55,
        0x55ffff,
        0xff5555,
        0xff55ff,
        0xffff55,
        0xffffff,
    ];
    for (code, color) in palette.into_iter().enumerate() {
        let rgb = [
            ((color >> 16) & 255) as u8,
            ((color >> 8) & 255) as u8,
            (color & 255) as u8,
        ];
        assert_eq!(
            super::formatting_color(code as u8, false),
            rgb.map(|v| f32::from(v) / 255.)
        );
        let shadow = if code == 6 {
            [42, 42, 0]
        } else {
            rgb.map(|v| v / 4)
        };
        assert_eq!(
            super::formatting_color(code as u8, true),
            shadow.map(|v| f32::from(v) / 255.)
        );
    }
}
#[test]
fn furnace_gui_matches_java() {
    let data: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../../data/vanilla-lava-furnace.json"
    ))
    .unwrap();
    for sample in data["furnace"].as_array().unwrap() {
        let progress = std::array::from_fn(|i| sample["progress"][i].as_i64().unwrap() as i16);
        let actual = furnace_progress(progress);
        let expected = sample["rects"].as_array().unwrap();
        assert_eq!(actual.len() + 1, expected.len());
        for ((dest, source), row) in actual.iter().zip(&expected[1..]) {
            let rect = [
                dest[0] + 72.,
                dest[1] + 37.,
                source[0],
                source[1],
                dest[2],
                dest[3],
            ];
            for i in 0..6 {
                assert_eq!(f64::from(rect[i]), row[i].as_f64().unwrap());
            }
        }
    }
    let mut inventory = crate::inventory::Inventory::default();
    inventory.open(1, 2, "ignored".into(), 3);
    let window = inventory.window.as_ref().unwrap();
    for (i, row) in data["slots"].as_array().unwrap().iter().enumerate() {
        let actual = slot_position(window, i, (320., 240.));
        assert_eq!(
            actual,
            [
                72. + row[0].as_f64().unwrap() as f32,
                37. + row[1].as_f64().unwrap() as f32
            ]
        );
    }
}
use super::*;
#[test]
fn block_icons_use_gui_lighting() {
    let widths = [6; 256];
    let mut b = Builder {
        mesh: Mesh::default(),
        scale: 1.,
        glyph_widths: &widths,
    };
    let stone = ItemStack {
        id: 1,
        count: 1,
        damage: 0,
    };
    b.item(stone, 0., 0.);
    let mut shades: Vec<_> = b
        .mesh
        .vertices
        .iter()
        .map(|v| (v.shade * 1000.).round() as i32)
        .collect();
    shades.sort();
    shades.dedup();
    // Right (+X, lit as -X by Tessellator's byte wrap), left (+Z), top.
    assert_eq!(shades, [500, 743, 1000]);
}
#[test]
fn special_icons_use_flat_sprites() {
    let widths = [6; 256];
    for (id, vertices) in [
        (50, 4),
        (69, 4),
        (75, 4),
        (76, 4),
        (30, 4),
        (29, 12),
        (33, 12),
        (44, 12),
        (53, 24),
        (67, 24),
        (85, 48),
    ] {
        let mut b = Builder {
            mesh: Mesh::default(),
            scale: 1.,
            glyph_widths: &widths,
        };
        b.item(
            ItemStack {
                id,
                count: 1,
                damage: 0,
            },
            0.,
            0.,
        );
        assert_eq!(b.mesh.vertices.len(), vertices, "item {id}");
        if matches!(id, 75 | 76) {
            assert_eq!(b.mesh.vertices[0].tile, if id == 75 { 115 } else { 99 });
        }
        if matches!(id, 29 | 33) {
            let top = if id == 29 { 106_u8 } else { 107 };
            assert!(b.mesh.vertices.iter().any(|v| v.tile == u32::from(top)));
        }
    }
}
#[test]
fn inventory_player_draws_armour() {
    let mut inventory = Inventory::default();
    for (slot, id) in [(5, 306), (6, 307), (7, 308), (8, 309)] {
        inventory.slots[slot] = Some(ItemStack {
            id,
            count: 1,
            damage: 0,
        });
    }
    let pose = crate::entity_mesh::PortraitPose::from_cursor(-30., 10.);
    let look = crate::player_appearance::Look {
        layer: 4,
        cape: false,
        modern: false,
        slim: false,
        classic: false,
    };
    let doll = crate::entity_mesh::portrait_with_fire(&inventory, Some(look), pose, false, None);
    let order = far_to_near(&doll);
    let quads = order.as_chunks::<6>().0;
    assert!(quads.len() < doll.indices.len() / 6);
    let point = |i: u32| glam::Vec3::from_array(doll.vertices[i as usize].position);
    let normal = |q: &[u32; 6]| {
        (point(q[1]) - point(q[0]))
            .cross(point(q[2]) - point(q[0]))
            .normalize()
    };
    let middle = |q: &[u32; 6]| q.iter().map(|&i| point(i)).sum::<glam::Vec3>() / 6.;
    let mode = |q: &[u32; 6]| doll.vertices[q[0] as usize].mode;
    assert!(quads.iter().all(|q| normal(q).z > 0.));
    let mut covered = 0;
    for (a, armour) in quads.iter().enumerate().filter(|(_, q)| mode(q) == 3.) {
        for (s, skin) in quads.iter().enumerate().filter(|(_, q)| mode(q) == 15.) {
            let n = normal(armour);
            let apart = middle(armour) - middle(skin);
            // Armour sits at most a model pixel out from the face it covers.
            let same_face = n.dot(normal(skin)) > 0.999
                && (0.0..0.07).contains(&apart.dot(n))
                && (apart - n * apart.dot(n)).length() < 0.01;
            if same_face {
                covered += 1;
                assert!(s < a, "skin face {s} drawn after the armour over it {a}");
            }
        }
    }
    assert!(covered > 10);
}
#[test]
fn screen_darkens_for_sleep() {
    let inv = Inventory::default();
    let mut hud = Hud::new(20);
    let shade = |hud: &Hud| {
        let mesh = hud.build(&inv, (320, 240), &[6; 256], None).0;
        let dark = [16. / 255., 16. / 255., 32. / 255.];
        let quad: Vec<_> = mesh
            .vertices
            .into_iter()
            .filter(|v| v.mode == 12. && v.tint == dark)
            .collect();
        quad.first().map(|v| (quad.len(), v.shade))
    };
    assert_eq!(shade(&hud), None);
    hud.sleep_timer = 50;
    assert_eq!(shade(&hud), Some((4, 110. / 255.)));
    hud.sleep_timer = 100;
    assert_eq!(shade(&hud), Some((4, 220. / 255.)));
    hud.sleep_timer = 105;
    assert_eq!(shade(&hud), Some((4, 110. / 255.)));
}
#[test]
fn record_title_fades() {
    let inv = Inventory::default();
    let mut hud = Hud::new(20);
    let text = |hud: &Hud| {
        let mesh = hud.build(&inv, (320, 240), &[6; 256], None).0;
        mesh.vertices
            .into_iter()
            .filter(|v| v.mode == 13.)
            .collect::<Vec<_>>()
    };
    assert!(text(&hud).is_empty());
    hud.now_playing("cat");
    let shown = text(&hud);
    // "Now playing: C418 - cat", each glyph with its shadow, above the hotbar.
    assert_eq!(shown.len(), "Now playing: C418 - cat".len() * 8);
    assert!(
        shown
            .iter()
            .all(|v| v.shade == 1. && v.position[1] < 240. - 22.)
    );
    hud.advance(2.5, 20);
    assert!(text(&hud).iter().all(|v| v.shade < 1. && v.shade > 0.));
    hud.advance(0.5, 20);
    assert!(text(&hud).is_empty());
}
#[test]
fn portal_overlay_fades_in() {
    let inv = Inventory::default();
    let mut hud = Hud::new(20);
    let tinted = |hud: &Hud| {
        let mesh = hud.build(&inv, (320, 240), &[6; 256], None).0;
        mesh.vertices
            .into_iter()
            .filter(|v| v.mode == 36.)
            .collect::<Vec<_>>()
    };
    assert!(tinted(&hud).is_empty());
    hud.portal = 0.5;
    let quad = tinted(&hud);
    assert_eq!(quad.len(), 4);
    assert_eq!(quad[0].tile, 14);
    assert!((quad[0].shade - (0.0625 * 0.8 + 0.2)).abs() < 1e-6);
    assert_eq!(quad[1].position, [320., 240., 0.]);
}

#[test]
fn slot_hitbox_and_hover() {
    let mut inv = Inventory::default();
    inv.open_player();
    let window = inv.window.as_ref().unwrap();
    let [x, y] = slot_position(window, 9, (320., 240.));
    assert_eq!(window_slot(window, [x - 1., y - 1.], (320, 240)), 9);
    let mut hud = Hud::new(20);
    hud.cursor = [0., 0.];
    let plain = hud.build(&inv, (320, 240), &[6; 256], None).0;
    hud.cursor = [x, y];
    let hovered = hud.build(&inv, (320, 240), &[6; 256], None).0;
    assert_eq!(hovered.vertices.len(), plain.vertices.len() + 4);
    assert_eq!(hovered.vertices.last().unwrap().mode, 12.);
}
#[test]
fn air_bubbles_show_underwater() {
    let inventory = Inventory::default();
    let mut hud = Hud::new(20);
    let dry = hud
        .build(&inventory, (320, 240), &[6; 256], None)
        .0
        .vertices
        .len();
    for (air, bubbles, popping) in [
        (300, 10, 0),
        (151, 6, 1),
        (150, 5, 0),
        (1, 1, 1),
        (0, 0, 0),
        (-19, 0, 0),
    ] {
        hud.air = Some(air);
        let mesh = hud.build(&inventory, (320, 240), &[6; 256], None).0;
        assert_eq!(mesh.vertices.len(), dry + bubbles * 4);
        assert_eq!(
            mesh.vertices
                .as_chunks::<4>()
                .0
                .iter()
                .filter(|quad| { quad[0].mode == 5. && quad[0].uv == [25. / 256., 27. / 256.] })
                .count(),
            popping
        );
    }
}
#[test]
fn health_and_hotbar_layout() {
    let mut inventory = Inventory::default();
    inventory.select(8);
    let (mesh, _) = Hud::new(7).build(&inventory, (960, 720), &[6; 256], None);
    // Four vertices per sprite: hotbar + selector + ten outlines + four fills.
    assert_eq!(mesh.vertices.len(), 16 * 4);
    let selector = &mesh.vertices[4];
    assert_eq!(selector.position[0], ((320. / 2.) - 91. - 1. + 160.) * 3.);
    let half = mesh
        .vertices
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|v| v[0].mode == 5. && (v[0].uv[0] - 61. / 256.).abs() < 0.00001)
        .count();
    assert_eq!(half, 1);
    assert_eq!(
        item_tile(ItemStack {
            id: 257,
            count: 1,
            damage: 0
        }),
        Some(98)
    );
    assert_eq!(
        item_tile(ItemStack {
            id: 351,
            count: 1,
            damage: 15
        }),
        Some(191)
    );
    // ItemCoal has no icon of its own for charcoal: both draw coal's.
    assert_eq!(
        item_tile(ItemStack {
            id: 263,
            count: 1,
            damage: 1
        }),
        Some(7)
    );
}

#[test]
fn record_text_takes_java_awt_colours() {
    // Color.HSBtoRGB(0, 0.7, 0.6) is 0x992E2E, and a third round is its green.
    assert_eq!(hsb(0., 0.7, 0.6), [153. / 255., 46. / 255., 46. / 255.]);
    assert_eq!(
        hsb(1. / 3., 0.7, 0.6),
        [46. / 255., 153. / 255., 46. / 255.]
    );
}

#[test]
fn font_mapping_includes_accents() {
    assert_eq!(super::font_glyph('A'), Some(65));
    assert_eq!(super::font_glyph('é'), Some(130));
    assert_eq!(super::font_glyph('£'), Some(156));
    assert_eq!(super::font_glyph('⌂'), Some(127));
    assert_eq!(super::font_glyph('`'), None);
    assert_eq!(super::font_glyph('§'), None);
}

/// Build a touch-circle mesh at `scale` and return it for inspection.
fn touch_circle_mesh(center: [f32; 2], diameter: f32, fill: f32, opacity: f32, scale: f32) -> super::Mesh {
    let widths = [6; 256];
    let mut b = super::Builder {
        mesh: super::Mesh::default(),
        scale,
        glyph_widths: &widths,
    };
    super::touch_circle(&mut b, center, diameter, fill, opacity);
    b.mesh
}

#[test]
fn touch_circle_matches_bedrock_geometry() {
    use super::*;
    // Measured from Bedrock on a 2800x1260 screen at GUI scale 6: 280 px
    // outer diameter, 7 px line, 2 1/3 hotbar slots wide.
    assert!((TOUCH_CIRCLE_DIAMETER_GUI - 46.6667).abs() < 0.01);
    assert!((touch_circle_diameter(100) * 6. - 280.).abs() < 0.1);
    assert!((touch_circle_diameter(100) / 20. - 2.3333).abs() < 0.01);
    assert!((touch_circle_diameter(50) - TOUCH_CIRCLE_DIAMETER_GUI / 2.).abs() < 0.001);
    assert!((touch_circle_diameter(200) - TOUCH_CIRCLE_DIAMETER_GUI * 2.).abs() < 0.001);
    // Corrupt or out-of-range percentages stay within the supported range.
    assert_eq!(touch_circle_diameter(0), touch_circle_diameter(50));
    assert_eq!(touch_circle_diameter(255), touch_circle_diameter(200));
    // Ring-only mesh: outer and inner vertices give the line width, and every
    // vertex carries the authentic ring alpha multiplied by opacity.
    let mesh = touch_circle_mesh([100., 80.], touch_circle_diameter(100), 0., 1., 1.);
    assert_eq!(mesh.vertices.len(), TOUCH_CIRCLE_SEGMENTS * 4);
    let radii: Vec<f32> = mesh
        .vertices
        .iter()
        .map(|v| (v.position[0] - 100.).hypot(v.position[1] - 80.))
        .collect();
    let outer = radii.iter().copied().fold(0., f32::max);
    let inner = radii.iter().copied().fold(f32::MAX, f32::min);
    assert!((outer - TOUCH_CIRCLE_DIAMETER_GUI / 2.).abs() < 0.001);
    assert!((outer - inner - TOUCH_CIRCLE_LINE_GUI).abs() < 0.001);
    assert!(mesh
        .vertices
        .iter()
        .all(|v| (v.shade - TOUCH_CIRCLE_RING_ALPHA).abs() < 0.001));
    assert!(mesh.vertices.iter().all(|v| v.position.iter().all(|p| p.is_finite())));
}

#[test]
fn touch_circle_scales_with_gui_on_phones_and_tablets() {
    use super::*;
    let slot = 20.;
    for scale in [1f32, 2., 3., 4., 5., 6., 7., 8.] {
        let center = [160.5, 120.25];
        let mesh = touch_circle_mesh(center, touch_circle_diameter(100), 0., 0.8, scale);
        let xs: Vec<f32> = mesh.vertices.iter().map(|v| v.position[0]).collect();
        let ys: Vec<f32> = mesh.vertices.iter().map(|v| v.position[1]).collect();
        let width = xs.iter().copied().fold(f32::MIN, f32::max)
            - xs.iter().copied().fold(f32::MAX, f32::min);
        let height = ys.iter().copied().fold(f32::MIN, f32::max)
            - ys.iter().copied().fold(f32::MAX, f32::min);
        let diameter = touch_circle_diameter(100) * scale;
        assert!((width - diameter).abs() < 0.05, "scale {scale} width {width}");
        assert!((height - diameter).abs() < 0.05, "scale {scale} height {height}");
        // The circle stays the same fraction of a hotbar slot at every scale.
        assert!((width / (slot * scale) - 2.3333).abs() < 0.01);
        // Centred exactly on the finger.
        let cx = (xs.iter().copied().fold(f32::MIN, f32::max)
            + xs.iter().copied().fold(f32::MAX, f32::min))
            / 2.;
        assert!((cx - center[0] * scale).abs() < 0.05);
        assert!(mesh.vertices.iter().all(|v| (v.shade - TOUCH_CIRCLE_RING_ALPHA * 0.8).abs() < 0.001));
    }
}

#[test]
fn touch_circle_mining_fill_grows_and_clamps() {
    use super::*;
    let diameter = touch_circle_diameter(100);
    let ring = touch_circle_mesh([50., 50.], diameter, 0., 1., 1.).vertices.len();
    let half = touch_circle_mesh([50., 50.], diameter, 0.5, 1., 1.).vertices.len();
    let full = touch_circle_mesh([50., 50.], diameter, 1., 1., 1.).vertices.len();
    assert_eq!(ring, TOUCH_CIRCLE_SEGMENTS * 4);
    assert_eq!(half, ring * 2);
    assert_eq!(full, ring * 2);
    // Out-of-range or non-finite progress behaves like 0 or 1, never NaN.
    assert_eq!(touch_circle_mesh([50., 50.], diameter, -2., 1., 1.).vertices.len(), ring);
    assert_eq!(touch_circle_mesh([50., 50.], diameter, f32::NAN, 1., 1.).vertices.len(), ring);
    assert_eq!(touch_circle_mesh([50., 50.], diameter, 99., 1., 1.).vertices.len(), full);
    let mesh = touch_circle_mesh([50., 50.], diameter, 1., 1., 1.);
    let outer = diameter / 2.;
    let inner = outer - TOUCH_CIRCLE_LINE_GUI;
    assert!(mesh.vertices.iter().all(|v| {
        let r = (v.position[0] - 50.).hypot(v.position[1] - 50.);
        r <= outer + 0.001
    }));
    assert!(mesh.vertices.iter().any(|v| (v.shade - TOUCH_CIRCLE_FILL_ALPHA).abs() < 0.001));
    assert!(mesh.vertices.iter().any(|v| (v.shade - TOUCH_CIRCLE_RING_ALPHA).abs() < 0.001));
    // A half-full fill reaches half of the inner rim, leaving the rim fixed.
    let half_mesh = touch_circle_mesh([50., 50.], diameter, 0.5, 1., 1.);
    let fill_max = half_mesh
        .vertices
        .iter()
        .filter(|v| (v.shade - TOUCH_CIRCLE_FILL_ALPHA).abs() < 0.001)
        .map(|v| (v.position[0] - 50.).hypot(v.position[1] - 50.))
        .fold(0., f32::max);
    assert!((fill_max - inner * 0.5).abs() < 0.01);
}

#[test]
fn touch_circle_ignores_bad_inputs_and_never_emits_non_finite_vertices() {
    use super::*;
    for (center, diameter, opacity) in [
        ([f32::NAN, 10.], 40., 1.),
        ([10., f32::INFINITY], 40., 1.),
        ([10., 10.], f32::NAN, 1.),
        ([10., 10.], -5., 1.),
        ([10., 10.], 40., f32::NAN),
        ([10., 10.], 40., 0.),
    ] {
        assert!(touch_circle_mesh(center, diameter, 0., opacity, 2.).vertices.is_empty());
    }
    // Extreme sizes clamp and still produce finite vertices.
    let mesh = touch_circle_mesh([10., 10.], 1e9, 2., 5., 3.);
    assert!(!mesh.vertices.is_empty());
    assert!(mesh.vertices.iter().all(|v| v.position.iter().all(|p| p.is_finite())));
    assert!(mesh.vertices.iter().all(|v| (0. ..=1.).contains(&v.shade)));
}
