//! What a frame of play tells the host about our hero.

use crate::*;

/// Our hero's looks and file go to the host once.
pub(crate) fn tell_the_host(game: &mut Game, session: &mut Session) -> EngineResult<()> {
    hw_client::hitch::mark("looks");
    // Our looks go to the others once (a hero from before the
    // creator is dressed by name as soon as the catalog is in).
    if game.my_look.is_none() && game.title_screen.is_none() {
        if let Some(cat) = &game.hero_catalog {
            let l = hw_client::creator::Creator::random_look(cat, people::name_seed(&game.name));
            if !hw_core::switch::set("HW_NAME") {
                save_look(&l);
            }
            game.my_look = Some(l);
        }
    }
    if !game.look_sent {
        if let Some(l) = &game.my_look {
            game.look_sent = true;
            session.send_look(looks::encode_with(l, game.my_metahuman.as_ref()));
        }
    }
    // Our hero file goes to the host once.
    if !game.sheet_sent {
        game.sheet_sent = true;
        if let Some(s) = game.hero_file.clone() {
            session.send_sheet(s);
        }
    }
    Ok(())
}
