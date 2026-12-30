//! The game menu's step of a frame, with the notices that come before it.

use crate::*;

/// The start of a frame of play: the version corner, notices, the chat line's keys and the game menu.
pub(crate) fn menus(
    game: &mut Game,
    session: &mut Session,
    world: &mut World,
    frame: &Frame,
) -> EngineResult<()> {
    let open_at = session.open_address();
    version_corner(
        &frame.ui,
        &mut game.whats_new,
        session.room_code(),
        open_at.as_deref(),
    );
    // `HW_FAME_DEMO=<seconds>` (screenshots): the hero starts where
    // the most townsfolk walk past at that time of the town's clock,
    // looking their way.
    if let (true, Some(t)) = (frame.first, hw_core::switch::number::<f64>("HW_FAME_DEMO")) {
        let folk = game
            .citizens
            .near(DVec2::new(game.spawn.x, game.spawn.y), 500.0, t, 4000);
        let flat = |c: &hw_sim::citizens::Citizen| DVec2::new(c.pos.x, c.pos.z);
        let best = folk
            .iter()
            .filter(|c| {
                c.speed > 0.1
                    && c.look < hw_sim::citizens::LOOKS
                    && !game.citizens.on_carriageway(flat(c), 0.5)
            })
            .max_by_key(|c| {
                folk.iter()
                    .filter(|o| flat(o).distance(flat(c)) < 7.0)
                    .map(|o| {
                        // Fans count for more: the shot is for them.
                        let fan = hw_sim::fame::is_fan(
                            Seed(game.world_seed),
                            o.id,
                            hw_sim::fame::Fame::Legend,
                        );
                        1 + 10 * fan as usize
                    })
                    .sum::<usize>()
            });
        if let Some(c) = best {
            // `HW_FAME_AHEAD` (m in front of them, default 3) and
            // `HW_FAME_TURN` (camera, degrees) frame the shot.
            let num = |k: &str, d: f64| hw_core::switch::number(k).unwrap_or(d);
            let ahead = num("HW_FAME_AHEAD", 3.0);
            let at = c.pos + DVec3::new(c.facing.x, 0.0, c.facing.y) * ahead;
            game.start_at = Some(at + DVec3::Y * 0.3);
            game.hero_cam.yaw =
                engine::flat::yaw_of(-c.facing) as f32 + num("HW_FAME_TURN", 0.0) as f32;
        }
    }
    if let Some(p) = game.start_at.take() {
        session.teleport(p);
        world.reset_eye_adaptation();
        if let Some(yaw) = hw_core::switch::number("HW_YAW") {
            game.hero_cam.yaw = yaw;
        }
        hw_client::hitch::event(format!("started at {:.0}, {:.0}, {:.0}", p.x, p.y, p.z));
    }
    driver_notice(&frame.ui, world, &mut game.driver_note);
    if game.crash_noted != Some(game.world_seed) {
        game.crash_noted = Some(game.world_seed);
        hw_client::crash::note("world seed", game.world_seed);
        hw_client::crash::note("people", game.world_people);
        hw_client::crash::note("room", session.room_code().unwrap_or("none"));
    }
    // Enter opens the chat line, Escape closes it. Before the menu,
    // so the Escape that closes the line opens no menu; Engine never
    // quits on Escape (`set_escape_quits(false)` on frame 1).
    let menus_open =
        game.menu.open || game.debug.open || game.powers.open || game.hero_file.is_none();
    let _ = game.chat.keys(frame.ui.ctx(), menus_open);
    // While typing the keys are the chat's: a locked pointer would let
    // them through to the hero (Engine only holds them back from a
    // free pointer), so it is freed until the line closes.
    if game.chat.typing && world.pointer_lock() {
        world.set_pointer_lock(false);
        game.chat_relock = true;
    } else if !game.chat.typing && game.chat_relock {
        world.set_pointer_lock(true);
        game.chat_relock = false;
    }
    // The menu (settings, controls, quit) opens from its button.
    game.menu.button(frame.ui.ctx());
    game.menu.hosting = open_at.is_some() || session.room_code().is_some();
    // The window's close button (and Alt+F4) while a hero plays goes
    // the menu's Quit way, so the hero is on disk first. Before this
    // point (loading, the title) Engine closes at once: nothing to save.
    world.set_handle_close(true);
    let mut menu_exit = game.menu.show(&frame.ui, world);
    if world.take_close_requested() {
        menu_exit = hw_client::settings::MenuExit::Quit;
    }
    match menu_exit {
        hw_client::settings::MenuExit::Stay => {}
        hw_client::settings::MenuExit::Quit => {
            // The hero is on disk before the window closes.
            if game.sheet_dirty && !game.cheated {
                save_hero(game.hero_file.clone());
            }
            save_tray(&game.powers.tray);
            save_cabinet(&game.cases.filed);
            if !game.demo_headline {
                save_cuttings(&game.fame.cuttings);
            }
            if game.demo_trophies.is_none() {
                save_trophies(&game.base.shelf);
            }
            // Nothing else is worth waiting for: leaving the
            // frame loop takes a whole town apart piece by piece,
            // and quitting took 7 to 8 s that way (measured on
            // 0.341, the watchdog's 5 s among them). The others are
            // told, the hero is on disk, and the system takes back
            // the rest at once.
            hw_client::heroslots::exit_watchdog();
            session.leave();
            Profile::flush();
            hw_client::heroslots::hard_exit(0);
        }
        hw_client::settings::MenuExit::Title => {
            // Everything the hero owns goes to disk first. The
            // window then closes, which stops every worker and the
            // server (friends are told), and `main` starts the game
            // again from its title screen: a fresh process is the
            // one teardown that cannot leak or race.
            if game.sheet_dirty && !game.cheated {
                save_hero(game.hero_file.clone());
            }
            save_tray(&game.powers.tray);
            save_cabinet(&game.cases.filed);
            if !game.demo_headline {
                save_cuttings(&game.fame.cuttings);
            }
            if game.demo_trophies.is_none() {
                save_trophies(&game.base.shelf);
            }
            hw_client::hitch::event("back to the title screen");
            hw_client::heroslots::exit_watchdog();
            RESTART_AT_TITLE.store(true, std::sync::atomic::Ordering::SeqCst);
            world.request_exit();
        }
    }
    game.hero_cam.look = game.menu.look;
    Ok(())
}
