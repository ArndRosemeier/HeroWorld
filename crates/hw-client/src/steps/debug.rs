//! The debug menu's step of a frame.

use crate::*;

/// Ctrl+Shift+F12: the debug menu (see `debugmenu.rs`), and what it was asked to do.
pub(crate) fn debug_menu(
    game: &mut Game,
    session: &mut Session,
    world: &mut World,
    frame: &Frame,
) -> EngineResult<()> {
    // Ctrl+Shift+F12: the debug menu (see `debugmenu.rs`).
    if hw_client::debugmenu::hotkey(frame.ui.ctx()) {
        game.debug.open = !game.debug.open;
        if game.debug.open {
            world.set_pointer_lock(false);
        }
    }
    if game.debug.open {
        use hw_client::debugmenu::{self as dm, DebugAction as A};
        game.debug.find_places(
            game.world_seed ^ game.world_people.to_bits(),
            &game.generated.area,
            &game.solids,
        );
        let me = session.my_position(&game.drawn);
        let mut calls: Vec<(u32, &'static str, f32)> = game
            .radio
            .calls
            .iter()
            .map(|(id, c)| {
                let d = me.map_or(0.0, |m| m.as_vec3().distance(c.at));
                (*id, c.kind.name(), d)
            })
            .collect();
        calls.sort_by(|a, b| a.2.total_cmp(&b.2));
        let info = dm::DebugInfo {
            sheet: &game.my_sheet,
            calls,
            hour: game_hour(),
            local: !session.joined(),
            unsaved: game.cheated,
            shading: world.debug_shading(),
        };
        let at = me.unwrap_or_else(|| world.camera().eye().as_dvec3());
        for a in game.debug.ui(frame.ui.ctx(), &info) {
            // Puts the hero at `p`, looking along `facing`.
            let mut go =
                |session: &mut Session, world: &mut World, p: glam::DVec3, facing: DVec2| {
                    hw_client::hitch::event(format!(
                        "debug menu: went to {:.0}, {:.0}, {:.0}",
                        p.x, p.y, p.z
                    ));
                    session.teleport(p);
                    world.reset_eye_adaptation();
                    game.flying = false;
                    game.hero_cam.yaw = engine::flat::yaw_of(facing) as f32;
                    game.hero_cam.pitch = -12.0;
                };
            match a {
                A::Go(i) => {
                    let Some(p) = game.debug.places.get(i).cloned() else {
                        continue;
                    };
                    if p.fly && !game.my_sheet.has(hw_net::PowerId(5)) {
                        game.fight.say("Flight first: Hero tab, Buy the whole tree");
                        continue;
                    }
                    go(session, world, p.at, p.facing);
                    if p.fly {
                        game.hero_flies = true;
                    }
                    game.fight.say(&p.name);
                }
                A::GoCall(id) => {
                    let Some(c) = game.radio.calls.get(&id) else {
                        continue;
                    };
                    let c2 = DVec2::new(c.at.x as f64, c.at.z as f64);
                    let p = c2 + c.facing * 14.0;
                    let to = dm::clear_near(&game.solids, p, None).unwrap_or(glam::DVec3::new(
                        p.x,
                        game.generated
                            .world
                            .ground(p)
                            .max(hw_gen::urban::world::WATER_LEVEL)
                            + 0.3,
                        p.y,
                    ));
                    go(
                        session,
                        world,
                        to,
                        (c2 - DVec2::new(to.x, to.z)).normalize_or(DVec2::X),
                    );
                }
                A::Level(l) => {
                    game.cheated = true;
                    session.debug_sheet(move |s| dm::at_level(s, l));
                }
                A::Karma(k) => {
                    game.cheated = true;
                    session.debug_sheet(move |mut s| {
                        s.karma = s.karma.saturating_add(k);
                        s
                    });
                }
                A::BuyAll => {
                    game.cheated = true;
                    session.debug_sheet(dm::buy_all);
                }
                A::Element(e) => {
                    game.cheated = true;
                    session.debug_sheet(move |mut s| {
                        s.element = e.code();
                        s
                    });
                }
                A::ClearPowers => {
                    game.cheated = true;
                    session.debug_sheet(dm::clear_powers);
                }
                A::Augments => {
                    game.cheated = true;
                    session.debug_sheet(|mut s| {
                        let level = hw_sim::progress::level_of(s.lifetime);
                        dm::give_augments(&mut s, level);
                        s
                    });
                }
                A::Regard(f, by) => {
                    game.cheated = true;
                    session.debug_sheet(move |s| dm::regard(s, f, by));
                }
                A::ResetRegard => {
                    game.cheated = true;
                    session.debug_sheet(dm::reset_regard);
                }
                A::Heal => session.debug_heal(),
                A::RestoreHero => {
                    if let Some(s) = game.hero_file.clone() {
                        session.send_sheet(s);
                    }
                    game.cheated = game.cheat_level.is_some();
                }
                A::Incident(hw_sim::incidents::IncidentKind::Collapse) => {
                    if session.debug_collapse(at).is_none() {
                        game.fight.say("No small building to bring down near here");
                    }
                }
                A::CityEvent(k) => {
                    session.debug_city_event(k);
                    game.fight.say(&format!(
                        "Starting: {} (the sirens tell you where)",
                        k.name()
                    ));
                }
                A::Nemesis(gang, beaten) => {
                    game.cheated = true;
                    session.debug_nemesis(gang, beaten);
                    game.fight
                        .say("Your nemesis is on the way: stay in the street");
                }
                A::Incident(k) => {
                    session.debug_incident(k);
                    game.fight
                        .say(&format!("Starting: {} (Go to lists it)", k.name()));
                }
                A::BlastBuilding => {
                    if session.debug_blast(at).is_none() {
                        game.fight.say("No building near here");
                    }
                }
                A::WreckCars => {
                    let n = session.wreck_cars(at, 45.0);
                    game.fight.say(&format!("Wrecked {n} cars"));
                }
                A::SmashProps => {
                    let n = session.debug_smash_props(&game.generated, at, 25.0);
                    game.fight.say(&format!("Knocked over {n} things"));
                }
                A::KnockPeople => {
                    let n = game.crowd.knock_down(world, at.as_vec3() + Vec3::Y, 10.0);
                    game.fight.say(&format!("Knocked over {n} people"));
                }
                A::BreakColossus => {
                    game.colossus_breaks = (game.colossus_breaks + 1).min(8);
                    session.debug_break_colossus(game.colossus_breaks);
                }
                A::Hour(h) => {
                    // Windows follow by glow channel: no rebuild.
                    set_game_hour(h);
                    hw_client::lighting::set_sky(world, h);
                    game.citizens.set_hour(h as f64);
                }
                A::FastForward(s) => session.fast_forward(s * hw_sim::TICK_HZ),
                A::FreeCamera => {
                    game.flying = !game.flying;
                    if game.flying {
                        game.fly.yaw_deg = game.hero_cam.yaw;
                        game.fly.pitch_deg = game.hero_cam.pitch;
                    }
                }
                A::Cutaway => {
                    let mut changed = game.town.cells_near(game.town.cut_focus, CUT_REACH);
                    game.town.cut_focus = DVec2::new(at.x, at.z);
                    game.town.cut_on = !game.town.cut_on;
                    changed.extend(game.town.cells_near(game.town.cut_focus, CUT_REACH));
                    game.town.rebuild(world, changed);
                    world.reset_eye_adaptation();
                }
                A::CutLevel(step) => {
                    game.town.cut_level = (game.town.cut_level as i32 + step).clamp(0, 40) as u32;
                    let changed = game.town.cells_near(game.town.cut_focus, CUT_REACH);
                    game.town.rebuild(world, changed);
                }
                A::Map => game.town_map.toggle(game.radio.hero_at),
                A::Rebuild(surface) => {
                    game.quality_log.mark(if surface {
                        "redo window surface"
                    } else {
                        "rebuild screen buffers"
                    });
                    world.request_renderer_rebuild(surface, !surface);
                }
                A::GpuCheck => {
                    game.quality_log.mark("GPU mesh check");
                    world.request_gpu_check();
                }
                A::Reupload(meshes) => {
                    game.quality_log.mark(if meshes {
                        "re-upload meshes"
                    } else {
                        "re-upload textures"
                    });
                    world.request_gpu_reupload(meshes, !meshes);
                }
                A::Shading(flags) => {
                    game.quality_log.mark(&format!("drawing checks {flags}"));
                    world.set_debug_shading(flags);
                }
            }
        }
    }
    Ok(())
}
