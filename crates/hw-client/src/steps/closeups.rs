//! Close-ups for screenshots (`HW_VIEW`), taken while a frame of play runs.

use crate::*;

/// `HW_VIEW=act|crime|getaway|citizen|cat|wibbet|...`: close-ups of what goes on in the street (screenshots).
pub(crate) fn street_closeups(game: &mut Game, world: &mut World, at: Moment) -> EngineResult<()> {
    let Moment { game_time, eye, .. } = at;
    // `HW_VIEW=act HW_ACT=<juggler|theremin|statue|prophet|spotter|
    // newsboy|stargazer|dancers|club|trader>`: the nearest such street act,
    // from in front and a little to the side (`HW_ACT_FAR=1`: wider).
    if game.view == "act" {
        game.act_try += 1;
        if game.act_spot.is_none() && game.act_try % 60 == 1 {
            let want = hw_core::switch::text("HW_ACT").unwrap_or_else(|| "juggler".into());
            let act = hw_sim::streetlife::Act::ALL
                .into_iter()
                .find(|a| format!("{a:?}").eq_ignore_ascii_case(&want));
            game.act_spot = act.and_then(|a| {
                game.street.find(
                    &game.citizens,
                    a,
                    game.spawn,
                    600.0,
                    game_time + game.act_skip,
                )
            });
            println!(
                "act view: {want} at {:?} (game time {game_time:.0} s)",
                game.act_spot
            );
        }
        if let Some((at, face)) = game.act_spot {
            let far = if hw_core::switch::set("HW_ACT_FAR") {
                2.0
            } else {
                1.0
            };
            let f = Vec3::new(face.x as f32, 0.0, face.y as f32);
            let side = Vec3::new(f.z, 0.0, -f.x);
            let p = at + f * 4.2 * far + side * 1.6 * far + Vec3::Y * (1.7 + 0.6 * far);
            let d = at + Vec3::Y * 1.2 - p;
            let pitch = (d.y / glam::Vec2::new(d.x, d.z).length())
                .atan()
                .to_degrees();
            game.fly = FlyCamera::new((p.x, p.y, p.z), engine::flat::yaw_of(d), pitch);
        }
    }
    // `HW_VIEW=crime HW_CRIME=<snatch|hassle|shakedown|protection|
    // tagging|vandals>`: the nearest such crime, the street's clock
    // jumped to the middle of it (`HW_CRIME_AT`: 0 as the crooks
    // arrive, 1 as the deed is done, 2 as they leave), from a few
    // metres off.
    if game.view == "crime" {
        game.crime_try += 1;
        if game.crime_spot.is_none() && game.crime_try % 30 == 1 {
            let life = game.street.crime.life().clone();
            let near = life.crimes_near(game.spawn, 400.0, game_time, 2.0 * 150.0);
            if let Some(c) = near.first() {
                let at: f64 = hw_core::switch::number("HW_CRIME_AT").unwrap_or(0.6);
                let when = if at <= 1.0 {
                    c.on + (c.done - c.on) * at
                } else {
                    c.done + (c.gone - c.done) * (at - 1.0) * 0.5
                };
                game.act_skip = when - game_time;
                let p = &c.place;
                // Where its people are then (a thief runs on).
                let folk = c.people(&life, when);
                let mid = if folk.is_empty() {
                    Vec3::new(p.at.x as f32, p.y as f32, p.at.y as f32)
                } else {
                    folk.iter().map(|f| f.pos.as_vec3()).sum::<Vec3>() / folk.len() as f32
                };
                let out = Vec3::new(p.inner.x as f32, 0.0, p.inner.y as f32);
                let side = Vec3::new(p.along.x as f32, 0.0, p.along.y as f32);
                let eye = mid - out * 5.5 + side * 2.5 + Vec3::Y * 2.2;
                game.crime_spot = Some((mid, eye, when));
                println!(
                    "crime view: {:?} at {:.0}, {:.0}, game time {:.0} s (skip {:.0} s)",
                    c.kind, p.at.x, p.at.y, game_time, game.act_skip
                );
            }
        }
        if let Some((at, p, when)) = game.crime_spot {
            // The street's clock held at that moment (a slow
            // render takes minutes of real time).
            game.act_skip = when - game_time;
            let d = at + Vec3::Y * 1.1 - p;
            let pitch = (d.y / glam::Vec2::new(d.x, d.z).length())
                .atan()
                .to_degrees();
            game.fly = FlyCamera::new((p.x, p.y, p.z), engine::flat::yaw_of(d), pitch);
        }
    }
    // `HW_VIEW=getaway HW_INCIDENT=robbery HW_TIMEOUT=<s>`: the crooks
    // of an unanswered call making off, from above and behind.
    if let (true, Some(at)) = (game.view == "getaway", game.getaway_at) {
        let p = at + Vec3::new(9.0, 7.0, 9.0);
        let d = at + Vec3::Y * 1.0 - p;
        let pitch = (d.y / glam::Vec2::new(d.x, d.z).length())
            .atan()
            .to_degrees();
        game.fly = FlyCamera::new((p.x, p.y, p.z), engine::flat::yaw_of(d), pitch);
    }
    // `HW_VIEW=citizen`: a close-up of the nearest passer-by.
    if game.view == "citizen" {
        if let Some(at) = game.crowd.nearest(world, eye) {
            let [x, z] = engine::flat::toward(at.yaw_degrees);
            let ahead = Vec3::new(x, 0.0, z);
            let side = Vec3::new(ahead.z, 0.0, -ahead.x);
            let p = at.position + ahead * 2.2 + side * 0.6 + Vec3::Y * 1.6;
            let d = at.position + Vec3::Y * 1.3 - p;
            let pitch = (d.y / glam::Vec2::new(d.x, d.z).length())
                .atan()
                .to_degrees();
            game.fly = FlyCamera::new((p.x, p.y, p.z), engine::flat::yaw_of(d), pitch);
        }
    }
    // `HW_VIEW=wibbet|drakelet|driftbell`: a close-up of the nearest one.
    let species = match game.view.as_str() {
        "wibbet" => Some(hw_sim::citizens::critters::Species::Wibbet),
        "drakelet" => Some(hw_sim::citizens::critters::Species::Drakelet),
        "driftbell" => Some(hw_sim::citizens::critters::Species::Driftbell),
        _ => None,
    };
    // `HW_VIEW=cat`: a close-up of the nearest cat; `HW_VIEW=tunnel
    // HW_RAT=1`: of the nearest rat.
    let pet = match game.view.as_str() {
        "cat" => game.cats.nearest(eye).map(|(at, yaw)| (at, yaw, 1.5)),
        "tunnel" if hw_core::switch::is("HW_RAT", "1") => {
            game.extras.rats.nearest().map(|(at, yaw)| (at, yaw, 0.7))
        }
        _ => None,
    };
    if let Some((at, yaw, away)) = pet {
        let yaw = (yaw + 50.0).to_radians();
        let off = Vec3::new(yaw.sin(), 0.0, yaw.cos()) * away + Vec3::Y * away * 0.33;
        let look = Vec3::Y * 0.1 * away - off;
        let pitch = (look.y / glam::Vec2::new(look.x, look.z).length())
            .atan()
            .to_degrees();
        let p = at + off;
        game.fly = FlyCamera::new((p.x, p.y, p.z), engine::flat::yaw_of(look), pitch);
    }
    // (`HW_WIBBET=cling`: one up a lamp post.)
    let cling = hw_core::switch::is("HW_WIBBET", "cling");
    if let Some((at, yaw, _)) = species.and_then(|s| game.critters.nearest(s, eye, cling)) {
        let [x, z] = engine::flat::toward(yaw);
        let ahead = Vec3::new(x, 0.0, z);
        let side = Vec3::new(ahead.z, 0.0, -ahead.x);
        // A wibbet from in front; a drakelet from beside it, with its
        // owner; a driftbell from below. One on a post from behind.
        let (off, look) = match game.view.as_str() {
            "driftbell" => (ahead * 3.0 + side * 2.0 - Vec3::Y * 2.5, Vec3::ZERO),
            "drakelet" => (ahead * 1.2 + side * 3.2 + Vec3::Y * 0.2, -Vec3::Y * 0.6),
            _ if cling => (side * 0.9 - ahead * 1.6 + Vec3::Y * 0.2, Vec3::ZERO),
            _ => (
                (ahead + side * 0.55).normalize() * 1.5 + Vec3::Y * 0.55,
                Vec3::Y * 0.25,
            ),
        };
        let p = at + off;
        let d = at + look - p;
        let pitch = (d.y / glam::Vec2::new(d.x, d.z).length())
            .atan()
            .to_degrees();
        game.fly = FlyCamera::new((p.x, p.y, p.z), engine::flat::yaw_of(d), pitch);
    }
    Ok(())
}

/// `HW_VIEW=sentry|getaway|police|safe|alpha|villain|airship|mothership|saucer|call`: close-ups of villains and their things (screenshots).
pub(crate) fn villain_closeups(
    game: &mut Game,
    session: &mut Session,
    world: &mut World,
    who: &Present,
) -> EngineResult<()> {
    let heroes = &who.heroes;
    // `HW_VIEW=sentry`: a close-up of the first robo-sentry (with
    // HW_INCIDENT=colossus HW_COLOSSUS_BREAK=2, the ones it drops).
    if game.view == "sentry" {
        if let Some((at, yaw)) = game.robots.sentry_at() {
            let ahead = Vec3::new(yaw.sin(), 0.0, yaw.cos());
            let side = Vec3::new(ahead.z, 0.0, -ahead.x);
            let p = at + ahead * 4.2 + side * 1.8 + Vec3::Y * 2.0;
            let d = at + Vec3::Y * 1.2 - p;
            let pitch = (d.y / glam::Vec2::new(d.x, d.z).length())
                .atan()
                .to_degrees();
            game.fly = FlyCamera::new((p.x, p.y, p.z), engine::flat::yaw_of(d), pitch);
        }
    }
    // `HW_VIEW=getaway` (with `HW_CASE=heist` or `chase`): the gang's
    // getaway car from in front of its nose, wherever it is
    // (`HW_GETAWAY_CAM="side,up,ahead"` in metres moves the camera).
    if game.view == "getaway" {
        if let Some((at, yaw)) = game.getaways.first(heroes) {
            let cam: Vec<f32> = hw_core::switch::text("HW_GETAWAY_CAM")
                .map(|v| v.split(',').filter_map(|k| k.trim().parse().ok()).collect())
                .unwrap_or_default();
            let (side_m, up_m, ahead_m) = (
                cam.first().copied().unwrap_or(2.6),
                cam.get(1).copied().unwrap_or(1.7),
                cam.get(2).copied().unwrap_or(4.4),
            );
            let ahead = Vec3::new(yaw.sin(), 0.0, yaw.cos());
            let side = Vec3::new(ahead.z, 0.0, -ahead.x);
            let p = at + ahead * ahead_m + side * side_m + Vec3::Y * up_m;
            let d = at + Vec3::Y * 0.95 - p;
            let pitch = (d.y / glam::Vec2::new(d.x, d.z).length())
                .atan()
                .to_degrees();
            game.fly = FlyCamera::new((p.x, p.y, p.z), engine::flat::yaw_of(d), pitch);
        }
    }
    // `HW_VIEW=police` (with `HW_POLICE=<s>`): the cruiser called to
    // the hero, from in front of its nose (`HW_POLICE_CAM="side,up,
    // ahead"` in metres moves the camera; `HW_POLICE_AT=officer`
    // looks at the first officer instead, from 2.5 m).
    if game.view == "police" {
        let car = heroes
            .iter()
            .find(|e| e.kind == hw_net::EntityKind::PoliceCar);
        let officer = heroes
            .iter()
            .find(|e| e.kind == hw_net::EntityKind::Officer)
            .filter(|_| hw_core::switch::is("HW_POLICE_AT", "officer"));
        if let Some(c) = car {
            let cam: Vec<f32> = hw_core::switch::text("HW_POLICE_CAM")
                .map(|v| v.split(',').filter_map(|n| n.parse().ok()).collect())
                .filter(|v: &Vec<f32>| v.len() == 3)
                .unwrap_or(vec![4.6, 1.9, 6.4]);
            let turn = glam::Quat::from_array(c.rot);
            let at = Vec3::from_array([c.pos[0] as f32, c.pos[1] as f32, c.pos[2] as f32]);
            let (eye, look) = match officer {
                Some(o) => {
                    let p = Vec3::from_array([o.pos[0] as f32, o.pos[1] as f32, o.pos[2] as f32]);
                    let face = glam::Quat::from_array(o.rot) * Vec3::Z;
                    (
                        p + face * 2.3 + Vec3::Y * 1.55 + face.cross(Vec3::Y) * 0.8,
                        p + Vec3::Y * 1.35,
                    )
                }
                None => (
                    at + turn * Vec3::new(cam[0], cam[1], cam[2]),
                    at + turn * Vec3::new(0.0, 0.75, 0.5),
                ),
            };
            let d = look - eye;
            let pitch = (d.y / glam::Vec2::new(d.x, d.z).length())
                .atan()
                .to_degrees();
            game.fly = FlyCamera::new((eye.x, eye.y, eye.z), engine::flat::yaw_of(d), pitch);
        }
    }
    // `HW_VIEW=safe`: a hideout's safe shut and broken open (the
    // painting in it), close up, set down by the hero.
    if game.view == "safe" && !game.safe_shown {
        if let Some(me) = session.my_position(heroes) {
            game.safe_shown = true;
            let at = me.as_vec3() + Vec3::new(3.0, 0.0, 0.0);
            for (k, open) in [false, true].into_iter().enumerate() {
                let p = at + Vec3::Z * (k as f32 * 1.7 - 0.85);
                world.place(
                    hw_client::safeview::safe_mesh(open),
                    Place::new(p.x, p.y, p.z).with_yaw_deg(-90.0),
                )?;
                if open {
                    world.place(
                        hw_client::missionview::thing_mesh(hw_sim::missions::board::CrimeKind::Art),
                        Place::new(p.x, p.y + 0.21, p.z)
                            .with_yaw_deg(-90.0)
                            .with_scale(0.95),
                    )?;
                }
            }
            let eye = at + Vec3::new(-2.6, 1.5, 0.9);
            let d = at + Vec3::Y * 0.8 - eye;
            let pitch = (d.y / glam::Vec2::new(d.x, d.z).length())
                .atan()
                .to_degrees();
            game.fly = FlyCamera::new((eye.x, eye.y, eye.z), engine::flat::yaw_of(d), pitch);
        }
    }
    // `HW_VIEW=alpha` (with HW_INCIDENT=rampage): a close-up of the
    // mutant alpha, from the side its fight faces.
    if game.view == "alpha" {
        if let Some(a) = heroes.iter().find(|e| e.kind == hw_net::EntityKind::Alpha) {
            let at = Vec3::new(a.pos[0] as f32, a.pos[1] as f32, a.pos[2] as f32);
            let p = at + Vec3::new(3.6, 2.4, 3.6);
            let d = at + Vec3::Y * 1.4 - p;
            let pitch = (d.y / glam::Vec2::new(d.x, d.z).length())
                .atan()
                .to_degrees();
            game.fly = FlyCamera::new((p.x, p.y, p.z), engine::flat::yaw_of(d), pitch);
        }
    }
    // `HW_VIEW=villain HW_VILLAIN=<kind>` (with an incident of theirs):
    // a close-up of the first villain of that kind ("legionary",
    // "captain", "delver"...).
    if game.view == "villain" {
        let want = hw_core::switch::text("HW_VILLAIN").unwrap_or_default();
        if let Some(a) = heroes
            .iter()
            .find(|e| format!("{:?}", e.kind).eq_ignore_ascii_case(&want))
        {
            let at = Vec3::new(a.pos[0] as f32, a.pos[1] as f32, a.pos[2] as f32);
            let (y, _, _) = glam::Quat::from_array(a.rot).to_euler(glam::EulerRot::YXZ);
            let ahead = Vec3::new(y.sin(), 0.0, y.cos());
            let side = Vec3::new(ahead.z, 0.0, -ahead.x);
            let p = at + ahead * 2.4 + side * 1.0 + Vec3::Y * 1.7;
            let d = at + Vec3::Y * 1.15 - p;
            let pitch = (d.y / glam::Vec2::new(d.x, d.z).length())
                .atan()
                .to_degrees();
            game.fly = FlyCamera::new((p.x, p.y, p.z), engine::flat::yaw_of(d), pitch);
        }
    }
    // `HW_VIEW=airship` (with HW_INCIDENT=pirates): the raiders'
    // airship from a rooftop's height down the street.
    if game.view == "airship" {
        if let Some((at, yaw)) = game.radio.ship_at() {
            let a = yaw.to_radians() + 1.1;
            let p = at + Vec3::new(a.sin(), 0.0, a.cos()) * 38.0 - Vec3::Y * 9.0;
            let d = at - Vec3::Y * 3.0 - p;
            let pitch = (d.y / glam::Vec2::new(d.x, d.z).length())
                .atan()
                .to_degrees();
            game.fly = FlyCamera::new((p.x, p.y, p.z), engine::flat::yaw_of(d), pitch);
        }
    }
    // `HW_VIEW=mothership|borer|event` (with `HW_EVENT=<kind>`): the
    // city event's set piece from `HW_VIEW_D` metres (the event from
    // far off over the roofs, as a hero on patrol first sees it).
    if matches!(
        game.view.as_str(),
        "mothership" | "borer" | "event" | "flyin"
    ) {
        let now = session.time(game.tick_clock.frac());
        let far = env_num("HW_VIEW_D").map(|d| d as f32);
        let aim = match game.view.as_str() {
            "mothership" => game.city_events.ship_at(now).map(|at| {
                let d = far.unwrap_or(75.0);
                (
                    at + Vec3::new(0.62, 0.0, 0.78) * d - Vec3::Y * (d * 0.22),
                    at,
                )
            }),
            "borer" => game.city_events.current().map(|t| {
                let f = Vec3::new(t.facing.x as f32, 0.0, t.facing.y as f32);
                let side = Vec3::new(f.z, 0.0, -f.x);
                let d = far.unwrap_or(17.0);
                let mid = t.at + f * 4.0 + Vec3::Y * 3.2;
                (
                    mid + side * (d * 0.55) + f * (d * 0.75) + Vec3::Y * (d * 0.6),
                    mid,
                )
            }),
            // A raider on its way in, from the street it makes for.
            "flyin" => game.city_events.craft_at().map(|at| {
                let d = far.unwrap_or(70.0);
                (at + Vec3::new(0.5, 0.0, 0.86) * d - Vec3::Y * (d * 0.3), at)
            }),
            _ => game.city_events.current().map(|t| {
                let d = far.unwrap_or(420.0);
                let to = t.at + Vec3::Y * 70.0;
                (t.at + Vec3::new(0.55, 0.0, -0.83) * d + Vec3::Y * 85.0, to)
            }),
        };
        if let Some((p, to)) = aim {
            let d = to - p;
            let pitch = (d.y / glam::Vec2::new(d.x, d.z).length())
                .atan()
                .to_degrees();
            game.fly = FlyCamera::new((p.x, p.y, p.z), engine::flat::yaw_of(d), pitch);
        }
    }
    // `HW_VIEW=saucer` (with HW_INCIDENT=saucer): the Zorrak saucer and
    // its beam from above the roofs, looking down at the street.
    if game.view == "saucer" {
        if let Some(at) = game.radio.saucer_at() {
            let c = game.radio.calls.values().next();
            let f = c.map_or(Vec3::Z, |c| {
                Vec3::new(c.facing.x as f32, 0.0, c.facing.y as f32)
            });
            let side = Vec3::new(f.z, 0.0, -f.x);
            let foot = c.map_or(at - Vec3::Y * 14.0, |c| c.at);
            // Above the roofs (the saucer hovers over them), so no wall
            // stands between the camera and the beam.
            let p = at + f * 42.0 + side * 16.0 + Vec3::Y * 2.0;
            let d = Vec3::new(at.x, at.y * 0.6 + foot.y * 0.4, at.z) - p;
            let pitch = (d.y / glam::Vec2::new(d.x, d.z).length())
                .atan()
                .to_degrees();
            game.fly = FlyCamera::new((p.x, p.y, p.z), engine::flat::yaw_of(d), pitch);
        }
    }
    // `HW_VIEW=call` (with HW_INCIDENT=<kind>): the first call on the
    // police visor, from over the rooftops 50 m off.
    if game.view == "call" {
        if let Some(c) = game.radio.calls.values().next() {
            let p = c.at + Vec3::new(35.0, 28.0, 35.0);
            let d = c.at + Vec3::Y * 12.0 - p;
            let pitch = (d.y / glam::Vec2::new(d.x, d.z).length())
                .atan()
                .to_degrees();
            game.fly = FlyCamera::new((p.x, p.y, p.z), engine::flat::yaw_of(d), pitch);
        }
    }
    Ok(())
}
