//! Public control API shared by the tray menu and the notebook.
use super::*;

#[test]
fn pinning_cancels_departure_without_clearing_pause() {
    let world = scene();
    let mut alice = Alice::new(&world, 42);
    let origin = alice.anchor().unwrap().on;
    let target = world
        .ledges()
        .iter()
        .find(|l| l.on != origin && !l.on.floor())
        .unwrap();
    alice.go_to(&world, *target);
    alice.set_paused(true);
    alice.set_pinned(true);
    assert!(alice.is_paused() && alice.is_pinned());
    let clock = alice.clock();
    after(&mut alice, &world, 1.);
    assert_eq!(alice.clock(), clock);
    alice.set_paused(false);
    for _ in 0..900 {
        alice.tick(1. / 60., &world);
        if let Some(contact) = alice.contact() {
            assert_eq!(contact.on, origin);
        }
    }
    alice.set_pinned(false);
    alice.go_to(&world, *target);
    for _ in 0..1200 {
        alice.tick(1. / 60., &world);
        if alice.anchor().is_some_and(|a| a.on == target.on) {
            return;
        }
    }
    panic!("could not leave the ledge after unpinning");
}

#[test]
fn last_request_during_a_jump_plays_on_landing() {
    let world = scene();
    let mut alice = Alice::new(&world, 223);
    alice.command(Request::Bounce, &world);
    after(&mut alice, &world, 0.32);
    assert!(alice.anchor().is_none());
    alice.command(Request::Nap, &world);
    alice.command(Request::Read, &world);
    assert!(alice.anchor().is_none());
    after(&mut alice, &world, 2.);
    assert_eq!(alice.pose(&world).act, Gesture::Read);
}

#[test]
fn dragging_a_paused_actor_reanchors_and_keeps_the_clock_stopped() {
    let world = scene();
    let mut alice = Alice::new(&world, 5);
    alice.set_paused(true);
    alice.grab();
    assert!(alice.holding() && !alice.frozen());
    alice.drag(Point::new(620., 231.), &world, 0.02);
    assert_eq!(alice.pose(&world).act, Gesture::Held);
    alice.release(&world, false);
    let pos = alice.position();
    let clock = alice.clock();
    assert!(alice.frozen());
    assert_eq!(alice.anchor().unwrap().on, Surface::App(3));
    after(&mut alice, &world, 1.);
    assert_eq!(alice.position(), pos);
    assert_eq!(alice.clock(), clock);
}

#[test]
fn losing_a_postcard_cancels_the_guided_walk() {
    let world = scene();
    let mut alice = Alice::new(&world, 17);
    let mut tour = Tour::start(&mut alice, &world, [2, 3, 4]).unwrap();
    let changed = World::build(
        world.screens().to_vec(),
        &[one(2, 44, 516), one(3, 425, 433)],
        world.size(),
    );
    alice.tick(0.02, &changed);
    assert!(!tour.advance(&mut alice, &changed));
    assert_eq!(alice.anchor().unwrap().on, Surface::App(2));
}
