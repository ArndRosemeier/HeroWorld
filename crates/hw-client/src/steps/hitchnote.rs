//! What a frame of play tells the hitch log.

use crate::*;

/// Where we are, for the hitch log (four times a second).
pub(crate) fn note_place(
    game: &mut Game,
    session: &mut Session,
    world: &mut World,
    frame: &Frame,
    at: Moment,
) -> EngineResult<()> {
    let Moment { hour, .. } = at;
    // Where we are, for the hitch log (four times a second).
    if frame.time - game.hitch_noted >= 0.25 {
        game.hitch_noted = frame.time;
        note_for_hitches(
            session.my_position(&game.drawn),
            world.camera().eye(),
            if game.flying {
                (game.fly.yaw_deg, game.fly.pitch_deg)
            } else {
                (game.hero_cam.yaw, game.hero_cam.pitch)
            },
            (game.world_seed, game.world_people),
            (hour, game.hero_flies, game.flying),
        );
        let c = (game.generated.area.lo + game.generated.area.hi) * 0.5;
        hw_client::hitch::context(
            "streamed",
            format!(
                "people and traffic square round {:.0}, {:.0}; {} citizens, {} cars drawn",
                c.x,
                c.y,
                game.crowd.shown(),
                game.traffic_view.shown()
            ),
        );
        let planning = game.generated.world.planning();
        hw_client::hitch::job(
            "town planning",
            (planning > 0).then(|| format!("{planning} districts or verge tiles")),
        );
        let drawing = game.town.drawing();
        hw_client::hitch::job(
            "town cells",
            (drawing > 0).then(|| format!("{drawing} being drawn")),
        );
        hw_client::hitch::job(
            "next area",
            game.area_job
                .is_some()
                .then(|| "people and traffic for the new square".into()),
        );
    }
    Ok(())
}
