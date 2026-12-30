//! The server ticks' step of a frame of play.

use crate::*;

/// Fixed ticks for the game, however fast frames come: our input goes to the server with each, and the session takes in what came back.
pub(crate) fn server_ticks(
    game: &mut Game,
    session: &mut Session,
    frame: &Frame,
    hero_input: hw_net::InputState,
) -> EngineResult<()> {
    hw_client::hitch::mark("server ticks");
    // Fixed ticks for the game, however fast frames come.
    let ticks = game.tick_clock.advance(frame.dt as f64);
    for _ in 0..ticks {
        // A power key goes out once, with the next tick.
        // (a click shorter than a tick still punches).
        let mut i = hero_input;
        if game.pending_power != 0 {
            hw_client::devlog::add(format!(
                "client: power {} goes to the server with this tick",
                game.pending_power
            ));
        }
        match std::mem::take(&mut game.pending_power) {
            0 => {}
            1 => i.smash = true,
            2 => i.blast = true,
            other => i.power = other,
        }
        session.tick(i);
        // The host left and GameHub made us the new one.
        if session.wants_take_over()
            && session.take_over(Seed(game.world_seed), &game.generated, &game.name)
        {
            game.sheet_sent = false;
            game.look_sent = false;
        }
    }
    hw_client::hitch::count("server ticks", ticks as u64);
    // Single player: the server runs these ticks on its own thread
    // while this frame goes on; we draw the world as it stood after
    // the frame before (waiting here only if it is not there yet).
    hw_client::hitch::mark("server wait");
    session.sync();
    if let Some((busy, _)) = session.server_load() {
        // The server thread's own time on the frame before's ticks.
        hw_client::hitch::count("server busy us", (busy * 1e6) as u64);
        // Which parts of it took long (1 ms and more).
        for &(name, us) in session.server_parts() {
            if us >= 1000 {
                hw_client::hitch::count(name, us);
            }
        }
        for line in session.server_overruns() {
            hw_client::hitch::event(line.clone());
        }
    }
    Ok(())
}
