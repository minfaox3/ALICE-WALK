use super::*;

pub(super) fn backdrop() -> Pixmap {
    let mut scene = Pixmap::new(W, H).unwrap();
    for (i, b) in scene
        .data_mut()
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .enumerate()
    {
        let x = (i % W as usize) as f32 / W as f32;
        let y = (i / W as usize) as f32 / H as f32;
        let glow = 1. - ((x - 0.76).hypot(y - 0.63) * 1.26).min(1.);
        let blue = (1. - (x - 0.19).hypot(y - 0.96)).max(0.);
        b.copy_from_slice(&[
            (7. + 16. * y + 14. * glow + 6. * blue) as u8,
            (20. + 21. * y + 39. * glow + 8. * blue) as u8,
            (42. + 32. * y + 46. * glow + 28. * blue) as u8,
            255,
        ]);
    }
    let mut g = 0x14831341u32;
    let mut rng = || {
        g = g.wrapping_mul(1664525).wrapping_add(1013904223);
        ((g >> 8) as f32) / 16777216.
    };
    for _ in 0..505 {
        let x = W as f32 * rng();
        let y = H as f32 * rng();
        if x < 519. && y < 212. {
            continue;
        }
        let r = rng() * 1.35 + 0.38;
        if let Some(b) = PathBuilder::from_circle(x, y, r) {
            fill(&mut scene, &b, 0xb9ebff, (rng() * 145. + 31.) as u8)
        }
    }
    for (x, y, s) in [
        (934., 158., 6.),
        (800., 63., 4.),
        (362., 286., 7.),
        (1086., 259., 5.),
        (43., 423., 4.),
        (568., 141., 3.),
        (857., 284., 5.),
        (1477., 67., 4.),
    ] {
        star(&mut scene, x, y, s, 0xffebb8, 230);
    }
    star(&mut scene, 92., 86., 28., 0xffdf9e, 255);
    type_run(
        &mut scene,
        "A L I C E",
        (142, 49),
        "Georgia",
        49,
        true,
        0xfffbef,
    );
    type_run(
        &mut scene,
        "星時計のおさんぽ",
        (72, 132),
        "Yu Mincho",
        33,
        true,
        0xffdf9e,
    );
    strip(&mut scene, 75., 196., 55., 2., 0xc8a260);
    let picture = alice_walk::render::harbour();
    let iw = picture.width() as f32 / 3.;
    let data = steps();
    for (i, l) in data.iter().enumerate() {
        let r = l.rect;
        let x = r.l;
        let y = r.t;
        let w = r.width();
        let h = w + 52.;
        for n in (1..=18).rev() {
            let e = n as f32;
            fill(
                &mut scene,
                &round(x - e, y + 12. - e, w + 2. * e, h + 2. * e, 14. + e),
                0x000716,
                6,
            );
        }
        fill(&mut scene, &round(x, y, w, h, 16.), 0x7b99a8, 235);
        fill(
            &mut scene,
            &round(x + 1., y + 1., w - 2., h - 2., 15.),
            0x10243c,
            255,
        );
        star(&mut scene, x + 30., y + 26., 10., 0xffdc9d, 255);
        let label = ["港の時計塔", "星渡りの鉄道橋", "月見の天文台"][i];
        type_run(
            &mut scene,
            label,
            ((x + 51.) as i32, (y + 12.) as i32),
            "Yu Gothic UI",
            18,
            true,
            0xfbf3df,
        );
        let palette = 0xcadce7;
        strip(&mut scene, x + w - 112., y + 26., 13., 1.7, palette);
        fill(
            &mut scene,
            &round(x + w - 74., y + 20., 12., 12., 1.8),
            palette,
            255,
        );
        fill(
            &mut scene,
            &round(x + w - 72.5, y + 21.5, 9., 9., 1.),
            0x10243c,
            255,
        );
        for k in -6..=6 {
            for yy in [k, -k] {
                let u = k as f32;
                strip(
                    &mut scene,
                    x + w - 30. + u,
                    y + 25. + yy as f32,
                    2.,
                    2.,
                    palette,
                );
            }
        }
        let mut mask = Mask::new(W, H).unwrap();
        mask.fill_path(
            &round(x + 1., y + 52., w - 2., w - 1., 8.),
            FillRule::Winding,
            true,
            Transform::identity(),
        );
        let s = w / iw;
        let tr = Transform::from_row(s, 0., 0., s, x - w * i as f32, y + 52.);
        scene.draw_pixmap(
            0,
            0,
            picture.as_ref(),
            &PixmapPaint {
                quality: FilterQuality::Bicubic,
                ..Default::default()
            },
            tr,
            Some(&mask),
        );
    }
    scene
}
