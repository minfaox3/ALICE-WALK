//! Physical coordinates, including displays with a negative origin.

/// Stable identity supplied by the desktop adapter or a test scene.
pub type Id = u64;

/// Position or vector in physical pixels. Positive Y points down.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}
impl Point {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
    pub fn distance(self, b: Self) -> f32 {
        (self.x - b.x).hypot(self.y - b.y)
    }
    pub fn blend(self, b: Self, t: f32) -> Self {
        Self::new(self.x + (b.x - self.x) * t, self.y + (b.y - self.y) * t)
    }
}
/// Axis-aligned bounds in desktop coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Box2 {
    pub l: f32,
    pub t: f32,
    pub r: f32,
    pub b: f32,
}
impl Box2 {
    pub fn new(l: i32, t: i32, r: i32, b: i32) -> Self {
        Self {
            l: l as _,
            t: t as _,
            r: r as _,
            b: b as _,
        }
    }
    pub fn width(self) -> f32 {
        self.r - self.l
    }
    pub fn height(self) -> f32 {
        self.b - self.t
    }
    pub fn midpoint(self) -> Point {
        Point::new((self.l + self.r) * 0.5, (self.t + self.b) * 0.5)
    }
    pub fn distance(self, p: Point) -> f32 {
        (p.x - p.x.clamp(self.l, self.r)).hypot(p.y - p.y.clamp(self.t, self.b))
    }
}
/// A monitor with a stable ID and DPI scale.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Screen {
    pub id: Id,
    pub rect: Box2,
    /// Usable bounds after removing the taskbar and other reserved areas.
    pub work: Box2,
    /// Scale factor, with 1.0 for 96 DPI.
    pub dpi: f32,
    pub primary: bool,
}
#[derive(Debug, Clone, Copy)]
pub struct Window {
    pub id: Id,
    pub rect: Box2,
    /// Whether Alice can stand on this window. Other windows still occlude edges.
    pub solid: bool,
}
