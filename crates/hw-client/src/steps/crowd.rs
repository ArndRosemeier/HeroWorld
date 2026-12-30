//! The crowd's step of a frame of play.

use crate::*;

/// The people and cars round the camera: who is indoors, whom the townsfolk stop for, and the traffic and the crowd stepped side by side.
pub(crate) fn crowd_and_traffic(
    game: &mut Game,
    session: &mut Session,
    world: &mut World,
    who: &Present,
    at: Moment,
) -> EngineResult<(
    hw_client::trafficview::TrafficPlan,
    hw_client::soundscape::Survey,
)> {
    let (heroes, mine) = (&who.heroes, who.mine);
    let Moment {
        game_time,
        dt,
        eye,
        eye2,
        ..
    } = at;
    hw_client::hitch::mark("crowd and traffic");
    // Cars on the streets, hover cars and taxis in the sky lanes.
    // Cars stop for anyone in the road (on their feet, knocked down
    // or lying hurt) and short of trouble, as the server's do.
    let mut standing: Vec<DVec3> = heroes
        .iter()
        .filter(|e| match e.kind {
            hw_net::EntityKind::Hero | hw_net::EntityKind::Bystander => true,
            _ => e
                .combat
                .is_some_and(|c| c.status != hw_net::Status::Carried),
        })
        .map(|e| DVec3::from_array(e.pos))
        .collect();
    standing.extend(game.radio.lying().map(|p| p.as_dvec3()));
    game.traffic
        .set_blockers(&standing, &game.alarms.car_stops());
    game.traffic.set_blocked(&game.alarms.road_blocks());
    // People at home, at work and shopping on the floors drawn
    // open near the camera: a hash per place, the nearest shown.
    let mut indoor: Vec<hw_sim::citizens::Indoor> = game
        .town
        .indoor_spots()
        .flat_map(|f| {
            f.spots
                .iter()
                .enumerate()
                .filter(|(_, s)| {
                    DVec2::new(s.place.at.x, s.place.at.z).distance(eye2) < INDOOR_SHOWN_M
                })
                .filter_map(|(n, s)| {
                    game.citizens
                        .indoors(f.building, f.level, n as u32, &s.place, game_time)
                })
        })
        .collect();
    // (Nearest in space: a building of halls has people on every
    // floor, and those on the camera's floor come first.)
    let eye3 = eye.as_dvec3();
    indoor.sort_by(|a, b| {
        let d = |c: &hw_sim::citizens::Indoor| c.citizen.pos.distance_squared(eye3);
        d(a).total_cmp(&d(b)).then(a.citizen.id.cmp(&b.citizen.id))
    });
    indoor.truncate(INDOOR_SHOWN_MAX);
    // The people who live and work along the Aether Tube, while the
    // camera is down there (tiles the deep view has planned).
    let world_plan = &game.generated.world;
    if (eye.y as f64) < world_plan.ground(eye2) - 3.0 {
        let mut folk: Vec<hw_sim::citizens::Indoor> = world_plan
            .deep_planned_near(eye2, TUBE_FOLK_SHOWN_M)
            .iter()
            .flat_map(|t| {
                t.folk
                    .iter()
                    .enumerate()
                    .filter(|(_, f)| DVec2::new(f.at.x, f.at.z).distance(eye2) < TUBE_FOLK_SHOWN_M)
                    .map(|(n, f)| game.citizens.tube_folk(t.key, n as u32, f, game_time))
                    .collect::<Vec<_>>()
            })
            .collect();
        // The workers and smugglers in the rooms off the utility tunnels.
        for (ri, room) in world_plan.underground().rooms.iter().enumerate() {
            for (n, f) in room.folk.iter().enumerate() {
                if DVec2::new(f.at.x, f.at.z).distance(eye2) < TUBE_FOLK_SHOWN_M {
                    // A tile key no deep tile has, one per room.
                    folk.push(game.citizens.tube_folk(
                        (ri as i64, 0x7_FF00),
                        n as u32,
                        f,
                        game_time,
                    ));
                }
            }
        }
        folk.sort_by(|a, b| {
            let d = |c: &hw_sim::citizens::Indoor| {
                DVec2::new(c.citizen.pos.x, c.citizen.pos.z).distance_squared(eye2)
            };
            d(a).total_cmp(&d(b)).then(a.citizen.id.cmp(&b.citizen.id))
        });
        folk.truncate(TUBE_FOLK_SHOWN_MAX);
        indoor.extend(folk);
    }
    game.crowd.set_indoor(indoor);
    // The heroes the townsfolk may stop for.
    game.crowd.set_stars(
        game.fame.stars(heroes, mine),
        Seed(game.world_seed),
        game.fame.fame.unwrap_or(hw_sim::fame::Fame::Nobody),
    );
    // The traffic drives on and its cars are placed on a worker,
    // while the citizens go to Engine here; the join below is the
    // only meeting point (the borrows keep the two apart).
    // It runs on one of Engine's frame threads, which are idle
    // while the game's own update runs and so start at once: a
    // thread started here each frame waited up to 31 ms for a core
    // while the town was being built on all of them.
    let critter_hero = session.my_position(heroes);
    let no_props = std::collections::BTreeMap::new();
    let broken_props = game.extras.props.as_ref().map_or(&no_props, |p| p.broken());
    let (traffic_plan, survey) = {
        let (traffic, traffic_view) = (&mut game.traffic, &mut game.traffic_view);
        let town_plan = &game.generated.world;
        let (plan, crowd_done) = engine::parallel::beside_frame(
            move || {
                traffic.advance_to(game_time);
                let plan = traffic_view.plan(traffic, eye2, game_time, dt);
                // What the soundscape asks of the town round the camera.
                let survey = hw_client::soundscape::Survey {
                    cars: traffic.near(eye2, 90.0, game_time, 40),
                    under: hw_client::soundscape::under(town_plan, eye),
                    way_up: hw_client::soundscape::way_up(town_plan, eye),
                    district: hw_client::soundscape::district(town_plan, eye2),
                };
                (plan, survey)
            },
            // Citizens around the camera, at the game's time.
            || {
                game.crowd
                    .update(world, &game.citizens, &game.alarms, eye2, game_time, dt)
                    .and_then(|()| {
                        game.sweepers
                            .update(world, &game.citizens, eye2, game_time, dt)
                    })?;
                if !game.critters_on {
                    return Ok(());
                }
                // After the citizens: a pet keeps its owner's time.
                let crowd = &game.crowd;
                game.critters.update(
                    world,
                    &game.citizens,
                    &game.alarms,
                    &|id| crowd.delay_of(id),
                    &|world, id| crowd.hand_of(world, id),
                    broken_props,
                    eye2,
                    critter_hero,
                    game_time,
                    dt,
                )
            },
        );
        crowd_done?;
        plan
    };
    Ok((traffic_plan, survey))
}
