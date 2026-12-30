//! The first world of a run.

use crate::*;

/// The world the game starts in, and the session if there is one yet: a friend's we join (`HW_JOIN`), our own, or on the title none; a big city behind the title starts as a hamlet while the real one is planned on a worker.
pub(crate) fn first_world(
    title_mode: bool,
    name: &str,
    profile: &Profile,
    people: f64,
    builds: &mut CityBuilds,
    stand_in: &mut bool,
) -> EngineResult<(GeneratedTown, Option<Session>, u64, f64)> {
    let (session, generated, world_seed, world_people) = match hw_core::switch::text("HW_JOIN") {
        Some(addr) if !title_mode => {
            let (mut session, seed, people) = Session::join(&addr, name).map_err(io)?;
            let generated = GeneratedTown::generate_on_planet(Seed(seed), people);
            session.attach_town(&generated);
            (Some(session), generated, seed, people)
        }
        _ => {
            let seed = Seed(env_num("HW_SEED").unwrap_or(profile.seed));
            if title_mode && people > hw_sim::DEFAULT_POPULATION {
                let small = hw_client::citybuild::SIZES[0].people;
                let generated = GeneratedTown::generate_on_planet(seed, small);
                let live = City {
                    seed: seed.0,
                    people: small,
                };
                builds.want(
                    City {
                        seed: seed.0,
                        people,
                    },
                    live,
                );
                *stand_in = true;
                (None, generated, seed.0, small)
            } else {
                let generated = GeneratedTown::generate_on_planet(seed, people);
                let open = hw_core::switch::set("HW_HOST");
                let session = if title_mode {
                    None
                } else {
                    Some(
                        Session::single(seed, &generated, name, open, profile.karma_rate)
                            .map_err(io)?,
                    )
                };
                (session, generated, seed.0, people)
            }
        }
    };
    Ok((generated, session, world_seed, world_people))
}
