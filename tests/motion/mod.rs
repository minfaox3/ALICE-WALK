use crate::fixtures::scene;
use alice_walk::{motion::*, world::*};

mod climbing;
mod commands;
mod edges;
mod soak;
mod windows;

fn after(a: &mut Alice, w: &World, time: f32) {
    for _ in 0..(time * 60.) as usize {
        a.tick(1. / 60., w);
    }
}
fn one(id: Id, x: i32, y: i32) -> Window {
    Window {
        id,
        rect: Box2::new(x, y, x + 340, y + 300),
        solid: true,
    }
}

fn two_steps(up: i32, reverse: bool, space: i32) -> World {
    let mut x0 = 165;
    let mut x1 = x0 + 340 + space;
    if reverse {
        std::mem::swap(&mut x0, &mut x1);
    }
    World::build(
        scene().screens().to_vec(),
        &[one(61, x0, 490), one(62, x1, 490 - up)],
        128.,
    )
}
