//! The news' step of a frame of play.

use crate::*;

/// The server's news of this frame: headlines, the nemesis, swaps, the square that moves with the heroes, chat, and everything the views are told; then broken props and buildings.
pub(crate) fn news(
    game: &mut Game,
    session: &mut Session,
    world: &mut World,
    frame: &Frame,
) -> EngineResult<()> {
    hw_client::hitch::mark("news");
    // Damage: broken buildings, repairs, impacts.
    let joined = session.joined();
    let mut news = session.take_news();
    // Deeds worth a headline (nothing is taken from the news).
    for m in &news {
        game.fame.hear(m, game.fame_hero);
        game.base.hear(m);
    }
    // Word of a nemesis: the radio, the street, the paper.
    {
        let me = session.my_player();
        for m in &news {
            game.nemesis.hear(
                m,
                me,
                |p| {
                    if Some(p) == me {
                        Some(game.name.clone())
                    } else {
                        session.player_name(p)
                    }
                },
                game.fame_hero,
                &mut game.fight,
            );
        }
        for (deed, at) in game.nemesis.deeds.drain(..) {
            game.fame.note(deed, at);
        }
    }
    // The host's word on a swap of augments goes to the bag.
    news.retain(|m| {
        let hw_net::ToClient::Swap(swap) = m else {
            return true;
        };
        let name = session
            .player_name(swap.with)
            .unwrap_or_else(|| "Teammate".into());
        let now = hw_client::uikit::now(frame.ui.ctx());
        game.powers.augments().swap_news(swap.clone(), name, now);
        false
    });
    square_moves(game, world, &mut news)?;
    // Broken and mended street props: their places, and lamps on them.
    game.radio.solids = Some(game.solids.clone());
    game.fight.solids = Some(game.solids.clone());
    game.radio.town = Some(game.generated.world.clone());
    game.city_events.town = Some(game.generated.world.clone());
    // What players say: the chat window's Local channel.
    for m in &news {
        if let hw_net::ToClient::Chat { from, text } = m {
            let who = session
                .player_name(*from)
                .unwrap_or_else(|| "A hero".into());
            let voice = if who == game.name {
                hw_client::chat::Voice::Me
            } else {
                hw_client::chat::Voice::Player
            };
            game.chat
                .add(hw_client::chat::Channel::Local, &who, text, voice);
        }
        if let hw_net::ToClient::AugmentOffer {
            from,
            augment,
            open,
        } = m
        {
            if *open {
                let who = session
                    .player_name(*from)
                    .unwrap_or_else(|| "A hero".into());
                game.team.offer = Some((*from, who, *augment));
            } else if game.team.offer.as_ref().is_some_and(|(f, _, _)| f == from) {
                game.team.offer = None;
            }
        }
        if let hw_net::ToClient::TeamChat { from, text } = m {
            let who = session
                .player_name(*from)
                .unwrap_or_else(|| "A hero".into());
            let voice = if who == game.name {
                hw_client::chat::Voice::Me
            } else {
                hw_client::chat::Voice::Player
            };
            game.chat
                .add(hw_client::chat::Channel::Team, &who, text, voice);
        }
    }
    news.retain(|m| hear(game, session, world, frame, m));
    hw_client::hitch::mark("props and damage");
    if let Some(v) = game.extras.props.as_mut() {
        for at in v.fall(frame.time) {
            hw_client::propview::tower_splash(world, at);
        }
        v.flush(world)?;
    }
    {
        let view = game.damage.get_or_insert_with(|| DamageView::new(joined));
        view.news(world, &mut game.town, &game.solids, news);
        let eye = world.camera().eye();
        game.extras
            .hall_furniture
            .news(&game.town.world, eye, view.take_furniture());
    }
    Ok(())
}

/// The square with people and traffic follows the heroes: the next one, made on a worker, is swapped in, the traffic news for it held until then, and a new one asked for when the server moves it.
fn square_moves(
    game: &mut Game,
    world: &mut World,
    news: &mut Vec<hw_net::ToClient>,
) -> EngineResult<()> {
    if let Some(rx) = &game.area_job {
        match rx.try_recv() {
            Ok((area, next, people, next_stands)) => {
                hw_client::hitch::event("new people and traffic square swapped in");
                game.area_job = None;
                game.generated.area = area;
                game.traffic = next;
                game.citizens = std::sync::Arc::new(people);
                game.citizens.set_hour(game_hour() as f64);
                game.street.clear(world);
                game.street = hw_client::streetview::StreetView::new(game.generated.area.clone());
                game.stands = next_stands;
                game.traffic_view.clear(world);
                game.riders.clear(world, &game.crowd);
                game.bus_folk.clear(world, &game.crowd);
                game.fame.clear(world, &mut game.crowd);
                game.crowd.clear(world);
                game.sweepers.clear(world);
                game.critters.clear(world);
                game.cats.clear(world);
                if let Some(ac) = game.ambient_critters.as_mut() {
                    ac.clear(world);
                }
                if let Some(s) = game.extras.signals.as_mut() {
                    s.clear(world);
                }
                news.splice(0..0, std::mem::take(&mut game.area_held));
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => game.area_job = None,
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
        }
    }
    if game.area_job.is_some() {
        // Traffic news belongs to the square still being made.
        news.retain(|m| {
            let traffic_news = matches!(
                m,
                hw_net::ToClient::Traffic { .. }
                    | hw_net::ToClient::CarsWrecked { .. }
                    | hw_net::ToClient::CarsCleared { .. }
                    | hw_net::ToClient::AreaMoved { .. }
            );
            if traffic_news {
                game.area_held.push(m.clone());
            }
            !traffic_news
        });
    }
    if let Some(i) = news
        .iter()
        .position(|m| matches!(m, hw_net::ToClient::AreaMoved { .. }))
    {
        if let hw_net::ToClient::AreaMoved { x, z } = news[i] {
            hw_client::hitch::event(format!(
                "people and traffic square moves to {x:.0}, {z:.0} (built on a thread)"
            ));
            // What came before it is for the old square; what comes
            // after waits for the new one.
            game.area_held.extend(news.drain(i + 1..));
            news.truncate(i);
            let world_town = game.generated.world.clone();
            let half = (game.generated.area.hi.x - game.generated.area.lo.x) * 0.5;
            let (tx, rx) = std::sync::mpsc::channel();
            engine::parallel::spawn_background("town area", move || {
                let area = std::sync::Arc::new(hw_gen::urban::area::Area::around(
                    world_town,
                    DVec2::new(x, z),
                    half,
                ));
                let next = hw_sim::traffic::Traffic::new(area.clone());
                let people = hw_sim::citizens::Citizens::new(area.clone(), next.signals());
                let next_stands = hw_sim::taxi::stands(&area);
                let _ = tx.send((area, next, people, next_stands));
            })
            .expect("a thread for town area");
            game.area_job = Some(rx);
        }
    }
    Ok(())
}

/// One piece of news goes to whoever it is for: the radio, the fight, the cases,
/// the town, the story, the paper. Says whether it is still news for the
/// damage view after that.
fn hear(
    game: &mut Game,
    session: &mut Session,
    world: &mut World,
    frame: &Frame,
    m: &hw_net::ToClient,
) -> bool {
    match m {
        hw_net::ToClient::Chat { .. }
        | hw_net::ToClient::TeamChat { .. }
        | hw_net::ToClient::AugmentOffer { .. } => false,
        hw_net::ToClient::Story { .. } => {
            game.story.hear(m);
            false
        }
        hw_net::ToClient::CityEvent {
            id, kind, phase, ..
        } => {
            hw_client::hitch::event(format!("city event {id} kind {kind} phase {phase}"));
            game.city_events.hear(world, m, &mut game.radio);
            false
        }
        hw_net::ToClient::Case { .. } | hw_net::ToClient::CaseBoard { .. } => {
            game.cases.hear(m);
            false
        }
        hw_net::ToClient::Incident {
            id, at, yaw, state, ..
        } => {
            // New, or over (not each step of a help bar).
            if *state != 0 || !game.radio.calls.contains_key(id) {
                hw_client::hitch::event(format!("incident {id} at {:.0}, {:.0}", at[0], at[2]));
            }
            game.radio.hear(world, m);
            // `HW_VIEW=getaway`: the camera follows the crooks
            // making off.
            if game.view == "getaway" && *state == hw_sim::incidents::GETTING_AWAY {
                game.getaway_at = Some(Vec3::from_array(*at));
            }
            // `HW_VIEW=incident`: the camera goes to the first call.
            if game.view == "incident"
                && game.radio.calls.len() == 1
                && game.radio.calls.contains_key(id)
            {
                let c = Vec3::from_array(*at);
                // From its front, close by, or the nearest way round
                // that no wall blocks.
                let a0 = hw_sim::props::byte_to_yaw(*yaw) as f32;
                let clear = |a: f32| {
                    (1..=20).all(|k| {
                        let q =
                            c + Vec3::new(a.sin(), 0.0, a.cos()) * (k as f32 * 0.5) + Vec3::Y * 1.6;
                        !game.solids.solid_at(q.as_dvec3())
                    })
                };
                let a = (0..16)
                    .map(|k| {
                        let s = if k % 2 == 0 { 1.0 } else { -1.0 };
                        a0 + s * ((k + 1) / 2) as f32 * std::f32::consts::TAU / 16.0
                    })
                    .find(|&a| clear(a))
                    .unwrap_or(a0);
                let p = c + Vec3::new(a.sin(), 0.0, a.cos()) * 9.0 + Vec3::Y * 3.5;
                let d = c - p;
                let yaw = engine::flat::yaw_of(d);
                let pitch = (d.y / glam::Vec2::new(d.x, d.z).length())
                    .atan()
                    .to_degrees();
                game.fly = FlyCamera::new((p.x, p.y, p.z), yaw, pitch + 22.0);
            }
            // `HW_VIEW=colossus`: the walking tank from in front, a
            // little above, as a hero would meet it.
            // (`HW_VIEW=colossus_close`: lower, to see the sentries it drops.)
            let close = game.view == "colossus_close";
            if (game.view == "colossus" || close)
                && game.radio.calls.len() == 1
                && game.radio.calls.contains_key(id)
            {
                let c = Vec3::from_array(*at);
                let a = hw_sim::props::byte_to_yaw(*yaw) as f32 + 0.5;
                let (out, up) = if close { (18.0, 9.0) } else { (16.0, 52.0) };
                let p = c + Vec3::new(a.sin(), 0.0, a.cos()) * out + Vec3::Y * up;
                let d = c + Vec3::Y * 4.0 - p;
                let yaw = engine::flat::yaw_of(d);
                let pitch = (d.y / glam::Vec2::new(d.x, d.z).length())
                    .atan()
                    .to_degrees();
                game.fly = FlyCamera::new((p.x, p.y, p.z), yaw, pitch);
            }
            // `HW_VIEW=signal`: from a rooftop, up at the emblem.
            if game.view == "signal"
                && game.radio.calls.len() == 1
                && game.radio.calls.contains_key(id)
            {
                let c =
                    Vec3::from_array(*at) + Vec3::Y * hw_client::dispatchview::SIGNAL_HEIGHT as f32;
                let a = hw_sim::props::byte_to_yaw(*yaw) as f32;
                let p = Vec3::from_array(*at)
                    + Vec3::new(a.sin(), 0.0, a.cos()) * 260.0
                    + Vec3::Y * 40.0;
                let d = c - p;
                let yaw = engine::flat::yaw_of(d);
                let pitch = (d.y / glam::Vec2::new(d.x, d.z).length())
                    .atan()
                    .to_degrees();
                game.fly = FlyCamera::new((p.x, p.y, p.z), yaw, pitch);
            }
            false
        }
        hw_net::ToClient::Crime { .. } => {
            game.street
                .crime
                .hear(m, session.time(game.tick_clock.frac()));
            false
        }
        hw_net::ToClient::Casualty { medic, yaw, .. } => {
            game.radio.hear(world, m);
            // `HW_VIEW=medic`: the camera by the ambulance.
            if game.view == "medic" {
                let c = Vec3::from_array(*medic);
                let a = hw_sim::props::byte_to_yaw(*yaw) as f32 + 0.7;
                let p = c + Vec3::new(a.sin(), 0.0, a.cos()) * 12.0 + Vec3::Y * 5.0;
                let d = c - p;
                game.fly = FlyCamera::new((p.x, p.y, p.z), engine::flat::yaw_of(d), -20.0);
            }
            false
        }
        hw_net::ToClient::PropsBroken { props, live } => {
            for &(i, fell) in props {
                if let Some(v) = game.extras.props.as_mut() {
                    v.set_broken(i, Some(fell));
                    // A water tower felled before our eyes comes
                    // down; one felled earlier lies there.
                    if *live {
                        v.start_fall(i, frame.time);
                    }
                }
                // A barricade knocked down no longer blocks the way.
                game.generated
                    .obstacles
                    .set_prop_broken(hw_gen::urban::quarter::DetailId(i), true);
                if let Some(l) = game.extras.lights.as_mut() {
                    l.refresh();
                }
                if let Some(s) = game.extras.signals.as_mut() {
                    s.refresh();
                }
            }
            false
        }
        hw_net::ToClient::CarsWrecked { cars, live } => {
            for &(id, _, fell, along) in cars {
                let _ = game
                    .traffic_view
                    .wreck(world, &mut game.traffic, id, fell, along, *live);
                // The people in it get out and run (or, wrecked
                // before we came, it is empty).
                if let Some(v) = game.traffic_view.wreck_of(id) {
                    let blow = hw_sim::props::byte_to_yaw(fell);
                    let eye = world.camera().eye().as_dvec3();
                    let blow = live.then_some(blow);
                    let _ = game
                        .riders
                        .bail_out(world, &game.crowd, &game.citizens, &v, blow, eye);
                }
            }
            false
        }
        hw_net::ToClient::Traffic {
            time,
            lane,
            first,
            cars,
        } => {
            game.traffic.sync_in(&hw_sim::traffic::TrafficChunk {
                time: *time,
                lane: *lane,
                first: *first,
                cars: cars.clone(),
            });
            false
        }
        hw_net::ToClient::Alarm { .. } => {
            game.alarms.apply(m);
            false
        }
        hw_net::ToClient::CarsCleared { cars } => {
            for &id in cars {
                game.traffic_view.clear_wreck(world, &mut game.traffic, id);
                game.riders.towed(id);
            }
            false
        }
        hw_net::ToClient::Gates { gates } => {
            let _ = game.fight.gates.apply(world, gates);
            false
        }
        hw_net::ToClient::Doors { doors, live } => {
            // A joined client keeps its own copy for collision (in
            // single player the server's is shared: no change then).
            for &(b, k, open) in doors {
                game.generated.obstacles.set_door(b, k, open);
                if *live {
                    game.door_view
                        .heard(world, &game.town, b, k, open, frame.time as f64);
                }
            }
            false
        }
        hw_net::ToClient::PropsTaken { props, .. } => {
            // A hero tore them loose: gone from where they stood
            // (the hero holds the thing itself, an entity).
            for &i in props {
                if let Some(v) = game.extras.props.as_mut() {
                    v.set_taken(i);
                }
                game.generated
                    .obstacles
                    .set_prop_broken(hw_gen::urban::quarter::DetailId(i), true);
                if let Some(l) = game.extras.lights.as_mut() {
                    l.refresh();
                }
                if let Some(s) = game.extras.signals.as_mut() {
                    s.refresh();
                }
            }
            false
        }
        hw_net::ToClient::PropsRepaired { props } => {
            for &i in props {
                if let Some(v) = game.extras.props.as_mut() {
                    v.set_broken(i, None);
                }
                game.generated
                    .obstacles
                    .set_prop_broken(hw_gen::urban::quarter::DetailId(i), false);
                if let Some(l) = game.extras.lights.as_mut() {
                    l.refresh();
                }
                if let Some(s) = game.extras.signals.as_mut() {
                    s.refresh();
                }
            }
            false
        }
        _ => true,
    }
}
