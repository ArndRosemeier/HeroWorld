//! The camera a view opens with (`HW_VIEW`).

use crate::*;

/// How a view opens: the free camera, whether it is on, and which way the
/// hero's camera looks.
pub(crate) struct Opening {
    pub(crate) fly: FlyCamera,
    pub(crate) flying: bool,
    pub(crate) hero_cam_yaw: f32,
}

/// The camera and the places a view (`HW_VIEW`) starts with. `spawn_line` is
/// where the hero starts and which way the street runs there.
pub(crate) fn open_view(
    view: &str,
    spawn_line: (DVec2, DVec2),
    hero_cam_yaw: f32,
    generated: &GeneratedTown,
    session: &mut Option<Session>,
    town: &mut TownView,
) -> EngineResult<Opening> {
    let (spawn, spawn_dir) = spawn_line;
    let fly = opening_camera(
        view,
        spawn,
        spawn_dir,
        generated,
        session,
        &generated.obstacles,
        town,
    )?;
    let flying = !matches!(
        view,
        "hero" | "inside" | "sky" | "title" | "fight" | "hangout" | "far"
    );
    let mut opening = Opening {
        fly,
        flying,
        hero_cam_yaw,
    };
    view_starts(
        view,
        spawn,
        spawn_dir,
        generated,
        session,
        town,
        &mut opening,
    )?;
    Ok(opening)
}

/// Where the free camera starts for each `HW_VIEW`: the hero's street by default, and a close-up or a vista for every view the screenshots know.
fn opening_camera(
    view: &str,
    spawn: DVec2,
    spawn_dir: DVec2,
    generated: &GeneratedTown,
    session: &mut Option<session::Session>,
    solids: &std::sync::Arc<Obstacles>,
    town: &mut TownView,
) -> EngineResult<FlyCamera> {
    let ground = |p: DVec2| {
        generated
            .world
            .ground(p)
            .max(hw_gen::urban::world::WATER_LEVEL)
    };
    let mut fly = match view {
        "street" | "citizen" | "alpha" | "riders" | "act" | "safe" | "wibbet" | "drakelet"
        | "driftbell" => {
            let p = spawn - spawn_dir * 8.0;
            let yaw = engine::flat::yaw_of(spawn_dir) as f32;
            FlyCamera::new((p.x as f32, ground(p) as f32 + 6.0, p.y as f32), yaw, 8.0)
        }
        "prop" => {
            // `HW_VIEW=prop HW_PROP=<kind>`: a close-up from in front of the
            // nearest prop of that kind (`HW_PROP_DIST` metres off).
            let name = hw_core::switch::text("HW_PROP").unwrap_or_else(|| "Car".into());
            let dist = env_num("HW_PROP_DIST").unwrap_or(5) as f64;
            let target = generated
                .area
                .props
                .iter()
                .filter(|p| format!("{:?}", p.kind).contains(&name))
                .min_by(|a, b| a.pos.distance(spawn).total_cmp(&b.pos.distance(spawn)));
            let (c, front) = target.map_or((spawn, spawn_dir), |t| (t.pos, t.dir));
            let p = c + (front + front.perp() * 0.45).normalize() * dist;
            let d = c - p;
            let yaw = engine::flat::yaw_of(d) as f32;
            // `HW_PROP_PITCH` (degrees, up is positive) for tall things.
            let pitch = hw_core::switch::number("HW_PROP_PITCH").unwrap_or(-12.0);
            FlyCamera::new((p.x as f32, ground(p) as f32 + 1.9, p.y as f32), yaw, pitch)
        }
        "props" | "park" | "lawn" => {
            // Close to parked cars (or a park fountain; `lawn`: low over the
            // park's grass), for screenshots.
            use hw_gen::urban::props::PropKind;
            let want = |k: &PropKind| {
                if view == "park" || view == "lawn" {
                    matches!(k, PropKind::Fountain)
                } else {
                    // HW_PROP picks a kind by name ("Hover", "Atomic", ...).
                    let name = hw_core::switch::text("HW_PROP").unwrap_or_else(|| "Car".into());
                    format!("{k:?}").contains(&name)
                }
            };
            let target = generated
                .area
                .props
                .iter()
                .filter(|p| want(&p.kind))
                .min_by(|a, b| a.pos.distance(spawn).total_cmp(&b.pos.distance(spawn)));
            let (c, side) = target.map_or((spawn, spawn_dir.perp()), |t| (t.pos, t.dir.perp()));
            let back = match view {
                "park" => 22.0,
                "lawn" => 10.0,
                _ => 9.0,
            };
            let p = c + side * back + side.perp() * back * 0.5;
            let d = c - p;
            let yaw = engine::flat::yaw_of(d) as f32;
            let (up, pitch) = match view {
                "park" => (9.0, -14.0),
                "lawn" => (1.5, -8.0),
                _ => (3.0, -14.0),
            };
            FlyCamera::new((p.x as f32, ground(p) as f32 + up, p.y as f32), yaw, pitch)
        }
        "graveyard" => {
            // `HW_VIEW=graveyard`: outside the nearest graveyard's gate,
            // looking in down its avenue (`HW_GRAVE_BACK` metres back,
            // `HW_GRAVE_UP` up; `HW_GRAVE_N` picks the n-th nearest).
            use hw_gen::urban::props::PropKind;
            let n = env_num("HW_GRAVE_N").unwrap_or(0) as usize;
            let back = env_num("HW_GRAVE_BACK").unwrap_or(14) as f64;
            let up = env_num("HW_GRAVE_UP").unwrap_or(7) as f64;
            let mut gates: Vec<_> = generated
                .area
                .props
                .iter()
                .filter(|p| p.kind == PropKind::GraveGate)
                .collect();
            gates.sort_by(|a, b| a.pos.distance(spawn).total_cmp(&b.pos.distance(spawn)));
            let (c, front) = gates
                .get(n.min(gates.len().saturating_sub(1)))
                .map_or((spawn, spawn_dir), |g| (g.pos, g.dir));
            println!(
                "graveyard view: gate at {c:?} ({} gates in the area)",
                gates.len()
            );
            let p = c + front * back;
            let d = c - front * 25.0 - p;
            let yaw = engine::flat::yaw_of(d) as f32;
            let pitch = -(up / back.max(1.0)).atan().to_degrees() as f32 * 0.6;
            FlyCamera::new(
                (p.x as f32, ground(p) as f32 + up as f32, p.y as f32),
                yaw,
                pitch,
            )
        }
        "pad" => {
            // Above the nearest rooftop taxi pad.
            let pad = generated
                .area
                .buildings
                .iter()
                .filter(|b| b.site.look().taxi_pad)
                .min_by(|a, b| {
                    let d = |x: &hw_gen::urban::world::WorldBuilding| x.site.origin.distance(spawn);
                    d(a).total_cmp(&d(b))
                });
            let (c, h) = pad.map_or((spawn, 20.0), |b| {
                let s = &b.site;
                let c = s.origin + s.along * s.size.x * 0.5 + s.inward * s.size.y * 0.5;
                let plan = hw_gen::building::BuildingPlan::generate(s);
                (c, b.base + plan.height())
            });
            let p = c + DVec2::new(-30.0, 30.0);
            FlyCamera::new((p.x as f32, h as f32 + 32.0, p.y as f32), 135.0, -42.0)
        }
        "timber" => {
            // Across the street from the nearest half-timbered house.
            let house = generated
                .area
                .building_ids
                .iter()
                .filter_map(|id| generated.obstacles.building(id.0))
                .filter(|(p, _)| hw_client::facades::facade(p).timber.is_some())
                .min_by(|a, b| {
                    a.0.site
                        .origin
                        .distance(spawn)
                        .total_cmp(&b.0.site.origin.distance(spawn))
                });
            match house {
                Some((plan, base)) => {
                    let s = &plan.site;
                    let front = s.origin + s.along * (s.size.x * 0.5);
                    let p = front - s.inward * 13.0 + s.along * 4.0;
                    let d = front - p;
                    let yaw = engine::flat::yaw_of(d) as f32;
                    let eye = base + 2.0;
                    let pitch = (4.0 / d.length()).atan().to_degrees() as f32;
                    FlyCamera::new((p.x as f32, eye as f32, p.y as f32), yaw, pitch)
                }
                None => FlyCamera::new((spawn.x as f32, 40.0, spawn.y as f32), 0.0, -20.0),
            }
        }
        "plinth" => {
            // Close up at the spire's plaza: its edge, steps and base, from
            // just outside, at eye height.
            use hw_gen::urban::landmarks::LandmarkKind;
            let l = hw_client::landmarkview::nearest(
                &generated.world,
                LandmarkKind::AetherSpire,
                spawn,
            );
            let (target, p) = l.map_or((spawn, spawn + spawn_dir * 10.0), |l| {
                let side = l.stairs.first().map_or(l.dir, |s| s.down);
                (
                    l.pos + side * (l.plaza * 0.5),
                    l.pos + side * (l.plaza + 9.0) + side.perp() * 7.0,
                )
            });
            let d = target - p;
            let yaw = engine::flat::yaw_of(d) as f32;
            let eye = ground(p) + 2.6;
            let pitch = ((ground(target).max(l.map_or(0.0, |l| l.base)) + 1.5 - eye) / d.length())
                .atan()
                .to_degrees() as f32;
            FlyCamera::new((p.x as f32, eye as f32, p.y as f32), yaw, pitch)
        }
        "base" | "basein" | "baseplinth" => {
            // The hero's base: from across its plaza, from its doorway
            // looking in, and close at one plinth (`HW_PLINTH=<slot>`).
            use hw_gen::urban::herobase;
            use hw_gen::urban::landmarks::LandmarkKind;
            let l =
                hw_client::landmarkview::nearest(&generated.world, LandmarkKind::HeroBase, spawn);
            match l.and_then(|l| Some((l, herobase::base(l)?))) {
                Some((l, b)) => {
                    let c = DVec2::new(b.middle.x, b.middle.z);
                    let slot: usize = hw_core::switch::number("HW_PLINTH").unwrap_or(3);
                    let (p, eye, to, to_y) = match view {
                        "base" => (
                            c + b.out * 24.0 + b.out.perp() * 9.0,
                            l.base + 3.2,
                            c,
                            l.base + 4.2,
                        ),
                        "basein" => (
                            c + b.out * (herobase::ROOM_R - 0.6) + b.out.perp() * 0.4,
                            l.base + 1.75,
                            c,
                            l.base + 1.35,
                        ),
                        _ => {
                            let s = b.slots[slot.min(b.slots.len() - 1)];
                            let s2 = DVec2::new(s.x, s.z);
                            let back = (c - s2).normalize_or_zero();
                            (
                                s2 + back * 1.5 + back.perp() * 0.5,
                                l.base + 1.6,
                                s2,
                                s.y + 0.4,
                            )
                        }
                    };
                    let d = to - p;
                    let yaw = engine::flat::yaw_of(d) as f32;
                    let pitch = ((to_y - eye) / d.length()).atan().to_degrees() as f32;
                    FlyCamera::new((p.x as f32, eye as f32, p.y as f32), yaw, pitch)
                }
                None => FlyCamera::new((spawn.x as f32, 40.0, spawn.y as f32), 0.0, -20.0),
            }
        }
        "statue" => {
            // The hero's statue in front of Hero Hall (`HW_STORY=7`), from
            // a few metres off, a little to one side, looking up at it.
            use hw_gen::urban::landmarks::LandmarkKind;
            let l =
                hw_client::landmarkview::nearest(&generated.world, LandmarkKind::HeroHall, spawn);
            match l.and_then(|l| l.statue_top()) {
                Some((top, face)) => {
                    let c = DVec2::new(top.x, top.z);
                    let p = c + face * 5.5 + face.perp() * 2.0;
                    let d = c - p;
                    let yaw = engine::flat::yaw_of(d) as f32;
                    let eye = top.y - 0.2;
                    let pitch = ((top.y + 1.1 - eye) / d.length()).atan().to_degrees() as f32;
                    FlyCamera::new((p.x as f32, eye as f32, p.y as f32), yaw, pitch)
                }
                None => FlyCamera::new((spawn.x as f32, 40.0, spawn.y as f32), 0.0, -20.0),
            }
        }
        "townheroes" => {
            // Hero Hall's own heroes on its plaza, the hall behind them.
            use hw_gen::urban::landmarks::LandmarkKind;
            let l =
                hw_client::landmarkview::nearest(&generated.world, LandmarkKind::HeroHall, spawn);
            let (c, base, face) = l.map_or((spawn, ground(spawn), spawn_dir), |l| {
                let spots = l.hero_spots();
                (spots.get(2).map_or(l.pos, |s| s.0), l.base, l.dir)
            });
            let p = c + face * 7.5 + face.perp() * 1.5;
            let d = c - p;
            let yaw = engine::flat::yaw_of(d) as f32;
            let eye = base + 1.9;
            FlyCamera::new((p.x as f32, eye as f32, p.y as f32), yaw, 4.0)
        }
        "comet" | "cometlobby" | "cometgallery" | "cometstairs" | "comethall" | "cometlift" => {
            // A Comet building (`HW_COMET=0|1|2`: the atrium, the grand
            // hall, the split-level one): from across its plaza, in at
            // its entrance, on its highest gallery, at its grand stair, in
            // its biggest office hall.
            use hw_gen::urban::landmarks::LandmarkKind;
            let want: usize = hw_core::switch::number("HW_COMET").unwrap_or(0);
            let all: Vec<_> = generated
                .world
                .landmarks
                .iter()
                .filter(|l| l.kind == LandmarkKind::CometBuilding)
                .collect();
            let l = all
                .iter()
                .find(|l| l.variant as usize % 3 == want)
                .or(all.first());
            let which = view.trim_start_matches("comet");
            match l.and_then(|l| hw_client::cometmesh::view(l, which)) {
                Some((eye, at)) => {
                    let d = at - eye;
                    let yaw = engine::flat::yaw_of(d) as f32;
                    let pitch = (d.y / d.x.hypot(d.z)).atan().to_degrees() as f32;
                    FlyCamera::new((eye.x as f32, eye.y as f32, eye.z as f32), yaw, pitch)
                }
                None => FlyCamera::new((spawn.x as f32, 40.0, spawn.y as f32), 0.0, -20.0),
            }
        }
        "halls" | "hallslobby" | "hallsgallery" | "hallsstairs" | "hallshall" | "hallslift" => {
            // A town office building of halls, the `HW_HALLS`-th nearest
            // the start (0 by default): the same views as a Comet building.
            let nth: usize = hw_core::switch::number("HW_HALLS").unwrap_or(0);
            let m = DVec2::splat(4000.0);
            let mut near: Vec<(f64, hw_gen::urban::world::WorldBuilding)> = generated
                .world
                .quarters_in(spawn - m, spawn + m)
                .iter()
                .flat_map(|q| q.buildings.clone())
                .filter(|b| b.site.halls.is_some())
                // (`HW_HALLS_USE=Lab`: only buildings of that use.)
                .filter(|b| {
                    hw_core::switch::text("HW_HALLS_USE")
                        .is_none_or(|want| format!("{:?}", b.site.usage) == want)
                })
                // (`HW_HALLS_HIDEOUT=1`: only gang hideouts.)
                .filter(|b| !hw_core::switch::set("HW_HALLS_HIDEOUT") || b.site.is_hideout())
                // (`HW_HALLS_CLUB=1`: only night clubs.)
                .filter(|b| !hw_core::switch::set("HW_HALLS_CLUB") || b.site.is_club())
                // (`HW_HALLS_SCHEME=Block`: only buildings of that scheme.)
                .filter(|b| {
                    hw_core::switch::text("HW_HALLS_SCHEME").is_none_or(|want| {
                        b.site
                            .layout()
                            .is_some_and(|l| format!("{:?}", l.scheme) == want)
                    })
                })
                .map(|b| (b.site.origin.distance(spawn), b))
                .collect();
            near.sort_by(|a, b| a.0.total_cmp(&b.0));
            let which = view.trim_start_matches("halls");
            if let Some((_, b)) = near.get(nth.min(near.len().saturating_sub(1))) {
                let l = b.site.layout();
                eprintln!(
                    "halls view: {:?} {} x {} storeys, origin {:.1} along {:.2} base {:.1}, {:?}",
                    b.site.usage,
                    b.site.size,
                    b.site.floors,
                    b.site.origin,
                    b.site.along,
                    b.base,
                    l.as_ref().map(|l| l.scheme)
                );
                // (A den's hall and its levels, to place `HW_HALLS_EYE`.)
                if let Some(l) = l
                    .as_ref()
                    .filter(|l| l.scheme == hw_gen::layout::Scheme::Den)
                {
                    let r = l.spaces[0].rect;
                    eprintln!(
                        "  den hall z {:.1}..{:.1}, levels {:?}",
                        r.min.y,
                        r.max.y,
                        l.levels()
                    );
                    for s in l.spaces.iter().filter(|s| s.within.is_some()) {
                        eprintln!(
                            "  deck {:?} x {:.1}..{:.1} z {:.1}..{:.1} at {:.1}",
                            s.kind, s.rect.min.x, s.rect.max.x, s.rect.min.y, s.rect.max.y, s.y
                        );
                    }
                }
            }
            // `HW_HALLS_EYE=x,y,z,x,y,z`: the eye and what it looks at, in
            // the building's own (x, z) and height over its ground.
            let own: Option<Vec<f64>> = hw_core::switch::text("HW_HALLS_EYE")
                .map(|v| v.split(',').filter_map(|t| t.trim().parse().ok()).collect());
            let chosen = near.get(nth.min(near.len().saturating_sub(1)));
            let pair = match (chosen, own.as_deref()) {
                (Some((_, b)), Some(&[x, y, z, tx, ty, tz])) => {
                    let p = |x, y, z| b.site.to_city(DVec3::new(x, b.base + y, z));
                    Some((p(x, y, z), p(tx, ty, tz)))
                }
                (Some((_, b)), _) => hw_client::cometmesh::halls_view(b, which),
                _ => None,
            };
            match pair {
                Some((eye, at)) => {
                    let d = at - eye;
                    let yaw = engine::flat::yaw_of(d) as f32;
                    let pitch = (d.y / d.x.hypot(d.z)).atan().to_degrees() as f32;
                    FlyCamera::new((eye.x as f32, eye.y as f32, eye.z as f32), yaw, pitch)
                }
                None => FlyCamera::new((spawn.x as f32, 40.0, spawn.y as f32), 0.0, -20.0),
            }
        }
        "indoor" => {
            // `HW_VIEW=indoor HW_PLACE=<Type|Browse|Cook|...>`: a close look at
            // someone doing that, in the nearest building of halls with a place
            // for it (`HW_PLACE_N` takes the n-th nearest; `HW_PLACE_SIDE=1`
            // from the side).
            let want = hw_core::switch::text("HW_PLACE").unwrap_or_else(|| "Type".into());
            let nth: usize = hw_core::switch::number("HW_PLACE_N").unwrap_or(0);
            let m = DVec2::splat(4000.0);
            let mut near: Vec<hw_gen::urban::world::WorldBuilding> = generated
                .world
                .quarters_in(spawn - m, spawn + m)
                .iter()
                .flat_map(|q| q.buildings.clone())
                .filter(|b| b.site.halls.is_some() && !b.site.is_hideout())
                // (`HW_HALLS_CLUB=1`: only night clubs.)
                .filter(|b| !hw_core::switch::set("HW_HALLS_CLUB") || b.site.is_club())
                .collect();
            near.sort_by(|a, b| {
                a.site
                    .origin
                    .distance(spawn)
                    .total_cmp(&b.site.origin.distance(spawn))
            });
            let mut found = Vec::new();
            for b in near.iter().take(400) {
                let Some(l) = b.site.layout() else { continue };
                let items = b.site.furniture_of(&l);
                let club = b
                    .site
                    .is_club()
                    .then(|| hw_gen::layout::furnish::club_space(&l))
                    .flatten();
                for st in hw_gen::layout::people::standing(&l, &items, club) {
                    if format!("{:?}", st.act) == want {
                        found.push((b.clone(), st));
                    }
                }
                if found.len() > nth {
                    break;
                }
            }
            match found.get(nth) {
                Some((b, st)) => {
                    let p = |v: DVec3| b.site.to_city(DVec3::new(v.x, b.base + v.y, v.z));
                    let face = DVec3::new(st.face.x, 0.0, st.face.y);
                    let side = DVec3::new(-st.face.y, 0.0, st.face.x);
                    let side_on = hw_core::switch::set("HW_PLACE_SIDE");
                    let (eye, at) = if side_on {
                        (
                            st.at + side * 2.4 + DVec3::Y * 1.5,
                            st.at + DVec3::Y * (st.hip.max(0.9)),
                        )
                    } else {
                        (
                            st.at - face * 2.6 + side * 0.6 + DVec3::Y * 1.9,
                            st.at + face * 0.8 + DVec3::Y * (st.hip.max(0.9)),
                        )
                    };
                    eprintln!(
                        "indoor view: {:?} act {:?} of {:?} at {:.1}, {:?}",
                        b.site.usage, st.act, b.site.id, st.at, st
                    );
                    let (eye, at) = (p(eye), p(at));
                    let d = at - eye;
                    let yaw = engine::flat::yaw_of(d) as f32;
                    let pitch = (d.y / d.x.hypot(d.z)).atan().to_degrees() as f32;
                    FlyCamera::new((eye.x as f32, eye.y as f32, eye.z as f32), yaw, pitch)
                }
                None => {
                    eprintln!("indoor view: no place for {want}");
                    FlyCamera::new((spawn.x as f32, 40.0, spawn.y as f32), 0.0, -20.0)
                }
            }
        }
        "hospital" | "ward" | "pods" | "hospitaldoor" => {
            // The hospital nearest the start: from across its plaza, inside
            // its Recovery Hall (`ward` from the door end, `pods` close at
            // the recovery pods), or at its entrance.
            use hw_gen::urban::landmarks::LandmarkKind;
            let l =
                hw_client::landmarkview::nearest(&generated.world, LandmarkKind::Hospital, spawn);
            match l {
                Some(l) => {
                    let (from, up, at, at_y) = match view {
                        "ward" => (DVec2::new(-9.0, -1.0), 2.4, DVec2::new(4.0, -10.5), 1.4),
                        "pods" => (DVec2::new(-1.5, -7.2), 1.7, DVec2::new(-6.0, -11.8), 1.3),
                        "hospitaldoor" => (DVec2::new(5.0, 14.0), 2.0, DVec2::new(0.0, 1.0), 3.0),
                        _ => (DVec2::new(26.0, 44.0), 14.0, DVec2::new(0.0, -8.0), 10.0),
                    };
                    let p = l.to_plan(from);
                    let t = l.to_plan(at);
                    let d = t - p;
                    let yaw = engine::flat::yaw_of(d) as f32;
                    let eye = l.base + up;
                    let pitch = ((l.base + at_y - eye) / d.length()).atan().to_degrees() as f32;
                    FlyCamera::new((p.x as f32, eye as f32, p.y as f32), yaw, pitch)
                }
                None => FlyCamera::new((spawn.x as f32, 40.0, spawn.y as f32), 0.0, -20.0),
            }
        }
        "spire" | "lighthouse" | "tesla" | "hall" | "rocket" => {
            // Looking up at a landmark from across its plaza.
            use hw_gen::urban::landmarks::LandmarkKind;
            let kind = match view {
                "spire" => LandmarkKind::AetherSpire,
                "tesla" => LandmarkKind::TeslaTower,
                "hall" => LandmarkKind::HeroHall,
                "rocket" => LandmarkKind::RocketGantry,
                _ => LandmarkKind::Lighthouse,
            };
            let l = hw_client::landmarkview::nearest(&generated.world, kind, spawn);
            let (c, base, h, face) = l.map_or((spawn, ground(spawn), 30.0, spawn_dir), |l| {
                // The lighthouse faces the land: look at it from the sea.
                let face = if view == "lighthouse" { -l.dir } else { l.dir };
                // Hero Hall's star stands 8 m over its roof.
                let h = if view == "hall" {
                    l.height + 9.0
                } else {
                    l.height
                };
                (l.pos, l.base, h, face)
            });
            // From above the rooftops, the landmark's whole height in view.
            let back = if view == "tesla" { 1.5 } else { 0.9 };
            let p = c + face * (h * back + 12.0) + face.perp() * h * 0.35;
            let d = c - p;
            let yaw = engine::flat::yaw_of(d) as f32;
            let eye = ground(p).max(base) + h * 0.5 + 6.0;
            let pitch = ((h * 0.4 - (eye - base)) / d.length()).atan().to_degrees() as f32;
            FlyCamera::new((p.x as f32, eye as f32, p.y as f32), yaw, pitch)
        }
        "herobots" => {
            // `HW_VIEW=herobots`: the plaza's row of heroes and the two
            // Herobots at its ends, from in front.
            use hw_gen::urban::landmarks::LandmarkKind;
            let l =
                hw_client::landmarkview::nearest(&generated.world, LandmarkKind::HeroHall, spawn);
            match l {
                Some(l) => {
                    let spots = l.herobot_spots();
                    let mid = spots
                        .first()
                        .zip(spots.last())
                        .map_or(l.pos, |(a, b)| (a.0 + b.0) * 0.5);
                    let p = mid + l.dir * 13.0;
                    let eye = ground(p).max(l.base) + 2.2;
                    let yaw = engine::flat::yaw_of(-l.dir) as f32;
                    FlyCamera::new((p.x as f32, eye as f32, p.y as f32), yaw, -4.0)
                }
                None => FlyCamera::new((spawn.x as f32, 40.0, spawn.y as f32), 0.0, -20.0),
            }
        }
        "rocketpad" | "rocketarm" | "rocketboard" => {
            // Close up at the rocket port: from the pad at eye height, level
            // with the crew arm, or at the countdown board.
            use hw_gen::urban::gantry::{ARM_HEIGHTS, BOARD_Y, TOWER_X};
            use hw_gen::urban::landmarks::LandmarkKind;
            let l = hw_client::landmarkview::nearest(
                &generated.world,
                LandmarkKind::RocketGantry,
                spawn,
            );
            let (p, eye, look_at, look_y) = match l {
                Some(l) => {
                    let (from, up, at, at_y) = match view {
                        "rocketpad" => (DVec2::new(-9.0, 16.0), 1.8, DVec2::ZERO, 9.0),
                        "rocketarm" => (
                            DVec2::new(12.0, 13.0),
                            ARM_HEIGHTS[1] + 2.0,
                            DVec2::new(3.0, 0.0),
                            ARM_HEIGHTS[1],
                        ),
                        _ => (
                            DVec2::new(TOWER_X - 6.0, 18.0),
                            BOARD_Y - 4.0,
                            DVec2::new(TOWER_X, 0.0),
                            BOARD_Y,
                        ),
                    };
                    (l.to_plan(from), l.base + up, l.to_plan(at), l.base + at_y)
                }
                None => (spawn, ground(spawn) + 2.0, spawn + spawn_dir, ground(spawn)),
            };
            let d = look_at - p;
            let yaw = engine::flat::yaw_of(d) as f32;
            let pitch = ((look_y - eye) / d.length()).atan().to_degrees() as f32;
            FlyCamera::new((p.x as f32, eye as f32, p.y as f32), yaw, pitch)
        }
        "spring" | "springclose" | "stones" | "stonesclose" | "wisp" | "race" | "ringclose"
        | "roofrun" | "hoopclose" => {
            // The sights (see `exploreview::view`; HW_SIGHT picks which one).
            match hw_client::exploreview::view(&generated.world, view) {
                Some((e, yaw, pitch)) => FlyCamera::new((e.x, e.y, e.z), yaw, pitch),
                None => FlyCamera::new((spawn.x as f32, 40.0, spawn.y as f32), 0.0, -20.0),
            }
        }
        "works" | "worksline" | "worksdock" | "workshall" => {
            // The robot works: the yard, the welders, the tank, the hall.
            match hw_client::worksview::view(&generated.world, view, spawn) {
                Some((e, yaw, pitch)) => FlyCamera::new((e.x, e.y, e.z), yaw, pitch),
                None => FlyCamera::new((spawn.x as f32, 40.0, spawn.y as f32), 0.0, -20.0),
            }
        }
        "tesladome" | "teslayard" => {
            // Close up at the Tesla tower: level with its dome, or up at it
            // from the yard by the lab.
            use hw_gen::urban::landmarks::LandmarkKind;
            let l =
                hw_client::landmarkview::nearest(&generated.world, LandmarkKind::TeslaTower, spawn);
            let (c, base, h, face) = l.map_or((spawn, ground(spawn), 60.0, spawn_dir), |l| {
                (l.pos, l.base, l.height, l.dir)
            });
            let d = hw_client::landmarkview::tesla_dims(h);
            let (p, eye, look) = if view == "tesladome" {
                let p = c + (face + face.perp() * 0.4).normalize() * (d.dr * 2.2 + 6.0);
                (p, base + d.rim_y + 1.5, base + d.rim_y + d.cap_h * 0.3)
            } else {
                let p = c + (face + face.perp() * 0.6).normalize() * 22.0;
                (p, ground(p).max(base) + 1.8, base + d.rim_y * 0.6)
            };
            let dd = c - p;
            let yaw = engine::flat::yaw_of(dd) as f32;
            let pitch = ((look - eye) / dd.length()).atan().to_degrees() as f32;
            FlyCamera::new((p.x as f32, eye as f32, p.y as f32), yaw, pitch)
        }
        "mast" | "mastapron" | "terminal" | "liner" => {
            // The airship mooring mast: across the airfield with the liner
            // moored (`mast`), up from the apron at the gangway and the
            // cargo hatch (`mastapron`), or alongside the liner on its round
            // (`liner`). HW_MAST_T sets how far into its cycle it is.
            use hw_gen::urban::landmarks::LandmarkKind;
            use hw_gen::urban::mast::{MastRoute, MOOR_Y, SHIP_LEN};
            let l = hw_client::landmarkview::nearest(
                &generated.world,
                LandmarkKind::MooringMast,
                spawn,
            );
            match l {
                Some(l) => {
                    let (eye, look) = match view {
                        "mast" => {
                            let side = l.dir.perp();
                            let p = l.pos + side * 120.0 - l.dir * 35.0;
                            let c = l.pos + l.dir * 35.0;
                            (
                                DVec3::new(p.x, ground(p).max(l.base) + 14.0, p.y),
                                DVec3::new(c.x, l.base + MOOR_Y * 0.55, c.y),
                            )
                        }
                        "mastapron" => {
                            let p = l.to_plan(DVec2::new(14.0, 4.0));
                            let c = l.to_plan(DVec2::new(0.0, 9.0));
                            (
                                DVec3::new(p.x, l.base + 1.7, p.y),
                                DVec3::new(c.x, l.base + MOOR_Y - 6.0, c.y),
                            )
                        }
                        "terminal" => {
                            let p = l.to_plan(DVec2::new(13.0, 3.0));
                            let c = l.to_plan(DVec2::new(-2.0, -12.0));
                            (
                                DVec3::new(p.x, l.base + 1.7, p.y),
                                DVec3::new(c.x, l.base + 4.0, c.y),
                            )
                        }
                        _ => {
                            let r = MastRoute::new(&generated.world, l);
                            let pose = r.pose(r.when(0.0, hw_client::mastview::view_t()));
                            let f = pose.forward();
                            let mid = pose.nose - f * (SHIP_LEN * 0.45);
                            let side = DVec3::new(f.z, 0.0, -f.x).normalize();
                            (mid + side * 75.0 + f * 40.0 + DVec3::Y * 8.0, mid)
                        }
                    };
                    let d = look - eye;
                    let yaw = engine::flat::yaw_of(d) as f32;
                    let pitch = (d.y / DVec2::new(d.x, d.z).length()).atan().to_degrees() as f32;
                    FlyCamera::new((eye.x as f32, eye.y as f32, eye.z as f32), yaw, pitch)
                }
                None => FlyCamera::new((spawn.x as f32, 40.0, spawn.y as f32), 0.0, -20.0),
            }
        }
        "harbour" | "cargoquay" | "freighter" | "shipclose" | "breakwater" => {
            // The harbour: over it from the land behind (`harbour`), along
            // the cargo quay under the cranes (`cargoquay`), alongside the
            // freighter wherever HW_HARBOUR_T puts it (`freighter`), close
            // to a ship (`shipclose`, HW_SHIP=freighter|liner|tug|launch),
            // or from the breakwater's head back at the town (`breakwater`).
            use hw_gen::urban::harbour::ShipKind;
            match &generated.world.harbour {
                Some(h) => {
                    let l = |x: f64, z: f64, y: f64| {
                        let p = h.to_plan(DVec2::new(x, z));
                        DVec3::new(p.x, h.deck + y, p.y)
                    };
                    let t = hw_client::harbourview::view_t();
                    let near_ship = |kind: ShipKind, pose: hw_gen::urban::harbour::ShipPose| {
                        let d = kind.dims();
                        let off = (d.len * 0.3).max(7.0);
                        // On the side away from the mole, out on the water.
                        let mole = h.to_plan(DVec2::new(0.0, 110.0));
                        let side = |s: f64| {
                            pose.to_plan(DVec2::new(s * (d.beam * 0.5 + off), d.len * 0.22))
                        };
                        let p = if side(1.0).distance(mole) > side(-1.0).distance(mole) {
                            side(1.0)
                        } else {
                            side(-1.0)
                        };
                        let c = pose.to_plan(DVec2::new(0.0, d.len * 0.05));
                        (
                            DVec3::new(p.x, d.free * 0.8 + off * 0.12 + 1.5, p.y),
                            DVec3::new(c.x, d.free * 0.9, c.y),
                        )
                    };
                    let (eye, look) = match view {
                        "harbour" => (l(-120.0, -90.0, 70.0), l(40.0, 140.0, 0.0)),
                        "cargoquay" => (l(15.5, 30.0, 1.8), l(34.0, 110.0, 9.0)),
                        "breakwater" => {
                            // Along its crown towards the light at its head.
                            let head = *h.breakwater().last().expect("breakwater");
                            let local = h.to_local(head);
                            let up = h.crown() - h.deck;
                            (l(137.0, 160.0, up + 1.8), l(local.x, local.y, up + 5.0))
                        }
                        "freighter" => near_ship(ShipKind::Freighter, h.freighter_pose(t).0),
                        _ => {
                            let want = hw_core::switch::text("HW_SHIP").unwrap_or_default();
                            let mut ships = h.moored();
                            ships.extend(h.ships_at(t));
                            let pick = ships
                                .iter()
                                .find(|(k, _)| format!("{k:?}").eq_ignore_ascii_case(&want))
                                .or(ships.first())
                                .copied()
                                .expect("a ship");
                            near_ship(pick.0, pick.1)
                        }
                    };
                    let d = look - eye;
                    let yaw = engine::flat::yaw_of(d) as f32;
                    let pitch = (d.y / DVec2::new(d.x, d.z).length()).atan().to_degrees() as f32;
                    FlyCamera::new((eye.x as f32, eye.y as f32, eye.z as f32), yaw, pitch)
                }
                None => FlyCamera::new((spawn.x as f32, 40.0, spawn.y as f32), 0.0, -20.0),
            }
        }
        "atomplant" | "atomgate" | "atomtower" => {
            // The atomic plant: the whole of it from the road, the gate and
            // its atom close up, or up at a cooling tower from its foot.
            use hw_gen::urban::atomic::{towers, PYLON_AT, PYLON_H, TOWER_FOOT, TOWER_H};
            use hw_gen::urban::landmarks::LandmarkKind;
            let l = hw_client::landmarkview::nearest(
                &generated.world,
                LandmarkKind::AtomicPlant,
                spawn,
            );
            let (p, eye, look, at) = match l {
                Some(l) => {
                    let base = l.base;
                    match view {
                        "atomplant" => {
                            let p = l.to_plan(DVec2::new(-30.0, 105.0));
                            (p, ground(p).max(base) + 14.0, base + 14.0, l.pos)
                        }
                        "atomgate" => {
                            let a = DVec2::new(PYLON_AT.0, PYLON_AT.1);
                            let p = l.to_plan(a + DVec2::new(4.5, 6.5));
                            (p, base + 4.0, base + PYLON_H + 1.5, l.to_plan(a))
                        }
                        _ => {
                            let t = towers()[0];
                            let p = l.to_plan(t + DVec2::new(-(TOWER_FOOT + 4.0), 5.0));
                            (p, base + 1.8, base + TOWER_H * 0.6, l.to_plan(t))
                        }
                    }
                }
                None => (
                    spawn,
                    ground(spawn) + 2.0,
                    ground(spawn) + 2.0,
                    spawn + spawn_dir,
                ),
            };
            let dd = at - p;
            let yaw = engine::flat::yaw_of(dd) as f32;
            let pitch = ((look - eye) / dd.length()).atan().to_degrees() as f32;
            FlyCamera::new((p.x as f32, eye as f32, p.y as f32), yaw, pitch)
        }
        "drill" | "drillbore" => {
            // The mole folk's drill rig: from the plinth's front edge up at
            // the derrick, or close at the bore and the drill.
            use hw_gen::urban::landmarks::LandmarkKind;
            let l =
                hw_client::landmarkview::nearest(&generated.world, LandmarkKind::MoleDrill, spawn);
            let (c, base, face, plaza) = l.map_or((spawn, ground(spawn), spawn_dir, 14.0), |l| {
                (l.pos, l.base, l.dir, l.plaza)
            });
            let (p, eye, look) = if view == "drill" {
                let p = c + (face + face.perp() * 0.35).normalize() * (plaza + 16.0);
                (p, ground(p).max(base) + 3.0, base + 11.0)
            } else {
                let p = c + (face - face.perp() * 0.5).normalize() * 12.0;
                (p, base + 4.5, base + 3.5)
            };
            let dd = c - p;
            let yaw = engine::flat::yaw_of(dd) as f32;
            let pitch = ((look - eye) / dd.length()).atan().to_degrees() as f32;
            FlyCamera::new((p.x as f32, eye as f32, p.y as f32), yaw, pitch)
        }
        "weather" | "weathertop" | "weatherfoot" | "weatherstreet" => {
            // The weather tower: from afar with its shower and the blocks
            // round it, close up at its crown, up at it from the doors, and
            // out in its rain on the street. HW_WEATHER picks the moment.
            use hw_gen::urban::landmarks::LandmarkKind;
            use hw_gen::urban::weather_tower::{rain_centre, WxDims};
            let l = hw_client::landmarkview::nearest(
                &generated.world,
                LandmarkKind::WeatherTower,
                spawn,
            );
            let (c, base, h, face) = l.map_or((spawn, ground(spawn), 50.0, spawn_dir), |l| {
                (l.pos, l.base, l.height, l.dir)
            });
            let d = WxDims::of(h);
            let rain = l.map_or(c + face * 40.0, rain_centre);
            let side = face.perp();
            let (p, eye, target) = match view {
                "weather" => {
                    let mid = (c + rain) * 0.5;
                    let p = mid + (side * 0.9 + face * 0.35).normalize() * 190.0;
                    (p, base + 28.0, (mid, base + h * 0.7))
                }
                "weathertop" => {
                    let p = c + (face + side * 0.5).normalize() * 15.0;
                    (p, base + d.crown_y + 2.0, (c, base + d.crown_y + 1.5))
                }
                "weatherfoot" => {
                    let p = c + (face * 1.0 + side * 0.25).normalize() * 24.0;
                    (p, ground(p).max(base) + 1.7, (c, base + h * 0.3))
                }
                _ => {
                    let p = rain + side * 18.0;
                    (p, ground(p) + 1.7, (c, base + h * 0.55))
                }
            };
            let dd = target.0 - p;
            let yaw = engine::flat::yaw_of(dd) as f32;
            let pitch = ((target.1 - eye) / dd.length()).atan().to_degrees() as f32;
            FlyCamera::new((p.x as f32, eye as f32, p.y as f32), yaw, pitch)
        }
        "quay" => {
            // Along a quay wall at the nearest steps down to the water.
            let st = generated
                .area
                .water_steps
                .iter()
                .min_by(|a, b| a.pos.distance(spawn).total_cmp(&b.pos.distance(spawn)));
            let (c, out, top) =
                st.map_or((spawn, spawn_dir, ground(spawn)), |s| (s.pos, s.out, s.top));
            let p = c + out * 9.0 + out.perp() * 14.0;
            let d = c - p;
            let yaw = engine::flat::yaw_of(d) as f32;
            FlyCamera::new((p.x as f32, top as f32 + 4.0, p.y as f32), yaw, -14.0)
        }
        "wrecked" => {
            // Two buildings near the start broken for the camera.
            let (eye, at) = session
                .as_mut()
                .and_then(|s| s.wreck_demo(generated))
                .unwrap_or((
                    glam::DVec3::new(spawn.x, ground(spawn) + 10.0, spawn.y),
                    glam::DVec3::new(spawn.x + 20.0, ground(spawn), spawn.y),
                ));
            let d = at - eye;
            let yaw = engine::flat::yaw_of(d) as f32;
            let pitch = (d.y / DVec2::new(d.x, d.z).length()).atan().to_degrees() as f32;
            FlyCamera::new((eye.x as f32, eye.y as f32, eye.z as f32), yaw, pitch)
        }
        "traffic" | "skylanes" => {
            // Down the main road nearest the start: cars on it, or (from
            // higher up) the sky lanes over it.
            let mut best: Option<(f64, DVec2, DVec2)> = None;
            let sky = view == "skylanes";
            let long = if sky { 60.0 } else { 45.0 };
            for r in &generated.world.main_roads {
                for w in r.pts.windows(2) {
                    let d = w[0].distance(spawn);
                    if w[0].distance(w[1]) > long && best.is_none_or(|b| d < b.0) {
                        best = Some((d, w[0], (w[1] - w[0]).normalize()));
                    }
                }
            }
            let (_, c, dir) = best.unwrap_or((0.0, spawn, spawn_dir));
            // From the start of a straight stretch, along it.
            let p = c - dir * if sky { 30.0 } else { 2.0 };
            let yaw = engine::flat::yaw_of(dir) as f32;
            let (up, pitch) = if sky { (30.0, 4.0) } else { (6.0, -10.0) };
            FlyCamera::new((p.x as f32, ground(p) as f32 + up, p.y as f32), yaw, pitch)
        }
        "signals" => {
            // Up the road at the traffic light nearest the start, its lamps
            // and the junction behind it.
            let lights = generated
                .area
                .props
                .iter()
                .filter(|p| p.kind == hw_gen::urban::props::PropKind::TrafficLight);
            match lights.min_by(|a, b| a.pos.distance(spawn).total_cmp(&b.pos.distance(spawn))) {
                Some(l) => {
                    let p = l.pos + l.dir * 5.0 - l.dir.perp() * 1.5;
                    let d = l.pos - p;
                    let yaw = engine::flat::yaw_of(d) as f32;
                    FlyCamera::new((p.x as f32, l.y as f32 + 3.0, p.y as f32), yaw, 0.0)
                }
                None => FlyCamera::new((spawn.x as f32, 10.0, spawn.y as f32), 0.0, -10.0),
            }
        }
        "graffiti" => {
            // In front of a tagged wall at the quarter's edge.
            let w = &generated.world;
            let a = &generated.area;
            let tags =
                hw_gen::urban::edge::tags(w, a.building_ids.iter().copied().zip(&a.buildings));
            match tags.iter().find(|t| t.image == 0).or(tags.first()) {
                Some(t) => {
                    let at = DVec2::new(t.at.x, t.at.z);
                    let p = at + t.normal * 7.0 + t.normal.perp() * 2.0;
                    let d = at - p;
                    let yaw = engine::flat::yaw_of(d) as f32;
                    FlyCamera::new((p.x as f32, t.at.y as f32 + 0.3, p.y as f32), yaw, -3.0)
                }
                None => FlyCamera::new((spawn.x as f32, 40.0, spawn.y as f32), 0.0, -20.0),
            }
        }
        "edge" => {
            // Outside the quarter, looking in past its first barricade.
            let w = &generated.world;
            match hw_gen::urban::edge::barricades(w, &generated.area.roads).first() {
                Some(b) => {
                    let p = b.at - b.along * 14.0 + b.along.perp() * (b.half + 1.0);
                    let d = b.at + b.along * 10.0 - p;
                    let yaw = engine::flat::yaw_of(d) as f32;
                    FlyCamera::new((p.x as f32, ground(p) as f32 + 2.2, p.y as f32), yaw, -6.0)
                }
                None => FlyCamera::new((spawn.x as f32, 40.0, spawn.y as f32), 0.0, -20.0),
            }
        }
        "rooftop" => {
            // Across the street from the quarter's first rooftop lookout, a
            // little above its roof.
            let w = &generated.area;
            let corners = hw_sim::quarter::corners(w);
            match hw_sim::quarter::lookouts(w, &corners).first() {
                Some(l) => {
                    let top = hw_sim::quarter::perch(solids, l)
                        .unwrap_or(glam::DVec3::new(l.at.x, 20.0, l.at.y));
                    let (at, roof) = (glam::DVec2::new(top.x, top.z), top.y);
                    let p = at + l.facing * 13.0 + l.facing.perp() * 5.0;
                    let d = at - p;
                    let yaw = engine::flat::yaw_of(d) as f32;
                    let pitch = (-2.0 / d.length()).atan().to_degrees() as f32;
                    FlyCamera::new((p.x as f32, roof as f32 + 3.0, p.y as f32), yaw, pitch)
                }
                None => FlyCamera::new((spawn.x as f32, 40.0, spawn.y as f32), 0.0, -20.0),
            }
        }
        "menace" => {
            // The mad scientist's quarter from 500 m out (HW_MENACE_D), over
            // the rooftops on the town's side, looking in.
            let w = &generated.area;
            match &w.town.dystopia {
                Some(d) => {
                    let out = hw_core::switch::number::<f64>("HW_MENACE_D").unwrap_or(500.0);
                    let dir = (spawn - d.centre).normalize_or(DVec2::X);
                    let edge = (0..400)
                        .map(|k| d.centre + dir * (k as f64 * 5.0))
                        .find(|p| !d.contains(*p))
                        .unwrap_or(d.centre + dir * d.radius);
                    let p = edge + dir * out;
                    let c = d.centre;
                    let dd = c - p;
                    let yaw = engine::flat::yaw_of(dd) as f32;
                    let eye = ground(p) + 38.0;
                    let pitch = ((ground(c) + 25.0 - eye) / dd.length()).atan().to_degrees() as f32;
                    FlyCamera::new((p.x as f32, eye as f32, p.y as f32), yaw, pitch)
                }
                None => FlyCamera::new((spawn.x as f32, 40.0, spawn.y as f32), 0.0, -20.0),
            }
        }
        "quarter" => {
            // On a street in the mad scientist's quarter, looking at his tower.
            use hw_gen::urban::landmarks::LandmarkKind;
            let w = &generated.area;
            let tower = hw_client::landmarkview::nearest(w, LandmarkKind::TeslaTower, spawn);
            let (c, h) = tower.map_or((spawn, 40.0), |l| (l.pos, l.height));
            let deep = |p: DVec2| w.town.dystopia.as_ref().is_some_and(|d| d.depth(p) > 0.9);
            let p = w
                .roads
                .iter()
                .flat_map(|r| r.pts.iter().copied())
                .filter(|p| deep(*p))
                .min_by(|a, b| {
                    (a.distance(c) - 110.0)
                        .abs()
                        .total_cmp(&(b.distance(c) - 110.0).abs())
                })
                .unwrap_or(spawn);
            let d = c - p;
            let yaw = engine::flat::yaw_of(d) as f32;
            let pitch = ((h * 0.5 - 3.0) / d.length()).atan().to_degrees() as f32;
            FlyCamera::new((p.x as f32, ground(p) as f32 + 3.0, p.y as f32), yaw, pitch)
        }
        "market" if generated.world.underground().cavern.is_some() => {
            // Molehaven's market from above: the well, the stalls and the
            // mole people about them.
            let c = generated
                .world
                .underground()
                .cavern
                .as_ref()
                .expect("cavern");
            let a = 0.6 + std::f64::consts::TAU / 10.0;
            let p = c.centre + DVec2::new(a.cos(), a.sin()) * 14.0;
            let d = c.centre - p;
            let yaw = engine::flat::yaw_of(d) as f32;
            FlyCamera::new((p.x as f32, c.floor as f32 + 8.0, p.y as f32), yaw, -26.0)
        }
        "lift" | "stairs" | "stairtop" | "stairfoot" | "tunnel" | "molehaven" | "molegate"
        | "moleramp" | "moleroom" | "molesign" => {
            // The underground: a stair pavilion on the street (`stairs`:
            // part way down the spiral), a utility tunnel from inside, or
            // Molehaven's great hall.
            let u = generated.world.underground();
            let lift = u
                .entrances
                .iter()
                .filter(|e| !e.molehaven)
                .min_by(|a, b| a.pos.distance(spawn).total_cmp(&b.pos.distance(spawn)));
            let tunnel = u
                .voids
                .iter()
                .filter(|v| v.kind == hw_gen::urban::underground::VoidKind::Tunnel)
                .filter(|v| v.max.x - v.min.x > 30.0)
                .min_by(|a, b| {
                    a.origin
                        .distance(spawn)
                        .total_cmp(&b.origin.distance(spawn))
                });
            match (view, lift, tunnel, &u.cavern) {
                ("stairs", Some(e), _, _) => {
                    // A few steps down, looking along the stair.
                    let route = e.spiral.route();
                    let k = 9.min(route.len() - 1);
                    let (a, b) = (route[k], route[(k + 3).min(route.len() - 1)]);
                    let d = b - a;
                    let yaw = engine::flat::yaw_of(d) as f32;
                    FlyCamera::new((a.x as f32, a.y as f32 + 1.6, a.z as f32), yaw, -30.0)
                }
                ("stairtop", Some(e), _, _) => {
                    // At the parapet, looking down the stairwell.
                    let p = e.pos + e.door * 2.6;
                    let d = e.pos - p;
                    let yaw = engine::flat::yaw_of(d) as f32;
                    FlyCamera::new((p.x as f32, e.top as f32 + 1.7, p.y as f32), yaw, -55.0)
                }
                ("stairfoot", Some(e), _, _) => {
                    // Where the stair comes down, looking at its foot.
                    // From the passage the shaft opens into, a few metres out.
                    let side = e.door.perp();
                    let a = [e.door, -e.door, side, -side]
                        .into_iter()
                        .flat_map(|d| [4.5, 3.5].map(|k| e.pos + d * k))
                        .find(|p| {
                            u.at(*p).any(|(_, v)| {
                                v.kind != hw_gen::urban::underground::VoidKind::Shaft
                                    && (v.floor_at(*p) - e.bottom).abs() < 0.6
                            })
                        })
                        .unwrap_or(e.pos + e.door * 3.5);
                    let d = e.pos - a;
                    let yaw = engine::flat::yaw_of(d) as f32;
                    FlyCamera::new((a.x as f32, e.bottom as f32 + 1.7, a.y as f32), yaw, -18.0)
                }
                ("lift", Some(e), _, _) => {
                    let p = e.pos + e.door * 9.0 + e.door.perp() * 4.0;
                    let d = e.pos - p;
                    let yaw = engine::flat::yaw_of(d) as f32;
                    FlyCamera::new((p.x as f32, e.top as f32 + 3.0, p.y as f32), yaw, -8.0)
                }
                ("tunnel", _, Some(v), _) => {
                    let p = v.world(DVec2::new(v.min.x + 2.0, 0.0)) - v.inward() * 0.8;
                    let yaw = engine::flat::yaw_of(v.along) as f32;
                    let y = v.floor_at(p) + 1.8;
                    FlyCamera::new((p.x as f32, y as f32, p.y as f32), yaw, -4.0)
                }
                ("molegate", _, _, _) if u.entrances.iter().any(|e| e.molehaven) => {
                    // Molehaven's gate from the street, a few steps off.
                    let e = u.entrances.iter().find(|e| e.molehaven).expect("gate");
                    let p = e.pos + e.door * 10.0 + e.door.perp() * 3.5;
                    let d = e.pos - p;
                    let yaw = engine::flat::yaw_of(d) as f32;
                    FlyCamera::new((p.x as f32, e.top as f32 + 2.2, p.y as f32), yaw, 8.0)
                }
                ("molesign", _, _, _) if !u.signs.is_empty() => {
                    // The signpost nearest the gate, from beside it.
                    let sg = &u.signs[0];
                    let p = sg.pos - sg.point * 3.0 + sg.point.perp() * 4.0;
                    let d = sg.pos - p;
                    let yaw = engine::flat::yaw_of(d) as f32;
                    let g = generated.world.ground(p);
                    FlyCamera::new((p.x as f32, g as f32 + 2.0, p.y as f32), yaw, 8.0)
                }
                ("moleramp", _, _, Some(c)) if c.ramp_sign.is_some() => {
                    // In the tunnel, looking at the sign over the ramp down.
                    let rs = c.ramp_sign.expect("sign");
                    let p = rs.at - rs.face * 7.0;
                    let d = rs.at - p;
                    let yaw = engine::flat::yaw_of(d) as f32;
                    FlyCamera::new((p.x as f32, rs.bottom as f32 - 0.9, p.y as f32), yaw, 4.0)
                }
                ("moleroom", _, _, Some(c)) if c.chambers.len() > 1 => {
                    // Into a side chamber from the hall (`HW_ROOM=n`: the
                    // n-th, 1 by default; `HW_ROOM_HIGH=1` looks down on it).
                    let n = hw_core::switch::number::<usize>("HW_ROOM")
                        .unwrap_or(1)
                        .clamp(1, c.chambers.len() - 1);
                    let high = hw_core::switch::set("HW_ROOM_HIGH");
                    let hall = &u.voids[c.chambers[0]];
                    let ch = &u.voids[c.chambers[n]];
                    let mid = ch.world((ch.min + ch.max) * 0.5);
                    let back = if high { 4.0 } else { 11.0 };
                    let p = mid + (hall.origin - mid).normalize_or(DVec2::X) * back;
                    let d = mid - p;
                    let yaw = engine::flat::yaw_of(d) as f32;
                    let (h, pitch) = if high { (7.5, -62.0) } else { (4.6, -18.0) };
                    FlyCamera::new((p.x as f32, c.floor as f32 + h, p.y as f32), yaw, pitch)
                }
                ("molehaven", _, _, Some(c)) => {
                    let hall = &u.voids[c.chambers[0]];
                    let p = hall.world(DVec2::new(hall.max.x - 4.0, hall.max.y * 0.5));
                    let d = c.centre - p;
                    let yaw = engine::flat::yaw_of(d) as f32;
                    FlyCamera::new((p.x as f32, c.floor as f32 + 5.0, p.y as f32), yaw, -10.0)
                }
                _ => FlyCamera::new(
                    (spawn.x as f32, ground(spawn) as f32 + 6.0, spawn.y as f32),
                    0.0,
                    -10.0,
                ),
            }
        }
        "station" | "tubeline" | "ruin" | "lab" | "grotto" | "kiosk" | "tube" | "capsule"
        | "homes" | "tubemarket" | "workshop" | "shrine" | "burrow" | "exit" | "exitstreet" => {
            // The deep underground: a tube station's hall, a tube stretch from
            // inside, a buried ruin, the villain's lab, a grotto in the Deeps,
            // the lab's street kiosk, or a station's street pavilion.
            hw_client::deepview::view_camera(&generated.world, view, spawn).unwrap_or_else(|| {
                FlyCamera::new(
                    (spawn.x as f32, ground(spawn) as f32 + 6.0, spawn.y as f32),
                    0.0,
                    -10.0,
                )
            })
        }
        "cutaway" => {
            let f = town.cut_focus;
            let h = ground(f) as f32;
            FlyCamera::new(
                (f.x as f32 - 55.0, h + 70.0, f.y as f32 + 55.0),
                135.0,
                -45.0,
            )
        }
        "mountains" | "woods" => {
            // The country round the town: from high over it towards the
            // highest ground in sight, or low over the woods beyond its edge.
            let w = &generated.world;
            let high = |d: DVec2| {
                (1..=24)
                    .map(|k| w.ground(d * (k as f64 * 2500.0)))
                    .fold(0.0, f64::max)
            };
            let d = (0..48)
                .map(|k| hw_core::det::dir2(k as f64 / 48.0 * std::f64::consts::TAU))
                .max_by(|a, b| high(*a).total_cmp(&high(*b)))
                .expect("48 directions");
            let yaw = engine::flat::yaw_of(d) as f32;
            if view == "mountains" {
                FlyCamera::new((0.0, ground(DVec2::ZERO) as f32 + 450.0, 0.0), yaw, -4.0)
            } else {
                let p = d * (w.half() + 300.0);
                FlyCamera::new(
                    (p.x as f32, ground(p) as f32 + 45.0, p.y as f32),
                    yaw,
                    -12.0,
                )
            }
        }
        "mesas" | "canyon" | "flora" => {
            // The tablelands round the town: from over its edge towards the
            // side where most of them stand, or from low over the river
            // where it runs through one.
            let w = &generated.world;
            let table = |p: DVec2| w.planet().map_or(0.0, |pl| pl.ground(p) - pl.lowland(p));
            let gorge = w.outer_rivers().and_then(|o| {
                let (r, levels) = o.rivers.first().zip(o.levels.first())?;
                let k = (1..r.pts.len()).rev().find(|k| {
                    let p = r.pts[*k];
                    // Past the town's edge, where the tables stand in full.
                    p.x.abs().max(p.y.abs()) > w.half() + 1500.0 && table(p) > 150.0
                })?;
                Some((r.pts[k], r.pts[k - 1], levels[k]))
            });
            match gorge {
                Some((at, up, level)) if view == "canyon" => {
                    let d = up - at;
                    let yaw = engine::flat::yaw_of(d) as f32;
                    FlyCamera::new((at.x as f32, level as f32 + 12.0, at.y as f32), yaw, 6.0)
                }
                _ => {
                    let tables = |d: DVec2| {
                        (0..12)
                            .map(|k| table(d * (w.half() + 1200.0 + k as f64 * 500.0)).min(400.0))
                            .sum::<f64>()
                    };
                    let d = (0..48)
                        .map(|k| hw_core::det::dir2(k as f64 / 48.0 * std::f64::consts::TAU))
                        .max_by(|a, b| tables(*a).total_cmp(&tables(*b)))
                        .expect("48 directions");
                    let yaw = engine::flat::yaw_of(d) as f32;
                    // What grows out there (flora): from head height
                    // over the valley floor just beyond the town.
                    let (out, up, pitch) = if view == "flora" {
                        (350.0, 6.0, -5.0)
                    } else {
                        (-600.0, 160.0, -3.0)
                    };
                    let mut p = d * (w.half() + out);
                    let mut yaw = yaw;
                    if view == "flora" {
                        // Towards the nearest tree in blossom (HW_PROP: any
                        // other wild thing by name, "Rock", "Bush", "Willow").
                        let name =
                            hw_core::switch::text("HW_PROP").unwrap_or_else(|| "Bloom".into());
                        let green = hw_gen::urban::greenery::Greenery::new(w);
                        let wild =
                            green.wild_trees(w, p - DVec2::splat(400.0), p + DVec2::splat(400.0));
                        let near = wild
                            .iter()
                            .filter(|t| format!("{:?}", t.kind).contains(&name))
                            .min_by(|a, b| a.pos.distance(p).total_cmp(&b.pos.distance(p)));
                        if let Some(t) = near {
                            let from = t.pos - d * 16.0;
                            yaw = engine::flat::yaw_of(d) as f32;
                            p = from;
                        }
                    }
                    FlyCamera::new((p.x as f32, ground(p) as f32 + up, p.y as f32), yaw, pitch)
                }
            }
        }
        "falls" | "cascade" | "headwater" => {
            // The river above the town: its lowest fall from close by, the
            // flight of falls from further down the valley, or the pool at
            // its head from far off (drawn there as far water).
            let w = &generated.world;
            let found = w.outer_rivers().and_then(|o| {
                let (r, levels) = o.rivers.first().zip(o.levels.first())?;
                let k = levels.windows(2).rposition(|l| l[0] > l[1])?;
                Some((r.pts.clone(), levels.clone(), k))
            });
            if let Some((pts, levels, k)) = found {
                let fall = (pts[k] + pts[k + 1]) * 0.5;
                // Upstream is towards the head.
                let up = (pts[k] - pts[k + 1]).normalize();
                let (at, look_at, above, pitch) = match view {
                    "falls" => (fall - up * 70.0, fall, levels[k] + 14.0, -14.0),
                    "cascade" => (fall - up * 420.0, fall, levels[k] + 90.0, -14.0),
                    _ => {
                        let head = pts[0];
                        let away = (head - fall).normalize_or(up);
                        (head + away * 2600.0, head, levels[0] + 500.0, -11.0)
                    }
                };
                let d = look_at - at;
                let yaw = engine::flat::yaw_of(d) as f32;
                FlyCamera::new((at.x as f32, above as f32, at.y as f32), yaw, pitch as f32)
            } else {
                FlyCamera::new((0.0, ground(DVec2::ZERO) as f32 + 300.0, 0.0), 0.0, -20.0)
            }
        }
        "river" => {
            // Looking at the first river near the town (for screenshots).
            let r = generated.world.town.land.rivers.first().map_or(spawn, |r| {
                *r.pts
                    .iter()
                    .min_by(|a, b| a.distance(spawn).total_cmp(&b.distance(spawn)))
                    .expect("river has points")
            });
            let p = r + DVec2::new(-120.0, 120.0);
            FlyCamera::new(
                (p.x as f32, ground(r) as f32 + 90.0, p.y as f32),
                135.0,
                -30.0,
            )
        }
        _ => {
            let p = spawn + DVec2::new(-900.0, 900.0);
            FlyCamera::new(
                (p.x as f32, ground(spawn) as f32 + 700.0, p.y as f32),
                135.0,
                -30.0,
            )
        }
    }
    .with_speed(40.0);
    fly.fast = 8.0;
    Ok(fly)
}

/// What else a view sets up at the start: a room, a door, a stoop or the inside of a building to look at, and the fight, hangout, rooftop, far and sky views' places.
fn view_starts(
    view: &str,
    spawn: DVec2,
    spawn_dir: DVec2,
    generated: &GeneratedTown,
    session: &mut Option<Session>,
    town: &mut TownView,
    opening: &mut Opening,
) -> EngineResult<()> {
    let Opening {
        fly,
        flying,
        hero_cam_yaw,
    } = opening;
    let solids = &generated.obstacles;
    let ground = |p: DVec2| {
        generated
            .world
            .ground(p)
            .max(hw_gen::urban::world::WATER_LEVEL)
    };
    // `HW_VIEW=room HW_ROOM=flat|shop|office|lobby|kitchen|bedroom|living`:
    // the free camera looking into the nearest room of that kind, its
    // floor cut open (furniture close-ups).
    let room_view = (view == "room")
        .then(|| hw_core::switch::text("HW_ROOM"))
        .flatten()
        .and_then(|r| {
            use hw_gen::building::RoomKind as K;
            let kind = match r.as_str() {
                "flat" => K::Apartment,
                "shop" => K::Shop,
                "office" => K::Office,
                "lobby" => K::Lobby,
                "kitchen" => K::Kitchen,
                "bedroom" => K::Bedroom,
                "living" => K::Living,
                "corridor" => K::Corridor,
                _ => return None,
            };
            // `HW_ROOM_SKIP=n` skips the n nearest such rooms' buildings.
            let skip = env_num("HW_ROOM_SKIP").unwrap_or(0) as usize;
            let mut from = spawn;
            let mut found = None;
            for _ in 0..=skip {
                found = town.find_room(from, 2500.0, kind);
                let (i, ..) = found?;
                // The next search starts just past this building.
                from = town.centre_of(i)? + DVec2::new(37.0, 23.0);
            }
            found
        });
    if let Some((i, level, k)) = room_view {
        if let Some(plan) = town.plan(i) {
            let base = generated
                .world
                .building(hw_gen::urban::quarter::DetailId(i))
                .map_or(0.0, |b| b.base);
            let f = &plan.floors[level];
            let room = &f.rooms[k];
            let c = room.rect.center();
            let y = base + f.elevation;
            // The free camera over the front wall, looking down into the
            // room; the floor is cut open there (`HW_ROOM_YAW` turns it,
            // `HW_ROOM_UP` raises it).
            let up = hw_core::switch::number::<f64>("HW_ROOM_UP").unwrap_or(5.5);
            let turn = hw_core::switch::number::<f64>("HW_ROOM_YAW")
                .unwrap_or(0.0)
                .to_radians();
            let back = DVec2::new(-turn.sin(), -turn.cos()) * (room.rect.size().y * 0.5 + 1.5);
            let eye = plan
                .site
                .to_city(glam::DVec3::new(c.x + back.x, y + up, c.y + back.y));
            let look = plan.site.to_city(glam::DVec3::new(c.x, y, c.y));
            let d = look - eye;
            let yaw = engine::flat::yaw_of(d) as f32;
            let pitch = (d.y.atan2(DVec2::new(d.x, d.z).length())).to_degrees() as f32;
            *fly = FlyCamera::new((eye.x as f32, eye.y as f32, eye.z as f32), yaw, pitch);
            *flying = true;
            town.cut_on = true;
            let fc = plan.site.to_city(glam::DVec3::new(c.x, 0.0, c.y));
            town.cut_focus = DVec2::new(fc.x, fc.z);
            town.cut_level = level as u32;
            println!(
                "room view: building {i}, floor {level}, room {k} ({:?})",
                room.kind
            );
        }
    } else if view == "door" {
        // `HW_VIEW=door HW_DOOR=front|glass|inner [HW_DOOR_OPEN=1]
        // [HW_DOOR_SKIP=n]`: the free camera in front of the nearest door
        // of that kind (inner ones with their floor cut open).
        use hw_gen::building::RoomKind as K;
        use hw_gen::doors::DoorKind;
        let want = hw_core::switch::text("HW_DOOR").unwrap_or_else(|| "front".into());
        let (kind, rooms): (DoorKind, &[K]) = match want.as_str() {
            "glass" => (DoorKind::Glass, &[K::Shop, K::Lobby]),
            "inner" => (DoorKind::Inner, &[K::Office, K::Apartment, K::Living]),
            _ => (
                DoorKind::Front,
                &[K::Living, K::Apartment, K::Shop, K::Kitchen],
            ),
        };
        let skip = env_num("HW_DOOR_SKIP").unwrap_or(0) as usize;
        let mut seen = 0;
        let mut found = None;
        'look: for &rk in rooms {
            let mut from = spawn;
            for _ in 0..12 {
                let Some((i, ..)) = town.find_room(from, 2500.0, rk) else {
                    break;
                };
                from = town.centre_of(i).unwrap_or(from) + DVec2::new(37.0, 23.0);
                let Some(plan) = town.plan(i) else { continue };
                if let Some(d) = plan.door_leaves().into_iter().find(|d| d.kind == kind) {
                    if seen == skip {
                        found = Some((i, plan, d));
                        break 'look;
                    }
                    seen += 1;
                }
            }
        }
        if let Some((i, plan, d)) = found {
            let base = generated
                .world
                .building(hw_gen::urban::quarter::DetailId(i))
                .map_or(0.0, |b| b.base);
            let k = plan
                .floors
                .iter()
                .position(|f| f.level == d.level)
                .unwrap_or(0);
            let y = base + plan.floors[k].elevation;
            // From the side the door opens away from (the street, or the
            // room it does not swing into), a little off centre.
            let (back, up) = if d.kind == DoorKind::Inner {
                (3.2, 3.2)
            } else {
                (4.2, 1.7)
            };
            let eye_b = d.point(0.9, -back);
            let eye = plan
                .site
                .to_city(glam::DVec3::new(eye_b.x, y + up, eye_b.y));
            let look = plan.site.to_city(glam::DVec3::new(d.at.x, y + 1.3, d.at.y));
            let dir = look - eye;
            let yaw = engine::flat::yaw_of(dir) as f32;
            let pitch = (dir.y.atan2(DVec2::new(dir.x, dir.z).length())).to_degrees() as f32;
            *fly = FlyCamera::new((eye.x as f32, eye.y as f32, eye.z as f32), yaw, pitch);
            *flying = true;
            if d.kind == DoorKind::Inner {
                town.cut_on = true;
                let fc = plan.site.to_city(glam::DVec3::new(d.at.x, 0.0, d.at.y));
                town.cut_focus = DVec2::new(fc.x, fc.z);
                town.cut_level = d.level;
            }
            if hw_core::switch::set("HW_DOOR_OPEN") {
                generated.obstacles.set_door(i, d.key, true);
            }
            println!("door view: building {i}, door {} ({:?})", d.key, d.kind);
        } else {
            println!("door view: no {want} door near the start");
        }
    } else if view == "stoop" {
        // `HW_VIEW=stoop [HW_DOOR_SKIP=n]`: the free camera before the
        // tallest stairs up to a street door within 700 m of the start
        // (the n-th tallest with HW_DOOR_SKIP).
        let skip = env_num("HW_DOOR_SKIP").unwrap_or(0) as usize;
        let mut all = Vec::new();
        for id in generated.area.building_ids.clone() {
            let Some(b) = generated.world.building(id) else {
                continue;
            };
            let c = b.site.corners();
            if (c[0] + c[2]).distance(spawn * 2.0) > 1400.0 || b.base - b.low < 0.5 {
                continue;
            }
            let Some(plan) = town.plan(id.0) else {
                continue;
            };
            for s in hw_gen::stoop::stoops(&plan, b.base, &|q| generated.world.ground(q)) {
                all.push((s.treads.len(), id.0, plan.site.clone(), s));
            }
        }
        all.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        if let Some((n, i, site, s)) = all.into_iter().nth(skip) {
            let eye_b = s.foot + s.out * 6.5 + s.down * 3.5;
            let look_b = (s.landing.rect.min + s.landing.rect.max) * 0.5;
            let eye = site.to_city(glam::DVec3::new(eye_b.x, s.foot_ground + 2.4, eye_b.y));
            let look = site.to_city(glam::DVec3::new(
                look_b.x,
                (s.top + s.foot_ground) * 0.5 + 0.6,
                look_b.y,
            ));
            let dir = look - eye;
            let yaw = engine::flat::yaw_of(dir) as f32;
            let pitch = (dir.y.atan2(DVec2::new(dir.x, dir.z).length())).to_degrees() as f32;
            *fly = FlyCamera::new((eye.x as f32, eye.y as f32, eye.z as f32), yaw, pitch);
            *flying = true;
            println!("stoop view: building {i}, {n} treads");
        } else {
            println!("stoop view: no stairs to a street door near the start");
        }
    } else if view == "inside" {
        // Start in the lobby of the tallest building near the start.
        let tower = town.tallest_near(spawn, 400.0);
        if let Some((i, plan)) = tower.and_then(|i| Some((i, town.plan(i)?))) {
            if plan.core.is_some() {
                let base = generated
                    .world
                    .building(hw_gen::urban::quarter::DetailId(i))
                    .map_or(0.0, |b| b.base);
                let lobby = plan.floors[0]
                    .rooms
                    .iter()
                    .find(|r| r.kind == hw_gen::building::RoomKind::Lobby)
                    .map(|r| r.rect.center())
                    .unwrap_or(plan.floors[0].outline.center());
                let p = plan
                    .site
                    .to_city(glam::DVec3::new(lobby.x, base + 0.1, lobby.y));
                if let Some(s) = session.as_mut() {
                    s.teleport(p);
                }
                let along = plan.site.inward;
                // Look into the building from behind the hero.
                *hero_cam_yaw = engine::flat::yaw_of(along) as f32;
            }
        }
    }
    if view == "fight" {
        // Down the street, facing the mad scientist's minions, in the open.
        let (mid, way) = hw_sim::first_fight_way(solids, (spawn, spawn_dir));
        let p = mid + way * hw_sim::FIRST_FIGHT_HERO;
        let p = hw_client::camclip::open_spot(solids, p, 2.0, ground(p));
        if let Some(s) = session.as_mut() {
            s.teleport(glam::DVec3::new(p.x, ground(p) + 0.3, p.y));
        }
        *hero_cam_yaw = engine::flat::yaw_of(way) as f32 + 18.0;
    }
    if view == "hangout" {
        // Down the street from a Chrome Jackets corner.
        let w = &generated.area;
        if let Some(c) = hw_sim::quarter::hangouts(w, spawn, hw_sim::HANGOUT_CLEAR).first() {
            // Down their pavement, from the kerb, looking at them.
            let p = c.at + c.facing.perp() * 26.0 + c.facing * 6.0;
            if let Some(s) = session.as_mut() {
                s.teleport(glam::DVec3::new(p.x, ground(p) + 0.3, p.y));
            }
            let ahead = (c.at - p).normalize_or(-c.facing);
            *hero_cam_yaw = engine::flat::yaw_of(ahead) as f32;
        }
    }
    if view == "rooftop" {
        // In the street below the quarter's first rooftop lookout.
        let w = &generated.area;
        let corners = hw_sim::quarter::corners(w);
        if let Some(l) = hw_sim::quarter::lookouts(w, &corners).first() {
            let p = l.at + l.facing * 30.0;
            if let Some(s) = session.as_mut() {
                s.teleport(glam::DVec3::new(p.x, ground(p) + 0.3, p.y));
            }
        }
    }
    if view == "far" {
        // On a main road across town, past where the people and traffic of
        // the start reach: the square with them must follow.
        let shift = hw_sim::AREA_SHIFT + 600.0;
        let far = generated
            .world
            .main_roads
            .iter()
            .flat_map(|r| r.pts.windows(2).map(|w| (w[0], w[1])))
            .filter(|(a, _)| (*a - spawn).abs().max_element() > shift)
            .min_by(|(a, _), (b, _)| a.distance(spawn).total_cmp(&b.distance(spawn)));
        if let Some((a, b)) = far {
            let along = (b - a).normalize_or(DVec2::X);
            let p = a + along * 30.0;
            if let Some(s) = session.as_mut() {
                s.teleport(glam::DVec3::new(p.x, ground(p) + 30.0, p.y));
            }
            *hero_cam_yaw = engine::flat::yaw_of(along) as f32;
        }
    }
    if view == "sky" {
        // Hovering above the town centre (with HW_FLY or V held on).
        let p = spawn + DVec2::new(-40.0, 40.0);
        if let Some(s) = session.as_mut() {
            s.teleport(glam::DVec3::new(p.x, ground(p) + 260.0, p.y));
        }
        *hero_cam_yaw = 135.0;
    }
    Ok(())
}
