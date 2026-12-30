//! The input's step of a frame of play.

use crate::*;

/// Hero input, relative to where the camera faces: keys, the mouse, powers, flight, rides and the free camera.
pub(crate) fn hero_input(
    game: &mut Game,
    session: &mut Session,
    world: &mut World,
    frame: &Frame,
    creating: bool,
) -> EngineResult<hw_net::InputState> {
    let input = &frame.input;
    hw_client::hitch::mark("hero input");
    // The debug log: every key the game got, and any the window got
    // that the game did not (the UI kept them).
    if let Some(k) = input.last_key_down() {
        hw_client::devlog::add(format!("key {k:?}"));
    } else {
        let ctx = frame.ui.ctx();
        let kept: Vec<String> = ctx.input(|i| {
            i.events
                .iter()
                .filter_map(|e| match e {
                    engine::ui::egui::Event::Key {
                        key,
                        pressed: true,
                        repeat: false,
                        ..
                    } => Some(format!("{key:?}")),
                    _ => None,
                })
                .collect()
        });
        if !kept.is_empty() {
            hw_client::devlog::add(format!(
                        "keys {kept:?} reached the window but not the game (UI wants keyboard {}, pointer {})",
                        ctx.wants_keyboard_input(),
                        ctx.wants_pointer_input()
                    ));
        }
    }
    // Hero input, relative to where the camera faces.
    let mut hero_input = hw_net::InputState::default();
    let my_kit = hw_sim::combat::Kit::of(&game.my_sheet);
    let can_fly = my_kit.travels(hw_sim::powers::travel::FLY);
    if !can_fly {
        game.hero_flies = false;
    }
    if input.pressed(Key::B) && !creating {
        game.powers.open = !game.powers.open;
    }
    // Clicks on a window are not punches.
    if !frame.ui.ctx().input(|i| i.focused) {
        game.focus_click = true;
    } else if !input.mouse_down(MouseButton::Left) {
        game.focus_click = false;
    }
    hero_keys(
        game,
        session,
        world,
        frame,
        &mut hero_input,
        &my_kit,
        creating,
    )?;
    Ok(hero_input)
}

/// The hero's own keys and mouse (not while the free camera flies): moving, jumping and flying, targets, powers, punches, and help for a teammate.
fn hero_keys(
    game: &mut Game,
    session: &mut Session,
    world: &mut World,
    frame: &Frame,
    hero_input: &mut hw_net::InputState,
    my_kit: &hw_sim::combat::Kit,
    creating: bool,
) -> EngineResult<()> {
    let input = &frame.input;
    let can_fly = my_kit.travels(hw_sim::powers::travel::FLY);
    let on_ui = frame.ui.ctx().is_pointer_over_area() || game.focus_click;
    if !game.flying {
        if input.pressed(Key::V) {
            if can_fly {
                game.hero_flies = !game.hero_flies;
            } else {
                game.fight.say("Flight is in the travel tree (B: powers)");
            }
        }
        if input.pressed(Key::R) && !creating && !on_ui_keys(frame) {
            game.autorun = !game.autorun;
        } else if input.pressed(Key::S) {
            game.autorun = false;
        }
        let mut dir = input.move_dir_xz(game.hero_cam.yaw);
        if let Some(s) = game.portal_script.as_mut() {
            if session.my_hero().is_some() {
                s.clock += frame.dt;
                s.time_frame(frame.dt);
            }
            if s.walking() {
                dir = Camera::facing_xz(game.hero_cam.yaw);
            }
        }
        if game.auto_walk || game.autorun {
            dir = autorun_dir(dir, Camera::facing_xz(game.hero_cam.yaw));
        }
        if game.hero_flies {
            // Forward follows the camera up and down, so you fly where you look.
            let flat = Camera::facing_xz(game.hero_cam.yaw);
            let ahead = dir.dot(flat);
            dir = dir - flat * ahead
                    // The camera looks down at the hero a little; level that out.
                    + Camera::direction(game.hero_cam.yaw, game.hero_cam.pitch + 12.0) * ahead;
            dir = dir.clamp_length_max(1.0);
        }
        hero_input.move_x = dir.x;
        hero_input.move_y = if game.hero_flies { dir.y } else { 0.0 };
        hero_input.move_z = dir.z;
        hero_input.jump = input.down(Key::Space);
        hero_input.descend = input.down(Key::Ctrl);
        hero_input.fly = game.hero_flies;
        hero_input.boost = input.down(Key::Shift);
        // Left mouse punches, Q fires an energy blast, both where the
        // camera looks (levelled a little, as it looks down at the hero).
        hero_input.smash = input.mouse_down(MouseButton::Left) && !on_ui;
        hero_input.blast = input.down(Key::Q);
        hero_input.aim =
            Camera::direction(game.hero_cam.yaw, game.hero_cam.pitch + 10.0).to_array();
        // Grapple Swing: F held hooks what the camera aims at; the
        // line is drawn to the same spot the server swings from.
        hero_input.grapple = input.down(Key::F)
            && !creating
            && !on_ui_keys(frame)
            && game.my_sheet.has(hw_net::PowerId(9));
        if hero_input.grapple {
            if let Some(feet) = session.my_position(&game.drawn) {
                let range =
                    hw_sim::grapple_range(hw_sim::progress::level_of(game.my_sheet.lifetime));
                if let Some(hook) =
                    hw_sim::grapple_anchor(&game.generated.obstacles, feet, hero_input.aim, range)
                {
                    let hand = feet + glam::DVec3::Y * hw_sim::GRAPPLE_HAND;
                    fightview::beam(
                        world,
                        hand.as_vec3(),
                        hook.as_vec3(),
                        rgb(255, 235, 170),
                        rgb(200, 150, 70),
                    );
                }
            }
        }
        // Fighting: keys, target, revive.
        let me_state = session
            .my_hero()
            .and_then(|id| game.drawn.iter().find(|e| e.id == id));
        let click_ray = world.cursor_ray(frame);
        let cam = world.camera();
        let look = (cam.target() - cam.eye()).normalize_or_zero();
        let alt = frame.ui.ctx().input(|i| i.modifiers.alt);
        // The friendly target: F1-F4, or a click on a teammate (which
        // does not also punch).
        game.team.keys(frame.ui.ctx());
        let ally_hit = !on_ui
            && input.mouse_clicked(MouseButton::Left)
            && game.team.click(&game.drawn, click_ray);
        let f = game.fight.input(
            input,
            me_state,
            &game.drawn,
            cam.eye(),
            look,
            fightview::Bar {
                sheet: Some(&game.my_sheet),
                tray: &game.powers.tray,
                alt,
                click_ray: (!on_ui && !ally_hit).then_some(click_ray),
            },
        );
        game.click_picked =
            (game.click_picked || f.picked || ally_hit) && input.mouse_down(MouseButton::Left);
        if game.click_picked {
            hero_input.smash = false;
        }
        if f.power != 0 && !(on_ui && f.power == hw_net::PowerId::STRIKE.0) {
            game.pending_power = f.power;
        }
        // HW_CARRY=1: every villain carries an augment (screenshots
        // of the gems and the drops).
        if game.carry_all {
            session.debug_carry();
        }
        if let Some(element) = game.cling_all {
            session.debug_cling(element);
        }
        // HW_AUTOFIGHT=1 fights on its own (for screenshots): bolts
        // while there is energy, punches up close.
        if game.auto_fight
            && (frame.time / 0.75).floor() != ((frame.time - frame.dt) / 0.75).floor()
        {
            if game.fight.target.is_none() {
                let eye = cam.eye();
                let t = fightview::pick_target(&game.drawn, eye, look, |e| {
                    game.fight.sees(me_state, eye, e)
                });
                game.fight.target = t;
            }
            let close = me_state
                .zip(
                    game.fight
                        .target
                        .and_then(|t| game.drawn.iter().find(|e| e.id == t)),
                )
                .is_some_and(|(m, t)| {
                    glam::DVec3::from_array(m.pos).distance(glam::DVec3::from_array(t.pos)) < 2.6
                });
            // Every keyed power the hero has, in turn (the blast
            // between them); punches up close.
            let blast = my_kit.blast.map_or(1, |b| b.0);
            let every: Vec<u8> = my_kit
                .owned()
                .filter(|&p| !hw_sim::powers::is_free(p) && hw_client::tray::keyed(p))
                // Toggles would only flip on and off.
                .filter(|&p| !hw_sim::powers::def_of(p).toggle)
                .flat_map(|p| [blast, p.0])
                .collect();
            let turn = if !game.auto_turn.is_empty() {
                &game.auto_turn[..]
            } else if every.is_empty() {
                &[1u8][..]
            } else {
                &every[..]
            };
            let k = (frame.time / 0.75) as usize % turn.len();
            let want = Some(hw_net::PowerId(turn[k])).filter(|p| game.my_sheet.has(*p));
            game.pending_power = match want {
                Some(p) if !(close && p.0 == blast) => p.0,
                _ if close => 1,
                _ => blast,
            };
            // With `HW_TRICK`, the sidekick is called once and left
            // to stand about.
            let have_pal = game.drawn.iter().any(|e| {
                e.kind == hw_net::EntityKind::Sidekick
                    && e.mount.map(|m| m.0) == me_state.map(|m| m.id)
            });
            if game.force_trick.is_some() && (have_pal || game.fight.target.is_some()) {
                game.pending_power = 0;
            }
        }
        if let Some(s) = game.portal_script.as_mut() {
            if let Some(p) = s.press() {
                game.pending_power = p.0;
            }
            if std::mem::take(&mut s.back) {
                let a = hero_input.aim;
                hero_input.aim = [-a[0], a[1], -a[2]];
            }
            if let Some(shot) = s.shot() {
                world.queue_screenshot(shot);
            }
            if s.done() {
                world.request_exit();
            }
        }
        let f = fightview::FightInput {
            target: game.fight.target,
            ..f
        };
        hero_input.target = f.target;
        hero_input.ally = game.team.ally;
        // `HW_HOLD=1` (screenshots): the help key held down.
        hero_input.revive = f.revive || game.hold_help;
        hero_input.hospital = f.hospital;
        let down = me_state
            .and_then(|m| m.combat)
            .is_some_and(|c| c.status != hw_net::Status::Standing);
        if down {
            // Down or carried: no running about (the server agrees).
            hero_input.move_x = 0.0;
            hero_input.move_y = 0.0;
            hero_input.move_z = 0.0;
            hero_input.jump = false;
        }
        if down {
            hero_input.smash = false;
            hero_input.blast = false;
        }
    }
    Ok(())
}
