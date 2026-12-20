//! Alice's window geometry, movement and drawing code.
//!
//! Feed a front-to-back list of rectangles to [world::World::build], advance
//! [motion::Alice::tick], then draw the resulting [motion::Pose] with [render::Art].
//! The Windows binary owns native handles. Simulations need only rectangles,
//! a seed and elapsed time.
//!
//! ```
//! use alice_walk::{
//!     motion::{Alice, Gesture, Request},
//!     world::{Box2, Screen, Window, World},
//! };
//!
//! let bounds = Box2::new(0, 0, 1280, 720);
//! let monitor = Screen { id: 1, rect: bounds, work: bounds, dpi: 1., primary: true };
//! let card = Window { id: 42, rect: Box2::new(200, 400, 700, 650), solid: true };
//! let world = World::build(vec![monitor], &[card], 128.);
//! let mut alice = Alice::new(&world, 7);
//! alice.command(Request::Read, &world);
//! alice.tick(1. / 60., &world);
//! assert_eq!(alice.pose(&world).act, Gesture::Read);
//! ```
#![forbid(unsafe_code)]

pub mod motion;
pub mod render;
pub mod world;
