//! The landmarks' step of a frame of play, and the hour of the day.

use crate::*;

/// The day runs: sky, grade, lit windows and the people out; then the landmarks' own life (lifts, the underground, the harbour, the rocket port, the weather tower) and the reflection probe over the street.
pub(crate) fn day_and_landmarks(
    game: &mut Game,
    session: &mut Session,
    world: &mut World,
    frame: &Frame,
) -> EngineResult<f32> {
    hw_client::hitch::mark("sky and lights");
    // The day runs: sky, grade, lit windows and the people out.
    let hour = hour_now(session.time(game.tick_clock.frac()));
    if game.swoop.is_none() {
        hw_client::lighting::set_sky(world, hour);
    }
    game.citizens.set_hour(hour as f64);
    game.town.set_hour(world, hour);
    if let (Some(lights), Some(props)) = (game.extras.lights.as_mut(), game.extras.props.as_ref()) {
        let dark = game.swoop.is_none() && hw_client::nightlights::dark_at(hour);
        let eye = world.camera().eye();
        let rooms = if dark {
            game.town
                .room_lamps(glam::DVec2::new(eye.x as f64, eye.z as f64), hour)
        } else {
            (0, &[][..])
        };
        lights.update(world, eye, dark, props, rooms)?;
    }
    if let Some(lights) = game.extras.comet_lights.as_mut() {
        let eye = world.camera().eye();
        lights.update(world, &game.town.world, eye)?;
    }
    {
        let eye = world.camera().eye();
        game.extras
            .hall_furniture
            .update(world, &game.town.world, eye, frame.dt)?;
        game.extras
            .hall_insides
            .update(world, &game.town.world, eye, &|i| game.town.is_hidden(i));
    }
    if let Some(lifts) = game.extras.lifts.as_mut() {
        let now = session.time(game.tick_clock.frac());
        lifts.update(world, world.camera().eye(), now)?;
    }
    hw_client::hitch::mark("underground");
    if let Some(under) = game.extras.under.as_mut() {
        under.update(world, world.camera().eye(), &game.generated.world)?;
    }
    hw_client::hitch::mark("deep");
    if let Some(deep) = game.extras.deep.as_mut() {
        deep.update(world, world.camera().eye(), &game.generated.world)?;
    }
    hw_client::hitch::mark("rats");
    game.extras.rats.update(
        world,
        world.camera().eye(),
        session.time(game.tick_clock.frac()),
        &game.generated.world,
    )?;
    hw_client::hitch::mark("dystopia");
    if let Some(d) = game.extras.dystopia.as_mut() {
        d.update(world, &game.generated.world, frame.dt, hour)?;
    }
    hw_client::hitch::mark("mast");
    if let Some(m) = game.extras.mast.as_mut() {
        m.update(world, session.time(game.tick_clock.frac()), frame.dt)?;
    }
    hw_client::hitch::mark("harbour");
    if let Some(h) = game.extras.harbour.as_mut() {
        h.update(world, session.time(game.tick_clock.frac()))?;
    }
    hw_client::hitch::mark("rocket port");
    if let Some(r) = game.extras.rocket.as_mut() {
        r.update(world, session.time(game.tick_clock.frac()), frame.dt)?;
    }
    hw_client::hitch::mark("atom");
    if let Some(a) = game.extras.atom.as_mut() {
        a.update(world, frame.dt)?;
    }
    hw_client::hitch::mark("cavern life");
    if let Some(c) = game.extras.cavern_life.as_mut() {
        let eye = world.camera().eye();
        c.update(world, eye, frame.dt)?;
    }
    hw_client::hitch::mark("drill rig");
    if let Some(d) = game.extras.drill.as_mut() {
        d.update(world, session.time(game.tick_clock.frac()))?;
    }
    hw_client::hitch::mark("weather tower");
    if let Some(w) = game.extras.weather.as_mut() {
        let eye = world.camera().eye();
        let sheltered = game.town.inside.is_some()
            || hw_client::soundscape::under(&game.generated.world, eye)
                != hw_client::soundscape::Under::No;
        w.update(
            world,
            session.time(game.tick_clock.frac()),
            hour,
            frame.dt,
            sheltered,
        )?;
        // Under its cloud the sky greys over and the sun goes in.
        if game.swoop.is_none() && w.wet() > 0.0 {
            hw_client::lighting::set_sky_wet(world, hour, w.wet());
        }
    }
    {
        let eye = world.camera().eye();
        let step = 48.0;
        let key = ((eye.x / step).round() as i32, (eye.z / step).round() as i32);
        if game.street_probe.map(|(_, k)| k) != Some(key) {
            let (x, z) = (key.0 as f32 * step, key.1 as f32 * step);
            let g = game.generated.world.ground(DVec2::new(x as f64, z as f64)) as f32;
            let probe = engine::reflections::ReflectionProbe::new(
                (x, g.max(0.0) + 6.0, z),
                (70.0, 24.0, 70.0),
            );
            match game.street_probe {
                Some((id, _)) => world.set_reflection_probe(id, probe)?,
                None => {
                    let id = world.add_reflection_probe(probe)?;
                    game.street_probe = Some((id, key));
                }
            }
            if let Some(p) = game.street_probe.as_mut() {
                p.1 = key;
            }
        }
    }
    Ok(hour)
}
