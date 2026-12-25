//! Clips the packs don't have, posed here on a character's own skeleton:
//! flying ("fly", the classic one fist ahead), hovering ("hover", upright,
//! legs together, arms easy at the sides) and the hero's stances.
//!
//! Each is laid over the idle clip, so the breathing and the small shifts
//! of weight stay. Limbs are posed by aiming bones in the character's own
//! space (+Y up, +Z forward, +X its left), which works whatever the rig's
//! bone rolls; the joints in between follow. A flier is drawn upright here:
//! the game tips the whole body into the flight direction.

use engine::anim::{AnimatedModel, AnimationClip, JointChannels, QuatTrack, Vec3Track};
use engine::place::Place;
use glam::{EulerRot, Mat3, Mat4, Quat, Vec3};
use std::sync::Arc;

/// One aim: point `bone` (towards `child`) along `dir` in model space.
struct Aim {
    bone: &'static str,
    child: &'static str,
    dir: Vec3,
}

const fn aim(bone: &'static str, child: &'static str, x: f32, y: f32, z: f32) -> Aim {
    Aim {
        bone,
        child,
        dir: Vec3::new(x, y, z),
    }
}

/// Adds "fly" and "hover" made from the model's "idle".
pub fn add_flight_clips(model: &mut AnimatedModel) -> Result<(), String> {
    let fly = make_clip(model, "fly", 2.4, |t| {
        // A slow flutter of the legs and the trailing arm.
        let w = (t * std::f32::consts::TAU).sin();
        let v = (t * std::f32::consts::TAU + 1.3).sin();
        Pose {
            aims: vec![
                // The leading fist, straight ahead of the head.
                aim("upperarm_r", "lowerarm_r", -0.12, 1.0, 0.16),
                aim("lowerarm_r", "hand_r", -0.08, 1.0, 0.12),
                // The other arm along the body, a little bent.
                aim("upperarm_l", "lowerarm_l", 0.22, -1.0, -0.12 + 0.03 * v),
                aim("lowerarm_l", "hand_l", 0.12, -1.0, 0.18),
                // Legs together, one knee bent, toes pointed.
                aim("thigh_l", "calf_l", 0.05, -1.0, -0.04 + 0.03 * w),
                aim("calf_l", "foot_l", 0.04, -1.0, -0.18 - 0.05 * w),
                aim("thigh_r", "calf_r", -0.04, -1.0, 0.1 - 0.03 * w),
                aim("calf_r", "foot_r", -0.03, -1.0, -0.55 + 0.06 * w),
                aim("foot_l", "ball_l", 0.0, -1.0, 0.35),
                aim("foot_r", "ball_r", 0.0, -1.0, 0.3),
            ],
            // The head up to look where it flies (the body lies flat).
            turns: vec![("neck_01", Vec3::X, -0.55), ("head", Vec3::X, -0.35)],
            lift: 0.0,
            seated: false,
            lean: 1.0,
            lay: None,
        }
    })?;
    let hover = make_clip(model, "hover", 3.2, |t| {
        let w = (t * std::f32::consts::TAU).sin();
        let v = (t * std::f32::consts::TAU + 0.8).sin();
        Pose {
            aims: vec![
                // Upright and at ease on the air: arms down and a little
                // out, drifting, fists loose.
                aim("upperarm_l", "lowerarm_l", 0.3, -1.0, 0.03 + 0.03 * v),
                aim("lowerarm_l", "hand_l", 0.2, -1.0, 0.16 + 0.04 * v),
                aim("upperarm_r", "lowerarm_r", -0.3, -1.0, 0.03 - 0.03 * v),
                aim("lowerarm_r", "hand_r", -0.2, -1.0, 0.16 - 0.04 * v),
                // Legs long and together, one knee a touch soft, toes
                // pointed down: no crouch.
                aim("thigh_l", "calf_l", 0.03, -1.0, 0.02 + 0.015 * w),
                aim("calf_l", "foot_l", 0.02, -1.0, -0.05 - 0.015 * w),
                aim("thigh_r", "calf_r", -0.03, -1.0, 0.07 - 0.015 * w),
                aim("calf_r", "foot_r", -0.02, -1.0, -0.13 + 0.015 * w),
                aim("foot_l", "ball_l", 0.0, -1.0, 0.45),
                aim("foot_r", "ball_r", 0.0, -1.0, 0.5),
            ],
            // Chest out, chin up.
            turns: vec![
                ("spine_03", Vec3::X, -0.06 - 0.01 * v),
                ("head", Vec3::X, -0.08),
            ],
            lift: 0.04 * w,
            seated: false,
            lean: 1.0,
            lay: None,
        }
    })?;
    model.clips.retain(|c| c.name != "fly" && c.name != "hover");
    model.clips.push(fly);
    model.clips.push(hover);
    Ok(())
}

/// Adds "heroic": the classic hero's stance for the title and the creator,
/// fists on the hips, feet apart, chest out and chin up, breathing slowly.
pub fn add_heroic_clip(model: &mut AnimatedModel) -> Result<(), String> {
    let heroic = make_clip(model, "heroic", 4.0, |t| {
        let w = (t * std::f32::consts::TAU).sin();
        Pose {
            aims: vec![
                // Elbows out, fists on the hips.
                aim("upperarm_l", "lowerarm_l", 0.8, -0.55, -0.22 + 0.02 * w),
                aim("lowerarm_l", "hand_l", -0.5, -0.8, -0.12),
                aim("upperarm_r", "lowerarm_r", -0.8, -0.55, -0.22 + 0.02 * w),
                aim("lowerarm_r", "hand_r", 0.5, -0.8, -0.12),
                // Feet planted apart.
                aim("thigh_l", "calf_l", 0.2, -1.0, 0.0),
                aim("calf_l", "foot_l", 0.17, -1.0, -0.03),
                aim("thigh_r", "calf_r", -0.2, -1.0, 0.0),
                aim("calf_r", "foot_r", -0.17, -1.0, -0.03),
                aim("foot_l", "ball_l", 0.15, -0.3, 1.0),
                aim("foot_r", "ball_r", -0.15, -0.3, 1.0),
            ],
            // Chest out, chin up.
            turns: vec![
                ("spine_03", Vec3::X, -0.08 - 0.015 * w),
                ("head", Vec3::X, -0.14),
            ],
            lift: -0.02,
            seated: false,
            lean: 1.0,
            lay: None,
        }
    })?;
    model.clips.retain(|c| c.name != "heroic");
    model.clips.push(heroic);
    Ok(())
}

/// Adds "power pose": a fist punched up to the sky, the other on the hip,
/// chin up to follow it, for a level up. Played once; it ends held.
pub fn add_power_pose_clip(model: &mut AnimatedModel) -> Result<(), String> {
    let clip = make_clip(model, "power pose", 2.4, |t| {
        // The punch goes up in the first fifth, then holds, breathing.
        let k = (t / 0.2).clamp(0.0, 1.0);
        let k = k * k * (3.0 - 2.0 * k);
        let up = |from: Vec3, to: Vec3| from.lerp(to, k);
        let b = (t * std::f32::consts::TAU * 1.5).sin();
        // Out to the side of the head, so the arm reads from every side.
        let shoulder = up(Vec3::new(-0.7, 0.2, 0.5), Vec3::new(-0.42, 1.0, 0.1));
        let fore = up(Vec3::new(-0.1, 0.9, 0.5), Vec3::new(-0.14, 1.0, 0.04));
        Pose {
            aims: vec![
                aim(
                    "upperarm_r",
                    "lowerarm_r",
                    shoulder.x,
                    shoulder.y,
                    shoulder.z,
                ),
                aim("lowerarm_r", "hand_r", fore.x, fore.y, fore.z),
                // The other fist on the hip.
                aim("upperarm_l", "lowerarm_l", 0.8, -0.55, -0.2 + 0.02 * b),
                aim("lowerarm_l", "hand_l", -0.5, -0.8, -0.12),
                // Feet planted apart.
                aim("thigh_l", "calf_l", 0.2, -1.0, 0.0),
                aim("calf_l", "foot_l", 0.17, -1.0, -0.03),
                aim("thigh_r", "calf_r", -0.2, -1.0, 0.0),
                aim("calf_r", "foot_r", -0.17, -1.0, -0.03),
                aim("foot_l", "ball_l", 0.15, -0.3, 1.0),
                aim("foot_r", "ball_r", -0.15, -0.3, 1.0),
            ],
            // Chest out, the head tipped back to the fist.
            turns: vec![
                ("spine_03", Vec3::X, -0.1 - 0.015 * b),
                ("head", Vec3::X, -0.12 - 0.2 * k),
            ],
            lift: -0.02,
            seated: false,
            lean: 1.0,
            lay: None,
        }
    })?;
    model.clips.retain(|c| c.name != "power pose");
    model.clips.push(clip);
    Ok(())
}

/// Adds "visor tap" (over idle) and "visor tap walk" (over walk): the
/// right hand goes up to the temple, two fingers touch the police visor's
/// switch, and it comes down again, the head tipping a little toward it.
/// Played once, [`crate::visor::TAP_SECONDS`] long; the fingers are at the
/// temple from about a third of the way in.
pub fn add_visor_tap_clips(model: &mut AnimatedModel) -> Result<(), String> {
    let seconds = crate::visor::TAP_SECONDS;
    let pose = |t: f32| {
        // Up by 0.3, held (a small press) to 0.6, down by 1.
        let k = if t < 0.3 {
            t / 0.3
        } else if t < 0.6 {
            1.0
        } else {
            1.0 - (t - 0.6) / 0.4
        };
        let k = k * k * (3.0 - 2.0 * k);
        let press = if (0.3..0.6).contains(&t) {
            (((t - 0.3) / 0.3) * std::f32::consts::PI).sin()
        } else {
            0.0
        };
        let up = |from: Vec3, to: Vec3| from.lerp(to, k);
        // Elbow out to the side and up; the forearm folds back so the
        // fingers meet the temple.
        let shoulder = up(Vec3::new(-0.15, -1.0, 0.05), Vec3::new(-0.78, 0.32, 0.38));
        let fore = up(
            Vec3::new(-0.05, -1.0, 0.15),
            Vec3::new(0.92, 0.36 + 0.05 * press, 0.02),
        );
        Pose {
            aims: vec![
                aim(
                    "upperarm_r",
                    "lowerarm_r",
                    shoulder.x,
                    shoulder.y,
                    shoulder.z,
                ),
                aim("lowerarm_r", "hand_r", fore.x, fore.y, fore.z),
            ],
            turns: vec![("head", Vec3::Z, -0.07 * k)],
            lift: 0.0,
            seated: false,
            lean: 1.0,
            lay: None,
        }
    };
    let still = make_clip(model, "visor tap", seconds, pose)?;
    let walking = make_clip_over(model, "walk", "visor tap walk", seconds, pose)?;
    model
        .clips
        .retain(|c| c.name != "visor tap" && c.name != "visor tap walk");
    model.clips.push(still);
    model.clips.push(walking);
    Ok(())
}

/// A pose from `(bone, child, direction)` aims and `(bone, axis, angle)`
/// turns, standing.
fn stand(aims: Vec<Aim>, turns: Vec<(&'static str, Vec3, f32)>) -> Pose {
    Pose {
        aims,
        turns,
        lift: 0.0,
        seated: false,
        lean: 1.0,
        lay: None,
    }
}

/// Smoothstep of `k` (0..1).
fn ease(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// The street crooks' clips (see `crimeview`), for every villain:
/// "threaten" (a finger jabbing at someone's face, the other fist on the
/// hip), "shove" (both hands thrust out), "grab" (a snatch at a bag and a
/// yank back), "laugh" (hands on the belly, rocking back), "count" (thumbing
/// through the take, head down), "spray" (an arm out, sweeping a can over
/// a wall), "smash" (a two-fisted blow brought down from overhead),
/// "lookout" (arms folded, head turning up and down the street) and
/// "lounge" (slouched on one leg, hands at the hips).
pub fn add_menace_clips(model: &mut AnimatedModel) -> Result<(), String> {
    use std::f32::consts::TAU;
    let hip_l = || {
        [
            aim("upperarm_l", "lowerarm_l", 0.75, -0.55, -0.1),
            aim("lowerarm_l", "hand_l", -0.6, -0.1, 0.15),
        ]
    };
    let threaten = make_clip(model, "threaten", 1.6, |t| {
        // Two jabs a loop, leaning in.
        let k = (t * TAU * 2.0).sin().max(0.0);
        let mut aims = vec![
            aim("upperarm_r", "lowerarm_r", -0.25, -0.05 + 0.05 * k, 0.95),
            aim("lowerarm_r", "hand_r", -0.05, 0.12 - 0.08 * k, 1.0),
        ];
        aims.extend(hip_l());
        stand(
            aims,
            vec![
                ("spine_03", Vec3::X, 0.1 + 0.08 * k),
                ("head", Vec3::X, -0.12),
                ("head", Vec3::Z, 0.08 * (t * TAU).sin()),
            ],
        )
    })?;
    let shove = make_clip(model, "shove", 1.4, |t| {
        // A thrust at 0.15, held, drawn back for the next.
        let k = ease(if t < 0.15 {
            t / 0.15
        } else {
            1.0 - (t - 0.15) / 0.85
        });
        stand(
            vec![
                aim(
                    "upperarm_l",
                    "lowerarm_l",
                    0.2,
                    -0.35 + 0.3 * k,
                    0.55 + 0.4 * k,
                ),
                aim("lowerarm_l", "hand_l", 0.02, 0.15, 1.0),
                aim(
                    "upperarm_r",
                    "lowerarm_r",
                    -0.2,
                    -0.35 + 0.3 * k,
                    0.55 + 0.4 * k,
                ),
                aim("lowerarm_r", "hand_r", -0.02, 0.15, 1.0),
            ],
            vec![
                ("spine_03", Vec3::X, 0.05 + 0.18 * k),
                ("head", Vec3::X, -0.1),
            ],
        )
    })?;
    let grab = make_clip(model, "grab", 1.0, |t| {
        // Reach in by 0.35, yank back by 0.6, the prize held close.
        let reach = ease(t / 0.35);
        let yank = ease((t - 0.35) / 0.25);
        let up = Vec3::new(-0.2, -0.85, 0.2)
            .lerp(Vec3::new(-0.2, -0.35, 0.95), reach)
            .lerp(Vec3::new(-0.35, -0.8, -0.35), yank);
        let fore = Vec3::new(-0.05, -0.6, 0.6)
            .lerp(Vec3::new(-0.05, -0.15, 1.0), reach)
            .lerp(Vec3::new(0.2, 0.1, 0.95), yank);
        stand(
            vec![
                aim("upperarm_r", "lowerarm_r", up.x, up.y, up.z),
                aim("lowerarm_r", "hand_r", fore.x, fore.y, fore.z),
            ],
            vec![
                ("spine_03", Vec3::X, 0.18 * reach * (1.0 - yank)),
                ("spine_02", Vec3::Y, -0.25 * yank),
            ],
        )
    })?;
    let laugh = make_clip(model, "laugh", 1.2, |t| {
        let shake = (t * TAU * 6.0).sin();
        stand(
            vec![
                aim("upperarm_l", "lowerarm_l", 0.35, -0.85, 0.3),
                aim("lowerarm_l", "hand_l", -0.75, 0.05, 0.6),
                aim("upperarm_r", "lowerarm_r", -0.35, -0.85, 0.3),
                aim("lowerarm_r", "hand_r", 0.75, 0.05, 0.6),
            ],
            vec![
                ("spine_03", Vec3::X, -0.16 + 0.04 * shake),
                ("head", Vec3::X, -0.32 + 0.05 * shake),
            ],
        )
    })?;
    let count = make_clip(model, "count", 2.0, |t| {
        // The right thumb flicks the notes four times a loop.
        let flick = (t * TAU * 4.0).sin().max(0.0);
        stand(
            vec![
                aim("upperarm_l", "lowerarm_l", 0.22, -0.85, 0.4),
                aim("lowerarm_l", "hand_l", -0.3, 0.1, 1.0),
                aim("upperarm_r", "lowerarm_r", -0.22, -0.85, 0.4),
                aim("lowerarm_r", "hand_r", 0.3, 0.12 + 0.08 * flick, 1.0),
            ],
            vec![("head", Vec3::X, 0.38), ("spine_03", Vec3::X, 0.06)],
        )
    })?;
    let spray = make_clip(model, "spray", 2.4, |t| {
        // A zigzag over the wall: side to side twice, up and down thrice.
        let x = (t * TAU * 2.0).sin();
        let y = (t * TAU * 3.0).cos();
        let d = Vec3::new(-0.15 + 0.35 * x, 0.1 + 0.18 * y, 0.95);
        let mut aims = vec![
            aim("upperarm_r", "lowerarm_r", d.x - 0.1, d.y - 0.05, d.z),
            aim("lowerarm_r", "hand_r", d.x, d.y, d.z),
        ];
        aims.extend(hip_l());
        stand(
            aims,
            vec![("head", Vec3::Y, -0.25 * x), ("head", Vec3::X, -0.1 * y)],
        )
    })?;
    let smash = make_clip(model, "smash", 1.3, |t| {
        // Fists raised by 0.45, brought down at 0.55, back up slowly.
        let up = ease(t / 0.45) * (1.0 - ease((t - 0.45) / 0.1));
        let down = ease((t - 0.45) / 0.1) * (1.0 - ease((t - 0.6) / 0.4));
        let arm = |s: f32| {
            Vec3::new(0.2 * s, -0.9, 0.3)
                .lerp(Vec3::new(0.15 * s, 0.95, 0.25), up)
                .lerp(Vec3::new(0.08 * s, -0.45, 0.9), down)
        };
        let fore = |s: f32| {
            Vec3::new(0.05 * s, -0.6, 0.6)
                .lerp(Vec3::new(-0.1 * s, 0.9, 0.35), up)
                .lerp(Vec3::new(-0.15 * s, -0.6, 0.8), down)
        };
        let (l, r, fl, fr) = (arm(1.0), arm(-1.0), fore(1.0), fore(-1.0));
        stand(
            vec![
                aim("upperarm_l", "lowerarm_l", l.x, l.y, l.z),
                aim("lowerarm_l", "hand_l", fl.x, fl.y, fl.z),
                aim("upperarm_r", "lowerarm_r", r.x, r.y, r.z),
                aim("lowerarm_r", "hand_r", fr.x, fr.y, fr.z),
            ],
            vec![("spine_03", Vec3::X, -0.15 * up + 0.3 * down)],
        )
    })?;
    let folded = || {
        vec![
            aim("upperarm_l", "lowerarm_l", 0.3, -0.75, 0.4),
            aim("lowerarm_l", "hand_l", -0.92, 0.12, 0.3),
            aim("upperarm_r", "lowerarm_r", -0.3, -0.75, 0.42),
            aim("lowerarm_r", "hand_r", 0.92, 0.18, 0.26),
        ]
    };
    let lookout = make_clip(model, "lookout", 5.0, |t| {
        // Up the street, a look back, down it.
        let w = (t * TAU).sin();
        stand(
            folded(),
            vec![("head", Vec3::Y, 0.75 * w), ("spine_03", Vec3::Y, 0.2 * w)],
        )
    })?;
    let lounge = make_clip(model, "lounge", 4.0, |t| {
        let w = (t * TAU).sin();
        stand(
            vec![
                // Thumbs hooked in the belt, elbows out.
                aim("upperarm_l", "lowerarm_l", 0.45, -0.85, 0.0),
                aim("lowerarm_l", "hand_l", -0.45, -0.6, 0.45),
                aim("upperarm_r", "lowerarm_r", -0.45, -0.85, 0.0),
                aim("lowerarm_r", "hand_r", 0.45, -0.6, 0.45),
                // The weight on the right leg, the left knee bent.
                aim("thigh_l", "calf_l", 0.1, -1.0, 0.25),
                aim("calf_l", "foot_l", 0.08, -1.0, -0.2),
            ],
            vec![
                ("pelvis", Vec3::Z, 0.06),
                ("spine_03", Vec3::Z, -0.07),
                ("head", Vec3::Y, 0.3 * w),
                ("head", Vec3::X, -0.08),
            ],
        )
    })?;
    let clips = [
        threaten, shove, grab, laugh, count, spray, smash, lookout, lounge,
    ];
    model
        .clips
        .retain(|c| !clips.iter().any(|n| n.name == c.name));
    model.clips.extend(clips);
    Ok(())
}

/// A crime's victim's clips (see `crimeview`), for the townsfolk: "shout"
/// (pointing after the thief, a hand cupped at the mouth: "Stop, thief!")
/// and "shaken" (arms hugged round, head down, trembling).
pub fn add_victim_clips(model: &mut AnimatedModel) -> Result<(), String> {
    use std::f32::consts::TAU;
    let shout = make_clip(model, "shout", 1.5, |t| {
        let k = (t * TAU * 2.0).sin().max(0.0);
        stand(
            vec![
                aim("upperarm_r", "lowerarm_r", -0.2, 0.3 + 0.05 * k, 0.92),
                aim("lowerarm_r", "hand_r", -0.1, 0.35 + 0.05 * k, 0.95),
                aim("upperarm_l", "lowerarm_l", 0.55, -0.25, 0.65),
                aim("lowerarm_l", "hand_l", -0.6, 0.6, 0.45),
            ],
            vec![("spine_03", Vec3::X, 0.08 * k), ("head", Vec3::X, -0.1)],
        )
    })?;
    let shaken = make_clip(model, "shaken", 1.0, |t| {
        let w = (t * TAU * 5.0).sin() * 0.02;
        stand(
            vec![
                aim("upperarm_l", "lowerarm_l", 0.22, -0.8, 0.5 + w),
                aim("lowerarm_l", "hand_l", -0.95, 0.22, 0.2),
                aim("upperarm_r", "lowerarm_r", -0.22, -0.8, 0.52 - w),
                aim("lowerarm_r", "hand_r", 0.95, 0.26, 0.18),
            ],
            vec![("spine_03", Vec3::X, 0.12), ("head", Vec3::X, 0.32 + w)],
        )
    })?;
    model
        .clips
        .retain(|c| c.name != "shout" && c.name != "shaken");
    model.clips.extend([shout, shaken]);
    Ok(())
}

/// Smooth in over the first `rise` and out over the last `fall` of a
/// clip's 0..1 time: 0 at the ends, 1 in between.
fn envelope(t: f32, rise: f32, fall: f32) -> f32 {
    let k = (t / rise).min((1.0 - t) / fall).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// The sidekick's idle tricks (see [`crate::tricks`]), each laid over its
/// idle and played once: "wave" (up at its hero, the hand swinging over
/// its head), "hop" (two happy little hops, arms flung up), "look around"
/// (a hand at the brow, the head sweeping round), "polish" (buffing its
/// chest core, then a proud look up), "head tilt" (a curious tip one way,
/// then the other), "stretch" (arms up, up on its toes, a lean back).
/// The robot's "dance" is the packs' own.
pub fn add_sidekick_clips(model: &mut AnimatedModel) -> Result<(), String> {
    use std::f32::consts::{PI, TAU};
    let wave = make_clip(model, "wave", 2.4, |t| {
        let k = envelope(t, 0.18, 0.2);
        let w = (t * TAU * 3.0).sin() * k;
        let up = Vec3::new(-0.15, -1.0, 0.05).lerp(Vec3::new(-0.6, 0.75, 0.25), k);
        let fore = Vec3::new(-0.05, -1.0, 0.15).lerp(Vec3::new(-0.35 * w, 1.0, 0.25), k);
        Pose {
            aims: vec![
                aim("upperarm_r", "lowerarm_r", up.x, up.y, up.z),
                aim("lowerarm_r", "hand_r", fore.x, fore.y, fore.z),
            ],
            // Small, so it looks up to its hero; a happy sway.
            turns: vec![
                ("head", Vec3::X, -0.3 * k),
                ("head", Vec3::Z, 0.08 * w),
                ("spine_03", Vec3::Z, -0.05 * k),
            ],
            lift: 0.0,
            seated: false,
            lean: 1.0,
            lay: None,
        }
    })?;
    let hop = make_clip(model, "hop", 1.5, |t| {
        // A crouch, two hops (0.12..0.45 and 0.5..0.83), a settle.
        let hop_at = |a: f32, b: f32| {
            if (a..b).contains(&t) {
                ((t - a) / (b - a) * PI).sin()
            } else {
                0.0
            }
        };
        let air = hop_at(0.12, 0.45).max(hop_at(0.5, 0.83) * 0.8);
        let crouch = envelope(t, 0.1, 0.12) * (1.0 - air);
        let arms = envelope(t, 0.12, 0.2) * (0.35 + 0.65 * air);
        let ua = |side: f32| {
            Vec3::new(side * 0.3, -1.0, 0.1).lerp(Vec3::new(side * 0.7, 0.75, 0.2), arms)
        };
        let la = |side: f32| {
            Vec3::new(side * 0.1, -1.0, 0.25).lerp(Vec3::new(side * 0.45, 1.0, 0.3), arms)
        };
        let (l, r) = (ua(1.0), ua(-1.0));
        let (ll, rl) = (la(1.0), la(-1.0));
        Pose {
            aims: vec![
                aim("upperarm_l", "lowerarm_l", l.x, l.y, l.z),
                aim("lowerarm_l", "hand_l", ll.x, ll.y, ll.z),
                aim("upperarm_r", "lowerarm_r", r.x, r.y, r.z),
                aim("lowerarm_r", "hand_r", rl.x, rl.y, rl.z),
                // Feet tucked a little in the air.
                aim("thigh_l", "calf_l", 0.05, -1.0, 0.1 + 0.3 * air),
                aim("calf_l", "foot_l", 0.03, -1.0, -0.1 - 0.4 * air),
                aim("thigh_r", "calf_r", -0.05, -1.0, 0.1 + 0.3 * air),
                aim("calf_r", "foot_r", -0.03, -1.0, -0.1 - 0.4 * air),
            ],
            turns: vec![("head", Vec3::X, -0.2 * arms)],
            lift: 0.22 * air - 0.08 * crouch,
            seated: false,
            lean: 1.0,
            lay: None,
        }
    })?;
    let look = make_clip(model, "look around", 3.6, |t| {
        let k = envelope(t, 0.12, 0.15);
        // Left, a pause, right, a pause, back.
        let sweep = (t * TAU).sin();
        let sweep = sweep.signum() * sweep.abs().powf(0.5) * k;
        let up = Vec3::new(-0.15, -1.0, 0.05).lerp(Vec3::new(-0.55, 0.25, 0.75), k);
        let fore = Vec3::new(-0.05, -1.0, 0.15).lerp(Vec3::new(0.85, 0.35, 0.2), k);
        Pose {
            aims: vec![
                aim("upperarm_r", "lowerarm_r", up.x, up.y, up.z),
                aim("lowerarm_r", "hand_r", fore.x, fore.y, fore.z),
            ],
            turns: vec![
                ("spine_02", Vec3::Y, 0.25 * sweep),
                ("head", Vec3::Y, 0.55 * sweep),
                ("head", Vec3::X, -0.12 * k),
            ],
            lift: 0.0,
            seated: false,
            lean: 1.0,
            lay: None,
        }
    })?;
    let polish = make_clip(model, "polish", 2.8, |t| {
        let k = envelope(t, 0.12, 0.15);
        // Rubbing circles on the chest until 0.7, then a proud look up.
        let rub = if t < 0.72 { 1.0 } else { 0.0 };
        let c = (t * TAU * 5.0).sin() * 0.12 * rub;
        let s = (t * TAU * 5.0).cos() * 0.1 * rub;
        let up = Vec3::new(-0.15, -1.0, 0.05).lerp(Vec3::new(-0.35, -0.55, 0.8), k);
        let fore = Vec3::new(-0.05, -1.0, 0.15).lerp(Vec3::new(0.95, 0.25 + s, 0.25 + c), k);
        let proud = envelope(((t - 0.72) / 0.28).clamp(0.0, 1.0), 0.3, 0.3);
        Pose {
            aims: vec![
                aim("upperarm_r", "lowerarm_r", up.x, up.y, up.z),
                aim("lowerarm_r", "hand_r", fore.x, fore.y, fore.z),
                // The other fist on the hip.
                aim(
                    "upperarm_l",
                    "lowerarm_l",
                    0.8 * k,
                    -0.55 - 0.45 * (1.0 - k),
                    -0.2 * k,
                ),
                aim("lowerarm_l", "hand_l", -0.5 * k, -0.8, -0.12 * k),
            ],
            turns: vec![
                ("head", Vec3::X, 0.4 * k * rub - 0.3 * proud),
                ("spine_03", Vec3::X, -0.1 * proud),
            ],
            lift: 0.0,
            seated: false,
            lean: 1.0,
            lay: None,
        }
    })?;
    let tilt = make_clip(model, "head tilt", 2.0, |t| {
        // One way, a beat, the other way, like a puppy hearing its name.
        let one = envelope((t / 0.5).clamp(0.0, 1.0), 0.3, 0.3);
        let two = envelope(((t - 0.45) / 0.55).clamp(0.0, 1.0), 0.3, 0.3);
        Pose {
            aims: Vec::new(),
            turns: vec![
                ("spine_03", Vec3::X, 0.08 * (one + two)),
                ("head", Vec3::Z, 0.42 * one - 0.38 * two),
                ("head", Vec3::X, -0.1 * (one + two)),
            ],
            lift: 0.0,
            seated: false,
            lean: 1.0,
            lay: None,
        }
    })?;
    let stretch = make_clip(model, "stretch", 2.6, |t| {
        let k = envelope(t, 0.3, 0.3);
        let w = (t * TAU).sin() * 0.05 * k;
        let ua = |side: f32| {
            Vec3::new(side * 0.3, -1.0, 0.1).lerp(Vec3::new(side * 0.25, 1.0, -0.05), k)
        };
        let la = |side: f32| {
            Vec3::new(side * 0.1, -1.0, 0.25).lerp(Vec3::new(side * 0.05, 1.0, -0.1), k)
        };
        let (l, r) = (ua(1.0), ua(-1.0));
        let (ll, rl) = (la(1.0), la(-1.0));
        Pose {
            aims: vec![
                aim("upperarm_l", "lowerarm_l", l.x, l.y, l.z),
                aim("lowerarm_l", "hand_l", ll.x, ll.y, ll.z),
                aim("upperarm_r", "lowerarm_r", r.x, r.y, r.z),
                aim("lowerarm_r", "hand_r", rl.x, rl.y, rl.z),
                // Up on its toes.
                aim("foot_l", "ball_l", 0.0, -0.3 - 0.6 * k, 1.0),
                aim("foot_r", "ball_r", 0.0, -0.3 - 0.6 * k, 1.0),
            ],
            turns: vec![
                ("spine_03", Vec3::X, -0.18 * k),
                ("spine_02", Vec3::Z, w),
                ("head", Vec3::X, -0.15 * k),
            ],
            lift: 0.04 * k,
            seated: false,
            lean: 1.0,
            lay: None,
        }
    })?;
    let made = [wave, hop, look, polish, tilt, stretch];
    model
        .clips
        .retain(|c| !made.iter().any(|m| m.name == c.name));
    model.clips.extend(made);
    Ok(())
}

/// Adds "cuffed": hands bound behind the back in energy cuffs, legs
/// dangling, a slow sway, for a villain hanging from a police drone.
pub fn add_cuffed_clip(model: &mut AnimatedModel) -> Result<(), String> {
    let cuffed = make_clip(model, "cuffed", 3.0, |t| {
        let w = (t * std::f32::consts::TAU).sin();
        Pose {
            aims: vec![
                aim("upperarm_l", "lowerarm_l", 0.18, -0.85, -0.45),
                aim("lowerarm_l", "hand_l", -0.6, -0.3, -0.5),
                aim("upperarm_r", "lowerarm_r", -0.18, -0.85, -0.45),
                aim("lowerarm_r", "hand_r", 0.6, -0.3, -0.5),
                aim("thigh_l", "calf_l", 0.05, -1.0, 0.1 + 0.08 * w),
                aim("calf_l", "foot_l", 0.03, -1.0, -0.2 + 0.05 * w),
                aim("thigh_r", "calf_r", -0.05, -1.0, 0.05 - 0.08 * w),
                aim("calf_r", "foot_r", -0.03, -1.0, -0.25 - 0.05 * w),
                aim("foot_l", "ball_l", 0.0, -1.0, 0.5),
                aim("foot_r", "ball_r", 0.0, -1.0, 0.5),
            ],
            // Head hung low.
            turns: vec![("head", Vec3::X, 0.35)],
            lift: 0.0,
            seated: false,
            lean: 1.0,
            lay: None,
        }
    })?;
    model.clips.retain(|c| c.name != "cuffed");
    model.clips.push(cuffed);
    Ok(())
}

/// Adds "hands up": someone being robbed, hands raised beside the head,
/// shoulders hunched, leaning away, trembling a little.
pub fn add_hands_up_clip(model: &mut AnimatedModel) -> Result<(), String> {
    let up = make_clip(model, "hands up", 1.6, |t| {
        let w = (t * std::f32::consts::TAU * 3.0).sin() * 0.03;
        Pose {
            aims: vec![
                // Upper arms out and up, forearms straight up, palms out.
                aim("upperarm_l", "lowerarm_l", 0.95, 0.1 + w, 0.2),
                aim("lowerarm_l", "hand_l", 0.1, 1.0, 0.15 + w),
                aim("upperarm_r", "lowerarm_r", -0.95, 0.1 - w, 0.2),
                aim("lowerarm_r", "hand_r", -0.1, 1.0, 0.15 - w),
                // Knees a little bent, one foot back.
                aim("thigh_l", "calf_l", 0.08, -1.0, 0.08),
                aim("calf_l", "foot_l", 0.06, -1.0, -0.1),
                aim("thigh_r", "calf_r", -0.08, -1.0, -0.12),
                aim("calf_r", "foot_r", -0.06, -1.0, -0.2),
            ],
            // Leaning back from the muggers, head turned half away.
            turns: vec![("spine_03", Vec3::X, -0.12), ("head", Vec3::Y, 0.35)],
            lift: -0.04,
            seated: false,
            lean: 1.0,
            lay: None,
        }
    })?;
    model.clips.retain(|c| c.name != "hands up");
    model.clips.push(up);
    Ok(())
}

/// The seated clips, "drive" (hands on the wheel) and "ride" (hands in the
/// lap), for people in cars. Their hips are held still at the model's
/// origin, so a rider is placed by its hip point on the seat (see
/// [`crate::carmesh::seats`]); thighs and shins run forward, the back
/// leans into the backrest. Only the head and the hands
/// move a little.
pub fn add_seated_clips(model: &mut AnimatedModel) -> Result<(), String> {
    // Short loops: each is baked for every look's crowd, and a sitter
    // hardly moves.
    let legs = || {
        vec![
            // Knees a little apart, thighs along the cushion.
            aim("thigh_l", "calf_l", 0.12, 0.02, 1.0),
            aim("thigh_r", "calf_r", -0.12, 0.02, 1.0),
            // Shins stretched out forward to the pedals, low cars' way
            // (a hover car's floor is a hand under the seat).
            aim("calf_l", "foot_l", 0.03, -0.15, 0.99),
            aim("calf_r", "foot_r", -0.03, -0.14, 0.99),
            aim("foot_l", "ball_l", 0.06, -0.15, 1.0),
            aim("foot_r", "ball_r", -0.06, -0.15, 1.0),
        ]
    };
    let drive = make_clip(model, "drive", 3.0, |t| {
        let w = (t * std::f32::consts::TAU).sin();
        let mut aims = legs();
        aims.extend([
            // Forearms out to the wheel at ten to two.
            aim("upperarm_l", "lowerarm_l", 0.1, -0.62, 0.78),
            aim("lowerarm_l", "hand_l", -0.22, 0.12 + 0.02 * w, 1.0),
            aim("upperarm_r", "lowerarm_r", -0.1, -0.62, 0.78),
            aim("lowerarm_r", "hand_r", 0.22, 0.12 - 0.02 * w, 1.0),
        ]);
        Pose {
            aims,
            turns: vec![("head", Vec3::Y, 0.06 * w)],
            lift: 0.0,
            seated: true,
            lean: 1.0,
            lay: None,
        }
    })?;
    let ride = make_clip(model, "ride", 3.0, |t| {
        let w = (t * std::f32::consts::TAU).sin();
        let mut aims = legs();
        aims.extend([
            // Hands resting on the thighs.
            aim("upperarm_l", "lowerarm_l", 0.14, -0.92, 0.32),
            aim("lowerarm_l", "hand_l", -0.04, -0.42, 1.0),
            aim("upperarm_r", "lowerarm_r", -0.14, -0.92, 0.32),
            aim("lowerarm_r", "hand_r", 0.04, -0.42, 1.0),
        ]);
        Pose {
            aims,
            // Watching the street go by.
            turns: vec![("head", Vec3::Y, 0.14 * w)],
            lift: 0.0,
            seated: true,
            lean: 1.0,
            lay: None,
        }
    })?;
    model
        .clips
        .retain(|c| c.name != "drive" && c.name != "ride");
    model.clips.push(drive);
    model.clips.push(ride);
    Ok(())
}

/// The clips for people indoors (see `hw_core::Act`), each short and made
/// to loop. Standing ones are laid over "idle". The sitting ones hold the
/// hips still at the model's origin like the car seats' (so a sitter is
/// placed by the hip point on the seat), thighs along the cushion, shins
/// down, and sit upright at a desk and leaning back on a sofa.
pub fn add_indoor_clips(model: &mut AnimatedModel) -> Result<(), String> {
    use std::f32::consts::TAU;
    let sin = |t: f32, n: f32| (t * TAU * n).sin();
    // A bump that rises and falls once over the loop and rests between.
    let bump = |t: f32, from: f32, to: f32| {
        let x = ((t - from) / (to - from)).clamp(0.0, 1.0);
        (x * std::f32::consts::PI).sin()
    };
    // The legs of a sitter on a chair: thighs forward, shins down.
    let chair = || {
        vec![
            aim("thigh_l", "calf_l", 0.1, 0.0, 1.0),
            aim("thigh_r", "calf_r", -0.1, 0.0, 1.0),
            aim("calf_l", "foot_l", 0.03, -1.0, 0.12),
            aim("calf_r", "foot_r", -0.03, -1.0, 0.12),
            aim("foot_l", "ball_l", 0.0, -0.3, 1.0),
            aim("foot_r", "ball_r", 0.0, -0.3, 1.0),
        ]
    };
    let sit = |aims: Vec<Aim>, turns: Vec<(&'static str, Vec3, f32)>, lean: f32| {
        let mut all = chair();
        all.extend(aims);
        Pose {
            aims: all,
            turns,
            lift: 0.0,
            seated: true,
            lean,
            lay: None,
        }
    };
    let stand = |aims: Vec<Aim>, turns: Vec<(&'static str, Vec3, f32)>| Pose {
        aims,
        turns,
        lift: 0.0,
        seated: false,
        lean: 1.0,
        lay: None,
    };
    let clips = vec![
        // Typing: hands on the keys, eyes on the screen.
        make_clip(model, "type", 2.0, |t| {
            let f = sin(t, 6.0) * 0.05;
            sit(
                vec![
                    aim("upperarm_l", "lowerarm_l", 0.3, -0.8, 0.45),
                    aim("lowerarm_l", "hand_l", -0.12, -0.3 + f, 1.0),
                    aim("upperarm_r", "lowerarm_r", -0.3, -0.8, 0.45),
                    aim("lowerarm_r", "hand_r", 0.12, -0.3 - f, 1.0),
                ],
                vec![
                    ("spine_03", Vec3::X, 0.1),
                    ("head", Vec3::X, 0.3),
                    ("head", Vec3::Y, 0.08 * sin(t, 1.0)),
                ],
                0.15,
            )
        })?,
        // Writing: the right hand moves across a page, the left holds it.
        make_clip(model, "write", 2.4, |t| {
            let w = sin(t, 3.0);
            sit(
                vec![
                    aim("upperarm_l", "lowerarm_l", 0.35, -0.8, 0.4),
                    aim("lowerarm_l", "hand_l", 0.05, -0.45, 1.0),
                    aim("upperarm_r", "lowerarm_r", -0.3, -0.8, 0.45),
                    aim("lowerarm_r", "hand_r", 0.05 + 0.18 * w, -0.5, 1.0),
                ],
                vec![
                    ("spine_03", Vec3::X, 0.16),
                    ("head", Vec3::X, 0.42),
                    ("head", Vec3::Y, 0.06 * sin(t, 1.0)),
                ],
                0.1,
            )
        })?,
        // Reading, sitting: a book held up before the chest.
        make_clip(model, "sit read", 3.0, |t| {
            sit(
                vec![
                    aim("upperarm_l", "lowerarm_l", 0.3, -0.9, 0.25),
                    aim("lowerarm_l", "hand_l", -0.35, 0.55, 1.0),
                    aim("upperarm_r", "lowerarm_r", -0.3, -0.9, 0.25),
                    aim("lowerarm_r", "hand_r", 0.35, 0.55, 1.0),
                ],
                vec![
                    ("head", Vec3::X, 0.38),
                    ("head", Vec3::Y, 0.1 * sin(t, 1.0) * bump(t, 0.3, 0.7)),
                ],
                0.5,
            )
        })?,
        // A cup (or a fork) to the mouth now and then.
        make_clip(model, "sit sip", 5.0, |t| {
            let k = bump(t, 0.2, 0.7);
            sit(
                vec![
                    aim("upperarm_l", "lowerarm_l", 0.3, -0.95, 0.2),
                    aim("lowerarm_l", "hand_l", -0.1, -0.5, 1.0),
                    aim("upperarm_r", "lowerarm_r", -0.3, -0.9 + 0.5 * k, 0.3),
                    aim(
                        "lowerarm_r",
                        "hand_r",
                        0.1 + 0.4 * k,
                        -0.3 + 1.2 * k,
                        1.0 - 0.7 * k,
                    ),
                ],
                vec![
                    ("head", Vec3::X, 0.1 - 0.1 * k),
                    ("head", Vec3::Y, 0.12 * sin(t, 1.0)),
                ],
                0.6,
            )
        })?,
        // Leaning back, hands in the lap, looking about.
        make_clip(model, "sit relax", 6.0, |t| {
            let w = sin(t, 1.0);
            sit(
                vec![
                    aim("upperarm_l", "lowerarm_l", 0.14, -0.92, 0.32),
                    aim("lowerarm_l", "hand_l", -0.04, -0.42, 1.0),
                    aim("upperarm_r", "lowerarm_r", -0.14, -0.92, 0.32),
                    aim("lowerarm_r", "hand_r", 0.04, -0.42, 1.0),
                ],
                vec![
                    ("head", Vec3::Y, 0.35 * w),
                    ("head", Vec3::X, 0.05 * sin(t, 2.0)),
                ],
                1.0,
            )
        })?,
        // Talking, sitting: a hand speaking, a nod.
        make_clip(model, "sit talk", 4.0, |t| {
            let g = bump(t, 0.1, 0.5) + bump(t, 0.6, 0.9) * 0.7;
            sit(
                vec![
                    aim("upperarm_l", "lowerarm_l", 0.2, -0.95, 0.2),
                    aim("lowerarm_l", "hand_l", -0.05, -0.5, 1.0),
                    aim("upperarm_r", "lowerarm_r", -0.4, -0.8 + 0.4 * g, 0.4),
                    aim("lowerarm_r", "hand_r", 0.15 - 0.3 * g, 0.1 + 0.5 * g, 1.0),
                ],
                vec![
                    ("head", Vec3::X, -0.05 + 0.1 * sin(t, 2.0)),
                    ("head", Vec3::Y, 0.2 * sin(t, 1.0)),
                ],
                0.4,
            )
        })?,
        // Reading, standing: a book or papers held up.
        make_clip(model, "read", 3.0, |t| {
            stand(
                vec![
                    aim("upperarm_l", "lowerarm_l", 0.3, -0.9, 0.2),
                    aim("lowerarm_l", "hand_l", -0.35, 0.45, 1.0),
                    aim("upperarm_r", "lowerarm_r", -0.3, -0.9, 0.2),
                    aim("lowerarm_r", "hand_r", 0.35, 0.45, 1.0),
                ],
                vec![
                    ("head", Vec3::X, 0.4),
                    ("head", Vec3::Y, 0.1 * sin(t, 1.0) * bump(t, 0.3, 0.7)),
                ],
            )
        })?,
        // Looking over a shelf: a hand reaches out, the head scans.
        make_clip(model, "browse", 4.0, |t| {
            let k = bump(t, 0.35, 0.75);
            stand(
                vec![
                    aim(
                        "upperarm_r",
                        "lowerarm_r",
                        -0.3,
                        -0.7 + 0.3 * k,
                        0.5 + 0.5 * k,
                    ),
                    aim("lowerarm_r", "hand_r", -0.1, 0.1 * k, 1.0),
                    aim("upperarm_l", "lowerarm_l", 0.3, -0.95, 0.15),
                    aim("lowerarm_l", "hand_l", 0.05, -0.8, 0.5),
                ],
                vec![
                    ("spine_03", Vec3::X, 0.06 + 0.06 * k),
                    ("head", Vec3::Y, 0.45 * sin(t, 1.0)),
                    ("head", Vec3::X, 0.08),
                ],
            )
        })?,
        // Stirring a pot: the right hand goes round, the left steadies.
        make_clip(model, "cook", 2.0, |t| {
            let a = t * TAU * 2.0;
            stand(
                vec![
                    aim("upperarm_r", "lowerarm_r", -0.3, -0.75, 0.45),
                    aim(
                        "lowerarm_r",
                        "hand_r",
                        0.1 + 0.2 * a.cos(),
                        -0.55,
                        1.0 + 0.2 * a.sin(),
                    ),
                    aim("upperarm_l", "lowerarm_l", 0.3, -0.85, 0.35),
                    aim("lowerarm_l", "hand_l", -0.1, -0.5, 1.0),
                ],
                vec![("spine_03", Vec3::X, 0.1), ("head", Vec3::X, 0.38)],
            )
        })?,
        // Wiping a surface: the right arm sweeps side to side, leaning in.
        make_clip(model, "wipe", 1.6, |t| {
            let w = sin(t, 2.0);
            stand(
                vec![
                    aim("upperarm_r", "lowerarm_r", -0.4, -0.7, 0.5),
                    aim("lowerarm_r", "hand_r", 0.15 - 0.55 * w, -0.5, 1.0),
                    aim("upperarm_l", "lowerarm_l", 0.3, -0.9, 0.2),
                    aim("lowerarm_l", "hand_l", 0.0, -0.6, 0.8),
                ],
                vec![
                    ("spine_03", Vec3::X, 0.16),
                    ("head", Vec3::X, 0.3),
                    ("spine_03", Vec3::Y, 0.12 * w),
                ],
            )
        })?,
        // Working with the hands at a bench or a machine.
        make_clip(model, "tinker", 2.4, |t| {
            let a = sin(t, 3.0);
            let b = sin(t + 0.3, 2.0);
            stand(
                vec![
                    aim("upperarm_l", "lowerarm_l", 0.3, -0.8, 0.45),
                    aim("lowerarm_l", "hand_l", -0.25 + 0.1 * a, -0.5, 1.0),
                    aim("upperarm_r", "lowerarm_r", -0.3, -0.8, 0.45),
                    aim("lowerarm_r", "hand_r", 0.25 - 0.1 * b, -0.5, 1.0),
                ],
                vec![
                    ("spine_03", Vec3::X, 0.12),
                    ("head", Vec3::X, 0.4),
                    ("head", Vec3::Y, 0.1 * a),
                ],
            )
        })?,
        // Serving: hands over the counter, a handing-over now and then, a
        // nod.
        make_clip(model, "serve", 4.0, |t| {
            let k = bump(t, 0.5, 0.8);
            stand(
                vec![
                    aim("upperarm_l", "lowerarm_l", 0.3, -0.8, 0.45),
                    aim("lowerarm_l", "hand_l", -0.15, -0.5, 1.0),
                    aim(
                        "upperarm_r",
                        "lowerarm_r",
                        -0.3,
                        -0.75 + 0.25 * k,
                        0.5 + 0.3 * k,
                    ),
                    aim("lowerarm_r", "hand_r", 0.1 - 0.2 * k, -0.4 + 0.3 * k, 1.0),
                ],
                vec![
                    ("head", Vec3::X, 0.12 + 0.1 * sin(t, 2.0)),
                    ("head", Vec3::Y, 0.12 * sin(t, 1.0)),
                ],
            )
        })?,
        // Looking round an exhibit, hands behind the back.
        make_clip(model, "admire", 6.0, |t| {
            stand(
                vec![
                    aim("upperarm_l", "lowerarm_l", 0.35, -0.9, -0.25),
                    aim("lowerarm_l", "hand_l", -0.6, -0.2, -0.8),
                    aim("upperarm_r", "lowerarm_r", -0.35, -0.9, -0.25),
                    aim("lowerarm_r", "hand_r", 0.6, -0.2, -0.8),
                ],
                vec![
                    ("head", Vec3::X, -0.2 + 0.1 * sin(t, 2.0)),
                    ("head", Vec3::Y, 0.5 * sin(t, 1.0)),
                ],
            )
        })?,
    ];
    let names: Vec<String> = clips.iter().map(|c| c.name.clone()).collect();
    model.clips.retain(|c| !names.contains(&c.name));
    model.clips.extend(clips);
    Ok(())
}

/// The rescue clips for townsfolk: "wave" (trapped, an arm up waving for
/// help), "beckon" (the medic waving the hero over), "lie" (hurt, on
/// their back on the ground; the model's origin is the ground under the
/// hips, the head towards -Z) and "carried" (in a hero's arms: tipped back,
/// knees over one arm, an arm hanging; the hips at the origin, the legs
/// towards +Z), and "thanks" (a hand on the heart and a wave, for their
/// hero).
pub fn add_rescue_clips(model: &mut AnimatedModel) -> Result<(), String> {
    use std::f32::consts::TAU;
    let wave = make_clip(model, "wave", 1.2, |t| {
        // Two waves a loop, side to side over the head.
        let w = (t * TAU * 2.0).sin();
        Pose {
            aims: vec![
                aim("upperarm_r", "lowerarm_r", -0.35, 0.95, 0.12),
                aim("lowerarm_r", "hand_r", -0.12 - 0.5 * w, 1.0, 0.08),
                // The other hand held out, pleading.
                aim("upperarm_l", "lowerarm_l", 0.45, -0.35, 0.6),
                aim("lowerarm_l", "hand_l", 0.15, 0.25, 1.0),
            ],
            turns: vec![("head", Vec3::X, -0.12), ("head", Vec3::Y, 0.1 * w)],
            lift: 0.0,
            seated: false,
            lean: 1.0,
            lay: None,
        }
    })?;
    let beckon = make_clip(model, "beckon", 1.2, |t| {
        // "Over here!": the forearm swings up and back towards the chest.
        let k = 0.5 + 0.5 * (t * TAU * 2.0).sin();
        Pose {
            aims: vec![
                aim("upperarm_r", "lowerarm_r", -0.6, 0.05, 0.8),
                aim("lowerarm_r", "hand_r", -0.15, 0.8, 0.5 - 0.9 * k),
            ],
            turns: vec![("head", Vec3::Y, -0.15)],
            lift: 0.0,
            seated: false,
            lean: 1.0,
            lay: None,
        }
    })?;
    let lie = make_clip(model, "lie", 2.0, |t| {
        let w = (t * TAU).sin();
        Pose {
            aims: vec![
                // Arms along the sides, a little out; one knee drawn up.
                aim("upperarm_l", "lowerarm_l", 0.3, -1.0, 0.0),
                aim("lowerarm_l", "hand_l", 0.25, -1.0, 0.12),
                aim("upperarm_r", "lowerarm_r", -0.3, -1.0, 0.0),
                aim("lowerarm_r", "hand_r", -0.2, -1.0, 0.2),
                aim("thigh_l", "calf_l", 0.1, -1.0, 0.0),
                aim("calf_l", "foot_l", 0.08, -1.0, 0.0),
                aim("thigh_r", "calf_r", -0.08, -1.0, 0.45),
                aim("calf_r", "foot_r", -0.05, -1.0, -0.4),
            ],
            // On the back (tipped back a quarter turn about the hips), the
            // head rolled to one side, moving a little.
            turns: vec![
                ("pelvis", Vec3::X, -std::f32::consts::FRAC_PI_2),
                ("head", Vec3::Z, 0.45 + 0.05 * w),
            ],
            lift: 0.0,
            seated: false,
            lean: 1.0,
            lay: Some(0.13),
        }
    })?;
    let carried = make_clip(model, "carried", 2.0, |t| {
        // Swaying with the hero's steps.
        let w = (t * TAU).sin();
        // Cradled in both arms (see `add_carry_clips`): tipped back about
        // the hips so the thighs rise over the hero's arm and the shins
        // hang, the back curled up so the head rests by the hero's
        // shoulder, turned to them. The arm on the hero's side reaches
        // round their neck, the other hangs. Aims come first and the turns
        // carry them along, so each is aimed in the body as it will be.
        let hips = -1.25;
        let curl = 0.1;
        let arms = Quat::from_axis_angle(Vec3::X, -(hips + curl));
        let arm = |bone, child, d: Vec3| Aim {
            bone,
            child,
            dir: arms * d,
        };
        Pose {
            aims: vec![
                aim("thigh_l", "calf_l", 0.1, -0.78, 0.63),
                aim("thigh_r", "calf_r", -0.06, -0.78, 0.63),
                aim("calf_l", "foot_l", 0.05, -0.46, -0.9 + 0.05 * w),
                aim("calf_r", "foot_r", -0.03, -0.46, -0.9 - 0.05 * w),
                // Round the hero's neck (the hero is on the left, +x).
                arm("upperarm_l", "lowerarm_l", Vec3::new(0.7, 0.3, 0.35)),
                arm("lowerarm_l", "hand_l", Vec3::new(0.5, -0.05, 0.85)),
                // Limp, swinging a little.
                arm(
                    "upperarm_r",
                    "lowerarm_r",
                    Vec3::new(-0.25, -1.0, 0.1 + 0.08 * w),
                ),
                arm(
                    "lowerarm_r",
                    "hand_r",
                    Vec3::new(-0.1, -1.0, 0.25 + 0.1 * w),
                ),
            ],
            turns: vec![
                ("pelvis", Vec3::X, hips),
                ("spine_01", Vec3::X, curl),
                ("neck_01", Vec3::X, 0.05),
                ("head", Vec3::Z, -0.45),
                ("head", Vec3::X, -0.05 - 0.04 * w),
            ],
            lift: 0.0,
            seated: false,
            lean: 1.0,
            lay: Some(0.0),
        }
    })?;
    let thanks = make_clip(model, "thanks", 1.4, |t| {
        // A hand on the heart, the other raised in a happy little wave,
        // a small bow of the head and shoulders.
        let w = (t * TAU * 2.0).sin();
        Pose {
            aims: vec![
                aim("upperarm_r", "lowerarm_r", -0.25, -0.75, 0.45),
                aim("lowerarm_r", "hand_r", 0.75, 0.45, 0.35),
                aim("upperarm_l", "lowerarm_l", 0.55, 0.35, 0.45),
                aim("lowerarm_l", "hand_l", 0.15 + 0.35 * w, 1.0, 0.2),
            ],
            turns: vec![("spine_03", Vec3::X, 0.12), ("head", Vec3::X, 0.1)],
            lift: 0.0,
            seated: false,
            lean: 1.0,
            lay: None,
        }
    })?;
    let trapped = make_clip(model, "trapped", 3.0, |t| {
        // Half lying, legs pinned (the game puts them under the wreck or the
        // rubble), up on the right elbow. Twice a loop they heave up and tug
        // at the stuck knee with the left hand, then sink back, the head
        // tipped back in pain and the left hand pushing at what holds them.
        let x = (t * 2.0).rem_euclid(1.0);
        // Quick in, slow out: a strain, then giving up.
        let k = if x < 0.25 {
            (x / 0.25 * std::f32::consts::FRAC_PI_2).sin()
        } else {
            (1.0 - (x - 0.25) / 0.75).max(0.0).powi(2)
        };
        let shake = (t * TAU * 22.0).sin() * k;
        // The whole body tips back about the hips, the back curls up on a
        // heave. Aims come first and the turns carry them along, so each is
        // aimed in the body as it will be tipped.
        let hips = -0.85;
        let back = 0.1 + 0.35 * k;
        let legs = Quat::from_axis_angle(Vec3::X, -hips);
        let arms = Quat::from_axis_angle(Vec3::X, -(hips + back));
        let leg = |bone, child, d: Vec3| Aim {
            bone,
            child,
            dir: legs * d,
        };
        let arm = |bone, child, d: Vec3| Aim {
            bone,
            child,
            dir: arms * d,
        };
        Pose {
            aims: vec![
                // Straight out along the ground, a little apart.
                leg("thigh_l", "calf_l", Vec3::new(0.12, -0.12, 1.0)),
                leg("calf_l", "foot_l", Vec3::new(0.08, -0.05, 1.0)),
                leg("thigh_r", "calf_r", Vec3::new(-0.14, -0.1, 1.0)),
                leg("calf_r", "foot_r", Vec3::new(-0.1, -0.05, 1.0)),
                // Up on the right elbow, the forearm flat behind.
                arm("upperarm_r", "lowerarm_r", Vec3::new(-0.35, -0.9, -0.25)),
                arm("lowerarm_r", "hand_r", Vec3::new(-0.2, -0.1, -1.0)),
                // The left hand pushes at what holds the legs, then grabs
                // the knee on a heave.
                arm(
                    "upperarm_l",
                    "lowerarm_l",
                    Vec3::new(0.3, 0.1 - 0.5 * k, 1.0),
                ),
                arm(
                    "lowerarm_l",
                    "hand_l",
                    Vec3::new(0.05, 0.25 - 0.75 * k + 0.05 * shake, 1.0),
                ),
            ],
            turns: vec![
                ("pelvis", Vec3::X, hips),
                ("spine_01", Vec3::X, back),
                ("spine_02", Vec3::Y, 0.15 * k + 0.03 * shake),
                ("head", Vec3::X, -0.35 + 0.75 * k),
                ("head", Vec3::Y, 0.3 * (1.0 - k) * (t * TAU).sin()),
            ],
            lift: 0.0,
            seated: false,
            lean: 1.0,
            lay: Some(0.13),
        }
    })?;
    let names = ["wave", "beckon", "lie", "carried", "thanks", "trapped"];
    model.clips.retain(|c| !names.contains(&c.name.as_str()));
    model
        .clips
        .extend([wave, beckon, lie, carried, thanks, trapped]);
    Ok(())
}

/// Clips for watching the street acts (see `streetview`), for everyone
/// in town: "clap" (hands meeting in front of the chest) and "look up"
/// (head back, a hand shading the eyes: at the stars, or a saucer).
pub fn add_audience_clips(model: &mut AnimatedModel) -> Result<(), String> {
    use std::f32::consts::TAU;
    let clap = make_clip(model, "clap", 1.2, |t| {
        // Three claps a loop: the hands swing apart and meet.
        let k = 0.5 + 0.5 * (t * TAU * 3.0).cos();
        let open = 0.12 + 0.3 * k;
        Pose {
            aims: vec![
                aim("upperarm_l", "lowerarm_l", 0.3, -0.75, 0.55),
                aim("lowerarm_l", "hand_l", -0.35 + open, 0.35, 1.0),
                aim("upperarm_r", "lowerarm_r", -0.3, -0.75, 0.55),
                aim("lowerarm_r", "hand_r", 0.35 - open, 0.35, 1.0),
            ],
            turns: vec![("head", Vec3::X, -0.05)],
            lift: 0.0,
            seated: false,
            lean: 1.0,
            lay: None,
        }
    })?;
    let look_up = make_clip(model, "look up", 4.0, |t| {
        let w = (t * TAU).sin();
        Pose {
            aims: vec![
                // The right hand at the brow, shading the eyes.
                aim("upperarm_r", "lowerarm_r", -0.55, 0.25, 0.75),
                aim("lowerarm_r", "hand_r", 0.85, 0.35, 0.2),
            ],
            turns: vec![
                ("spine_03", Vec3::X, -0.1),
                ("head", Vec3::X, -0.45),
                ("head", Vec3::Y, 0.25 * w),
            ],
            lift: 0.0,
            seated: false,
            lean: 1.0,
            lay: None,
        }
    })?;
    let names = ["clap", "look up"];
    model.clips.retain(|c| !names.contains(&c.name.as_str()));
    model.clips.extend([clap, look_up]);
    Ok(())
}

/// What townsfolk do when a hero they know comes by (see `fameview`):
/// "cheer" (both arms thrown up, bouncing on the toes) and "autograph" (a
/// little book held out in the left hand, the right waving a pencil over
/// it, up on the toes to be seen). They wave and clap with the clips they
/// have already.
pub fn add_fan_clips(model: &mut AnimatedModel) -> Result<(), String> {
    use std::f32::consts::TAU;
    let cheer = make_clip(model, "cheer", 1.0, |t| {
        // Two bounces a loop; the fists pump up as the heels leave the
        // ground.
        let k = (t * TAU * 2.0).sin();
        let up = 0.5 + 0.5 * k;
        Pose {
            aims: vec![
                aim("upperarm_l", "lowerarm_l", 0.5 - 0.1 * up, 0.85, 0.12),
                aim("lowerarm_l", "hand_l", 0.22 - 0.12 * up, 1.0, 0.05),
                aim("upperarm_r", "lowerarm_r", -0.5 + 0.1 * up, 0.85, 0.12),
                aim("lowerarm_r", "hand_r", -0.22 + 0.12 * up, 1.0, 0.05),
            ],
            turns: vec![
                ("spine_03", Vec3::X, -0.08 - 0.03 * up),
                ("head", Vec3::X, -0.16),
            ],
            lift: 0.035 * up,
            seated: false,
            lean: 1.0,
            lay: None,
        }
    })?;
    let autograph = make_clip(model, "autograph", 1.6, |t| {
        // The pencil wags; the book is pushed out a little, hopefully.
        let w = (t * TAU * 2.0).sin();
        let push = 0.5 + 0.5 * (t * TAU).sin();
        Pose {
            aims: vec![
                // The book, held out flat at the chest.
                aim("upperarm_l", "lowerarm_l", 0.22, -0.5, 0.75 + 0.1 * push),
                aim("lowerarm_l", "hand_l", -0.12, 0.28, 1.0),
                // The pencil, up by the shoulder.
                aim("upperarm_r", "lowerarm_r", -0.4, -0.45, 0.6),
                aim("lowerarm_r", "hand_r", -0.05 + 0.14 * w, 0.95, 0.3),
            ],
            turns: vec![
                ("spine_03", Vec3::X, 0.05),
                ("head", Vec3::X, -0.14),
                ("head", Vec3::Z, 0.06 * w),
            ],
            lift: 0.02 * push,
            seated: false,
            lean: 1.0,
            lay: None,
        }
    })?;
    let names = ["cheer", "autograph"];
    model.clips.retain(|c| !names.contains(&c.name.as_str()));
    model.clips.extend([cheer, autograph]);
    Ok(())
}

/// A hero's "sign": someone's autograph book in the left hand, the right
/// writing a name across it with a flourish, eyes on the page.
pub fn add_sign_clip(model: &mut AnimatedModel) -> Result<(), String> {
    use std::f32::consts::TAU;
    let sign = make_clip(model, "sign", 1.2, |t| {
        // The hand runs along the line and loops: three strokes a second.
        let x = (t * TAU * 3.0).sin();
        let y = (t * TAU * 6.0).cos();
        Pose {
            aims: vec![
                aim("upperarm_l", "lowerarm_l", 0.2, -0.8, 0.42),
                aim("lowerarm_l", "hand_l", -0.42, 0.3, 0.86),
                aim("upperarm_r", "lowerarm_r", -0.28, -0.75, 0.5),
                aim(
                    "lowerarm_r",
                    "hand_r",
                    0.36 + 0.07 * x,
                    0.34 + 0.03 * y,
                    0.86,
                ),
            ],
            turns: vec![("head", Vec3::X, 0.3), ("spine_03", Vec3::X, 0.05)],
            lift: 0.0,
            seated: false,
            lean: 1.0,
            lay: None,
        }
    })?;
    model.clips.retain(|c| c.name != "sign");
    model.clips.push(sign);
    Ok(())
}

/// The street acts' clips (see `hw_sim::streetlife`), for the performers:
/// "preach" (on the soapbox, a finger stabbing at the sky), "theremin"
/// (hands hovering by the aerials, the right one trembling the vibrato),
/// "statue" (a spaceman pointing to the stars, perfectly still), "startle"
/// (the statue lunging at someone who came too close), "juggle" (hands
/// tossing in turn, eyes up), "binoculars" (both hands at the eyes,
/// scanning the sky), "holler" (a paper held high, a hand cupped to the
/// mouth), "peer" (bent to a telescope's eyepiece) and "carry case"
/// (walking with a case in the right hand). Also the audience's clips.
pub fn add_street_clips(model: &mut AnimatedModel) -> Result<(), String> {
    use std::f32::consts::TAU;
    add_audience_clips(model)?;
    if !model.clips.iter().any(|c| c.name == "talk") {
        // Townsfolk only watch.
        return Ok(());
    }
    let preach = make_clip(model, "preach", 2.4, |t| {
        // The finger jabs up twice a loop; the other hand flung out.
        let k = (t * TAU * 2.0).sin().max(0.0);
        Pose {
            aims: vec![
                aim("upperarm_r", "lowerarm_r", -0.35, 0.85 + 0.1 * k, 0.3),
                aim("lowerarm_r", "hand_r", -0.1, 1.0, 0.25 - 0.2 * k),
                aim("upperarm_l", "lowerarm_l", 0.7, -0.15, 0.55),
                aim("lowerarm_l", "hand_l", 0.45, 0.2, 0.9),
            ],
            turns: vec![
                ("spine_03", Vec3::X, -0.06 - 0.05 * k),
                ("head", Vec3::X, -0.22),
                ("head", Vec3::Y, 0.3 * (t * TAU).sin()),
            ],
            lift: 0.0,
            seated: false,
            lean: 1.0,
            lay: None,
        }
    })?;
    let theremin = make_clip(model, "theremin", 3.0, |t| {
        // Right hand by the pitch aerial (forward right, upright), fingers
        // trembling; left hand rising and falling over the loop.
        let vib = (t * TAU * 6.0).sin() * 0.04;
        let vol = 0.5 + 0.5 * (t * TAU).sin();
        Pose {
            aims: vec![
                aim("upperarm_r", "lowerarm_r", -0.3, -0.55, 0.75),
                aim("lowerarm_r", "hand_r", -0.25 + vib, 0.25, 1.0),
                aim("upperarm_l", "lowerarm_l", 0.4, -0.6, 0.65),
                aim("lowerarm_l", "hand_l", 0.35, -0.15 + 0.45 * vol, 1.0),
            ],
            turns: vec![
                ("spine_02", Vec3::Y, 0.06 * (t * TAU).sin()),
                ("head", Vec3::X, 0.18),
                ("head", Vec3::Z, 0.1 * (t * TAU * 0.5).sin()),
            ],
            lift: 0.0,
            seated: false,
            lean: 1.0,
            lay: None,
        }
    })?;
    let statue_pose = |_t: f32| Pose {
        // The space pioneer: right arm pointing at the stars, left fist on
        // the hip, one foot forward, chin up.
        aims: vec![
            aim("upperarm_r", "lowerarm_r", -0.35, 0.8, 0.5),
            aim("lowerarm_r", "hand_r", -0.25, 0.75, 0.6),
            aim("upperarm_l", "lowerarm_l", 0.75, -0.55, -0.1),
            aim("lowerarm_l", "hand_l", -0.6, -0.1, 0.15),
            aim("thigh_l", "calf_l", 0.08, -1.0, 0.2),
            aim("calf_l", "foot_l", 0.05, -1.0, 0.0),
        ],
        turns: vec![("head", Vec3::X, -0.25), ("head", Vec3::Y, -0.25)],
        lift: 0.0,
        seated: false,
        lean: 1.0,
        lay: None,
    };
    let statue = make_clip_from(model, "idle", "statue", Some(2.0), statue_pose, true)?;
    let startle = make_clip(model, "startle", 1.4, |t| {
        // Out of the pose in a flash, arms up and out at whoever is there,
        // then slowly back.
        let k = if t < 0.12 {
            t / 0.12
        } else {
            (1.0 - (t - 0.12) / 0.88).max(0.0)
        };
        let k = k * k * (3.0 - 2.0 * k);
        let mix = |a: Vec3, b: Vec3| a.lerp(b, k);
        let ru = mix(Vec3::new(-0.35, 0.8, 0.5), Vec3::new(-0.5, 0.45, 0.75));
        let rl = mix(Vec3::new(-0.25, 0.75, 0.6), Vec3::new(-0.1, 0.6, 0.8));
        let lu = mix(Vec3::new(0.75, -0.55, -0.1), Vec3::new(0.5, 0.45, 0.75));
        let ll = mix(Vec3::new(-0.6, -0.1, 0.15), Vec3::new(0.1, 0.6, 0.8));
        Pose {
            aims: vec![
                aim("upperarm_r", "lowerarm_r", ru.x, ru.y, ru.z),
                aim("lowerarm_r", "hand_r", rl.x, rl.y, rl.z),
                aim("upperarm_l", "lowerarm_l", lu.x, lu.y, lu.z),
                aim("lowerarm_l", "hand_l", ll.x, ll.y, ll.z),
            ],
            turns: vec![
                ("spine_03", Vec3::X, 0.25 * k),
                ("head", Vec3::X, -0.25 + 0.2 * k),
            ],
            lift: 0.0,
            seated: false,
            lean: 1.0,
            lay: None,
        }
    })?;
    let juggle = make_clip(model, "juggle", 1.0, |t| {
        // A cascade: the hands toss in turn, twice a loop.
        let l = 0.5 + 0.5 * (t * TAU * 2.0).sin();
        let r = 0.5 + 0.5 * (t * TAU * 2.0 + std::f32::consts::PI).sin();
        Pose {
            aims: vec![
                aim("upperarm_l", "lowerarm_l", 0.3, -0.85, 0.3),
                aim("lowerarm_l", "hand_l", 0.25, -0.1 + 0.55 * l, 1.0),
                aim("upperarm_r", "lowerarm_r", -0.3, -0.85, 0.3),
                aim("lowerarm_r", "hand_r", -0.25, -0.1 + 0.55 * r, 1.0),
            ],
            turns: vec![("head", Vec3::X, -0.3)],
            lift: 0.0,
            seated: false,
            lean: 1.0,
            lay: None,
        }
    })?;
    let binoculars = make_clip(model, "binoculars", 6.0, |t| {
        // Both hands at the eyes; a slow sweep along the sky and back.
        let sweep = (t * TAU).sin();
        Pose {
            aims: vec![
                aim("upperarm_l", "lowerarm_l", 0.55, -0.3, 0.75),
                aim("lowerarm_l", "hand_l", -0.45, 0.85, 0.3),
                aim("upperarm_r", "lowerarm_r", -0.55, -0.3, 0.75),
                aim("lowerarm_r", "hand_r", 0.45, 0.85, 0.3),
            ],
            turns: vec![
                ("spine_03", Vec3::X, -0.15),
                ("spine_02", Vec3::Y, 0.35 * sweep),
                ("head", Vec3::X, -0.4),
            ],
            lift: 0.0,
            seated: false,
            lean: 1.0,
            lay: None,
        }
    })?;
    let holler = make_clip(model, "holler", 1.6, |t| {
        // The paper waved up high; the other hand cupped at the mouth.
        let k = (t * TAU * 2.0).sin();
        Pose {
            aims: vec![
                aim("upperarm_r", "lowerarm_r", -0.4, 0.85, 0.2),
                aim("lowerarm_r", "hand_r", -0.15 + 0.2 * k, 1.0, 0.1),
                aim("upperarm_l", "lowerarm_l", 0.5, -0.4, 0.75),
                aim("lowerarm_l", "hand_l", -0.6, 0.75, 0.25),
            ],
            turns: vec![
                ("head", Vec3::X, -0.15),
                ("head", Vec3::Y, 0.4 * (t * TAU * 0.5).sin()),
            ],
            lift: 0.0,
            seated: false,
            lean: 1.0,
            lay: None,
        }
    })?;
    let peer = make_clip(model, "peer", 4.0, |t| {
        // Bent to the eyepiece, a hand on the tube, the other turning the
        // focus now and then.
        let f = (t * TAU * 2.0).sin().max(0.0);
        Pose {
            aims: vec![
                aim("upperarm_r", "lowerarm_r", -0.25, -0.55, 0.8),
                aim("lowerarm_r", "hand_r", 0.2, 0.15, 1.0),
                aim("upperarm_l", "lowerarm_l", 0.3, -0.6, 0.75),
                aim("lowerarm_l", "hand_l", -0.1, 0.05 + 0.15 * f, 1.0),
                aim("thigh_l", "calf_l", 0.08, -1.0, 0.12),
                aim("thigh_r", "calf_r", -0.08, -1.0, -0.12),
            ],
            turns: vec![
                ("spine_01", Vec3::X, 0.3),
                ("spine_03", Vec3::X, 0.15),
                ("head", Vec3::X, 0.15),
            ],
            lift: -0.03,
            seated: false,
            lean: 1.0,
            lay: None,
        }
    })?;
    let point_up = make_clip(model, "point up", 3.0, |t| {
        // "There! Zorrak!": an arm up at the sky, the head following.
        let w = (t * TAU).sin();
        Pose {
            aims: vec![
                aim("upperarm_r", "lowerarm_r", -0.3, 0.75, 0.55),
                aim("lowerarm_r", "hand_r", -0.2, 0.85, 0.5 + 0.05 * w),
            ],
            turns: vec![("head", Vec3::X, -0.4), ("head", Vec3::Y, 0.15 * w)],
            lift: 0.0,
            seated: false,
            lean: 1.0,
            lay: None,
        }
    })?;
    let carry = make_clip_over(model, "walk", "carry case", None, |_| Pose {
        // The case at the end of a straight right arm, a little out.
        aims: vec![
            aim("upperarm_r", "lowerarm_r", -0.22, -1.0, 0.0),
            aim("lowerarm_r", "hand_r", -0.12, -1.0, 0.05),
        ],
        turns: vec![("spine_03", Vec3::Z, -0.05)],
        lift: 0.0,
        seated: false,
        lean: 1.0,
        lay: None,
    })?;
    let names = [
        "preach",
        "theremin",
        "statue",
        "startle",
        "juggle",
        "binoculars",
        "holler",
        "peer",
        "point up",
        "carry case",
    ];
    model.clips.retain(|c| !names.contains(&c.name.as_str()));
    model.clips.extend([
        preach, theremin, statue, startle, juggle, binoculars, holler, peer, point_up, carry,
    ]);
    Ok(())
}

/// The hero's clips for carrying someone hurt in both arms: "carry idle",
/// "carry walk", "carry jog" and "carry sprint", each its plain clip with
/// the forearms held out level at the waist as a cradle (see
/// [`add_rescue_clips`]'s "carried") and the back leaning a little against
/// the weight.
pub fn add_carry_clips(model: &mut AnimatedModel) -> Result<(), String> {
    add_laden_clips(model, "carry", &["idle", "walk", "jog", "sprint"], || {
        Pose {
            aims: vec![
                // Upper arms down by the sides, forearms out level at the
                // waist: the right under the back, the left under the knees.
                aim("upperarm_l", "lowerarm_l", 0.3, -0.9, 0.3),
                aim("lowerarm_l", "hand_l", 0.02, -0.08, 1.0),
                aim("upperarm_r", "lowerarm_r", -0.3, -0.9, 0.3),
                aim("lowerarm_r", "hand_r", -0.02, -0.08, 1.0),
            ],
            turns: vec![("spine_03", Vec3::X, -0.06)],
            lift: 0.0,
            seated: false,
            lean: 1.0,
            lay: None,
        }
    })
}

/// The hero's clips for holding a lamp post, a tree or a car overhead
/// (`hw_sim::heave`): "heave idle", "heave walk", "heave jog", "heave
/// sprint" and "heave hover", each its plain clip with both arms up, the
/// elbows a little out and the hands under the load (it rides
/// `hw_sim::combat::CARRY_HEIGHT` over the feet), the chest up under it.
pub fn add_heave_clips(model: &mut AnimatedModel) -> Result<(), String> {
    add_laden_clips(
        model,
        "heave",
        &["idle", "walk", "jog", "sprint", "hover"],
        || Pose {
            aims: vec![
                aim("upperarm_l", "lowerarm_l", 0.42, 0.9, -0.05),
                aim("lowerarm_l", "hand_l", -0.12, 0.99, 0.04),
                aim("upperarm_r", "lowerarm_r", -0.42, 0.9, -0.05),
                aim("lowerarm_r", "hand_r", 0.12, 0.99, 0.04),
            ],
            // The chest up and the head a little back, looking where it goes.
            turns: vec![("spine_03", Vec3::X, -0.08), ("head", Vec3::X, -0.1)],
            lift: 0.0,
            seated: false,
            lean: 1.0,
            lay: None,
        },
    )
}

/// Makes "`prefix` `base`" for every one of `bases` the model has: the base
/// clip with the arms held as `pose` says all through it.
fn add_laden_clips(
    model: &mut AnimatedModel,
    prefix: &str,
    bases: &[&str],
    pose: impl Fn() -> Pose,
) -> Result<(), String> {
    let mut made = Vec::new();
    for base in bases {
        if !model.clips.iter().any(|c| c.name == *base) {
            continue;
        }
        let name = format!("{prefix} {base}");
        made.push(make_clip_over(model, base, &name, None, |_| pose())?);
    }
    let names: Vec<String> = made.iter().map(|c| c.name.clone()).collect();
    model.clips.retain(|c| !names.contains(&c.name));
    model.clips.extend(made);
    Ok(())
}

/// The clip a hero carrying someone plays for its plain clip `clip`.
pub fn carry_clip(clip: &str) -> Option<&'static str> {
    Some(match clip {
        "idle" => "carry idle",
        "walk" => "carry walk",
        "jog" => "carry jog",
        "sprint" => "carry sprint",
        _ => return None,
    })
}

/// The clip a hero holding a load overhead plays for its plain clip `clip`.
pub fn heave_clip(clip: &str) -> Option<&'static str> {
    Some(match clip {
        "idle" => "heave idle",
        "walk" => "heave walk",
        "jog" => "heave jog",
        "sprint" => "heave sprint",
        "hover" => "heave hover",
        _ => return None,
    })
}

/// How a sitter leans back (bone, radians about its left-right axis; a
/// negative angle tips it back) and holds its head up again.
const SEATED_LEAN: [(&str, f32); 4] = [
    ("spine_01", -0.27),
    ("spine_02", -0.14),
    ("neck_01", 0.22),
    ("head", 0.16),
];

/// A pose at one moment: aims, then turns of whole joints (axis in model
/// space, radians), then a lift of the hips. `seated`: the hips are held
/// still (no shifting of weight) with the pelvis at the model's origin.
struct Pose {
    aims: Vec<Aim>,
    turns: Vec<(&'static str, Vec3, f32)>,
    lift: f32,
    seated: bool,
    /// How far a sitter leans back into the seat: 1 as in a car seat, 0 sitting
    /// upright (at a desk).
    lean: f32,
    /// Last of all, the hips moved to this height over the model's origin
    /// (a body laid down: see [`add_rescue_clips`]).
    lay: Option<f32>,
}

/// Adds every procedural hero clip (`fly`, `hover`, `heroic`, `power pose`,
/// `visor tap`, `visor tap walk`, `carry *`, `sign`) onto `model`. Works on
/// both 3-spine (MakeHuman) and 5-spine (MetaHuman `GAME_JOINTS`) rigs.
pub fn add_hero_clips(model: &mut AnimatedModel) -> Result<(), String> {
    add_flight_clips(model)?;
    add_heroic_clip(model)?;
    add_power_pose_clip(model)?;
    // A hand to the temple to switch the police visor.
    add_visor_tap_clips(model)?;
    // Carrying someone hurt to the ambulance.
    add_carry_clips(model)?;
    // Holding a lamp post or a car overhead.
    add_heave_clips(model)?;
    // Signing an autograph book (see `fameview`).
    add_sign_clip(model)?;
    Ok(())
}

/// Gives the posed clips' capes their swing (Actors simulates the cloth
/// once per clip): in level flight the air streams from the head to the feet
/// (the game pitches the body about 80 degrees forward), hovering is nearly
/// still, and the heroic stance gets a breeze from the front so the cape
/// billows. A hero without a cape is left as is.
pub fn swing_cape(c: &mut actors_engine::CharacterModel) {
    use actors_engine::{swing_cape, CapeWind};
    let Some(rig) = c.cape.clone() else { return };
    let winds = [
        ("fly", Vec3::new(0.0, 0.99, 0.14) * 14.0),
        ("hover", Vec3::new(0.0, 0.3, 0.6)),
        ("heroic", Vec3::new(0.6, 0.0, 2.6)),
        ("power pose", Vec3::new(0.8, -0.4, 3.2)),
    ];
    for (name, travel) in winds {
        if let Some(i) = c.model.clips.iter().position(|k| k.name == name) {
            swing_cape(
                &mut c.model,
                &rig,
                i,
                CapeWind {
                    travel,
                    root_motion: false,
                },
            );
        }
    }
}

/// Samples "idle" `duration` seconds long at 30 fps and lays `pose(t)` over
/// it (`t` runs 0..1 over the loop).
fn make_clip(
    model: &AnimatedModel,
    name: &str,
    duration: f32,
    pose: impl Fn(f32) -> Pose,
) -> Result<AnimationClip, String> {
    make_clip_over(model, "idle", name, duration, pose)
}

/// [`make_clip`] over clip `base` (`duration`: `None` for the base's own
/// length, so a walk still loops on its steps).
fn make_clip_over(
    model: &AnimatedModel,
    base: &str,
    name: &str,
    duration: impl Into<Option<f32>>,
    pose: impl Fn(f32) -> Pose,
) -> Result<AnimationClip, String> {
    make_clip_from(model, base, name, duration.into(), pose, false)
}

/// [`make_clip_over`]; `frozen` holds the base at its first frame (a
/// living statue: not even breathing).
fn make_clip_from(
    model: &AnimatedModel,
    base: &str,
    name: &str,
    duration: Option<f32>,
    pose: impl Fn(f32) -> Pose,
    frozen: bool,
) -> Result<AnimationClip, String> {
    let base = model
        .clips
        .iter()
        .find(|c| c.name == base)
        .ok_or(format!("the model has no {base} clip"))?;
    let duration = duration.unwrap_or(base.duration).max(0.1);
    let sk = &model.skeleton;
    let n = sk.joint_names.len();
    let chest = upper_chest(sk);
    let joint = |name: &str| {
        let name = if name == "spine_03" { chest } else { name };
        sk.joint_names
            .iter()
            .position(|j| j == name)
            .ok_or(format!("no bone {name}"))
    };
    let bind_scales: Vec<Vec3> = model.bind_local.iter().map(|&(_, _, s)| s).collect();
    let frames = (duration * 30.0).round() as usize;
    let mut times = Vec::with_capacity(frames + 1);
    let mut rot: Vec<Vec<Quat>> = vec![Vec::with_capacity(frames + 1); n];
    let mut pos: Vec<Vec<Vec3>> = vec![Vec::with_capacity(frames + 1); n];
    for f in 0..=frames {
        let t = f as f32 / frames as f32;
        // The idle loops at its own length; sample it over ours.
        let bt = if frozen {
            0.0
        } else {
            (t * duration).rem_euclid(base.duration.max(1e-3))
        };
        let mut locals: Vec<(Vec3, Quat)> = (0..n)
            .map(|j| {
                let (bp, br, _) = model.bind_local[j];
                let ch = &base.channels[j];
                let p = ch.translation.as_ref().map_or(bp, |tr| sample_v(tr, bt));
                let r = ch.rotation.as_ref().map_or(br, |tr| sample_q(tr, bt));
                (p, r)
            })
            .collect();
        let p = pose(t);
        if p.seated {
            // Hips still at the origin: the bind pose's pelvis, lowered by
            // its own height.
            if let Ok(pelvis) = joint("pelvis") {
                let (bp, br, _) = model.bind_local[pelvis];
                locals[pelvis] = (bp, br);
                let g = globals(sk, &locals, &bind_scales);
                let parent = parent_matrix(sk, &g, pelvis);
                locals[pelvis].0 +=
                    parent
                        .inverse()
                        .transform_vector3(Vec3::new(0.0, -g[pelvis].w_axis.y, 0.0));
            }
        }
        if p.seated {
            // Leaning back into the seat (a car seat's back is tipped
            // about 20 degrees), the head held up to look ahead. Before
            // the aims, which then set the limbs in the leaning body.
            for (name, angle) in SEATED_LEAN {
                let angle = angle * p.lean;
                let b = joint(name)?;
                let g = globals(sk, &locals, &bind_scales);
                turn(
                    sk,
                    &mut locals,
                    &g,
                    b,
                    Quat::from_axis_angle(Vec3::X, angle),
                );
            }
        }
        for a in &p.aims {
            let (b, c) = (joint(a.bone)?, joint(a.child)?);
            let g = globals(sk, &locals, &bind_scales);
            let from = (g[c].w_axis.truncate() - g[b].w_axis.truncate()).normalize_or_zero();
            let to = a.dir.normalize_or_zero();
            if from == Vec3::ZERO || to == Vec3::ZERO {
                continue;
            }
            turn(sk, &mut locals, &g, b, Quat::from_rotation_arc(from, to));
        }
        for (name, axis, angle) in &p.turns {
            let b = joint(name)?;
            let g = globals(sk, &locals, &bind_scales);
            turn(sk, &mut locals, &g, b, Quat::from_axis_angle(*axis, *angle));
        }
        if let Ok(pelvis) = joint("pelvis") {
            if p.lift != 0.0 {
                let g = globals(sk, &locals, &bind_scales);
                let parent = parent_matrix(sk, &g, pelvis);
                locals[pelvis].0 += parent.inverse().transform_vector3(Vec3::Y * p.lift);
            }
            if let Some(h) = p.lay {
                let g = globals(sk, &locals, &bind_scales);
                let parent = parent_matrix(sk, &g, pelvis);
                let at = g[pelvis].w_axis.truncate();
                locals[pelvis].0 +=
                    parent
                        .inverse()
                        .transform_vector3(Vec3::new(-at.x, h - at.y, -at.z));
            }
        }
        times.push(t * duration);
        for j in 0..n {
            rot[j].push(locals[j].1);
            pos[j].push(locals[j].0);
        }
    }
    // One list of key times, shared by every joint's tracks.
    let times: engine::shared::Shared<f32> = times.into();
    let channels = (0..n)
        .map(|j| JointChannels {
            translation: Some(Vec3Track {
                times: times.clone(),
                values: std::mem::take(&mut pos[j]).into(),
            }),
            rotation: Some(QuatTrack {
                times: times.clone(),
                values: std::mem::take(&mut rot[j]).into(),
            }),
            scale: base.channels[j].scale.clone(),
        })
        .collect();
    Ok(AnimationClip {
        name: name.into(),
        duration,
        channels,
    })
}

/// The skeleton's model stored on animated character entities so bone-attached
/// props, visors and held gear can convert between model space and each joint's
/// bind frame regardless of rig axis convention (MakeHuman vs MetaHuman/UE).
#[derive(Clone)]
pub struct RigModel(pub Arc<AnimatedModel>);

/// Upper-chest bone: `spine_05` on 5-spine (MetaHuman `GAME_JOINTS`) skeletons,
/// `spine_03` on 3-spine (MakeHuman) skeletons.
pub fn upper_chest(sk: &engine::anim::Skeleton) -> &'static str {
    if sk.joint_names.iter().any(|j| j == "spine_05") {
        "spine_05"
    } else {
        "spine_03"
    }
}

/// Model-space bind transform of `bone` (`inverse_bind[j].inverse()`).
pub fn bind_global(model: &AnimatedModel, bone: &str) -> Option<Mat4> {
    let j = model.skeleton.joint_index(bone)?;
    Some(model.skeleton.inverse_bind.get(j)?.inverse())
}

fn bind_linear(b: Mat4) -> (Vec3, Quat, Mat4) {
    let (s, r, _) = b.to_scale_rotation_translation();
    (
        s,
        r,
        Mat4::from_scale_rotation_translation(s, r, Vec3::ZERO),
    )
}

fn place_from_mat4(m: Mat4) -> Place {
    let (sc, rot, tr) = m.to_scale_rotation_translation();
    let (yaw, pitch, roll) = rot.to_euler(EulerRot::YXZ);
    Place::new(tr.x, tr.y, tr.z)
        .with_yaw_deg(yaw.to_degrees())
        .with_pitch_deg(pitch.to_degrees())
        .with_roll_deg(roll.to_degrees())
        .with_stretch(sc)
}

/// Converts a model-space offset (metres, +Y up, +Z forward) at `bone` into
/// `bone`'s local bind frame so `bone_transform.transform_point3(local)` moves
/// along the model direction on both MakeHuman and rotated/scaled UE rigs.
pub fn model_offset_in_bone(model: &AnimatedModel, bone: &str, offset: Vec3) -> Vec3 {
    if offset == Vec3::ZERO {
        return Vec3::ZERO;
    }
    let Some(b) = bind_global(model, bone) else {
        return offset;
    };
    let (s, r, linear) = bind_linear(b);
    if r.angle_between(Quat::IDENTITY) < 0.25 && (s.y - 1.0).abs() < 0.05 {
        return offset;
    }
    linear.inverse().transform_vector3(offset)
}

/// Converts a `Place` written in model-aligned axes (metres, +Y up, +Z forward)
/// at a head bone into that joint's bind frame for `World::attach_to_bone`.
/// Preserves MakeHuman head attachments identically while aligning UE/MetaHuman
/// head axes and scales.
pub fn head_place_in_bone(model: &AnimatedModel, bone: &str, place: Place) -> Place {
    let Some(b) = bind_global(model, bone) else {
        return place;
    };
    let (s, r, linear) = bind_linear(b);
    if r.angle_between(Quat::IDENTITY) < 0.25 && (s.y - 1.0).abs() < 0.05 {
        return place;
    }
    place_from_mat4(linear.inverse() * place.to_matrix())
}

/// Converts a MakeHuman-convention hand-local `Place` (`+Y` along fingers, `+Z`
/// toward palm/front, metres) into `bone`'s actual bind frame for
/// `World::attach_to_bone`. Leaves MakeHuman hands unchanged and aligns
/// UE/MetaHuman hand axes and scales via the wrist-to-finger axis.
pub fn hand_place_in_bone(model: &AnimatedModel, bone: &str, place: Place) -> Place {
    let Some(b) = bind_global(model, bone) else {
        return place;
    };
    let (s, r, linear) = bind_linear(b);
    let p_hand = b.w_axis.truncate();
    let side = if bone.ends_with("_l") { "l" } else { "r" };
    let finger = bind_global(model, &format!("middle_01_{side}"))
        .or_else(|| bind_global(model, &format!("index_01_{side}")))
        .map(|m| m.w_axis.truncate());
    let y_axis = finger
        .map(|f| (f - p_hand).normalize_or_zero())
        .filter(|v| *v != Vec3::ZERO)
        .unwrap_or(Vec3::NEG_Y);
    if (r * Vec3::Y).dot(y_axis) > 0.85 && (s.y - 1.0).abs() < 0.05 {
        return place;
    }
    let z_axis = Vec3::Z
        .reject_from_normalized(y_axis)
        .try_normalize()
        .unwrap_or(Vec3::Z);
    let x_axis = y_axis.cross(z_axis).normalize_or(Vec3::X);
    let hand_frame = Mat4::from_mat3(Mat3::from_cols(x_axis, y_axis, z_axis));
    place_from_mat4(linear.inverse() * hand_frame * place.to_matrix())
}

fn parent_matrix(sk: &engine::anim::Skeleton, g: &[Mat4], j: usize) -> Mat4 {
    match sk.parents[j] {
        Some(p) => g[p],
        None => sk.root_transforms.get(j).copied().unwrap_or(Mat4::IDENTITY),
    }
}

/// Turns joint `j` by `r` (model space) about itself: its local rotation
/// becomes parent⁻¹ · r · parent · local.
fn turn(sk: &engine::anim::Skeleton, locals: &mut [(Vec3, Quat)], g: &[Mat4], j: usize, r: Quat) {
    let parent = parent_matrix(sk, g, j)
        .to_scale_rotation_translation()
        .1
        .normalize();
    locals[j].1 = (parent.inverse() * r * parent * locals[j].1).normalize();
}

/// Model-space transform of every joint (parents come first).
fn globals(sk: &engine::anim::Skeleton, locals: &[(Vec3, Quat)], scales: &[Vec3]) -> Vec<Mat4> {
    let mut out = vec![Mat4::IDENTITY; locals.len()];
    let mut done = vec![false; locals.len()];
    fn visit(
        j: usize,
        sk: &engine::anim::Skeleton,
        locals: &[(Vec3, Quat)],
        scales: &[Vec3],
        out: &mut [Mat4],
        done: &mut [bool],
    ) {
        if done[j] {
            return;
        }
        let (lp, lr) = locals[j];
        let local = Mat4::from_scale_rotation_translation(scales[j], lr, lp);
        out[j] = match sk.parents[j] {
            Some(p) => {
                visit(p, sk, locals, scales, out, done);
                out[p] * local
            }
            None => sk.root_transforms.get(j).copied().unwrap_or(Mat4::IDENTITY) * local,
        };
        done[j] = true;
    }
    for j in 0..locals.len() {
        visit(j, sk, locals, scales, &mut out, &mut done);
    }
    out
}

fn span(times: &[f32], t: f32) -> (usize, usize, f32) {
    if times.len() < 2 || t <= times[0] {
        return (0, 0, 0.0);
    }
    let last = times.len() - 1;
    if t >= times[last] {
        return (last, last, 0.0);
    }
    let i = times
        .partition_point(|&x| x <= t)
        .saturating_sub(1)
        .min(last - 1);
    let f = (t - times[i]) / (times[i + 1] - times[i]).max(1e-6);
    (i, i + 1, f)
}

fn sample_v(tr: &Vec3Track, t: f32) -> Vec3 {
    let (a, b, f) = span(&tr.times, t);
    tr.values[a].lerp(tr.values[b], f)
}

fn sample_q(tr: &QuatTrack, t: f32) -> Quat {
    let (a, b, f) = span(&tr.times, t);
    tr.values[a].slerp(tr.values[b], f)
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine::anim::Skeleton;
    use std::f32::consts::FRAC_PI_2;

    /// Builds a Z-up, centimetre-scaled 5-spine UE `GAME_JOINTS`-style model
    /// whose root_transforms rotate Z-up into Y-up and scale cm to metres.
    fn five_spine_ue_model() -> AnimatedModel {
        let root_xform = Mat4::from_scale_rotation_translation(
            Vec3::splat(0.01),
            Quat::from_rotation_x(-FRAC_PI_2),
            Vec3::ZERO,
        );
        // UE Z-up centimetres: pelvis at z=92cm, spine_01..05 up to z=142cm, head at z=163cm.
        // Local bone orientation rotates +X along bone up (+Z in UE space).
        let ue_bone_rot = Quat::from_rotation_y(-FRAC_PI_2);
        let defs: &[(&str, Option<usize>, Vec3)] = &[
            ("pelvis", None, Vec3::new(0.0, 0.0, 92.0)),
            ("spine_01", Some(0), Vec3::new(0.0, 0.0, 102.0)),
            ("spine_02", Some(1), Vec3::new(0.0, 0.0, 112.0)),
            ("spine_03", Some(2), Vec3::new(0.0, 0.0, 122.0)),
            ("spine_04", Some(3), Vec3::new(0.0, 0.0, 132.0)),
            ("spine_05", Some(4), Vec3::new(0.0, 0.0, 142.0)),
            ("neck_01", Some(5), Vec3::new(0.0, 0.0, 150.0)),
            ("neck_02", Some(6), Vec3::new(0.0, 0.0, 156.0)),
            ("head", Some(7), Vec3::new(0.0, 0.0, 163.0)),
            ("hand_r", Some(5), Vec3::new(-30.0, 0.0, 90.0)),
            ("middle_01_r", Some(9), Vec3::new(-36.0, 0.0, 82.0)),
        ];
        let n = defs.len();
        let joint_names: Vec<String> = defs.iter().map(|(s, _, _)| (*s).into()).collect();
        let parents: Vec<Option<usize>> = defs.iter().map(|(_, p, _)| *p).collect();
        let ue_world: Vec<Mat4> = defs
            .iter()
            .map(|(_, _, p)| Mat4::from_rotation_translation(ue_bone_rot, *p))
            .collect();
        let model_bind: Vec<Mat4> = ue_world.iter().map(|&w| root_xform * w).collect();
        let bind_local: Vec<(Vec3, Quat, Vec3)> = (0..n)
            .map(|i| {
                let local = match parents[i] {
                    Some(p) => ue_world[p].inverse() * ue_world[i],
                    None => ue_world[i],
                };
                let (s, r, t) = local.to_scale_rotation_translation();
                (t, r, s)
            })
            .collect();
        let inverse_bind: Vec<Mat4> = model_bind.iter().map(|m| m.inverse()).collect();
        let root_transforms: Vec<Mat4> = (0..n)
            .map(|i| {
                if parents[i].is_none() {
                    root_xform
                } else {
                    Mat4::IDENTITY
                }
            })
            .collect();
        let idle = AnimationClip {
            name: "idle".into(),
            duration: 1.0,
            channels: vec![JointChannels::default(); n].into(),
        };
        AnimatedModel {
            skeleton: Skeleton {
                joint_names,
                parents,
                inverse_bind,
                joint_node_indices: (0..n).collect(),
                root_transforms,
            },
            bind_local,
            meshes: Vec::new(),
            clips: vec![idle],
            morph_targets: Vec::new(),
            colliders: Vec::new(),
            cloth: None,
        }
    }

    #[test]
    fn ue_five_spine_lift_and_chest_turn_work_in_model_space() {
        let model = five_spine_ue_model();
        assert_eq!(upper_chest(&model.skeleton), "spine_05");

        let clip = make_clip(&model, "test", 0.5, |_| Pose {
            aims: vec![],
            turns: vec![("pelvis", Vec3::Y, 0.3), ("spine_03", Vec3::X, -0.25)],
            lift: 0.25,
            seated: false,
            lean: 0.0,
            lay: None,
        })
        .expect("make_clip succeeds on 5-spine UE skeleton");

        let sk = &model.skeleton;
        let bind_scales: Vec<Vec3> = model.bind_local.iter().map(|&(_, _, s)| s).collect();
        let bind_locals: Vec<(Vec3, Quat)> =
            model.bind_local.iter().map(|&(p, r, _)| (p, r)).collect();
        let g_bind = globals(sk, &bind_locals, &bind_scales);

        let posed_locals: Vec<(Vec3, Quat)> = (0..sk.joint_names.len())
            .map(|j| {
                let p = clip.channels[j].translation.as_ref().unwrap().values[0];
                let r = clip.channels[j].rotation.as_ref().unwrap().values[0];
                (p, r)
            })
            .collect();
        let g_posed = globals(sk, &posed_locals, &bind_scales);

        // 1. Pelvis lift of +0.25m moves pelvis straight up along model +Y (not +Z or 0.25cm!).
        let dp = g_posed[0].w_axis.truncate() - g_bind[0].w_axis.truncate();
        assert!(
            (dp - Vec3::new(0.0, 0.25, 0.0)).length() < 1e-4,
            "expected +0.25m model +Y lift, got {dp:?}"
        );

        // 2. Root joint (`pelvis`, parent=None) turned cleanly about model +Y by +0.3 rad.
        let r_pelvis_bind = g_bind[0].to_scale_rotation_translation().1;
        let r_pelvis_posed = g_posed[0].to_scale_rotation_translation().1;
        let delta_pelvis = (r_pelvis_posed * r_pelvis_bind.inverse()).normalize();
        let expected_pelvis = Quat::from_axis_angle(Vec3::Y, 0.3);
        assert!(
            delta_pelvis.angle_between(expected_pelvis) < 1e-4,
            "pelvis root turn wrong: got {delta_pelvis:?}, expected {expected_pelvis:?}"
        );

        // 3. "spine_03" turn resolved to spine_05 (index 5), leaving spine_03 (index 3) unrotated.
        assert!(
            posed_locals[3].1.angle_between(bind_locals[3].1) < 1e-5,
            "spine_03 should remain untouched on a 5-spine skeleton"
        );
        let r_s5_parent = g_posed[4].to_scale_rotation_translation().1;
        let r_s5_expected =
            (Quat::from_axis_angle(Vec3::X, -0.25) * r_s5_parent * bind_locals[5].1).normalize();
        let r_s5_posed = g_posed[5].to_scale_rotation_translation().1;
        assert!(
            r_s5_posed.angle_between(r_s5_expected) < 1e-4,
            "spine_05 chest turn wrong: got {r_s5_posed:?}, expected {r_s5_expected:?}"
        );
    }

    #[test]
    fn ue_bind_frame_helpers_align_head_and_hand_attachments() {
        let model = five_spine_ue_model();
        let head_bind = bind_global(&model, "head").unwrap();

        // Model-space +0.19m Y offset converted to UE head local frame transforms back to +0.19m Y.
        let off_local = model_offset_in_bone(&model, "head", Vec3::new(0.0, 0.19, 0.0));
        let off_world = head_bind.transform_point3(off_local) - head_bind.w_axis.truncate();
        assert!(
            (off_world - Vec3::new(0.0, 0.19, 0.0)).length() < 1e-4,
            "expected +0.19m Y, got {off_world:?}"
        );

        // Head attachment Place converted into UE head bone frame yields exact model-aligned cap.
        let cap_place = Place::new(0.0, 0.068, 0.004)
            .with_pitch_deg(-4.0)
            .with_scale(1.12);
        let bone_local = head_place_in_bone(&model, "head", cap_place);
        let composed = head_bind * bone_local.to_matrix();
        let want = Mat4::from_translation(head_bind.w_axis.truncate()) * cap_place.to_matrix();
        assert!(
            composed.abs_diff_eq(want, 1e-4),
            "head attachment mismatch:\ncomposed={composed:?}\nwant={want:?}"
        );

        // Hand attachment converts MakeHuman +Y finger offset into UE hand frame along wrist->middle.
        let hand_bind = bind_global(&model, "hand_r").unwrap();
        let finger_bind = bind_global(&model, "middle_01_r").unwrap();
        let want_dir = (finger_bind.w_axis.truncate() - hand_bind.w_axis.truncate()).normalize();
        let grip = hand_place_in_bone(&model, "hand_r", Place::new(0.0, 0.08, 0.0));
        let placed = hand_bind * grip.to_matrix();
        let delta = placed.w_axis.truncate() - hand_bind.w_axis.truncate();
        assert!(
            (delta - want_dir * 0.08).length() < 1e-4,
            "hand grip offset should sit 8cm along finger axis: got {delta:?}, want {:?}",
            want_dir * 0.08
        );
    }
}
