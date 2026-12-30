//! The street life's step of a frame of play.

use crate::*;

/// Life in the streets round the camera: butterflies and birds, cats, the fans and the paper, street performers and the night club.
pub(crate) fn street_life(
    game: &mut Game,
    session: &mut Session,
    world: &mut World,
    frame: &Frame,
    who: &Present,
    at: Moment,
) -> EngineResult<()> {
    let (heroes, mine) = (&who.heroes, who.mine);
    let Moment {
        hour,
        game_time,
        eye2,
        eye,
        dt,
        ..
    } = at;
    // Ambient wildlife (butterflies, songbirds, fireflies, midges, moths)
    // runs alongside HeroWorld's sci-fi critters; loud powers startle flocks.
    if let Some(ac) = game.ambient_critters.as_mut() {
        for (at, radius) in game.fight.startles.drain(..) {
            ac.startle(at, radius);
        }
        let ground = hw_client::critterview::TownCritterGround {
            town: game.generated.world.clone(),
            green: game.town.green.clone(),
        };
        let focus = session
            .my_position(heroes)
            .map_or_else(|| world.camera().eye(), |p| p.as_vec3());
        let movers: Vec<Vec3> = heroes
            .iter()
            .take(16)
            .map(|h| Vec3::new(h.pos[0] as f32, h.pos[1] as f32, h.pos[2] as f32))
            .collect();
        let daylight = ((hour - 5.5).min(20.0 - hour) / 2.0).clamp(0.0, 1.0);
        ac.update(
            world,
            &ground,
            &CritterScene {
                focus,
                daylight,
                movers: &movers,
            },
            frame.dt,
        )?;
    } else {
        game.fight.startles.clear();
    }
    // House cats round the hero, while they are out on the streets.
    hw_client::hitch::mark("cats");
    if game.critters_on && {
        // (Nobody sees them from below ground.)
        let eye = world.camera().eye();
        let at = glam::DVec2::new(eye.x as f64, eye.z as f64);
        eye.y as f64 > game.generated.world.ground(at) - 3.0
    } {
        let me = session.my_position(heroes);
        let focus = me.map_or_else(|| world.camera().eye(), |p| p.as_vec3());
        let others: Vec<Vec3> = heroes
            .iter()
            .map(|h| Vec3::new(h.pos[0] as f32, h.pos[1] as f32, h.pos[2] as f32))
            .filter(|p| {
                let d = p.distance(focus);
                d > 0.5 && d < 40.0
            })
            .take(8)
            .collect();
        let daylight = ((hour - 5.5).min(20.0 - hour) / 2.0).clamp(0.0, 1.0);
        game.cats.update(
            world,
            &game.generated.world,
            &game.town.green,
            focus,
            &others,
            daylight,
            frame.dt,
        )?;
    }
    // Fame, after the crowd moved: fans' looks, the autograph book,
    // what those who stopped say, the paper.
    {
        let me = mine.and_then(|id| {
            let h = heroes.iter().find(|h| h.id == id)?;
            Some((
                id,
                Vec3::new(h.pos[0] as f32, h.pos[1] as f32, h.pos[2] as f32),
                Vec3::from_array(h.vel).length(),
            ))
        });
        game.fame_hero = me.map(|m| m.1);
        game.fame.update(
            world,
            &mut game.crowd,
            game.actors.as_ref(),
            game.my_look.as_ref(),
            &game.my_sheet,
            &game.name,
            &game.generated.area,
            me,
            game_time,
        )?;
        if game.demo_headline && frame.first {
            game.fame.demo_headline(&game.name);
        }
        // The newsboys cry the latest edition.
        game.street.headline = game.fame.latest.as_ref().map(hw_client::headlines::cry);
        // The hero's base: what the deeds were worth, the trophies
        // under their bells while we are near.
        if !game.base_sited {
            game.base_sited = true;
            game.base.set_town(world, &game.generated.world);
        }
        for deed in game.fame.told.drain(..) {
            game.base.note(&deed);
        }
        let eye = world.camera().eye();
        game.base.update(world, eye, game.fame_hero)?;
        if game.base.shelf != game.trophies_saved {
            game.trophies_saved = game.base.shelf.clone();
            if game.demo_trophies.is_none() {
                save_trophies(&game.trophies_saved);
            }
        }
        // New cuttings go to the hero's file: on this thread, like
        // the cabinet's saves, so the two never race over the profile.
        if game.fame.cuttings != game.cuttings_saved {
            game.cuttings_saved = game.fame.cuttings.clone();
            // (The screenshots' sample pages are not the hero's.)
            if !game.demo_headline {
                save_cuttings(&game.cuttings_saved);
            }
        }
    }
    // Street performers, odd folk and the night club round the camera.
    // (`HW_STREETLIFE=0` turns it off, to measure without it.)
    if !hw_core::switch::is("HW_STREETLIFE", "0") {
        let hero_at = session.my_position(heroes).map(|p| p.as_vec3());
        // Villains carrying something off: their bodies.
        game.fight.loot.retain(|id, _| {
            heroes.iter().any(|h| {
                h.id == *id
                    && h.combat
                        .is_none_or(|c| c.status == hw_net::Status::Standing)
            })
        });
        let carried: Vec<(EntityId, u16)> = game
            .fight
            .loot
            .iter()
            .filter_map(|(id, l)| game.hero_entities.get(id).map(|e| (e.0, *l)))
            .collect();
        game.street.update(
            world,
            &game.citizens,
            &game.alarms,
            &game.models,
            game.actors.as_ref(),
            eye2,
            eye,
            hero_at,
            &carried,
            game_time + game.act_skip,
            dt,
        )?;
    }
    Ok(())
}
