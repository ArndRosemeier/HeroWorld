//! The title screen's frame: the city behind it, the hero in the foreground, and the way into a game.

use crate::*;

/// A frame while the title shows: its hero and its city are kept up, and what
/// the player chose there (play, host, join, a new hero) is started.
///
/// It stays one long function: the title (`t`) is borrowed from the game from
/// the first line to the last, so its parts cannot take the game beside it.
pub(crate) fn title_frame(game: &mut Game, world: &mut World, frame: &Frame) -> EngineResult<()> {
    hw_client::hitch::mark("title");
    let Some(t) = game.title_screen.as_mut() else {
        return Ok(());
    };
    t.no_people = game.actors.is_none();
    // The hero in the foreground: built on the worker, the
    // creator's newest looks first.
    if let Some(p) = &game.actors {
        if let Some((key, look, mh)) = t.wanted_look() {
            p.request_look_with(key, look, mh, true);
        }
        let want = t.wanted_key();
        for b in p.finished() {
            match b.who {
                Who::Look(k) => {
                    t.hero_built(world, k, b.model.clone(), &b.initial_morphs)?;
                    if Some(k) == want {
                        game.asked.insert(b.who.clone());
                        if !b.initial_morphs.is_empty() {
                            game.model_morphs.insert(b.who.clone(), b.initial_morphs);
                        } else {
                            game.model_morphs.remove(&b.who);
                        }
                        game.models.insert(b.who.clone(), b.model);
                    }
                }
                _ => game.held.push(b),
            }
        }
        // Looks left behind in the creator are not kept.
        let mine = game
            .my_look
            .as_ref()
            .map(|l| looks::key_with(l, game.my_metahuman.as_ref()));
        game.models.retain(|w, _| match w {
            Who::Look(k) => Some(*k) == want || Some(*k) == mine,
            _ => true,
        });
        game.model_morphs.retain(|w, _| game.models.contains_key(w));
        game.asked.retain(|w| match w {
            Who::Look(k) => game.models.contains_key(w) || Some(*k) == mine,
            _ => true,
        });
    }
    // Another city finished planning: swap it in.
    if let Some((city, g)) = game.builds.poll() {
        hw_client::hitch::event(format!(
            "world {} ({} people) swapped in behind the title",
            city.seed, city.people
        ));
        hw_client::hitch::job("new world", None);
        game.stand_in = false;
        game.town.clear(world);
        game.extras.despawn(world);
        game.world_seed = city.seed;
        game.world_people = city.people;
        // A big city takes a while to free: not on this thread.
        hw_client::citybuild::dispose(std::mem::replace(&mut game.generated, g));
        game.solids = game.generated.obstacles.clone();
        game.town = TownView::new(game.generated.world.clone());
        game.minimap = hw_client::minimap::Minimap::new(game.generated.world.clone());
        game.town_map = hw_client::townmap::TownMap::new(game.generated.world.clone());
        game.sounds.stop(world);
        game.traffic = hw_sim::traffic::Traffic::new(game.generated.area.clone());
        game.citizens = std::sync::Arc::new(hw_sim::citizens::Citizens::new(
            game.generated.area.clone(),
            game.traffic.signals(),
        ));
        game.street.clear(world);
        game.street = hw_client::streetview::StreetView::new(game.generated.area.clone());
        game.citizens.set_hour(game_hour() as f64);
        game.stands = hw_sim::taxi::stands(&game.generated.area);
        game.area_job = None;
        game.area_held.clear();
        game.traffic_view.clear(world);
        game.radio.clear(world);
        game.city_events.clear(world);
        game.signal.clear(world);
        game.story.clear(world);
        game.cases.clear(world);
        game.riders.clear(world, &game.crowd);
        game.bus_folk.clear(world, &game.crowd);
        game.fame.clear(world, &mut game.crowd);
        game.base.clear(world);
        game.nemesis.clear();
        game.crowd.clear(world);
        game.sweepers.clear(world);
        game.critters.clear(world);
        game.cats.clear(world);
        if let Some(ac) = game.ambient_critters.as_mut() {
            ac.clear(world);
        }
        game.ambient_critters = if game.critters_on {
            Critters::new(CritterSettings::default(), game.generated.world.seed.0).ok()
        } else {
            None
        };
        game.fight.clear_vfx(world);
        // The new town's extras come in like the first ones.
        if let Some(l) = game.extras_load.take() {
            l.abandon(world);
        }
        game.extras_loaded = false;
    }
    if !game.extras_loaded && game.extras_load.is_none() && t.wants_heavy() && !game.builds.busy() {
        hw_client::hitch::event("props, trees and ground start loading behind the title");
        hw_client::hitch::line("props, trees and ground start loading behind the title");
        game.extras_load = Some(ExtrasLoad::start(
            game.generated.world.clone(),
            game.town.green.clone(),
        ));
    }
    let eye = world.camera().eye();
    let eye = DVec2::new(eye.x as f64, eye.z as f64);
    hw_client::hitch::mark("title town");
    // A hamlet standing in behind the cover is never seen.
    if !(game.stand_in && game.builds.busy()) {
        game.town.update_background(world, eye, TITLE_BUILD_MS);
    }
    if let Some(v) = game.extras.props.as_mut() {
        v.update(eye, TITLE_BUILD_MS * 0.5);
        v.flush(world)?;
    }
    if let Some(w) = game.extras.waterfront.as_mut() {
        w.update(world, eye, true);
    }
    let (built, wanted) = game.town.progress(eye);
    let building = game.builds.coming();
    // While a plan runs, the bar is the plan's own progress and
    // its stage; the town's cells count once it is there.
    let planning = game.builds.progress();
    let what = match (building, planning) {
        (Some(c), Some((_, stage))) if !stage.is_empty() => format!(
            "Building the {}: {}...",
            hw_client::citybuild::size_of(c.people).name.to_lowercase(),
            stage.to_lowercase()
        ),
        (Some(c), _) => format!(
            "Building the {}...",
            hw_client::citybuild::size_of(c.people).name.to_lowercase()
        ),
        (None, _) if wanted == 0 => String::new(),
        (None, _) => "Building the city...".into(),
    };
    // Planning the city is the first PLAN_SHARE of the bar and
    // drawing its cells the rest, so it never jumps back.
    const PLAN_SHARE: f32 = 0.8;
    let cells = if wanted == 0 {
        1.0
    } else {
        built as f32 / wanted as f32
    };
    let done = if game.builds.busy() {
        // Waiting to start (an older plan still stopping) shows
        // nothing yet.
        planning.map_or(0.0, |(f, _)| f * PLAN_SHARE)
    } else if wanted == 0 {
        1.0
    } else {
        PLAN_SHARE + (1.0 - PLAN_SHARE) * cells
    };
    t.set_world_ready(game.extras_loaded && !game.builds.busy(), cells);
    if game.swap_loading {
        world.set_loading_progress(done);
    }
    hw_client::hitch::mark("title screen");
    let mut choice = t.frame(
        world,
        frame,
        &game.generated.world,
        &game.solids,
        (done, &what),
    )?;
    // A joined world (or a new hero's) waits for its town.
    if choice.is_none() && !game.builds.busy() && done >= 1.0 {
        match game.waiting.take() {
            Some(Waiting::Joined(mut s)) => {
                s.attach_town(&game.generated);
                game.session = Some(*s);
            }
            Some(Waiting::Single) => choice = Some(Choice::Continue),
            Some(Waiting::Host) => choice = Some(Choice::Host),
            None => {}
        }
    }
    let live = City {
        seed: game.world_seed,
        people: game.world_people,
    };
    let mine = City {
        seed: t.profile.seed,
        people: t.profile.people,
    };
    // Play in `city` once it is there: Some(then) when it is
    // the one we have, else it is planned and `then` waits.
    let mut want_world = |city: City, then: Waiting| {
        game.builds.want(city, live);
        if city == live {
            return Some(then);
        }
        hw_client::hitch::job(
            "new world",
            Some(format!("seed {}, {} people", city.seed, city.people)),
        );
        game.waiting = Some(then);
        None
    };
    hw_client::hitch::mark("title choice");
    // The hero picked on the title (any of the twenty slots) is
    // the one played: take their name, file, tray and cabinet.
    if matches!(
        choice,
        Some(Choice::Continue | Choice::Host | Choice::Join(_))
    ) {
        t.profile.ensure_hero();
        if !hw_core::switch::set("HW_NAME") {
            game.name = t.profile.name.clone();
        }
        if game.cheat_level.is_none() && game.cheat_story.is_none() {
            game.hero_file = t.profile.hero.clone();
            game.my_sheet = game
                .hero_file
                .clone()
                .unwrap_or_else(hw_sim::progress::starter);
        }
        game.powers.tray = t.profile.tray.clone();
        game.cases.filed = t.profile.cabinet.clone();
        game.cabinet_saved = game.cases.filed.clone();
        game.fame.load(t.profile.cuttings.clone());
        game.cuttings_saved = game.fame.cuttings.clone();
        if game.demo_trophies.is_none() {
            game.base.load(t.profile.trophies.clone());
            game.trophies_saved = game.base.shelf.clone();
        }
    }
    match choice {
        Some(Choice::Continue) => {
            if want_world(mine, Waiting::Single).is_some() {
                game.session = Some(
                    Session::single(
                        Seed(game.world_seed),
                        &game.generated,
                        &game.name,
                        false,
                        t.profile.karma_rate,
                    )
                    .map_err(io)?,
                );
            }
        }
        Some(Choice::City(city)) => {
            if matches!(game.waiting, Some(Waiting::Joined(_))) {
                // A friend's world is on its way: it comes first.
                t.status = Some((
                    "You are joining a friend: your own city can wait.".into(),
                    true,
                ));
            } else {
                game.builds.want(city, live);
            }
        }
        Some(Choice::NewHero { name: n, .. }) => {
            game.name = n;
            t.profile.name = game.name.clone();
            // A new hero picks an origin first, and starts with
            // an empty tray and cabinet. (The title made their
            // slot: see `Title::new_hero`.)
            game.powers.tray = t.profile.tray.clone();
            game.cases.filed = t.profile.cabinet.clone();
            game.cabinet_saved = game.cases.filed.clone();
            game.fame.load(t.profile.cuttings.clone());
            game.cuttings_saved = game.fame.cuttings.clone();
            if game.demo_trophies.is_none() {
                game.base.load(t.profile.trophies.clone());
                game.trophies_saved = game.base.shelf.clone();
            }
            game.hero_file = None;
            game.my_sheet = hw_sim::progress::starter();
            if want_world(mine, Waiting::Single).is_some() {
                game.session = Some(
                    Session::single(
                        Seed(game.world_seed),
                        &game.generated,
                        &game.name,
                        false,
                        t.profile.karma_rate,
                    )
                    .map_err(io)?,
                );
            }
        }
        Some(Choice::Host) => {
            if want_world(mine, Waiting::Host).is_some() {
                match Session::single(
                    Seed(game.world_seed),
                    &game.generated,
                    &game.name,
                    true,
                    t.profile.karma_rate,
                ) {
                    Ok(s) => game.session = Some(s),
                    Err(e) => t.status = Some((format!("Could not open your world: {e}"), true)),
                }
            }
        }
        Some(Choice::Join(code)) => match Session::join(&code, &game.name) {
            Ok((mut s, seed, people)) => {
                let theirs = City { seed, people };
                if want_world(theirs, Waiting::Single).is_some() {
                    s.attach_town(&game.generated);
                    game.session = Some(s);
                } else {
                    game.waiting = Some(Waiting::Joined(Box::new(s)));
                }
            }
            Err(e) => t.status = Some((format!("Could not join: {e}"), true)),
        },
        Some(Choice::Quit) | None => {}
    }
    if game.waiting.is_some() && !game.swap_loading && !game.shooting {
        world.show_loading(heroworld_loading_screen("Building the city..."));
        world.set_loading_progress(done);
        game.swap_loading = true;
    }
    if game.session.is_some() {
        if game.swap_loading {
            world.set_loading_progress(1.0);
            world.hide_loading(0.35);
            game.swap_loading = false;
        }
        // Off we go: the camera swoops down to the hero.
        let (eye, yaw, pitch) = t.camera(&game.generated.world, &game.solids);
        game.swoop = Some(hw_client::startflight::StartFlight::new(eye, yaw, pitch));
        game.quality_log.mark("the game starts (title left)");
        game.hero_cam.yaw = yaw;
        game.music_fade_at = Some(frame.time + 20.0);
        t.profile.played = true;
        t.profile.last_played = hw_client::heroslots::now_secs();
        t.profile.seed = game.world_seed;
        t.profile.people = game.world_people;
        // Nothing else is wanted now.
        game.builds.stop();
        // A hero from before the creator keeps the clothes
        // the game dressed them in.
        if t.profile.look.is_none() {
            if let Some(cat) = &game.hero_catalog {
                t.profile.look = Some(hw_client::creator::Creator::random_look(
                    cat,
                    people::name_seed(&game.name),
                ));
            }
        }
        game.my_look = t.profile.look.clone();
        game.my_metahuman = t.profile.metahuman.clone();
        t.profile.save();
        game.menu = hw_client::settings::GameMenu::new(&t.profile);
        game.still_ui = t.profile.reduced_motion;
        t.leave(world);
        let _ = world.set_depth_of_field(None);
        let _ = world.set_motion_blur(None);
        // The game goes on drawing cells on the workers.
        hw_client::hitch::event("left the title");
        game.title_screen = None;
    } else if game.swap_loading && game.waiting.is_none() {
        world.hide_loading(0.35);
        game.swap_loading = false;
    }
    Ok(())
}
