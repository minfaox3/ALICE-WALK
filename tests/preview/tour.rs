use super::*;

pub(super) fn steps() -> [Window; 3] {
    [(2, 78, 594), (3, 581, 463), (4, 1084, 214)].map(|(id, x, y)| Window {
        id,
        rect: Box2::new(x, y, x + 438, y + 490),
        solid: true,
    })
}

/// Private, synthetic stage. Pass ALICE_FFMPEG to select a local development encoder.
pub(super) fn performance(mut paint_frame: impl FnMut(usize, &World, &Alice)) {
    let bounds = Box2::new(0, 0, W as i32, H as i32);
    let desk = Screen {
        id: 1,
        rect: bounds,
        work: bounds,
        dpi: 1.,
        primary: true,
    };
    let world = World::build(vec![desk], &steps(), HEIGHT);
    let mut a = Alice::new(&world, 202612);
    let mut tour = Tour::start(&mut a, &world, [2, 3, 4]);
    let mut previous = None;
    let mut seen = std::collections::HashSet::new();
    for i in 0..SECONDS * FPS {
        if i > 0 {
            a.tick(1. / FPS as f32, &world);
            if let Some(t) = tour.as_mut()
                && !t.advance(&mut a, &world)
            {
                tour = None;
            }
        }

        if i == 28 * FPS + 2 {
            a.command(Request::Sit, &world);
        }
        if i == 31 * FPS && a.anchor().is_some() {
            let (l, _) = world.resolve(a.anchor().unwrap()).unwrap();
            a.rest_on(
                l,
                (a.position().x - l.left) / l.length(),
                Gesture::Sleep,
                3.57,
            );
        }
        if i == 36 * FPS + 6 {
            a.command(Request::Wave, &world);
        }
        if i == 37 * FPS + 22 {
            let (l, _) = world.resolve(a.anchor().unwrap()).unwrap();
            a.rest_on(l, (a.position().x - l.left) / l.length(), Gesture::Idle, 2.);
        }
        let gesture = a.pose(&world).act;
        seen.insert(gesture);
        if previous != Some(gesture) {
            println!(
                "{i:03}  {:05.2}s  {gesture:?}  ({:.0}, {:.0})",
                a.clock(),
                a.position().x,
                a.position().y
            );
            previous = Some(gesture);
        }
        assert!(
            a.position().x > 0.32 * a.height() && a.position().x < W as f32 - 0.32 * a.height()
        );
        assert!(a.position().y >= 0.99 * a.height() && a.position().y <= H as f32);
        paint_frame(i, &world, &a);
    }
    for act in [
        Gesture::Walk,
        Gesture::Run,
        Gesture::Peek,
        Gesture::Jump,
        Gesture::Read,
        Gesture::Glide,
        Gesture::Climb,
        Gesture::Land,
        Gesture::Wave,
        Gesture::Sleep,
        Gesture::Stretch,
        Gesture::Sit,
        Gesture::Hang,
        Gesture::Shimmy,
        Gesture::Reach,
        Gesture::Pull,
        Gesture::Kneel,
    ] {
        assert!(seen.contains(&act), "missing {act:?}");
    }
    assert!(a.landings() >= 3);
}
#[test]
fn route_visits_all_cards() {
    performance(|_, _, _| {});
}
