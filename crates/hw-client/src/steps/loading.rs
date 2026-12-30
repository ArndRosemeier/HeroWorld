//! The first frame and the loading of the town: what a frame does before the title or the game has it.

use crate::*;

/// The town's extras, made on a worker and put in a few per frame, and what heroes can be made of, once the packs are loaded.
pub(crate) fn extras_and_packs(game: &mut Game, world: &mut World) -> EngineResult<()> {
    hw_client::hitch::mark("extras");
    // The town's extras, made on a worker and put in a few per frame
    // (see `extras.rs`); on the title and, if it was left early, in
    // the game.
    if let Some(l) = game.extras_load.as_mut() {
        match l.step(world, EXTRAS_MS)? {
            Some(e) => {
                hw_client::hitch::event("props, trees and ground are in");
                hw_client::hitch::line(format!(
                    "props, trees and ground are in, {:.1} s after the start",
                    game.t0.elapsed().as_secs_f64()
                ));
                hw_client::hitch::job("town extras", None);
                game.extras = e;
                game.extras_loaded = true;
                game.extras_load = None;
            }
            None => hw_client::hitch::job("town extras", Some(l.state())),
        }
    }
    hw_client::hitch::mark("packs");
    // What heroes can be made of, once the packs are loaded.
    if game.hero_catalog.is_none() {
        if let Some(c) = game.actors.as_ref().and_then(|p| p.take_catalog()) {
            if let Some(t) = game.title_screen.as_mut() {
                t.set_catalog(c.clone());
            }
            game.hero_catalog = Some(c);
        }
    }
    Ok(())
}

/// A direct launch (no title): the town and its extras are built behind Engine's loading screen, a part a frame. Says whether the frame ends here.
pub(crate) fn direct_loading(game: &mut Game, world: &mut World) -> EngineResult<bool> {
    if game.direct_load == 1 {
        let eye = world.camera().eye();
        let eye = DVec2::new(eye.x as f64, eye.z as f64);
        world.set_loading_progress(0.15);
        game.town.build_all(world, eye);
        world.set_loading_progress(0.55);
        game.direct_load = 2;
        return Ok(true);
    } else if game.direct_load == 2 {
        let eye = world.camera().eye();
        let eye = DVec2::new(eye.x as f64, eye.z as f64);
        game.extras = hw_client::extras::spawn_now(
            world,
            game.generated.world.clone(),
            game.town.green.clone(),
        )?;
        game.extras_loaded = true;
        if game.view == "capsule" {
            if let Some((p, d)) = hw_client::deepview::capsule_spot(
                &game.generated.world,
                game.generated.world.spawn_line().0,
            ) {
                let place = Place::new(p.x as f32, p.y as f32, p.z as f32)
                    .with_yaw_deg(engine::flat::yaw_of(d) as f32);
                let e = world.place(hw_client::deepview::capsule_mesh(), place)?;
                game.extras.entities.push(e);
            }
        }
        if let Some(v) = game.extras.props.as_mut() {
            v.update(eye, f64::INFINITY);
            v.flush(world)?;
        }
        if let Some(w) = game.extras.waterfront.as_mut() {
            w.update(world, eye, false);
        }
        world.set_loading_progress(1.0);
        world.hide_loading(0.35);
        world.reset_eye_adaptation();
        game.direct_load = 0;
    }
    Ok(false)
}

/// The first frame: the player's settings, the sky, and the town round the start (at once for a screenshot, behind the loading screen on a direct launch, bit by bit behind the title). Says whether the frame ends here.
pub(crate) fn first_frame(game: &mut Game, world: &mut World, frame: &Frame) -> EngineResult<bool> {
    if frame.first {
        hw_client::hitch::mark("first frame");
        hw_client::hitch::line(format!(
            "first frame, {:.1} s after the start (the town was planned before the window opened)",
            game.t0.elapsed().as_secs_f64()
        ));
        // The power effects' WGSL materials (bubble film, ice):
        // added now so Engine builds their pipelines at the start.
        hw_client::powerfx::install_materials(world)?;
        // Meshes live on the graphics card only: Engine lets go of
        // its RAM copy once uploaded (feet still stand on them).
        // Robot parts are shattered the frame they are made, before
        // that. `HW_KEEP_MESHES=1` keeps the copies (to compare).
        if !hw_core::switch::set("HW_KEEP_MESHES") {
            world.set_cpu_meshes(engine::CpuMeshes::Release);
        }
        // The player's settings (screenshots keep full detail).
        let mut p = game.profile.clone();
        p.smooth &= !game.shooting;
        hw_client::settings::apply(world, &p);
        hw_client::settings::apply_volumes(world, &p);
        // Escape frees a pinned mouse and closes open panels; never quit.
        world.set_escape_quits(false);
        // `HW_SHADING=<flags>`: Engine's drawing checks from the start.
        if let Some(f) = hw_core::switch::number("HW_SHADING") {
            world.set_debug_shading(f);
        }
        // `HW_CRASH_TEST=1`: crash at once (tries the crash reporter).
        if hw_core::switch::set("HW_CRASH_TEST") {
            panic!("HW_CRASH_TEST asked for a crash");
        }
        hw_client::lighting::set_sky(world, game_hour());
        world.set_moons(moons())?;
        if let Some(t) = game.title_screen.as_mut() {
            t.enter(world);
            let (eye, yaw, pitch) = t.camera(&game.generated.world, &game.solids);
            world.look_first_person(eye, yaw, pitch);
        }
        // Behind the title the town builds bit by bit while you look.
        // On a direct launch (no title, interactive), hand the window to
        // Engine's dedicated loading-screen thread first so it animates
        // smoothly while `town.build_all` and `extras::spawn_now` run on
        // the following frames. Headless screenshots skip the screen.
        if game.title_screen.is_none() && !game.shooting {
            world.show_loading(heroworld_loading_screen("Entering the city..."));
            world.set_loading_progress(0.05);
            game.direct_load = 1;
            return Ok(true);
        }
        let eye = world.camera().eye();
        let eye = DVec2::new(eye.x as f64, eye.z as f64);
        let all_now = game.title_screen.is_none() || game.shooting;
        if all_now {
            game.town.build_all(world, eye);
            game.extras = hw_client::extras::spawn_now(
                world,
                game.generated.world.clone(),
                game.town.green.clone(),
            )?;
            game.extras_loaded = true;
            // `HW_VIEW=capsule`: a tube capsule standing at the
            // nearest platform, for a close-up.
            if game.view == "capsule" {
                if let Some((p, d)) = hw_client::deepview::capsule_spot(
                    &game.generated.world,
                    game.generated.world.spawn_line().0,
                ) {
                    let place = Place::new(p.x as f32, p.y as f32, p.z as f32)
                        .with_yaw_deg(engine::flat::yaw_of(d) as f32);
                    let e = world.place(hw_client::deepview::capsule_mesh(), place)?;
                    game.extras.entities.push(e);
                }
            }
            if let Some(v) = game.extras.props.as_mut() {
                v.update(eye, f64::INFINITY);
                v.flush(world)?;
            }
            if let Some(w) = game.extras.waterfront.as_mut() {
                w.update(world, eye, false);
            }
        }
    }
    Ok(false)
}
