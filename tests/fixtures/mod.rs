//! Small, deterministic desktops shared by the movement and drawing tests.
use alice_walk::world::*;

pub fn scene() -> World {
    let r = Box2::new(0, 0, 1280, 720);
    let display = Screen {
        id: 1,
        rect: r,
        work: r,
        dpi: 1.,
        primary: true,
    };
    let ws = [
        (2, Box2::new(44, 516, 494, 850)),
        (3, Box2::new(425, 433, 823, 880)),
        (4, Box2::new(802, 192, 1245, 921)),
    ];
    World::build(
        vec![display],
        &ws.map(|(id, rect)| Window {
            id,
            rect,
            solid: true,
        }),
        135.,
    )
}

pub fn proof_dir() -> std::path::PathBuf {
    use std::path::PathBuf;
    let dir = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target"))
        .join("proof");
    std::fs::create_dir_all(&dir).expect("create test output folder");
    dir
}
