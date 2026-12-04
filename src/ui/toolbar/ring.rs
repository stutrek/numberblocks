//! The ring round the Rays button that shows how much ray power is left.

use super::*;

/// How many steps the ray power ring is drawn in.
pub(super) const RING_STEPS: usize = 20;
pub(super) const RAY_ORANGE: Color = Color::srgb(1.0, 0.55, 0.1);

/// The ring round the Rays button, with its pictures from empty to full.
#[derive(Component)]
pub struct RayRing(pub(super) Vec<Handle<Image>>);

/// The ray power ring at `full` (0..1): a faint track, and an orange arc
/// from the top going clockwise, with round ends.
pub(super) fn paint_ring(full: f32) -> Canvas {
    let s = 128.0;
    let c = v(s / 2.0, s / 2.0);
    let (r, w) = (s / 2.0 - 6.0, 5.5);
    let mut cv = Canvas::new(s as usize, s as usize);
    cv.fill(INK.with_alpha(0.12), |p| (p.distance(c) - r).abs() - w);
    if full <= 0.0 {
        return cv;
    }
    let end = full * std::f32::consts::TAU;
    // Angle clockwise from the top, 0..TAU (canvas y points down).
    let at = |a: f32| c + Vec2::new(a.sin(), -a.cos()) * r;
    cv.fill(RAY_ORANGE, |p| {
        let d = p - c;
        let a = d.x.atan2(-d.y).rem_euclid(std::f32::consts::TAU);
        if a <= end {
            (d.length() - r).abs() - w
        } else {
            p.distance(at(0.0)).min(p.distance(at(end))) - w
        }
    });
    cv
}
