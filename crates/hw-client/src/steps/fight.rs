//! The fight's steps of a frame of play: effects, robots, and the hero's sheet.

use crate::*;

/// The fight follows the fighters, and our sheet as the host has it: a level up shows, the file is kept.
pub(crate) fn fight_and_sheet(
    game: &mut Game,
    session: &mut Session,
    world: &mut World,
    frame: &Frame,
    who: &Present,
) -> EngineResult<()> {
    let (mine, heroes) = (who.mine, &who.heroes);
    let me_state = mine.and_then(|id| heroes.iter().find(|e| e.id == id));
    hw_client::hitch::mark("fight");
    game.fight.update(world, frame.dt, heroes, me_state);
    // Our sheet as the host has it: a level up shows, the file is kept.
    if let Some(s) = session.take_sheet() {
        let before = hw_sim::progress::level_of(game.my_sheet.lifetime);
        let after = hw_sim::progress::level_of(s.lifetime);
        if game.sheet_synced && after > before {
            game.powers.level_up(after);
            game.power_pose_until = frame.time + POWER_POSE_SECONDS;
        }
        // Synced once the host has our hero: the very sheet we sent,
        // or the same origin with at least as much karma (the host
        // may tidy a sheet, and a file that never matched would
        // never be saved again).
        let ours =
            |f: &hw_net::Sheet| f.origin == s.origin && s.lifetime >= f.lifetime && f.lifetime > 0;
        if game.hero_file.as_ref() == Some(&s) || game.hero_file.as_ref().is_some_and(ours) {
            game.sheet_synced = true;
        }
        if game.sheet_synced && !game.cheated {
            game.hero_file = Some(s.clone());
            game.sheet_dirty = true;
        }
        game.my_sheet = s;
    }
    if game.sheet_dirty && frame.time - game.sheet_saved_at > 3.0 {
        save_hero(game.hero_file.clone());
        game.sheet_dirty = false;
        game.sheet_saved_at = frame.time;
    }
    game.powers.update(frame.dt);
    Ok(())
}

/// What the server says happened: effects, the sights' wisps and gates, rescue bubbles, robots, safes, police cars and getaway cars.
pub(crate) fn effects_and_robots(
    game: &mut Game,
    session: &mut Session,
    world: &mut World,
    frame: &Frame,
    who: &Present,
) -> EngineResult<()> {
    let (heroes, mine) = (&who.heroes, who.mine);
    // HW_COMBO_SHOW=<combo code>: that combo goes off on the screen
    // once a second at the nearest villain (screenshots).
    if let Some(code) = game.show_combo {
        if frame.time.floor() != (frame.time - frame.dt).floor() {
            let eye = world.camera().eye();
            game.fight.show_combo(world, code, eye, heroes);
        }
    }
    let (events, now) = session.take_fx();
    for line in session.take_server_log() {
        hw_client::devlog::add(line);
    }
    game.fight.muzzles = game.robots.muzzles(world);
    game.fight
        .on_fx(world, &events, now, mine, &game.hero_entities, heroes);
    // The sights: wisps, springs, waystones and the courses' gates.
    hw_client::hitch::mark("sights");
    if let Some(x) = game.extras.explore.as_mut() {
        x.on_fx(world, &events, mine, &game.my_sheet.finds);
        x.update(
            world,
            world.camera().eye(),
            session.my_position(heroes).map(|p| p.as_vec3()),
            &game.my_sheet.finds,
            frame.time as f64,
            frame.dt,
        )?;
    }
    // Rescue bubbles take the rescue's own people; those set down
    // in the street walk off.
    for (key, at, hurt) in std::mem::take(&mut game.fight.bubbled) {
        if let Some((who, lift)) = game.radio.into_bubble(world, at, hurt) {
            game.fight.bubbles.hold(world, key, who, lift, !hurt);
        }
    }
    for (who, feet, dir) in std::mem::take(&mut game.fight.bubbles.landed) {
        game.radio.walk_off(world, who, feet, dir);
    }
    let muzzles = game.fight.muzzles.clone();
    game.robots
        .on_fx(world, &mut game.fight, &events, heroes, &muzzles, mine);
    hw_client::hitch::mark("robots");
    game.robots.update(world, heroes, frame.dt)?;
    // The hideouts' safes, and where they stand for the things in them.
    game.safes.update(world, heroes)?;
    game.police_view.update(world, heroes, frame.dt)?;
    // The sacks in a heist's car (a car caught in flight is full).
    let loot: Vec<hw_client::getawayview::Loot> = game
        .cases
        .cases
        .values()
        .filter(|s| s.stage == hw_sim::missions::INSIDE)
        .filter_map(|s| {
            use hw_client::getawayview::{Loot, SACKS};
            let sacks = match s.kind {
                hw_sim::missions::CaseKind::Heist => (s.gauge * SACKS as f32).round() as usize,
                hw_sim::missions::CaseKind::Chase => SACKS,
                _ => return None,
            };
            Some(Loot {
                car: s.mark,
                at: s.at,
                sacks,
            })
        })
        .collect();
    game.getaways.update(world, heroes, &loot, frame.dt)?;
    // A case after something that moves points at it where it is.
    game.cases.follow(heroes);
    game.cases.safes = heroes
        .iter()
        .filter(|e| e.kind == hw_net::EntityKind::Safe)
        .map(|e| {
            let (at, facing) = hw_client::safeview::stands(e);
            (at.as_vec3(), facing.as_vec2())
        })
        .collect();
    game.robots.music(world, heroes);
    Ok(())
}
