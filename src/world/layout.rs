//! Convert a z-ordered snapshot into reachable segments and full contact edges.

use super::{Box2, Ledge, Screen, Surface, Window, World};

fn subtract(spans: &mut Vec<(f32, f32)>, l: f32, r: f32) {
    let count = spans.len();
    for i in (0..count).rev() {
        let (a, b) = spans[i];
        if l >= b || r <= a {
            continue;
        }
        spans.swap_remove(i);
        if l > a {
            spans.push((a, l));
        }
        if r < b {
            spans.push((r, b));
        }
    }
}
pub(super) fn height(screen: Screen, size: f32) -> f32 {
    (size * screen.dpi)
        .round()
        .clamp(56., 420.)
        .min(screen.work.height() * 0.43)
        .min(screen.work.width() * 0.6)
        .max(10.)
}

impl World {
    /// Compute visible segments from windows in front-to-back order.
    /// `size` is the requested standing height at 96 DPI. Each monitor scales
    /// and limits it independently. Use a fallback desktop during screen changes.
    pub fn build(mut screens: Vec<Screen>, wins: &[Window], size: f32) -> Self {
        screens.retain(|m| m.work.width() > 48. && m.work.height() > 48.);
        if screens.is_empty() {
            let b = Box2::new(0, 0, 1024, 720);
            screens.push(Screen {
                id: 1,
                rect: b,
                work: b,
                dpi: 1.,
                primary: true,
            });
        }
        let mut ledges = Vec::new();
        let mut active = Vec::new();
        for &m in &screens {
            let w = m.work;
            let h = height(m, size);
            let edge = h * 0.369;
            for (k, win) in wins.iter().enumerate() {
                let rect = win.rect;
                if !win.solid || rect.width() < (h * 0.40).max(54.) || rect.height() < 34. * m.dpi {
                    continue;
                }
                // DWM can put a maximized border a few pixels outside the work area.
                if rect.t < w.t - 16. * m.dpi || rect.t > w.b - 18. * m.dpi {
                    continue;
                }
                let lip = rect.t.max(w.t);
                let hang = lip < w.t + h * 1.008;
                let can_hang = lip + h <= w.b;
                if hang && !can_hang {
                    continue;
                }
                let y = if hang { lip + h } else { lip };
                let l = rect.l.max(w.l);
                let r = rect.r.min(w.r);
                if r - l < h * 0.39 {
                    continue;
                }
                let ledge = |a: f32, b: f32| {
                    let margin = h * if hang { 0.252 } else { 0.165 };
                    let left = (a + margin).max(w.l + edge);
                    let right = (b - margin).min(w.r - edge);
                    (right - left >= h * 0.055).then_some(Ledge {
                        on: Surface::App(win.id),
                        screen: m.id,
                        full: rect,
                        left,
                        right,
                        y,
                        h,
                        lip,
                        hang,
                        can_hang,
                    })
                };
                if let Some(whole) = ledge(l, r) {
                    active.push(whole);
                } else {
                    continue;
                }
                let mut spans = vec![(l, r)];
                for above in &wins[..k] {
                    let b = above.rect;
                    if b.t <= lip + 0.5 && b.b > lip - 1. {
                        subtract(&mut spans, b.l, b.r);
                    }
                    if spans.is_empty() {
                        break;
                    }
                }
                ledges.extend(spans.into_iter().filter_map(|(a, b)| ledge(a, b)));
            }
            ledges.push(Ledge {
                on: Surface::Desk(m.id),
                screen: m.id,
                full: w,
                left: w.l + edge,
                right: w.r - edge,
                y: w.b,
                h,
                lip: w.b,
                hang: false,
                can_hang: false,
            });
        }
        Self {
            screens,
            ledges,
            size,
            active,
        }
    }
}
