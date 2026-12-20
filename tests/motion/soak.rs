use super::*;

#[test]
fn simulated_desktop() {
    let full = scene();
    let mut count = std::collections::HashMap::new();
    let mut moves = 0;
    let mut falls = 0;
    for j in 1..=6 {
        let mut a = Alice::new(&full, j * 313);
        a.set_pace(match j % 3 {
            0 => Pace::Quiet,
            1 => Pace::Normal,
            _ => Pace::Busy,
        });
        let mut desk = full.clone();
        for i in 0..180_000 {
            if i % 1999 == 11 {
                let shift = (i / 391) % 60;
                let windows = [
                    one(2, 88 + shift, 530),
                    one(3, 449, 395 - shift),
                    one(4, 800, 161 + shift),
                ];
                desk = World::build(
                    full.screens().to_vec(),
                    &windows[..((i / 1999) % 4) as usize],
                    123. + (i % 3) as f32 * 26.,
                );
            }
            if i % 4223 == 207 {
                a.grab();
                a.drag(
                    Point::new((i % 1320) as f32, (i % 651) as f32),
                    &desk,
                    0.053,
                );
                a.release(&desk, true);
            }
            a.tick(1. / 50., &desk);
            let p = a.pose(&desk);
            *count.entry(p.act).or_insert(0u64) += 1;
            let r = desk.monitor(a.screen_id()).work;
            assert!(
                a.position().x >= r.l
                    && a.position().x <= r.r
                    && a.position().y <= r.b + 0.2
                    && a.position().y >= r.t + a.height() * 0.993,
                "{p:?} at {:?}",
                a.position()
            );
            if let Some(pin) = a.anchor() {
                let (_, q) = desk.resolve(pin).unwrap();
                assert!(q.distance(a.position()) < 0.5);
            }
            if p.act == Gesture::Fall {
                falls += 1;
            }
        }
        moves += a.landings();
    }
    println!(
        "6 simulated hours • {moves} landings • {falls} falling frames • pose distribution {count:?}"
    );
    for g in [
        Gesture::Walk,
        Gesture::Run,
        Gesture::Jump,
        Gesture::Climb,
        Gesture::Glide,
        Gesture::Peek,
        Gesture::Sleep,
        Gesture::Read,
        Gesture::Wave,
        Gesture::Sit,
    ] {
        assert!(
            count.get(&g).copied().unwrap_or_default() > 200,
            "missing {g:?}"
        );
    }
    assert!(moves > 300);
}
