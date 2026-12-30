//! The town round the camera: the last step of a frame of play.

use crate::*;

/// Roads, buildings, doors, props and water round the camera: what comes in and what goes.
pub(crate) fn town_around(
    game: &mut Game,
    world: &mut World,
    frame: &Frame,
    me: Option<DVec3>,
) -> EngineResult<()> {
    hw_client::hitch::mark("town");
    // Roads and buildings around the camera, full detail close by;
    // on the way in from the title also around the hero, so the
    // camera arrives where everything is in.
    let eye = world.camera().eye();
    let focus = match &game.swoop {
        Some(f) => f.focus(eye, me.map(|p| p.as_vec3())),
        None => vec![DVec2::new(eye.x as f64, eye.z as f64)],
    };
    game.town
        .update_background_around(world, &focus, BUILD_BUDGET_MS);
    // Broken buildings take the place of whole ones in the frame
    // the town's drawing without them goes in.
    if let Some(d) = game.damage.as_mut() {
        d.swap(world, &game.town);
    }
    hw_client::hitch::mark("doors");
    game.door_view.update(
        world,
        &game.town,
        &game.generated.obstacles,
        frame.dt,
        frame.time as f64,
    )?;
    hw_client::hitch::mark("props");
    // Street props, trees and hedges around the camera.
    if let Some(v) = game.extras.props.as_mut() {
        v.update_around(&focus, BUILD_BUDGET_MS * 0.5);
        v.flush(world)?;
    }
    hw_client::hitch::mark("waterfront");
    // Engine's water: a coast's open sea, or the clear green-blue of the
    // town's rivers and lakes (the silty river look reads as black from above).
    if let Some(w) = world.water_mut() {
        let look = if game.town.world.coastal() {
            engine::water::WaterLook::ocean()
        } else {
            engine::water::WaterLook::lake()
        };
        if *w.look() != look {
            w.set_look(look);
        }
    }
    if let Some(w) = game.extras.waterfront.as_mut() {
        w.update(world, DVec2::new(eye.x as f64, eye.z as f64), true);
    }
    Ok(())
}
