//! Fit the visible belly to a short span of the simulation mask.
//! The physics rectangle and the launch origin always stay in rule space.
use crate::{
    clip::Pose,
    voxel::{Model, TILE},
};
use bevy::prelude::*;
use ddt_core::{Ground, Unit};

#[derive(Default, Clone, Copy)]
pub struct Support {
    previous: Option<Vec2>,
    pitch: f32,
    hang: f32,
}
const N: usize = 19;
#[derive(Default, Clone, Copy)]
struct Profile {
    // Heights relative to the highest contact of the collision rectangle.
    floor: [f32; N],
    half: f32,
}
impl Profile {
    fn read(g: &Ground, u: &Unit) -> Self {
        let half = (u.width / 2. - g.cell * 0.12).max(g.cell);
        let floor = std::array::from_fn(|i| {
            let dx = half * (i as f64 / ((N - 1) as f64) * 2. - 1.);
            let y = g
                .surface(u.x + dx, u.y + g.cell * 0.9, g.cell * 0.12)
                .unwrap_or(-1.);
            (y - u.y).clamp(-1., 0.) as f32
        });
        Self {
            floor,
            half: half as f32,
        }
    }
    fn angle(&self) -> f32 {
        // Average small pads at the head and feet. A vertical lip
        // supports a progressively shorter part of the body as it passes.
        let pad = |i: usize| {
            self.floor[i..i + 4]
                .iter()
                .map(|v| v.max(-0.74))
                .sum::<f32>()
                * 0.25
        };
        let mut slope = (pad(N - 4) - pad(0)) / (self.half * 1.667);
        let deep = self.floor.iter().filter(|&&z| z < -0.46).count();
        if deep > 0 && self.floor.windows(2).any(|p| (p[1] - p[0]).abs() > 0.29) {
            let reach = (deep as f32 * 2. / N as f32).min(1.);
            slope *= reach * reach * 0.72;
        }
        slope.clamp(-1., 1.).atan()
    }
    fn height(&self, angle: f32) -> f32 {
        // Settle onto the highest point beneath the inclined support line.
        // Test its projected span, which shortens when tilted.
        let span = self.half * angle.cos();
        self.floor
            .iter()
            .enumerate()
            .map(|(i, &y)| {
                let dx = self.half * (i as f32 * 2. / (N - 1) as f32 - 1.);
                if dx.abs() > span + 0.026 {
                    return -1.;
                }
                y - dx * angle.tan()
            })
            .fold(-1., f32::max)
            .max(-span * angle.tan().abs())
    }
}
impl Support {
    pub fn fit(
        &mut self,
        ground: &Ground,
        u: &Unit,
        free: bool,
        dt: f32,
        dir: f32,
        place: &mut Transform,
        pose: &mut Pose,
        model: &Model,
    ) {
        let point = place.translation.truncate();
        let profile = if free {
            Profile::default()
        } else {
            Profile::read(ground, u)
        };
        let free = free || profile.floor.iter().all(|v| *v < -0.075);
        let target = if free { 0. } else { profile.angle() };
        let factor = if self.previous.is_none_or(|p| p.distance(point) > 0.96) {
            1.
        } else {
            1. - (-18. * dt).exp()
        };
        self.previous = Some(point);
        self.pitch += (target - self.pitch) * factor;
        let mut height = 0.;
        let mut gap = 0.;
        if !free {
            height = profile.height(self.pitch);
            let end = if dir > 0. { 2 } else { N - 3 };
            gap = height - dir * profile.half * 0.78 * self.pitch.tan() - profile.floor[end];
        }
        let sag = ((gap - 0.05) / 0.21).clamp(0., 1.);
        self.hang += (sag - self.hang) * factor;
        self.hang = self.hang.min((gap / 0.13).clamp(0., 1.));
        if self.hang > 1e-3 {
            let axis = (place.rotation.inverse() * Vec3::Z) * place.scale * place.scale.x;
            for (i, p) in model.parts.iter().enumerate() {
                if p.name.starts_with("leg_") && p.parent.is_none() {
                    let q = Quat::from_axis_angle(axis, 0.58 * dir * self.hang);
                    pose.swing(i + 1, q);
                    pose.shift(i + 1, -Vec3::Y * (0.025 * TILE * self.hang));
                }
            }
        }
        place.translation.y += height;
        place.rotation = Quat::from_rotation_z(self.pitch) * place.rotation;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rests_on_the_slope_and_limits_roll() {
        for rise in [-1.2, -0.65, -0.2, 0., 0.21, 0.68, 1.17] {
            let profile = Profile {
                half: 0.45,
                floor: std::array::from_fn(|i| {
                    let x = i as f32 * 0.05 - 0.45;
                    x * rise - 0.45 * rise.abs()
                }),
            };
            let angle = profile.angle();
            assert!(angle.abs() <= std::f32::consts::FRAC_PI_4);
            assert!((angle - rise.atan()).abs() < 0.02 || rise.abs() > 0.58);
            let y = profile.height(angle);
            let mut touch = false;
            for (i, &z) in profile.floor.iter().enumerate() {
                let x = i as f32 * 0.05 - 0.45;
                if x.abs() > 0.45 * angle.cos() + 0.026 {
                    continue;
                }
                let gap = y + x * angle.tan() - z;
                assert!(gap > -0.001);
                touch |= gap.abs() < 0.025;
            }
            if rise.abs() < 0.5 {
                assert!(touch)
            }
        }
    }
}
