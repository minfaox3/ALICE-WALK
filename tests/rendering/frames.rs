use super::*;

#[test]
fn plates() {
    let a = Art::new(200.);
    for (file, w, h, sz, items, cols) in [
        (
            "gait",
            216,
            225,
            184.,
            vec![Walk; 8]
                .into_iter()
                .chain(vec![Run; 8])
                .collect::<Vec<_>>(),
            4,
        ),
        (
            "all",
            256,
            285,
            209.,
            vec![
                Idle, Wave, Look, Jump, Climb, Glide, Held, Fall, Read, Sit, Sleep, Peek, Watch,
                Stretch, Run, Walk,
            ],
            4,
        ),
        (
            "blink",
            212,
            254,
            180.,
            vec![Idle, Walk, Read, Sit, Peek, Look],
            3,
        ),
        (
            "motion",
            168,
            193,
            146.,
            vec![Walk; 12]
                .into_iter()
                .chain(vec![Run; 12])
                .collect::<Vec<_>>(),
            6,
        ),
    ] {
        let mut pix = Pixmap::new(cols * w, items.len() as u32 / cols * h).unwrap();
        pix.fill(if file == "all" {
            Color::from_rgba8(32, 55, 83, 255)
        } else {
            Color::from_rgba8(215, 228, 232, 255)
        });
        let n = if file == "motion" { 12. } else { 8. };
        for (i, g) in items.iter().copied().enumerate() {
            let x = ((i as u32 % cols) * w + w / 2) as f32;
            let y = ((i as u32 / cols) * h) as f32 + sz + if file == "all" { 32. } else { 25. };
            let mut color = Paint::default();
            color.set_color_rgba8(142, 115, 88, 220);
            pix.fill_rect(
                Rect::from_xywh(x - w as f32 / 2., y, w as f32, 2.).unwrap(),
                &color,
                Transform::identity(),
                None,
            );
            let p = Pose {
                act: g,
                face: 1.,
                age: 1.3,
                remain: 2.,
                time: 3. + i as f32 * 0.125,
                gait: (i as f32 / n).fract(),
                blink: file == "blink",
                height: sz,
                on_ground: false,
                ..Pose::default()
            };
            a.render(&mut pix, x, y, p, true);
        }
        pix.save_png(dir().join(format!("{file}.png"))).unwrap();
    }
}
#[test]
fn transparent_premultiplied() {
    let a = Art::new(200.);
    let mut p = Pixmap::new(212, 288).unwrap();
    let now = std::time::Instant::now();
    for i in 0..1200 {
        p.fill(Color::TRANSPARENT);
        let q = Pose {
            act: [
                Idle, Walk, Run, Sit, Read, Peek, Climb, Glide, Jump, Wave, Held, Stretch, Look,
                Sleep, Watch, Land, Fall, Hang, Shimmy, Reach, Pull, Kneel,
            ][i % 22],
            height: 166.,
            time: i as f32 / 33.,
            age: 1.,
            gait: (i as f32 * 0.033).fract(),
            progress: ((i as f32) * 0.13).fract(),
            rail: if i % 3 == 0 { 72. } else { 0. },
            on_ground: false,
            face: if i % 2 == 0 { 1. } else { -1. },
            ..Pose::default()
        };
        a.render(&mut p, 106., 211., q, true);
        assert!(
            p.data()
                .as_chunks::<4>()
                .0
                .iter()
                .all(|b| b[..3].iter().all(|v| *v <= b[3]))
        );
        assert!(
            p.data()
                .as_chunks::<4>()
                .0
                .iter()
                .filter(|b| b[3] > 114)
                .count()
                > 1760
        );
        for edge in 0..p.width() {
            assert!(p.pixel(edge, 0).unwrap().alpha() < 2);
            assert!(p.pixel(edge, p.height() - 1).unwrap().alpha() < 2);
        }
    }
    println!("1200 renders + full alpha checks in {:?}", now.elapsed());
}

#[test]
fn details() {
    let art = Art::new(485.);
    let mut p = Pixmap::new(1500, 1572).unwrap();
    p.fill(Color::from_rgba8(79, 114, 153, 255));
    for (i, g) in [Run, Run, Walk, Wave, Climb, Sit, Read, Peek, Idle]
        .iter()
        .enumerate()
    {
        let pose = Pose {
            act: *g,
            age: 1.45,
            remain: 1.,
            gait: if i == 1 { 0.64 } else { 0.02 },
            time: 1.8,
            height: 485.,
            on_ground: false,
            blink: i >= 6,
            ..Pose::default()
        };
        let floor = if i == 5 || i == 6 { 421. } else { 506. };
        art.render(
            &mut p,
            (i % 3) as f32 * 500. + 250.,
            (i / 3) as f32 * 524. + floor,
            pose,
            true,
        );
    }
    p.save_png(dir().join("details.png")).unwrap();
}
