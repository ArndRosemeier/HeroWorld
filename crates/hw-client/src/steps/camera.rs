//! The camera's step of a frame of play.

use crate::*;

/// The camera: free flight, behind the hero, in a ride, and the way down from the title.
pub(crate) fn camera(
    game: &mut Game,
    session: &mut Session,
    world: &mut World,
    frame: &Frame,
    who: &Present,
    at: Moment,
    ride: (Option<f32>, bool),
) -> EngineResult<Option<DVec3>> {
    let (heroes, mine) = (&who.heroes, who.mine);
    let Moment { hour, .. } = at;
    let (ride_yaw, ride_close) = ride;
    hw_client::hitch::mark("camera");
    // Camera.
    let me = session.my_position(heroes);
    let inside = me.and_then(|p| game.solids.inside(p));
    if inside != game.town.inside {
        let cells: BTreeSet<_> = [game.town.inside, inside]
            .into_iter()
            .flatten()
            .filter_map(|i| game.town.cell_of_building(i.building))
            .collect();
        game.town.inside = inside;
        game.town.rebuild(world, cells);
    }
    let open_above = inside.and_then(|i| {
        let (plan, base) = game.solids.building(i.building)?;
        // Buildings of halls are never drawn cut open: their
        // walls and ceilings are all there, so the camera must
        // stay clear of every one of them.
        if plan.layout.is_some() {
            return None;
        }
        let f = &plan.floors[i.level as usize];
        Some(base + f.elevation + 2.6)
    });
    match (game.flying, me) {
        (false, Some(p)) => {
            if let Some(y) = ride_yaw {
                if !frame.input.mouse_down(MouseButton::Right) {
                    let turn = hw_core::angle::turn_deg(game.hero_cam.yaw, y);
                    game.hero_cam.yaw += turn * (1.0 - 0.3f32.powf(frame.dt));
                }
                // Behind the taxi, well back; close behind a
                // capsule, in the tube.
                game.hero_cam.distance = if ride_close {
                    5.5
                } else {
                    game.hero_cam.distance.max(10.0)
                };
            }
            // Stepped through a portal: the camera turns as the
            // hero did, so the walking keys still go the same way.
            if let Some(turn) = game.fight.gate_turn.take() {
                game.hero_cam.yaw = (game.hero_cam.yaw + turn).rem_euclid(360.0);
            }
            let orbit = game.portal_script.as_ref().and_then(|s| s.orbit());
            let kept = (game.hero_cam.yaw, game.hero_cam.distance);
            if let Some(deg) = orbit {
                game.hero_cam.yaw += deg;
                game.hero_cam.distance = HeroCamera::MAX_DISTANCE;
            }
            game.hero_cam.update(
                world,
                frame,
                p.as_vec3(),
                &game.solids,
                open_above,
                game.fight.gates.pairs(),
            );
            if orbit.is_some() {
                (game.hero_cam.yaw, game.hero_cam.distance) = kept;
            }
            // The camera in the hero's head (a narrow stair shaft,
            // a tight corner): the hero is not drawn, so the view
            // is never from inside the body. Next frame's place
            // brings it back.
            let head = p.as_vec3() + Vec3::Y * (BODY_HEIGHT as f32 - 0.15);
            if world.camera().eye().distance(head) < 1.0 {
                if let Some(&(e, _)) = mine.and_then(|m| game.hero_entities.get(&m)) {
                    if let Ok(m) = world.world_transform(e) {
                        let at = m.w_axis.truncate();
                        let _ = world.set_place(e, Place::new(at.x, at.y, at.z).with_scale(0.0001));
                    }
                }
            }
            let shake = game.fight.shake();
            if shake != Vec3::ZERO {
                let cam = world.camera();
                world.look_first_person(
                    cam.eye() + shake,
                    game.hero_cam.view_yaw,
                    game.hero_cam.pitch,
                );
            }
        }
        _ => {
            game.fly.update(world, frame);
            let q = DVec2::new(game.fly.position.x as f64, game.fly.position.z as f64);
            let under = game.solids.ground_for(q, game.fly.position.y as f64);
            // Below the streets the water level does not count.
            let floor = if under < game.solids.ground_at(q) - 1.0 {
                under
            } else {
                under.max(hw_gen::urban::world::WATER_LEVEL)
            };
            game.fly.position.y = game.fly.position.y.max(floor as f32 + 1.8);
        }
    }
    // Just off the title: the camera holds the title's view until the
    // hero's surroundings are in, then flies an arc down to the hero,
    // the sun climbing from golden hour to the game's hour.
    if let Some(f) = game.swoop.as_mut() {
        use hw_client::startflight::{Pose, WARM_RADIUS_M};
        let cam = world.camera();
        let (to_eye, look_at) = (cam.eye(), cam.target());
        let d = (look_at - to_eye).normalize_or_zero();
        let to = Pose {
            eye: to_eye,
            yaw: engine::flat::yaw_of(d),
            pitch: d.y.clamp(-1.0, 1.0).asin().to_degrees(),
        };
        let hero = me.map(|p| p.as_vec3());
        let ready = hero.map(|h| {
            let at = DVec2::new(h.x as f64, h.z as f64);
            let focus = f.focus(world.camera().eye(), hero);
            let mine = session.my_hero();
            game.town.ready_near(&focus, at, WARM_RADIUS_M)
                && game
                    .extras
                    .props
                    .as_ref()
                    .is_none_or(|v| v.ready_near(at, WARM_RADIUS_M))
                && mine.is_some_and(|m| game.hero_entities.contains_key(&m))
        });
        match f.step(frame.dt, ready, to, look_at) {
            Some((p, k)) => {
                world.look_first_person(p.eye, p.yaw, p.pitch);
                // `HW_FLIGHT_SHOTS=<dir>`: a picture every 8 frames of the
                // flight (to look at the path).
                if k > 0.0 {
                    if let Some(dir) = hw_core::switch::text("HW_FLIGHT_SHOTS") {
                        game.flight_frames += 1;
                        if game.flight_frames % 8 == 1 {
                            world.queue_screenshot(
                                std::path::Path::new(&dir)
                                    .join(format!("flight-{:04}.png", game.flight_frames)),
                            );
                        }
                    }
                }
                let hour = title::TITLE_HOUR + (hour - title::TITLE_HOUR) * k;
                hw_client::lighting::set_sky(world, hour);
            }
            None => {
                hw_client::hitch::event("the camera reached the hero");
                game.swoop = None;
                world.reset_eye_adaptation();
            }
        }
    }
    Ok(me)
}
