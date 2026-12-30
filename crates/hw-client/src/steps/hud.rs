//! The screen's step of a frame of play: visor, HUD and windows.

use crate::*;

/// What the parts of the screen share of a frame.
#[derive(Clone, Copy)]
struct Screen<'a> {
    /// Our hero as the server sends it, and where it stands.
    me_state: Option<&'a hw_net::EntityState>,
    hero_at: Option<Vec3>,
    /// The level of the fight our hero is in (1: none).
    fighting: u8,
    /// The camera's view and projection.
    view_proj: Mat4,
}

/// The fight's screen over everything: the police visor, the HUD, the windows and the pointer.
pub(crate) fn hud(
    game: &mut Game,
    session: &mut Session,
    world: &mut World,
    frame: &Frame,
    who: &Present,
    at: Moment,
    survey: &hw_client::soundscape::Survey,
) -> EngineResult<()> {
    let (mine, heroes, creating) = (who.mine, &who.heroes, at.creating);
    hw_client::hitch::mark("fight screen");
    let view_proj = world.camera().view_projection(frame.aspect);
    let me_state = mine.and_then(|id| heroes.iter().find(|e| e.id == id));
    visor(game, world, frame, who, view_proj)?;
    let names = |e: &hw_net::EntityState| {
        e.owner
            .and_then(|o| session.player_name(o))
            .unwrap_or_else(|| "Your teammate".into())
    };
    let moved = game.fight.hud(
        frame.ui.ctx(),
        view_proj,
        me_state,
        heroes,
        &names,
        fightview::Bar {
            sheet: Some(&game.my_sheet),
            tray: &game.powers.tray,
            alt: false,
            click_ray: None,
        },
    );
    game.team.draw(frame.ui.ctx());
    if let Some((from, accept)) = game.team.offer_prompt(frame.ui.ctx(), frame.time) {
        session.answer_offer(from, accept);
    }
    if let Some(c) = moved {
        game.powers.tray.apply(c);
        save_tray(&game.powers.tray);
    }
    let fighting = me_state.and_then(|m| m.combat).map_or(1, |c| c.level);
    hw_client::hitch::mark("radio");
    game.radio.me = mine.map(|m| m.0);
    // Holding the help key: the rescue bar fills.
    let holding = (frame.input.down(Key::E) || game.hold_help)
        .then(|| session.my_position(heroes).map(|p| p.as_vec3()))
        .flatten();
    game.radio.hero_at = session.my_position(heroes).map(|p| p.as_vec3());
    game.radio.update(frame.dt, holding);
    let hero_at = round_the_hero(game, session, world, frame, who)?;
    let on = Screen {
        me_state,
        hero_at,
        fighting,
        view_proj,
    };
    chat_and_radio(game, session, frame, world.camera(), on)?;
    maps_and_books(game, session, world, frame, who, at, on)?;
    sounds(game, world, frame, survey, on)?;
    powers_window(game, session, frame, fighting, creating)?;
    pointer(game, world, frame, creating)?;
    Ok(())
}

/// The police visor first, so the HUD's panels sit over it.
fn visor(
    game: &mut Game,
    world: &mut World,
    frame: &Frame,
    who: &Present,
    view_proj: Mat4,
) -> EngineResult<()> {
    let (mine, mates) = (who.mine, &who.mates);
    let me_state = mine.and_then(|id| who.heroes.iter().find(|e| e.id == id));
    // The police visor first, so the HUD's panels sit over it.
    {
        let toggle = (frame.input.pressed(Key::T) && !game.chat.typing && !on_ui_keys(frame))
            || std::mem::take(&mut game.visor_asked);
        let visor_marks = game.cases.visor_marks();
        let why = game
            .visor
            .update(frame.dt, toggle, &game.radio, visor_marks.len());
        if game.visor.take_tap() {
            game.visor_tap_until = frame.time + hw_client::visor::TAP_SECONDS;
        }
        // Over the hero's eyes, seen from behind.
        let body = mine
            .and_then(|m| game.hero_entities.get(&m))
            .map(|&(e, _)| e);
        game.visor.holo(world, body, world.camera().eye());
        let level = me_state.and_then(|m| m.combat).map_or(1, |c| c.level);
        let eye = world.camera().eye();
        game.visor.draw(
            frame.ui.ctx(),
            view_proj,
            eye,
            &game.radio,
            &visor_marks,
            mates,
            level,
            why,
        );
    }
    Ok(())
}

/// What is at hand round the hero: a door to open, a rescue to help with, the city's events, the Doctor's statue, the nemesis.
fn round_the_hero(
    game: &mut Game,
    session: &mut Session,
    world: &mut World,
    frame: &Frame,
    who: &Present,
) -> EngineResult<Option<Vec3>> {
    let (heroes, mine) = (&who.heroes, who.mine);
    // E at a door opens or shuts it, unless E has a rescue or
    // a downed teammate to help here (holding E is theirs).
    if let Some(hero) = session.my_position(heroes) {
        let h = hero.as_vec3();
        let rescue = game
            .radio
            .help(h)
            .is_some_and(|x| x != hw_client::radioview::Help::CarryThem);
        let me = mine.and_then(|id| heroes.iter().find(|e| e.id == id));
        let standing = me
            .and_then(|m| m.combat)
            .is_none_or(|c| c.status == hw_net::Status::Standing);
        let teammate_down = heroes.iter().any(|e| {
            Some(e.id) != mine
                && e.kind == hw_net::EntityKind::Hero
                && e.combat.is_some_and(|c| c.status == hw_net::Status::Down)
                && Vec3::from_array(e.pos.map(|v| v as f32)).distance(h)
                    <= hw_sim::combat::REVIVE_REACH as f32
        });
        let door = (!rescue && !teammate_down && standing)
            .then(|| hw_client::doorview::door_at_hand(&game.generated.obstacles, hero))
            .flatten();
        // F wakes a Herobot standing near, or sends a woken one
        // home.
        let bot = heroes
            .iter()
            .filter_map(|e| {
                let (slot, woken) = match (e.kind, e.mount) {
                    (hw_net::EntityKind::Herobot, Some(m)) => (m.1, false),
                    (hw_net::EntityKind::Hero, Some(m)) if m.1 >= hw_net::HEROBOT_MOUNT => {
                        (m.1 - hw_net::HEROBOT_MOUNT, true)
                    }
                    _ => return None,
                };
                let d = Vec3::from_array(e.pos.map(|v| v as f32)).distance(h);
                (d <= hw_sim::herobots::REACH as f32).then_some((d, slot, woken))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let (Some((_, slot, woken)), true) = (bot, standing) {
            if frame.input.pressed(Key::H) && !game.chat.typing && !on_ui_keys(frame) {
                session.herobot(slot);
            }
            engine::ui::egui::Area::new(engine::ui::egui::Id::new("herobot prompt"))
                .interactable(false)
                .anchor(
                    engine::ui::egui::Align2::CENTER_BOTTOM,
                    engine::ui::egui::vec2(0.0, -215.0),
                )
                .show(frame.ui.ctx(), |ui| {
                    hw_client::googie::plate(ui, false, |ui| {
                        ui.label(
                            engine::ui::egui::RichText::new(format!(
                                "H: {} Herobot {}",
                                if woken { "send home" } else { "wake" },
                                slot + 1
                            ))
                            .color(engine::ui::egui::Color32::from_rgb(140, 230, 255))
                            .size(17.0),
                        );
                    });
                });
        }
        if let Some(d) = door {
            if frame.input.pressed(Key::E) && !game.chat.typing && !on_ui_keys(frame) {
                session.use_door(d.building, d.key, !d.open);
            }
            engine::ui::egui::Area::new(engine::ui::egui::Id::new("door prompt"))
                .interactable(false)
                .anchor(
                    engine::ui::egui::Align2::CENTER_BOTTOM,
                    engine::ui::egui::vec2(0.0, -170.0),
                )
                .show(frame.ui.ctx(), |ui| {
                    hw_client::googie::plate(ui, false, |ui| {
                        ui.label(
                            engine::ui::egui::RichText::new(hw_client::doorview::prompt(
                                d.open, d.kind,
                            ))
                            .color(engine::ui::egui::Color32::from_rgb(255, 230, 140))
                            .size(17.0),
                        );
                    });
                });
        }
    }
    game.radio.animate(world, frame.dt);
    game.radio.rescues(world, frame.dt, &|at, heading| {
        game.traffic.street_stretch(at, heading, 9.0, 70.0, 400.0)
    });
    game.radio.carry(world, |id| {
        let h = heroes.iter().find(|h| h.id.0 == id)?;
        let yaw = game.anims.get(&h.id).map_or(0.0, |a| a.yaw());
        Some((
            Vec3::new(h.pos[0] as f32, h.pos[1] as f32, h.pos[2] as f32),
            yaw,
        ))
    });
    game.city_events.update(
        world,
        frame.dt,
        session.time(game.tick_clock.frac()),
        &mut game.radio,
    );
    game.signal
        .update(world, &game.generated.world, &game.radio);
    game.story.update(world, &mut game.radio, frame.dt);
    game.cases
        .update(world, &game.generated.world, &mut game.radio, frame.dt);
    game.story.statue(
        world,
        game.actors.as_ref(),
        &game.models,
        game.my_look.as_ref(),
        &game.generated.world,
    )?;
    let hero_at = session.my_position(heroes).map(|p| p.as_vec3());
    game.story.panel(frame.ui.ctx(), hero_at);
    game.cases.panel(frame.ui.ctx(), hero_at);
    // The nemesis on the radio, and their name as they show.
    if let Some(f) = game.force_nemesis.filter(|_| hero_at.is_some()) {
        session.debug_nemesis(f.0, f.1);
        game.force_nemesis = None;
    }
    if game.demo_nemesis {
        game.nemesis.demo(&game.name);
    }
    game.nemesis.draw(frame.ui.ctx(), frame.dt);
    Ok(hero_at)
}

/// The chat window (what was said near the hero, Starling on the wrist radio, what the player types), team voice, and the radio's panel.
fn chat_and_radio(
    game: &mut Game,
    session: &mut Session,
    frame: &Frame,
    cam: &Camera,
    on: Screen,
) -> EngineResult<()> {
    let Screen {
        hero_at, fighting, ..
    } = on;
    // The chat window: what was said near the hero this frame,
    // Starling on the wrist radio, and what the player types.
    {
        use hw_client::chat::{Channel, Voice};
        for s in game.fight.said.drain(..) {
            game.chat.hear(&s, hero_at);
        }
        // `HW_SPEECH=1`: a few bubbles round the hero, to look at
        // them (a long line, a shout, one behind the camera).
        let demo_here = hero_at.unwrap_or(Vec3::ZERO);
        if game.speech_demo
            && game
                .speech_demo_at
                .is_none_or(|a| a.distance(demo_here) > 3.0)
        {
            // Round what the camera looks at (again when the
            // hero is placed somewhere else).
            if game.speech_demo_at.is_none() {
                hw_client::title::install_fonts(frame.ui.ctx());
            }
            game.speech_demo_at = Some(demo_here);
            game.fight.speech.clear();
            if let Some(h) = hero_at.map(|_| demo_here) {
                use hw_client::speech::Speech;
                let side = (cam.target() - cam.eye())
                    .cross(Vec3::Y)
                    .normalize_or_zero();
                let ahead = (cam.target() - cam.eye()).with_y(0.0).normalize_or_zero();
                game.fight.speech.add(Speech::say(
                            h + side * 2.5 + ahead * 3.0,
                            "Gee whiz, a real hero! Wait till I tell the folks down at the diner, they'll never believe it!",
                            Voice::Folk,
                        ));
                game.fight.speech.add(Speech::shout(
                    h - side * 2.0 + ahead * 5.0,
                    "Stop, thief!",
                    Voice::Folk,
                ));
                game.fight.speech.add(Speech::say(
                    h + side * 0.6 + ahead * 9.0,
                    "Swell day for it.",
                    Voice::Ally,
                ));
                game.fight.speech.add(Speech::say(
                    h - ahead * 12.0 + side * 3.0,
                    "Hey, over here!",
                    Voice::Folk,
                ));
                game.fight
                    .speech
                    .add(Speech::say(h, "Hello, citizens!", Voice::Me));
            }
        }
        // What the street acts and their watchers say.
        for s in game.street.said.drain(..) {
            game.fight.bubble(&s);
            game.chat.hear(&s, hero_at);
        }
        // What admirers and fans call out.
        for s in game.fame.said.drain(..) {
            game.fight.bubble(&s);
            game.chat.hear(&s, hero_at);
        }
        // Thanks from the people at rescues.
        for s in game.radio.said.drain(..) {
            game.fight.bubble(&s);
            game.chat.hear(&s, hero_at);
        }
        for l in game.story.heard.drain(..) {
            game.chat.add(Channel::Local, l.who, &l.text, Voice::Ally);
        }
        for w in game.base.words.drain(..) {
            game.chat
                .add(Channel::Local, "Your base", &w.text, Voice::Ally);
        }
        for l in game.cases.heard.drain(..) {
            game.chat.add(Channel::Local, l.who, &l.text, Voice::Ally);
        }
        game.chat.update(frame.dt);
        // Team voice: open the microphone while friends are here,
        // hold the key to talk, and show who is talking.
        {
            let others = session.others();
            let want = game.voice_profile.enabled && !others.is_empty();
            let mailbox = session.voice_box();
            if !want || game.voice.as_ref().is_some_and(|(b, _)| !b.same(&mailbox)) {
                game.voice = None;
            }
            if want && game.voice.is_none() {
                game.voice = Some((mailbox.clone(), hw_client::voice::Voice::start(mailbox)));
            }
            let talking = game.voice_profile.enabled
                && !game.chat.typing
                && !on_ui_keys(frame)
                && frame.input.down(game.voice_profile.key());
            let mut names = Vec::new();
            if let Some((_, v)) = &game.voice {
                v.set_talking(talking);
                for (p, n) in &others {
                    v.set_gain(*p, game.voice_profile.gain_of(n));
                }
                for p in v.speaking() {
                    if let Some((_, n)) = others.iter().find(|o| o.0 == p) {
                        if game.voice_profile.gain_of(n) > 0.0 {
                            names.push(n.clone());
                        }
                    }
                }
            }
            game.chat.voice_label = (!others.is_empty()).then(|| {
                if talking {
                    "Voice: talking".to_string()
                } else {
                    format!("Voice ({})", game.voice_profile.key)
                }
            });
            if game.chat.voice_clicked {
                game.voice_ui.open = !game.voice_ui.open;
            }
            game.voice_ui.speaking(frame.ui.ctx(), talking, &names);
            if game.voice_ui.panel(
                frame.ui.ctx(),
                game.voice.as_ref().map(|(_, v)| v),
                &mut game.voice_profile,
                &others,
            ) {
                let mut p = Profile::load();
                p.voice = game.voice_profile.clone();
                p.save();
            }
        }
        let (beside, above) = fightview::beside_tray(
            frame.ui.ctx().screen_rect().width(),
            game.powers.tray.second_row(),
        );
        if let Some((channel, text)) = game.chat.ui(frame.ui.ctx(), beside, above) {
            // A friend's world sends our words back to us; our
            // own world does not.
            match channel {
                Channel::Local => {
                    session.say(&text);
                    if !session.joined() {
                        game.chat.add(Channel::Local, &game.name, &text, Voice::Me);
                    }
                    if let Some(h) = hero_at {
                        game.fight.speech(h, &text);
                    }
                }
                Channel::Team => {
                    session.say_team(&text);
                    if !session.joined() {
                        game.chat.add(Channel::Team, &game.name, &text, Voice::Me);
                    }
                }
            }
        }
    }
    game.radio.panel(
        frame.ui.ctx(),
        cam.eye(),
        cam.target() - cam.eye(),
        fighting,
        hero_at,
    );
    Ok(())
}

/// The compass, the minimap and the town map, the fame's marks and scrapbook, the case file and the hero's base, and the blur of fast flight.
fn maps_and_books(
    game: &mut Game,
    session: &mut Session,
    world: &mut World,
    frame: &Frame,
    who: &Present,
    at: Moment,
    on: Screen,
) -> EngineResult<()> {
    let (mates, game_time) = (&who.mates, at.game_time);
    let Screen {
        me_state,
        hero_at,
        fighting,
        view_proj,
    } = on;
    let cam = world.camera();
    let look = cam.target() - cam.eye();
    game.city_events.hud(frame.ui.ctx(), cam.eye(), look);
    hw_client::hitch::mark("compass and map");
    hw_client::dispatchview::compass(frame.ui.ctx(), cam.eye(), look, &game.radio, fighting);
    // The minimap (N hides it) and the town's sounds.
    hw_client::hitch::mark("minimap");
    let eye = cam.eye();
    let centre = hero_at.unwrap_or(eye);
    let at2 = DVec2::new(centre.x as f64, centre.z as f64);
    let eye2 = DVec2::new(eye.x as f64, eye.z as f64);
    let height = (eye.y as f64 - game.generated.world.ground(eye2)).max(0.0) as f32;
    if let Some(x) = game.extras.explore.as_mut() {
        x.ui(frame.ui.ctx(), &game.my_sheet.finds);
        let marks = x.marks(&game.my_sheet.finds);
        game.town_map.tally = x.tally(&game.my_sheet.finds);
        game.minimap.marks.clone_from(&marks);
        game.town_map.marks = marks;
    }
    game.minimap.update(
        frame.ui.ctx(),
        &game.generated.world,
        at2,
        look,
        height as f64,
        mates,
        &game.radio,
        fighting,
        frame.input.pressed(Key::N) && !on_ui_keys(frame),
    );
    // The town map (M): the minimap's tiles, the whole screen;
    // the pointer is let go while it is open.
    if frame.input.pressed(Key::M) {
        game.town_map.toggle(hero_at);
    }
    if game.town_map.open && world.pointer_lock() {
        world.set_pointer_lock(false);
        game.town_map.relock = true;
    }
    // "Arrange the screen" (menu button): the pointer is free so
    // pieces can be dragged; Done or Enter ends it.
    hw_client::layout::edit_bar(frame.ui.ctx());
    game.town_map.show(
        frame.ui.ctx(),
        &game.generated.world,
        hero_at,
        look,
        mates,
        &game.radio,
        fighting,
    );
    if !game.town_map.open && std::mem::take(&mut game.town_map.relock) {
        world.set_pointer_lock(true);
    }
    // The plate of the plinth our hero stands at, in their base.
    game.base.hud(frame.ui.ctx());
    // The press cuttings (I): our hero's fame and front pages.
    if frame.input.pressed(Key::I) && !on_ui_keys(frame) {
        game.fame.scrapbook.toggle();
    }
    if game.fame.scrapbook.open && world.pointer_lock() {
        world.set_pointer_lock(false);
        game.fame.scrapbook.relock = true;
    }
    game.fame.hud(
        frame.ui.ctx(),
        view_proj,
        &game.my_sheet,
        game_time,
        frame.dt,
        me_state.is_some_and(|m| m.combat.is_some_and(|c| c.target.is_some())),
    );
    if !game.fame.scrapbook.open && std::mem::take(&mut game.fame.scrapbook.relock) {
        world.set_pointer_lock(true);
    }
    // The case file (J): it comes up on its own when a case
    // opens or closes; opened with J it takes the pointer.
    if frame.input.pressed(Key::J) && !on_ui_keys(frame) {
        game.case_file.toggle();
    }
    game.case_file.update(&mut game.cases, frame.dt);
    // A case closed: keep the cabinet. On this thread like the
    // hero file's saves (`save_hero`), so the two never race over
    // the profile; it happens once a case, a small file.
    if game.cases.filed != game.cabinet_saved {
        game.cabinet_saved = game.cases.filed.clone();
        save_cabinet(&game.cabinet_saved);
    }
    game.case_file
        .show(frame.ui.ctx(), &mut game.cases, &game.story);
    if game.case_file.taking_pointer() && world.pointer_lock() {
        world.set_pointer_lock(false);
        game.case_file.relock = true;
    }
    if !game.case_file.taking_pointer() && std::mem::take(&mut game.case_file.relock) {
        world.set_pointer_lock(true);
    }
    // The police computer (Y, or its monitor): Crime-o-Vision
    // and the desktop of tools; it takes the pointer.
    if frame.input.pressed(Key::Y) && !game.chat.typing && !on_ui_keys(frame) {
        game.police.toggle();
    }
    if game.police.icon(frame.ui.ctx(), &game.cases.board) && !game.police.crimes {
        game.police.desktop = !game.police.desktop;
    }
    let my_level = me_state.and_then(|m| m.combat).map_or(1, |c| c.level);
    for act in game
        .police
        .show(frame.ui.ctx(), &game.cases.board, hero_at, my_level)
    {
        use hw_client::police::{Action, App};
        match act {
            Action::Take(n) => session.take_case(n),
            Action::Open(app) => {
                if app != App::CrimeOVision {
                    game.police.desktop = false;
                }
                match app {
                    App::CrimeOVision => {}
                    App::CaseFile => game.case_file.toggle(),
                    App::Visor => game.visor_asked = true,
                    App::Map => game.town_map.toggle(hero_at),
                    App::Powers => game.powers.open = true,
                }
            }
        }
    }
    if game.police.taking_pointer() && world.pointer_lock() {
        world.set_pointer_lock(false);
        game.police.relock = true;
    }
    if !game.police.taking_pointer() && std::mem::take(&mut game.police.relock) {
        world.set_pointer_lock(true);
    }
    if let Some(h) = hero_at {
        if let Some((was, _)) = game.hero_was {
            let moved = glam::Vec2::new(h.x - was.x, h.z - was.z).length();
            let now = moved / frame.dt.max(1e-3);
            game.hero_speed += (now.min(80.0) - game.hero_speed) * (frame.dt * 8.0).min(1.0);
        }
        game.hero_was = Some((h, frame.time));
    }
    let _ = world.set_motion_blur(hw_client::lighting::flight_motion_blur(
        world.quality(),
        game.hero_speed,
        game.swoop.is_some(),
        game.still_ui,
        game.shooting,
    ));
    Ok(())
}

/// The way up when underground, and what the town sounds like here and now.
fn sounds(
    game: &mut Game,
    world: &mut World,
    frame: &Frame,
    survey: &hw_client::soundscape::Survey,
    on: Screen,
) -> EngineResult<()> {
    let Screen {
        me_state, hero_at, ..
    } = on;
    let eye = world.camera().eye();
    let eye2 = DVec2::new(eye.x as f64, eye.z as f64);
    let height = (eye.y as f64 - game.generated.world.ground(eye2)).max(0.0) as f32;
    hw_client::hitch::mark("soundscape");
    // `survey`: asked of the town on the traffic worker above;
    // people from the crowd.
    way_up_hint(&frame.ui, eye, world.camera().target() - eye, survey.way_up);
    let scene = hw_client::soundscape::Scene {
        now: frame.time as f64,
        dt: frame.dt,
        eye,
        hero: hero_at,
        flying: game.hero_flies,
        grounded: me_state.is_none_or(|m| m.grounded),
        speed: game.hero_speed,
        height,
        indoors: game.town.inside.is_some(),
        under: survey.under,
        hour: game_hour(),
        district: survey.district,
        around: game.minimap.surroundings(eye2, 45.0),
        people: game.crowd.within(eye, 35.0),
        cars: &survey.cars,
        alarms: game
            .alarms
            .active()
            .map(|a| (a.id, a.kind, a.at.as_vec3()))
            .collect(),
        medics: game
            .radio
            .calls
            .values()
            .filter_map(|c| c.casualty.map(|k| k.medic))
            .collect(),
        clock: game
            .generated
            .world
            .town
            .growth
            .centres
            .iter()
            .find(|c| c.kind == hw_gen::urban::growth::CentreKind::Core)
            .map(|c| {
                Vec3::new(
                    c.pos.x as f32,
                    game.generated.world.ground(c.pos) as f32,
                    c.pos.y as f32,
                )
            }),
        boss_music: game.robots.music_on()
            || game.music_fade_at.is_some()
            || game.street.music_near(),
        tesla: game
            .extras
            .dystopia
            .as_mut()
            .map(|d| d.heard())
            .unwrap_or_default(),
        mast: {
            // The freighter's horn plays as the liner's does.
            let mut m = game
                .extras
                .mast
                .as_mut()
                .map(|m| m.heard())
                .unwrap_or_default();
            if let Some(h) = game.extras.harbour.as_mut() {
                m.horns.extend(h.heard().horns);
            }
            m
        },
        rocket: game
            .extras
            .rocket
            .as_mut()
            .map(|r| r.heard())
            .unwrap_or_default(),
        atom: game
            .extras
            .atom
            .as_mut()
            .map(|a| a.heard())
            .unwrap_or_default(),
        drill: game
            .extras
            .drill
            .as_mut()
            .map(|d| d.heard())
            .unwrap_or_default(),
        weather: game
            .extras
            .weather
            .as_mut()
            .map(|w| w.heard())
            .unwrap_or_default(),
        works: game
            .extras
            .dystopia
            .as_mut()
            .map(|d| d.works_heard())
            .unwrap_or_default(),
    };
    hw_client::hitch::mark("sounds");
    game.sounds.update(world, &scene);
    Ok(())
}

/// The powers window: what was bought, given up or set into a socket goes to the host, and a new hero's origin makes its file.
fn powers_window(
    game: &mut Game,
    session: &mut Session,
    frame: &Frame,
    fighting: u8,
    creating: bool,
) -> EngineResult<()> {
    hw_client::hitch::mark("powers window");
    for a in game
        .powers
        .ui(frame.ui.ctx(), &game.my_sheet, fighting, creating)
    {
        match a {
            PowerAction::Buy(p) => session.buy(p),
            PowerAction::GiveUp(p) => session.give_up(p),
            PowerAction::Augment(a) => session.augment(a),
            PowerAction::Create(s) => {
                game.hero_file = Some(s.clone());
                game.my_sheet = s.clone();
                session.send_sheet(s);
                save_hero(game.hero_file.clone());
            }
            PowerAction::Element(e) => {
                // Picked once by a hero from before the power
                // trees: the hero file as the server has it,
                // with the element.
                let mut s = game.my_sheet.clone();
                s.element = e.code();
                game.hero_file = Some(s.clone());
                game.my_sheet = s.clone();
                session.send_sheet(s);
                save_hero(game.hero_file.clone());
            }
        }
    }
    Ok(())
}

/// Whose the pointer is: a window open needs the cursor, otherwise the mouse looks about; and the click that goes to the world.
fn pointer(game: &mut Game, world: &mut World, frame: &Frame, creating: bool) -> EngineResult<()> {
    // Powers bought or given up take or free their keys.
    if game.powers.tray.sync(&game.my_sheet) {
        save_tray(&game.powers.tray);
    }
    // Escape frees a pinned mouse (Engine does that) and closes
    // the open window; it never opens the menu or quits (see
    // `set_escape_quits(false)` on frame 1).
    if frame
        .ui
        .ctx()
        .input(|i| i.key_pressed(engine::ui::egui::Key::Escape))
        && !world.pointer_lock()
        && !game.chat.typing
    {
        game.powers.open = false;
    }
    // Always-on mouselook: decided last, once every window of
    // this frame is known, so it wins over the pointer frees
    // and re-pins above. Alt held shows the pointer.
    let cursor_needed = game.menu.open
        || hw_client::layout::editing()
        || game.debug.open
        || game.powers.open
        || creating
        || hw_sim::powers::Element::from_code(game.my_sheet.element)
            == hw_sim::powers::Element::None
        || game.chat.typing
        || game.taxi_menu
        || game.tube_menu.is_some()
        || game.town_map.open
        || game.case_file.taking_pointer()
        || game.police.taking_pointer()
        || frame.ui.ctx().input(|i| i.modifiers.alt);
    let clicked_in_world =
        frame.input.mouse_clicked(MouseButton::Left) && !frame.ui.ctx().is_pointer_over_area();
    if let Some(lock) = game.mouselook.update(
        game.menu.mouselook,
        cursor_needed,
        world.pointer_lock(),
        clicked_in_world,
    ) {
        world.set_pointer_lock(lock);
    }
    Ok(())
}
