use super::*;

/// Start with a close-up on a mock maximized window, to show the upper-boundary case.
pub(super) fn introduction(art: &Art, feed: &mut impl Write, gif: bool) {
    let pic = alice_walk::render::harbour();
    let mut sky = Pixmap::new(W, H).unwrap();
    let scale = (H as f32 - 54.) / pic.height() as f32;
    let scene = Transform::from_row(
        scale,
        0.,
        0.,
        scale,
        -(pic.width() as f32 * scale - W as f32) * 0.52,
        54.,
    );
    sky.draw_pixmap(
        0,
        0,
        pic.as_ref(),
        &PixmapPaint {
            quality: FilterQuality::Bicubic,
            ..Default::default()
        },
        scene,
        None,
    );
    let width = W as usize;
    for (k, rgba) in sky.data_mut().as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let x = (k % width) as f32 / W as f32;
        let y = (k / width) as f32 / H as f32;
        let f = (0.985
            - 0.85
                * alice_walk::motion::ease((y - 0.43) / 0.58)
                * (1. - alice_walk::motion::ease(x * 1.44 - 0.27) * 0.65))
            .max(0.);
        for (c, b) in rgba[..3].iter_mut().zip([3., 11., 31.]) {
            *c = (*c as f32 * f + b * (1. - f)) as u8;
        }
    }
    fill(&mut sky, &round(0., 0., W as f32, 55., 0.), 0x0a2039, 255);
    strip(&mut sky, 0., 0., W as f32, 3., 0xc18b48);
    strip(&mut sky, 0., 53., W as f32, 2., 0x41627b);
    star(&mut sky, 33., 27., 11., 0xffdd93, 255);
    type_run(
        &mut sky,
        "星渡りの鉄道橋",
        (59, 13),
        "Yu Gothic UI",
        20,
        true,
        0xfff6de,
    );
    strip(&mut sky, 1438., 27., 15., 1.5, 0xf2f7f8);
    for (a, b) in [(1490., 23.), (1495., 19.)] {
        fill(&mut sky, &round(a, b, 13., 12., 1.), 0xe4f3fc, 255);
        fill(
            &mut sky,
            &round(a + 1.5, b + 1.5, 10., 9., 1.),
            0x0a2039,
            255,
        );
    }
    for k in -7..=7 {
        for j in [k, -k] {
            strip(
                &mut sky,
                1559. + k as f32,
                26. + j as f32,
                1.9,
                1.9,
                0xf2f7f8,
            )
        }
    }
    star(&mut sky, 98., 640., 16., 0xffdf9c, 255);
    type_run(
        &mut sky,
        "A L I C E    /    W A L K",
        (136, 620),
        "Georgia",
        26,
        true,
        0xffe6ae,
    );
    type_run(
        &mut sky,
        "星時計のおさんぽ",
        (77, 678),
        "Yu Mincho",
        71,
        true,
        0xfffaf1,
    );
    strip(&mut sky, 85., 820., 61., 3., 0xffe4a8);
    type_run(
        &mut sky,
        "窓の縁をつたって、隣の窓へ。",
        (174, 801),
        "Yu Gothic UI",
        25,
        true,
        0xfff8e7,
    );
    let area = Box2::new(0, 0, W as i32, H as i32);
    let display = Screen {
        id: 1,
        rect: area,
        work: area,
        dpi: 1.,
        primary: true,
    };
    let world = World::build(
        vec![display],
        &[Window {
            id: 5,
            rect: area,
            solid: true,
        }],
        361.,
    );
    let mut a = Alice::new(&world, 2);
    a.rest_on(world.ledges()[0], 0.28, Gesture::Hang, 5.);
    let mut out = sky.clone();
    for i in 0..6 * FPS {
        if i == 14 {
            a.command(Request::Hang, &world);
        }
        a.tick(1. / FPS as f32, &world);
        let p = a.pose(&world);
        assert!(matches!(p.act, Gesture::Hang | Gesture::Shimmy));
        out.data_mut().copy_from_slice(sky.data());
        art.render(&mut out, a.position().x, a.position().y, p, true);
        if gif && (i >= 4 * FPS || !i.is_multiple_of(2)) {
            continue;
        }
        if !gif && matches!(i, 7 | 69 | 84 | 96 | 119 | 132) {
            out.save_png(dir().join(format!("intro-{i}.png"))).unwrap();
        }
        feed.write_all(out.data()).unwrap();
    }
}
