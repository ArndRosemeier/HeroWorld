//! The rides' step of a frame of play: taxis and the Aether Tube.

use crate::*;

/// G: a taxi or, in a station, the Aether Tube: "Where to?", getting in and out, and how the camera rides along.
pub(crate) fn rides(
    game: &mut Game,
    session: &mut Session,
    world: &mut World,
    frame: &Frame,
) -> EngineResult<(Option<f32>, bool)> {
    let input = &frame.input;
    let mut ride_yaw: Option<f32>;
    let mut ride_close = false;
    // In a tube station or a capsule, G is for the tube, not a taxi.
    let tube_here = {
        let my_id = session.my_hero();
        game.drawn
            .iter()
            .find(|e| Some(e.id) == my_id)
            .is_some_and(|m| {
                hw_sim::tube::station_at(game.generated.world.tube(), DVec3::from_array(m.pos))
                    .is_some()
                    || game
                        .drawn
                        .iter()
                        .any(|t| t.kind == hw_net::EntityKind::Capsule && t.owner == m.owner)
            })
    };
    // G: a taxi. "Where to?", or out of the one you are in (sending
    // a coming one away).
    {
        let my_id = session.my_hero();
        let me = game.drawn.iter().find(|e| Some(e.id) == my_id);
        let cab = me.and_then(|m| {
            game.drawn
                .iter()
                .find(|t| t.kind == hw_net::EntityKind::Taxi && t.owner == m.owner)
        });
        let riding = me.is_some_and(|m| hw_sim::taxi::riding(m, &game.drawn));
        // Riding, the camera swings round behind the taxi.
        ride_yaw = cab.filter(|_| riding).map(|t| {
            let (y, _, _) = glam::Quat::from_array(t.rot).to_euler(glam::EulerRot::YXZ);
            y.to_degrees()
        });
        if !game.flying && !tube_here && input.pressed(Key::G) {
            if cab.is_some() {
                session.hail_taxi(hw_sim::taxi::HOP_OUT);
                game.taxi_dest = None;
            } else {
                game.taxi_menu = !game.taxi_menu;
                if game.taxi_menu {
                    world.set_pointer_lock(false);
                }
            }
        }
        if let Some(i) = taxi_panel(&frame.ui, &mut game.taxi_menu, &game.stands) {
            session.hail_taxi(i as u8);
            game.taxi_dest = Some(i);
        }
        // The ride is over once our taxi has come and gone.
        if cab.is_some() {
            game.taxi_seen = true;
        } else if game.taxi_seen {
            game.taxi_seen = false;
            game.taxi_dest = None;
        }
        let to = game
            .taxi_dest
            .and_then(|i| game.stands.get(i))
            .map(|s| s.name.as_str());
        taxi_status(&frame.ui, cab.is_some(), riding, to);
    }
    // G in a tube station: the Aether Tube's "Where to?"; in a capsule
    // (or waiting for one), out.
    {
        let net = game.generated.world.tube();
        let my_id = session.my_hero();
        let me = game.drawn.iter().find(|e| Some(e.id) == my_id);
        let capsule = me.and_then(|m| {
            game.drawn
                .iter()
                .find(|t| t.kind == hw_net::EntityKind::Capsule && t.owner == m.owner)
        });
        let riding = me.is_some_and(|m| hw_sim::tube::riding(m, &game.drawn));
        if let Some(t) = capsule.filter(|_| riding) {
            let (y, _, _) = glam::Quat::from_array(t.rot).to_euler(glam::EulerRot::YXZ);
            ride_yaw = Some(y.to_degrees());
            ride_close = true;
        }
        let here = me.and_then(|m| hw_sim::tube::station_at(net, DVec3::from_array(m.pos)));
        if !game.flying && tube_here && input.pressed(Key::G) {
            if capsule.is_some() {
                session.ride_tube(hw_sim::tube::HOP_OUT);
                game.tube_dest = None;
            } else if game.tube_menu.is_some() {
                game.tube_menu = None;
            } else if let Some(s) = here {
                game.tube_menu = Some((s, hw_sim::tube::reachable(net, s)));
                world.set_pointer_lock(false);
            }
        }
        // Walked out of the station: the list goes.
        if game
            .tube_menu
            .as_ref()
            .is_some_and(|(s, _)| here != Some(*s))
        {
            game.tube_menu = None;
        }
        if let Some(i) = tube_panel(&frame.ui, &mut game.tube_menu, net) {
            session.ride_tube(i as u16);
            game.tube_dest = Some(i);
        }
        if capsule.is_some() {
            game.tube_seen = true;
        } else if game.tube_seen {
            game.tube_seen = false;
            game.tube_dest = None;
        }
        let to = game
            .tube_dest
            .and_then(|i| net.stations.get(i))
            .map(|s| s.name.as_str());
        tube_status(&frame.ui, capsule.is_some(), riding, to, here.is_some());
    }
    Ok((ride_yaw, ride_close))
}
