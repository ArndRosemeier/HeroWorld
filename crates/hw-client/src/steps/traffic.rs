//! The traffic's steps of a frame of play.

use crate::*;

/// The cars as the worker placed them, the people in them and at the bus stops, and a joined hero's bumps into them.
pub(crate) fn traffic_and_riders(
    game: &mut Game,
    session: &mut Session,
    world: &mut World,
    frame: &Frame,
    who: &Present,
    at: Moment,
    traffic_plan: hw_client::trafficview::TrafficPlan,
) -> EngineResult<()> {
    let heroes = &who.heroes;
    let Moment {
        game_time,
        eye2,
        eye,
        ..
    } = at;
    let input = &frame.input;
    hw_client::hitch::mark("traffic view");
    // Joined a friend: our own hero bumps into the cars and airships
    // near it as the host's does, from the same game clock (the host
    // sets them itself when we host).
    if matches!(session, Session::Remote { .. }) {
        if let Some(me) = session.my_position(heroes) {
            let mut movers = game.traffic.car_solids(&[me], 25.0, game_time);
            if let Some(pad) = game.extras.rocket.as_ref().and_then(|r| r.pad()) {
                movers.extend(pad.solids(game_time, &[me], 25.0));
            }
            movers.extend(game.airships.solids_near(&[me], game_time));
            movers.extend(game.story.statue_solids(&game.generated.world));
            movers.extend(hw_client::safeview::solids(heroes));
            movers.extend(hw_sim::police::solids_of(heroes));
            movers.extend(hw_sim::missions::getaway::solids_of(heroes));
            if let Some(l) = game.extras.lifts.as_ref() {
                movers.extend(l.lifts().solids_near(&[me], 25.0, game_time));
            }
            game.solids.set_movers(movers);
        }
    }
    if let (Some(s), Some(props)) = (game.extras.signals.as_mut(), game.extras.props.as_ref()) {
        s.update(world, &game.traffic, props, eye2, game_time)?;
    }
    game.traffic_view.apply(world, traffic_plan)?;
    // Drivers and passengers in the cars near the camera, and the
    // cabbies of hero taxis.
    hw_client::hitch::mark("riders");
    let mut cars = game.traffic_view.riding().to_vec();
    cars.append(&mut game.cabs);
    game.riders.update(
        world,
        &game.crowd,
        &cars,
        &game.citizens,
        eye.as_dvec3(),
        frame.dt as f64,
    )?;
    // People waiting at the bus stops, getting on and off.
    game.bus_folk.update(
        world,
        &game.crowd,
        &game.traffic,
        &game.citizens,
        game.traffic_view.riding(),
        eye2,
        game_time,
        frame.dt as f64,
    )?;
    // `HW_VIEW=riders`: beside the driver of the nearest car (of
    // `HW_RIDER=cruiser|bubble|hover|taxi`, if given), looking in.
    if game.view == "riders" {
        let want = hw_core::switch::text("HW_RIDER").unwrap_or_default();
        let near = cars.iter().find(|v| {
            let name = match v.kind {
                hw_sim::traffic::VehicleKind::Car(m, _) => format!("{m:?}"),
                hw_sim::traffic::VehicleKind::SkyCar(_) => "Hover".into(),
                hw_sim::traffic::VehicleKind::Taxi => "Taxi".into(),
                hw_sim::traffic::VehicleKind::Bus(_) => "Bus".into(),
            };
            want.is_empty() || name.eq_ignore_ascii_case(&want)
        });
        if let Some(at) = near.and_then(|v| hw_client::riderview::seat_place(v, 0)) {
            let [x, z] = engine::flat::toward(at.yaw_degrees);
            let ahead = Vec3::new(x, 0.0, z);
            let left = Vec3::new(ahead.z, 0.0, -ahead.x);
            // `HW_RIDER_CAM=front` looks in through the windscreen.
            let p = if hw_core::switch::is("HW_RIDER_CAM", "front") {
                at.position + ahead * 3.2 + left * 0.4 + Vec3::Y * 0.7
            } else {
                at.position + left * 1.9 + ahead * 0.6 + Vec3::Y * 0.35
            };
            let d = at.position + Vec3::Y * 0.35 - p;
            let pitch = (d.y / glam::Vec2::new(d.x, d.z).length())
                .atan()
                .to_degrees();
            game.fly = FlyCamera::new((p.x, p.y, p.z), engine::flat::yaw_of(d), pitch);
        }
    }
    // K knocks the people around the hero over (a test of ragdolls).
    if !game.flying && input.pressed(Key::K) {
        if let Some(p) = session.my_position(heroes) {
            let n = game.crowd.knock_down(world, p.as_vec3() + Vec3::Y, 6.0);
            eprintln!("knocked over {n}");
        }
    }
    Ok(())
}
