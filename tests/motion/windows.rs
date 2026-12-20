use super::*;

#[test]
fn occlusion_split_merge() {
    let base = scene().screens().to_vec();
    let top = one(1, 450, 200);
    let rear = Window {
        id: 2,
        rect: Box2::new(230, 366, 1000, 700),
        solid: true,
    };
    let w = World::build(base.clone(), &[top, rear], 145.);
    assert_eq!(w.ledges().len(), 4);
    assert!(w.ledges()[1].right < 450. && w.ledges()[2].left > 790.);
    let w2 = World::build(base, &[rear], 145.);
    let old = w2.ledges()[0].anchor(600.);
    assert!(w.resolve(old).is_none());
    let pin = w.ledges()[2].anchor(880.);
    assert_eq!(w2.resolve(pin).unwrap().1.x, 880.);
}
#[test]
fn ride_and_fall_on_close() {
    let m = scene().screens().to_vec();
    let desk = |x, y| World::build(m.clone(), &[one(6, x, y), one(7, 330, 572)], 124.);
    let start = desk(210, 210);
    let mut a = Alice::new(&start, 9);
    let p = a.position();
    let moved = desk(348, 328);
    a.tick(0.016, &moved);
    assert!(a.position().distance(Point::new(p.x + 138., p.y + 118.)) < 0.2);
    let lower = World::build(m.clone(), &[one(7, 330, 572)], 124.);
    after(&mut a, &lower, 0.85);
    assert_eq!(a.anchor().unwrap().on, Surface::App(7));
    assert_eq!(a.position().y, 572.);
    let floor = World::build(m, &[], 124.);
    after(&mut a, &floor, 0.68);
    assert_eq!(a.position().y, 720.);
    assert!(a.anchor().unwrap().on.floor());
}
#[test]
fn jump_climb_glide_and_catch() {
    let w = scene();
    let mut a = Alice::new(&w, 223);
    let mut seen = std::collections::HashMap::new();
    for (i, r) in [
        (1, Request::Climb),
        (2, Request::Climb),
        (3, Request::Glide),
    ] {
        a.command(r, &w);
        for _ in 0..1500 {
            a.tick(1. / 60., &w);
            *seen.entry(a.pose(&w).act).or_insert(0u32) += 1;
            if a.landings() == i {
                break;
            }
        }
        assert_eq!(a.landings(), i);
    }
    assert!(
        seen.get(&Gesture::Jump).copied().unwrap_or_default() > 10
            && seen.get(&Gesture::Climb).copied().unwrap_or_default() > 20
            && seen.get(&Gesture::Glide).copied().unwrap_or_default() > 5,
        "{seen:?}"
    );
    a.command(Request::Bounce, &w);
    after(&mut a, &w, 0.32);
    assert!(a.anchor().is_none());
    let empty = World::build(w.screens().to_vec(), &[], w.size());
    after(&mut a, &empty, 1.75);
    assert!(a.anchor().unwrap().on.floor());
    assert!(a.position().y <= 720.);
}
#[test]
fn mixed_scale_and_negative_origins() {
    let mut monitors = scene().screens().to_vec();
    let r = Box2::new(-1440, -250, 0, 650);
    monitors.push(Screen {
        id: 23,
        rect: r,
        work: Box2::new(-1400, -250, 0, 590),
        dpi: 1.5,
        primary: false,
    });
    let w = World::build(monitors, &[one(9, -768, 180)], 128.);
    let mut a = Alice::new(&w, 7);
    a.grab();
    a.drag(Point::new(-609., 158.), &w, 0.018);
    assert_eq!(a.screen_id(), 23);
    assert_eq!(a.height(), 192.);
    a.release(&w, false);
    after(&mut a, &w, 0.58);
    assert_eq!(a.anchor().unwrap().on, Surface::App(9));
    a.set_paused(true);
    a.grab();
    a.drag(Point::new(-900., -120.), &w, 0.05);
    a.release(&w, false);
    assert!(a.frozen());
    a.tick(0.02, &scene());
    assert_eq!(a.screen_id(), 1);
    assert!(a.position().x > 0.);
}
#[test]
fn follow_resize_when_paused() {
    let w = scene();
    let mut a = Alice::new(&w, 177);
    let anchor = a.anchor().unwrap();
    let new = World::build(
        w.screens().to_vec(),
        &[Window {
            id: 2,
            rect: Box2::new(240, 400, 1120, 880),
            solid: true,
        }],
        145.,
    );
    a.set_paused(true);
    after(&mut a, &new, 7.);
    assert_eq!(a.clock(), 0.);
    assert!((a.position().x - (240. + 880. * anchor.u)).abs() < 0.05);
    assert_eq!(a.position().y, 400.);
}

#[test]
fn high_dpi_on_upper_left_monitor() {
    let mut monitors = scene().screens().to_vec();
    let block = Box2::new(-1920, -1050, 0, 30);
    monitors.push(Screen {
        id: 93,
        rect: block,
        work: Box2::new(-1920, -1050, 0, -15),
        dpi: 1.75,
        primary: false,
    });
    let w = World::build(
        monitors,
        &[Window {
            id: 122,
            rect: block,
            solid: true,
        }],
        160.,
    );
    let mut a = Alice::new(&w, 83);
    a.choose_new_home(&w, 93);
    a.command(Request::Hang, &w);
    let lip = a.position().y - a.height();
    assert_eq!(lip, -1050.);
    let start = a.position().x;
    after(&mut a, &w, 1.);
    assert!((a.position().x - start).abs() > 60.);
    assert_eq!(a.pose(&w).act, Gesture::Shimmy);
    a.set_paused(true);
    let old = a.position();
    after(&mut a, &w, 4.);
    assert_eq!(a.position(), old);
}

#[test]
fn z_order_change_during_hop_does_not_reroute_to_another_window() {
    let desk = two_steps(74, false, 13);
    let mut a = Alice::new(&desk, 2779);
    a.go_to(&desk, desk.ledges()[1]);
    for _ in 0..480 {
        a.tick(1. / 60., &desk);
        if a.pose(&desk).act == Gesture::Jump {
            break;
        }
    }
    assert!(a.anchor().is_none());
    let other = Window {
        id: 988,
        rect: Box2::new(40, 0, 1250, 710),
        solid: true,
    };
    let w = World::build(desk.screens().to_vec(), &[other, one(62, 518, 416)], 128.);
    after(&mut a, &w, 1.21);
    assert_eq!(a.anchor().unwrap().on, Surface::App(62));
}
