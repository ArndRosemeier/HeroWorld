//! Screenshot demos that run inside a frame of play (`HW_WRECK`, `HW_HEAVE`, `HW_FELL`, `HW_SMASH`, `HW_TAXI`).

use crate::*;

/// O and P (the free camera, a screenshot), and the demos that screenshots ask for: wrecked cars, a heaved car, a felled tower, a blast, a taxi ride.
pub(crate) fn keys_and_demos(
    game: &mut Game,
    session: &mut Session,
    world: &mut World,
    frame: &Frame,
) -> EngineResult<()> {
    hw_client::hitch::mark("input and menus");
    let input = &frame.input;
    if input.pressed(Key::O) {
        game.flying = !game.flying;
        if game.flying {
            // Start the free camera where the hero camera was.
            game.fly.yaw_deg = game.hero_cam.yaw;
            game.fly.pitch_deg = game.hero_cam.pitch;
        }
    }
    if input.pressed(Key::P) {
        let locked = world.pointer_lock();
        world.set_pointer_lock(!locked);
    }
    if let Some(n) = game.wreck_demo.as_mut() {
        if *n == 0 {
            let eye = world.camera().eye().as_dvec3();
            eprintln!("wrecked {} cars", session.wreck_cars(eye, 45.0));
            game.wreck_demo = None;
        } else {
            *n -= 1;
        }
    }
    if let Some(n) = game.heave_demo.as_mut() {
        if *n == 0 {
            let posts = hw_core::switch::is("HW_HEAVE_WHAT", "post");
            let lifted = session.heave_demo(posts);
            eprintln!("lifted {lifted:?}");
            if let Some((_, aim)) = lifted {
                // Looking at the house it will be thrown at.
                game.hero_cam.yaw = engine::flat::yaw_of(aim) as f32;
                world.reset_eye_adaptation();
            }
            game.heave_demo = None;
        } else {
            *n -= 1;
        }
    } else if let Some(n) = game.heave_throw.as_mut() {
        if *n == 0 {
            let cam = world.camera();
            let aim = (cam.target() - cam.eye()).normalize_or_zero().as_dvec3();
            eprintln!("threw it: {}", session.heave_throw(aim));
            game.heave_throw = None;
        } else {
            *n -= 1;
        }
    }
    if let Some(n) = game.fell_demo.as_mut() {
        if *n == 0 {
            let eye = world.camera().eye().as_dvec3();
            eprintln!("felled a water tower: {}", session.fell_tower(eye));
            game.fell_demo = None;
        } else {
            *n -= 1;
        }
    }
    if let Some(n) = game.smash_demo.as_mut() {
        if *n == 0 {
            let cam = world.camera();
            let reach = env_num("HW_SMASH_AT").unwrap_or(4) as f32;
            let dir = (cam.target() - cam.eye()).normalize_or_zero();
            let at = (cam.eye() + dir * reach).as_dvec3();
            eprintln!("smashed {} elements", session.smash(at, 3.0, 4000.0));
            game.smash_demo = None;
        } else {
            *n -= 1;
        }
    }
    if let Some((dest, secs)) = game.taxi_demo.take() {
        session.hail_taxi(dest as u8);
        game.taxi_dest = Some(dest);
        session.fast_forward(secs as u32 * hw_sim::TICK_HZ);
    }
    Ok(())
}
