//! Life in Nili's face: she blinks, flicks her ears and breathes.

use bevy::prelude::*;

/// A part of Nili's model that moves on its own, with the pose it rests in.
#[derive(Component)]
pub struct Feature {
    part: Part,
    side: f32,
    rest: Transform,
}

#[derive(Clone, Copy, PartialEq)]
enum Part {
    Eye,
    Glint,
    Ear,
    Body,
    Tail,
}

/// Marks the moving parts once Nili's model has been loaded.
pub fn mark(mut commands: Commands, added: Query<(Entity, &Name, &Transform), Added<Name>>) {
    for (entity, name, rest) in &added {
        let name = name.as_str();
        let part = if name.starts_with("Augenlicht") || name.starts_with("Augenglanz") {
            Part::Glint
        } else if name.starts_with("Auge ") {
            Part::Eye
        } else if name.starts_with("Ohr ") || name.starts_with("Ohrmuschel") {
            Part::Ear
        } else if name == "Runder Körper" || name == "Bauchfleck" {
            Part::Body
        } else if name == "Schwanz" {
            Part::Tail
        } else {
            continue;
        };
        let side = if name.ends_with("-1") { -1.0 } else { 1.0 };
        commands.entity(entity).insert(Feature {
            part,
            side,
            rest: *rest,
        });
    }
}

/// How far the eyes are shut at `t`: a quick blink every few seconds, now and then two.
fn blink(t: f32) -> f32 {
    let cycle = t.rem_euclid(7.3);
    [1.1, 4.6, 4.86]
        .into_iter()
        .map(|at| 1.0 - ((cycle - at) / 0.075).abs())
        .fold(0.0, f32::max)
        .clamp(0.0, 1.0)
}

/// A short ear flick, each ear at its own time.
fn flick(t: f32, side: f32) -> f32 {
    let cycle = (t + side * 1.7).rem_euclid(5.9);
    if cycle < 0.5 {
        (cycle / 0.5 * std::f32::consts::TAU * 2.0).sin() * (1.0 - cycle / 0.5)
    } else {
        0.0
    }
}

pub fn animate(time: Res<Time>, mut features: Query<(&Feature, &mut Transform)>) {
    let t = time.elapsed_secs();
    let shut = blink(t);
    for (feature, mut transform) in &mut features {
        let rest = feature.rest;
        match feature.part {
            Part::Eye => {
                transform.scale = rest.scale * Vec3::new(1.0 + shut * 0.08, 1.0 - shut * 0.9, 1.0);
            }
            Part::Glint => {
                transform.scale = rest.scale * (1.0 - shut).max(0.0);
            }
            Part::Ear => {
                // Ears turn around the point where they meet the head.
                let root = Vec3::new(feature.side * 0.24, 1.47, 0.03);
                let turn = Quat::from_rotation_z(-feature.side * flick(t, feature.side) * 0.3);
                transform.translation = root + turn * (rest.translation - root);
                transform.rotation = turn * rest.rotation;
            }
            Part::Body => {
                let breath = (t * 1.9).sin() * 0.012;
                transform.scale = rest.scale * Vec3::new(1.0 + breath, 1.0, 1.0 + breath * 1.6);
            }
            Part::Tail => {
                let wag = (t * 6.0).sin() * (t * 0.7).sin().max(0.0);
                transform.translation = rest.translation + Vec3::X * wag * 0.035;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eyes_are_open_most_of_the_time_and_shut_fully_in_a_blink() {
        let open = (0..730).filter(|&i| blink(i as f32 * 0.01) == 0.0).count();
        assert!(open > 650, "{open}");
        assert!(blink(1.1) > 0.99);
        assert_eq!(flick(3.0, 1.0), 0.0);
    }
}
