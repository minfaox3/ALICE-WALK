use super::*;

#[test]
fn edge_sequence() {
    use crate::fixtures::scene;
    use alice_walk::{
        motion::{Alice, Request},
        world::*,
    };
    let a = Art::new(200.);
    let mut film = Pixmap::new(1488, 1176).unwrap();
    film.fill(Color::from_rgba8(39, 65, 90, 255));
    let mut ledge = Paint::default();
    ledge.set_color_rgba8(243, 205, 144, 255);
    for i in 0..12 {
        let x = ((i % 6) * 248 + 124) as f32;
        let y = if i < 6 { 10. } else { 302. };
        film.fill_rect(
            Rect::from_xywh(x - 123., y, 246., 3.).unwrap(),
            &ledge,
            Transform::identity(),
            None,
        );
        a.render(
            &mut film,
            x,
            y + 238.,
            Pose {
                act: Shimmy,
                height: 238.,
                time: 0.5,
                gait: i as f32 / 12.,
                rail: 72.,
                ..Pose::default()
            },
            true,
        );
    }
    let w = World::build(
        scene().screens().to_vec(),
        &[
            Window {
                id: 2,
                rect: Box2::new(120, 512, 570, 901),
                solid: true,
            },
            Window {
                id: 3,
                rect: Box2::new(588, 322, 1072, 880),
                solid: true,
            },
        ],
        190.,
    );
    for step in 0..12 {
        let mut actor = Alice::new(&w, 42);
        actor.command(Request::Scramble, &w);
        while actor.pose(&w).act != Reach {
            actor.tick(1. / 100., &w);
            assert!(actor.clock() < 8.);
        }
        for _ in 0..step * 12 {
            actor.tick(0.01, &w);
        }
        let sx = ((step % 6) * 248 + 124) as f32;
        let top = if step < 6 { 695. } else { 1010. };
        let sz = 137.;
        let pose = actor.pose(&w);
        let lip = sx + ((588. - actor.position().x) / 190. * sz).clamp(-113., 114.);
        film.fill_rect(
            Rect::from_xywh(lip, top, sx + 121. - lip, 2.).unwrap(),
            &ledge,
            Transform::identity(),
            None,
        );
        a.render(
            &mut film,
            sx,
            top + (actor.position().y - 322.) * sz / 190.,
            Pose { height: sz, ..pose },
            true,
        );
    }
    film.save_png(dir().join("edge-sequence.png")).unwrap();
}

#[test]
fn edge_art_stays_inside_the_screen() {
    // Match the actual top boundary, without the extra padding of the layered window.
    for height in [72, 128, 240, 362, 420] {
        let art = Art::new(height as f32);
        assert!(art.matches(height as f32));
        let mut out = Pixmap::new(height * 2, height + height / 3).unwrap();
        for direction in [-1., 1.] {
            for frame in 0..50 {
                out.fill(Color::TRANSPARENT);
                let pose = Pose {
                    act: Shimmy,
                    gait: frame as f32 / 50.,
                    rail: 72.,
                    height: height as f32,
                    face: direction,
                    ..Pose::default()
                };
                art.render(&mut out, height as f32, height as f32, pose, true);
                // Only the small gold handles may touch the very top row, never her hair.
                let top = &out.data()[..height as usize * 8];
                assert!(
                    top.as_chunks::<4>()
                        .0
                        .iter()
                        .filter(|p| p[3] > 120)
                        .all(|p| p[2] <= p[0])
                );
                assert!(
                    out.data()
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .all(|p| p[0] <= p[3] && p[1] <= p[3] && p[2] <= p[3])
                );
                let count = out
                    .data()
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .filter(|p| p[3] > 115)
                    .count();
                assert!(count > (height * height / 6) as usize);
                assert!(
                    out.data()
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .rev()
                        .take(height as usize * 2)
                        .all(|p| p[3] == 0)
                );
            }
        }
    }
}
