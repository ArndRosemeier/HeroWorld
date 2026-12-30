//! The people's worker, started with the game.

use crate::*;

/// People from Actors, built on a worker thread from the packs: our hero first, then the townsfolk and the villains. None without the packs.
pub(crate) fn start_people(
    profile: &Profile,
    name: &str,
    generated: &GeneratedTown,
    view: &str,
) -> EngineResult<Option<hw_client::people::People>> {
    let actors = match people::packs_dir() {
        Some(dir) => {
            let p = People::start(dir);
            // Our own hero first: in the looks from the creator, or (a
            // hero from before it) dressed by name until the catalog is in.
            match &profile.look {
                Some(l) => p.request_look_with(
                    looks::key_with(l, profile.metahuman.as_ref()),
                    l.clone(),
                    profile.metahuman.clone(),
                    false,
                ),
                None => p.request(Who::Hero(name.to_string()), 0),
            }
            for kind in VillainKind::ALL {
                for look in 0..people::VILLAIN_LOOKS {
                    p.request(Who::Villain(kind, look), 0);
                }
            }
            for look in 0..hw_sim::citizens::LOOKS + hw_sim::citizens::MOLE_LOOKS {
                p.request(Who::Citizen(look), generated.world.seed.0);
            }
            // The ambulance medic at rescues.
            p.request(Who::Medic, 0);
            // The police's officers.
            for k in 0..hw_sim::police::LOOKS {
                p.request(Who::Officer(k), 0);
            }
            // `HW_VIEW=act`: the street acts' people at once (in play they
            // are asked for when an act first comes near).
            if view == "act" {
                for act in hw_sim::streetlife::Act::ALL {
                    for k in 0..act.performers() {
                        p.request(Who::Street(act, k), 0);
                    }
                }
                for k in 0..hw_sim::streetlife::GUEST_LOOKS {
                    p.request(Who::Guest(k), 0);
                }
            }
            Some(p)
        }
        None => {
            eprintln!(
                "No Actors packs found: heroes are drawn as placeholders and the streets stay empty. Run scripts/fetch-packs (start.bat does it)."
            );
            None
        }
    };
    Ok(actors)
}
