use super::*;

fn tall_trip() -> (Alice, Vec<Screen>, [Window; 4]) {
    let screens = scene().screens().to_vec();
    let start = one(100, 160, 570);
    let goal = one(200, 500, 154);
    let other = one(300, 888, 332);
    let rear = Window {
        id: 400,
        rect: Box2::new(30, 10, 1220, 700),
        solid: true,
    };
    let windows = [start, goal, other, rear];
    let world = World::build(screens.clone(), &windows, 116.);
    let mut a = Alice::new(&world, 47001);
    let l = *world
        .ledges()
        .iter()
        .find(|l| l.on == Surface::App(goal.id))
        .unwrap();
    a.go_to(&world, l);
    for _ in 0..540 {
        a.tick(1. / 60., &world);
        let p = a.pose(&world);
        if p.act == Gesture::Climb && p.age > 0.38 {
            return (a, screens, windows);
        }
    }
    panic!("expected to be climbing");
}
#[test]
fn closing_unrelated_window_during_climb() {
    let (mut a, screens, [start, goal, _, rear]) = tall_trip();
    let desk = World::build(screens, &[start, goal, rear], 116.);
    for _ in 0..420 {
        a.tick(1. / 60., &desk);
        assert_ne!(a.pose(&desk).act, Gesture::Fall);
        if let Some(pin) = a.anchor() {
            assert_eq!(pin.on, Surface::App(goal.id));
            return;
        }
    }
    panic!("lost the ladder");
}
#[test]
fn closing_other_window_reorders_foreground() {
    let (mut a, screens, [start, goal, _, rear]) = tall_trip();
    // Closing the front window can bring an overlapping window to the front.
    let desk = World::build(screens, &[rear, start, goal], 116.);
    assert!(desk.ledges().iter().all(|l| l.on != Surface::App(goal.id)));
    for _ in 0..420 {
        a.tick(1. / 60., &desk);
        assert_ne!(a.pose(&desk).act, Gesture::Fall, "the target still exists");
        if let Some(pin) = a.anchor() {
            assert_eq!(pin.on, Surface::App(goal.id));
            after(&mut a, &desk, 0.46);
            assert_eq!(a.anchor().unwrap().on, Surface::App(goal.id));
            return;
        }
    }
    panic!("missed destination");
}
#[test]
fn closing_actual_destination_releases_ladder() {
    let (mut a, screens, [start, _, other, _]) = tall_trip();
    let desk = World::build(screens, &[start, other], 116.);
    a.tick(1. / 60., &desk);
    assert_eq!(a.pose(&desk).act, Gesture::Fall);
    after(&mut a, &desk, 1.5);
    assert!(a.anchor().is_some());
}

#[test]
fn rechecking_a_valid_handle_does_not_add_a_route() {
    let (mut a, screens, [start, goal, other, _]) = tall_trip();
    let mut missed = World::build(screens, &[start, other], 116.);
    let anchor = a.contact().unwrap();
    assert!(missed.track(anchor).is_none());
    missed.confirm_contact(goal);
    assert!(missed.track(anchor).is_some());
    assert!(missed.resolve(anchor).is_none());
    for _ in 0..420 {
        a.tick(1. / 60., &missed);
        if a.anchor().is_some() {
            break;
        }
        assert_ne!(a.pose(&missed).act, Gesture::Fall);
    }
    assert_eq!(a.anchor().unwrap().on, Surface::App(goal.id));
}

#[test]
fn departing_window_can_close_while_ladder_tracks_moving_target() {
    let (mut a, screens, [_, goal, other, rear]) = tall_trip();
    let mut same = goal;
    for frame in 0..450 {
        let t = (frame as f32 * 0.09).sin();
        same.rect.l = goal.rect.l + (t * 38.).round();
        same.rect.r = goal.rect.r - (t * 4.).round();
        same.rect.t = goal.rect.t + (t * 16.).round();
        let order = match frame % 3 {
            0 => [other, same, rear],
            1 => [rear, same, other],
            _ => [same, rear, other],
        };
        let w = World::build(screens.clone(), &order, 116.);
        a.tick(1. / 60., &w);
        assert_eq!(a.contact().unwrap().on, Surface::App(goal.id));
        assert_ne!(a.pose(&w).act, Gesture::Fall);
        if a.anchor().is_some() {
            assert!((a.position().y - same.rect.t).abs() < 0.001);
            return;
        }
    }
    panic!("did not reach the moving window");
}
