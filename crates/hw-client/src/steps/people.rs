//! The step of a frame of play that takes in the people built on the worker.

use crate::*;

/// People finished on the worker thread come into the game: crowds' looks, rescues' people, the heroes' models.
pub(crate) fn people_built(game: &mut Game, world: &mut World, frame: &Frame) -> EngineResult<()> {
    hw_client::hitch::mark("people built");
    // People finished on the worker thread (HW_WAIT_PEOPLE=1 waits
    // for all of them at the start, for screenshots).
    if let Some(p) = &game.actors {
        let mut done = std::mem::take(&mut game.held);
        done.extend(p.finished());
        if frame.first && hw_core::switch::set("HW_WAIT_PEOPLE") {
            let all = (hw_sim::citizens::LOOKS + hw_sim::citizens::MOLE_LOOKS) as usize
                + 1
                + 2 * people::VILLAIN_LOOKS as usize;
            let more = p.wait(all.saturating_sub(done.len()));
            done.extend(more);
        }
        // A new crowd uploads its look's model and maps (tens of
        // MB): one a frame, so they do not pile into one long frame.
        let all_now = frame.first || game.shooting;
        let mut crowds = 0;
        for b in done {
            // A fan in our hero's colours: a crowd of its own, if
            // the hero still looks as they did when it was asked for.
            if let Who::Fan(key, k) = b.who {
                if game.fame.fan_key() != Some(key) {
                    continue;
                }
                if crowds > 0 && !all_now {
                    game.held.push(b);
                    continue;
                }
                crowds += 1;
                game.crowd.add_fan_look(world, k, &b)?;
                continue;
            }
            if let Who::Citizen(look) = b.who {
                if crowds > 0 && !all_now {
                    game.held.push(b);
                    continue;
                }
                crowds += 1;
                game.crowd.add_look(world, look, &b)?;
            }
            hw_client::hitch::count("characters taken in", 1);
            // Rescues' people (trapped, hurt, the medic).
            game.radio.cast.add(&b.who, &b.model);
            if !b.initial_morphs.is_empty() {
                game.model_morphs.insert(b.who.clone(), b.initial_morphs);
            } else {
                game.model_morphs.remove(&b.who);
            }
            game.models.insert(b.who.clone(), b.model.clone());
        }
    }
    Ok(())
}
