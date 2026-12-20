use super::*;

#[test]
fn shimmy_at_top_and_follow_the_same_frame() {
    for border in [-8, 0, 43, 123] {
        let make = |x: i32| World::build(scene().screens().to_vec(), &[one(501, x, border)], 128.);
        let mut desk = make(300);
        let mut a = Alice::new(&desk, 223);
        assert!(a.anchor().unwrap().hang);
        assert_eq!(a.pose(&desk).act, Gesture::Hang);
        let old = a.position();
        a.command(Request::Hang, &desk);
        assert_eq!(a.pose(&desk).act, Gesture::Shimmy);
        after(&mut a, &desk, 0.82);
        assert!(a.position().x - old.x > 18.);
        let x = a.position().x;
        desk = make(370);
        a.tick(0., &desk);
        assert!((a.position().x - x - 70.).abs() < 0.1);
        assert!((a.position().y - a.height() - (border.max(0) as f32)).abs() < 0.01);
        assert!(a.pose(&desk).rail <= 72.);
        let gone = World::build(desk.screens().to_vec(), &[], 128.);
        a.tick(0.016, &gone);
        assert_eq!(a.pose(&gone).act, Gesture::Fall);
    }
}
#[test]
fn can_drop_into_a_grip_and_pull_back_up() {
    let w = two_steps(127, false, 17);
    let mut a = Alice::new(&w, 22);
    assert!(a.can_hang(&w));
    a.command(Request::Hang, &w);
    after(&mut a, &w, 1.01);
    let first = a.anchor().unwrap();
    assert_eq!(first.on, Surface::App(61));
    assert!(first.hang);
    assert_eq!(a.position().y, 618.);
    let mut moved = false;
    for _ in 0..240 {
        a.tick(1. / 60., &w);
        if a.pose(&w).act == Gesture::Shimmy {
            moved = true;
            break;
        }
    }
    assert!(moved);
    a.command(Request::Scramble, &w);
    after(&mut a, &w, 1.52);
    let last = a.anchor().unwrap();
    assert_eq!(last.on, first.on);
    assert!(!last.hang);
    assert_eq!(a.position().y, 490.);
}
#[test]
fn clamber_on_nearby_windows_both_directions() {
    for rev in [true, false] {
        for rise in [84, 102, 128, 151, 167] {
            let w = two_steps(rise, rev, 28);
            let mut a = Alice::new(&w, 8467);
            assert!(a.step_up(&w).is_some());
            a.command(Request::Scramble, &w);
            let mut seen = [false; 3];
            for _ in 0..480 {
                a.tick(1. / 60., &w);
                let pose = a.pose(&w);
                assert!(!matches!(
                    pose.act,
                    Gesture::Climb | Gesture::Glide | Gesture::Fall
                ));
                match pose.act {
                    Gesture::Reach => seen[0] = true,
                    Gesture::Pull => seen[1] = true,
                    Gesture::Kneel => seen[2] = true,
                    _ => {}
                }
                if a.landings() == 1 {
                    break;
                }
            }
            assert_eq!(seen, [true; 3]);
            assert_eq!(a.anchor().unwrap().on, Surface::App(62));
            assert_eq!(a.position().y, (490 - rise) as f32);
        }
    }
    for w in [
        two_steps(52, false, 8),
        two_steps(180, true, 10),
        two_steps(128, true, 230),
    ] {
        assert!(Alice::new(&w, 88).step_up(&w).is_none());
    }
}
#[test]
fn clamber_and_hang_ignore_a_different_closed_frame() {
    let w = two_steps(124, false, 5);
    let mut a = Alice::new(&w, 439);
    a.command(Request::Scramble, &w);
    for _ in 0..240 {
        a.tick(1. / 60., &w);
        if a.pose(&w).act == Gesture::Reach {
            break;
        }
    }
    assert_eq!(a.pose(&w).act, Gesture::Reach);
    let target = one(62, 510, 366);
    let front = Window {
        id: 630,
        rect: Box2::new(22, 10, 1100, 650),
        solid: true,
    };
    let covered = World::build(w.screens().to_vec(), &[front, target], 128.);
    after(&mut a, &covered, 1.61);
    assert_eq!(a.anchor().unwrap().on, Surface::App(62));
    let only = World::build(w.screens().to_vec(), &[target], 128.);
    a.command(Request::Hang, &only);
    after(&mut a, &only, 1.);
    a.command(Request::Hang, &only);
    after(&mut a, &covered, 0.2);
    assert_eq!(a.pose(&covered).act, Gesture::Shimmy);
    assert!(a.anchor().unwrap().hang);
}
#[test]
fn touching_the_top_turns_standing_into_gripping() {
    let scene = |y| World::build(scene().screens().to_vec(), &[one(22, 200, y)], 128.);
    let start = scene(318);
    let mut a = Alice::new(&start, 2);
    let top = scene(0);
    a.tick(0.016, &top);
    assert_eq!(a.anchor().unwrap().on, Surface::App(22));
    assert_eq!(a.pose(&top).act, Gesture::Hang);
    a.grab();
    a.drag(Point::new(438., 38.), &top, 0.06);
    a.release(&top, false);
    assert!(a.anchor().unwrap().hang);
    a.command(Request::Read, &top);
    after(&mut a, &top, 5.);
    assert_eq!(a.pose(&top).act, Gesture::Read);
    assert!(a.anchor().unwrap().on.floor());
}
#[test]
fn choosing_a_short_step_still_allows_both_routes() {
    let w = two_steps(120, false, 20);
    let mut climb = 0;
    let mut hop = 0;
    for seed in 1..=90 {
        let mut a = Alice::new(&w, seed * 67198339);
        a.go_to(&w, w.ledges()[1]);
        for _ in 0..420 {
            a.tick(1. / 60., &w);
            match a.pose(&w).act {
                Gesture::Jump => {
                    hop += 1;
                    break;
                }
                Gesture::Reach => {
                    climb += 1;
                    break;
                }
                _ => {}
            }
        }
    }
    println!("nearby ledge selection • hand climbs={climb} jumps={hop}");
    assert!(climb > 5 && hop > 5);
}

#[test]
fn adjacent_window_at_ceiling_catches_then_returns_to_feet() {
    for (from_x, target_x) in [(140, 513), (513, 140)] {
        let lower = one(781, from_x, 148);
        let upper = one(782, target_x, 0);
        let desk = World::build(scene().screens().to_vec(), &[lower, upper], 128.);
        let mut a = Alice::new(&desk, 407);
        let candidate = a.step_up(&desk).expect("a reachable upper lip");
        assert!(candidate.hang);
        assert_eq!(candidate.on, Surface::App(upper.id));
        a.command(Request::Scramble, &desk);
        let mut saw_reach = false;
        for _ in 0..420 {
            a.tick(1. / 60., &desk);
            let pose = a.pose(&desk);
            assert!(!matches!(
                pose.act,
                Gesture::Fall | Gesture::Kneel | Gesture::Pull
            ));
            if pose.act == Gesture::Reach {
                saw_reach = true
            }
            if a.landings() == 1 {
                break;
            }
        }
        assert!(saw_reach);
        assert_eq!(a.anchor().unwrap().on, Surface::App(upper.id));
        assert!(a.anchor().unwrap().hang);
        assert!(a.step_up(&desk).is_none());
        let start = a.position().x;
        after(&mut a, &desk, 1.3);
        assert_eq!(a.pose(&desk).act, Gesture::Shimmy);
        assert!((a.position().x - start).abs() > 12.);
        let down = World::build(
            scene().screens().to_vec(),
            &[one(upper.id, target_x, 260)],
            128.,
        );
        a.tick(0., &down);
        assert!(a.anchor().unwrap().hang);
        assert_eq!(a.position().y, 388.);
        a.command(Request::Scramble, &down);
        after(&mut a, &down, 1.45);
        assert_eq!(a.anchor().unwrap().on, Surface::App(upper.id));
        assert!(!a.anchor().unwrap().hang);
        assert_eq!(a.position().y, 260.);
    }
}

#[test]
fn neighbouring_window_wins_over_a_background_ledge() {
    for (from_x, target_x, dir) in [(275, 635, 1.), (635, 275, -1.)] {
        for (y, y_above) in [(148, 0), (425, 298)] {
            let lower = one(901, from_x, y);
            let next = one(902, target_x, y_above);
            let backdrop = Window {
                id: 903,
                rect: Box2::new(0, y_above, 1280, 720),
                solid: true,
            };
            let w = World::build(scene().screens().to_vec(), &[next, lower, backdrop], 128.);
            let mut a = Alice::new(&w, 329);
            let base = *w
                .ledges()
                .iter()
                .find(|l| l.on == Surface::App(901))
                .unwrap();
            a.rest_on(base, 0.5 + dir * 0.29, Gesture::Idle, 2.);
            assert_eq!(a.step_up(&w).unwrap().on, Surface::App(902));
            assert_eq!(
                StepAction::for_actor(&a, &w),
                if y_above == 0 {
                    StepAction::Catch
                } else {
                    StepAction::Climb
                }
            );
        }
    }
}
