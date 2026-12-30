//! The heroes' steps of a frame of play: who is here, and how each is drawn.

use crate::*;

/// Everyone the server sends is drawn: heroes, villains, taxis, capsules and things torn loose, each with its model, its place and its animation.
pub(crate) fn draw_heroes(
    game: &mut Game,
    session: &mut Session,
    world: &mut World,
    frame: &Frame,
    who: &Present,
) -> EngineResult<()> {
    let (heroes, mine) = (&who.heroes, who.mine);
    // Where everyone the server sends is, for the fight's lookups.
    let at_of = |id: hw_core::NetId| {
        heroes
            .iter()
            .find(|e| e.id == id)
            .map(|e| Vec3::new(e.pos[0] as f32, e.pos[1] as f32, e.pos[2] as f32))
    };
    // Street things torn loose (in a hero's hands, flying, lying
    // about) are drawn as the props they were, with the props.
    if let Some(v) = game.extras.props.as_mut() {
        let loose: Vec<_> = heroes
            .iter()
            .filter(|h| h.kind == hw_net::EntityKind::Heaved)
            .filter_map(|h| {
                let (kind, scale) = hw_sim::heave::of_mount(&game.prop_kinds, h.mount?)?;
                Some((
                    h.id.0,
                    kind,
                    scale,
                    Vec3::new(h.pos[0] as f32, h.pos[1] as f32, h.pos[2] as f32),
                    glam::Quat::from_array(h.rot).normalize(),
                ))
            })
            .collect();
        v.set_loose(&loose);
        v.flush(world)?;
    }
    for h in heroes {
        let vel = Vec3::from_array(h.vel);
        if h.kind == hw_net::EntityKind::Taxi
            || h.kind == hw_net::EntityKind::Capsule
            || (h.kind == hw_net::EntityKind::Hero
                && (hw_sim::taxi::riding(h, heroes) || hw_sim::tube::riding(h, heroes)))
        {
            // A taxi or a tube capsule, and its passenger out of
            // sight inside.
            let (y, _, _) = glam::Quat::from_array(h.rot).to_euler(glam::EulerRot::YXZ);
            let hidden = h.kind == hw_net::EntityKind::Hero;
            let place = Place::new(
                h.pos[0] as f32,
                h.pos[1] as f32 - if hidden { 2000.0 } else { 0.0 },
                h.pos[2] as f32,
            )
            .with_yaw_deg(y.to_degrees());
            match game.hero_entities.get(&h.id) {
                Some(&(e, _)) => world.set_place(e, place)?,
                None if !hidden => {
                    let mesh = if h.kind == hw_net::EntityKind::Capsule {
                        hw_client::deepview::capsule_mesh()
                    } else {
                        hw_client::propview::taxi_open_levels()
                            .into_iter()
                            .next()
                            .map(|l| l.mesh)
                            .expect("taxi model")
                    };
                    let e = world.place(mesh, place)?;
                    game.hero_entities.insert(h.id, (e, false));
                }
                None => {}
            }
            if !hidden && h.kind == hw_net::EntityKind::Taxi {
                game.cabs.push(hw_sim::traffic::Vehicle {
                    id: h.id.0 as u64 | hw_client::riderview::CAB_BIT,
                    kind: hw_sim::traffic::VehicleKind::Taxi,
                    pos: DVec3::from_array(h.pos),
                    dir: DVec3::new(y.sin() as f64, 0.0, y.cos() as f64),
                    roll: 0.0,
                    speed: 0.0,
                    odometer: 0.0,
                });
                // The canopy swings up on its front hinge while the
                // taxi is parked for a fare (the server's
                // `grounded`), and shuts before it flies.
                let (levels, hinge, _) = hw_client::propview::taxi_door_levels();
                let (e, open) = match game.canopies.get(&h.id) {
                    Some(&c) => c,
                    None => {
                        let mesh = levels.into_iter().next().map(|l| l.mesh).expect("canopy");
                        (world.place(mesh, place)?, 0.0)
                    }
                };
                let step = frame.dt / hw_sim::taxi::CANOPY as f32;
                let open = if h.grounded {
                    (open + step).min(1.0)
                } else {
                    (open - step).max(0.0)
                };
                game.canopies.insert(h.id, (e, open));
                let turn = glam::Quat::from_rotation_y(y);
                let at = Vec3::from_array([h.pos[0] as f32, h.pos[1] as f32, h.pos[2] as f32])
                    + turn * hinge.as_vec3();
                let eased = hw_core::ease::s_curve(open);
                world.set_place(
                    e,
                    Place::new(at.x, at.y, at.z)
                        .with_yaw_deg(y.to_degrees())
                        .with_pitch_deg(eased * 52.0),
                )?;
            }
            continue;
        }
        if h.kind == hw_net::EntityKind::Heaved {
            // Drawn with the props (above).
            continue;
        }
        if matches!(
            h.kind,
            hw_net::EntityKind::Crate | hw_net::EntityKind::Drone
        ) {
            // Physics bodies turn every way; Place turns yaw, pitch, roll in that order.
            let (y, x, z) = glam::Quat::from_array(h.rot).to_euler(glam::EulerRot::YXZ);
            let mut place = Place::new(h.pos[0] as f32, h.pos[1] as f32, h.pos[2] as f32)
                .with_yaw_deg(y.to_degrees())
                .with_pitch_deg(x.to_degrees())
                .with_roll_deg(z.to_degrees());
            if h.kind == hw_net::EntityKind::Drone {
                // A drone turns slowly while it hovers, bobbing a
                // little; crossing town it faces the way it flies,
                // leaning into it.
                let t = frame.time + h.id.0 as f32;
                let v = Vec3::from(h.vel);
                let flat = glam::Vec2::new(v.x, v.z);
                place = Place::new(
                    h.pos[0] as f32,
                    h.pos[1] as f32 + (t * 2.3).sin() * 0.06,
                    h.pos[2] as f32,
                );
                place = if flat.length() > 4.0 {
                    place
                        .with_yaw_deg(engine::flat::yaw_of(flat))
                        .with_pitch_deg((flat.length() * 0.4).min(14.0))
                } else {
                    place.with_yaw_deg(t * 40.0)
                };
            }
            match game.hero_entities.get(&h.id) {
                Some(&(e, _)) => world.set_place(e, place)?,
                None => {
                    let mesh = if h.kind == hw_net::EntityKind::Drone {
                        // A medical drone fetches heroes, police ones
                        // villains: the server says which.
                        let medical = h.mount.is_some_and(|m| m.1 == 1);
                        fightview::drone_mesh(medical)
                    } else {
                        citymesh::crate_mesh()
                    };
                    let e = world.place(mesh, place)?;
                    game.hero_entities.insert(h.id, (e, false));
                }
            }
            continue;
        }
        // Machines are drawn from their parts (`robotview`), a
        // police cruiser by `policeview`.
        if h.kind.is_robot() || h.kind == hw_net::EntityKind::PoliceCar {
            continue;
        }
        let feet = Vec3::new(h.pos[0] as f32, h.pos[1] as f32, h.pos[2] as f32);
        let villain = h.kind.is_enemy();
        // An officer walks and stands as the townsfolk do.
        let bystander = matches!(
            h.kind,
            hw_net::EntityKind::Bystander | hw_net::EntityKind::Officer
        );
        // The mutant alpha is a brute a head and a half taller.
        let size = if h.kind == hw_net::EntityKind::Alpha {
            1.35
        } else if h.kind == hw_net::EntityKind::Sidekick {
            hw_sim::sidekick::SIZE
        } else {
            1.0
        };
        // Our own flight we know; others' is told from their motion.
        let flying = (mine == Some(h.id)).then_some(game.hero_flies);
        let anim = game.anims.entry(h.id).or_default();
        let mut d = anim.step(
            vel,
            h.grounded,
            if villain || bystander || h.kind == hw_net::EntityKind::Sidekick {
                Some(false)
            } else {
                flying
            },
            frame.dt,
        );
        if h.kind == hw_net::EntityKind::Officer {
            // Standing, an officer faces the way the server turned
            // them (the street on guard, the evidence inside).
            if Vec3::new(vel.x, 0.0, vel.z).length() < 0.3 {
                let y = hw_sim::robots::rotation_yaw(h.rot).to_degrees() as f32;
                anim.face(y, frame.dt);
                d.yaw = anim.yaw();
            }
            // Collecting evidence, they reach down for it.
            if h.mount.is_some_and(|m| m.1 & 0x80 != 0) {
                d.clip = "interact";
                d.rate = 0.8;
                d.once = false;
            }
        }
        // Fighters face their foe while they stand and fight.
        let action_seq = game.fight.action_seq(h.id);
        let action = action_seq.map(|(c, _)| c);
        let foe = h.combat.and_then(|c| c.target).and_then(at_of);
        let slow = Vec3::new(vel.x, 0.0, vel.z).length() < 0.6;
        if let (Some(f), true) = (foe, action.is_some() || (villain && slow)) {
            let to = f - feet;
            if to.length() > 0.2 {
                anim.face(engine::flat::yaw_of(to), frame.dt);
                d.yaw = anim.yaw();
            }
        }
        // Signing an autograph book, our hero turns to its owner.
        let fame_sign = (mine == Some(h.id) && h.grounded && slow && action.is_none())
            .then(|| game.fame.signing(feet))
            .flatten();
        if let Some(y) = fame_sign {
            anim.turn_to(y, 4.0, frame.dt);
            d.yaw = anim.yaw();
        }
        // A sidekick standing by turns, unhurried, to its hero, and
        // now and then does a little trick.
        let mut trick = None;
        if h.kind == hw_net::EntityKind::Sidekick {
            let idle = d.clip == "idle"
                && h.grounded
                && action.is_none()
                && h.combat.is_none_or(|c| c.target.is_none());
            let owner = h.mount.and_then(|m| at_of(m.0));
            if let (true, Some(o)) = (idle, owner) {
                let to = o - feet;
                if to.length() > 0.3 {
                    anim.turn_to(engine::flat::yaw_of(to), 2.5, frame.dt);
                    d.yaw = anim.yaw();
                }
            }
            trick = game
                .tricks
                .entry(h.id)
                .or_default()
                .step(h.id.0 as u64, idle, frame.dt);
            // `HW_TRICK=wave` (screenshots): that trick, over and over.
            if let Some(t) = game.force_trick.filter(|_| idle) {
                trick = Some((t, false));
            }
        }
        // A bystander standing still faces the way the server turned
        // them (towards the muggers).
        if (bystander
            || matches!(
                h.kind,
                hw_net::EntityKind::NpcHero | hw_net::EntityKind::Herobot
            ))
            && slow
        {
            let (y, _, _) = glam::Quat::from_array(h.rot).to_euler(glam::EulerRot::YXZ);
            anim.face(y.to_degrees(), frame.dt);
            d.yaw = anim.yaw();
        }
        // A look per player until the hero creator, the same on
        // every machine; villains by kind, a few looks each.
        // A crook or victim of a street crime a hero stepped into
        // keeps the looks it was drawn in (the server sends them).
        let own_look = h.mount.filter(|m| m.0 == h.id).map(|m| m.1 as u32);
        let who = match h.kind {
            k if VillainKind::of(k).is_some() => {
                let v = VillainKind::of(k).expect("a villain");
                Who::Villain(v, own_look.unwrap_or(h.id.0) % v.looks())
            }
            // A hero's nemesis, in the looks the server gave them.
            hw_net::EntityKind::Nemesis => Who::Nemesis(h.mount.map_or(0, |m| m.1)),
            // A townsperson in a crime: one of the citizens' looks.
            hw_net::EntityKind::Bystander => {
                Who::Citizen(own_look.unwrap_or(h.id.0) % hw_sim::citizens::LOOKS)
            }
            // A police officer.
            hw_net::EntityKind::Officer => {
                Who::Officer((h.mount.map_or(0, |m| m.1) & 0x7f) % hw_sim::police::LOOKS)
            }
            // One of Hero Hall's own heroes.
            hw_net::EntityKind::NpcHero => Who::NpcHero(h.mount.map_or(0, |m| m.1)),
            // A Herobot: on the plaza, or woken and playing.
            hw_net::EntityKind::Herobot => Who::Herobot(h.mount.map_or(0, |m| m.1).min(1)),
            hw_net::EntityKind::Hero if h.mount.is_some_and(|m| m.1 >= hw_net::HEROBOT_MOUNT) => {
                Who::Herobot(h.mount.map_or(0, |m| m.1 - hw_net::HEROBOT_MOUNT).min(1))
            }
            // A hero's robot sidekick, by the power's theme.
            hw_net::EntityKind::Sidekick => Who::Sidekick(h.mount.map_or(0, |m| m.1).min(1)),
            // A hero in their looks, once they arrived (ours we
            // know); until then a stand-in, the same on every machine.
            _ => {
                let bytes = if mine == Some(h.id) {
                    game.my_look
                        .as_ref()
                        .map(|l| looks::encode_with(l, game.my_metahuman.as_ref()))
                } else {
                    h.owner
                        .and_then(|o| session.player_look(o))
                        .map(|b| b.to_vec())
                };
                match bytes.and_then(|b| Some((looks::key_of(&b), looks::decode_with(&b)?))) {
                    Some((key, (look, mh))) => {
                        let who = Who::Look(key);
                        if !game.asked.contains(&who) {
                            if let Some(p) = &game.actors {
                                p.request_look_with(key, look, mh, false);
                                game.asked.insert(who.clone());
                            }
                        }
                        who
                    }
                    None if mine == Some(h.id) && game.my_look.is_none() => {
                        Who::Hero(game.name.clone())
                    }
                    None => Who::Hero(format!("player {}", h.owner.map_or(0, |o| o.0))),
                }
            }
        };
        let model = game.models.get(&who).cloned();
        if model.is_none() && !game.asked.contains(&who) {
            if let Some(p) = &game.actors {
                p.request(who.clone(), 0);
                game.asked.insert(who.clone());
            }
        }
        let animated = model.is_some();
        let place = Place::new(feet.x, feet.y, feet.z)
            .with_yaw_deg(d.yaw)
            .with_scale(size);
        // A new model (their looks arrived) means a new body.
        let same = !animated || game.hero_who.get(&h.id) == Some(&who);
        // The server is the truth: a mob that can act again stands
        // where the server has it. A ragdoll thrown elsewhere (the
        // client's physics knows no walls) is replaced by a fresh
        // body there, not left drawing a body nothing is attacking
        // from.
        if let Some(&(old, true)) = game.hero_entities.get(&h.id) {
            let drawn = world
                .ragdoll_state(old)
                .and_then(|_| world.world_transform(old).ok().map(|m| m.w_axis.truncate()));
            let up = h
                .combat
                .is_some_and(|c| c.status == hw_net::Status::Standing);
            if drawn.is_some_and(|at| fightview::ragdoll_strayed(up, at, feet)) {
                game.fight.drop_gun(world, old);
                world.despawn(old);
                game.hero_entities.remove(&h.id);
                game.settle.remove(&h.id);
            }
        }
        let (e, _) = match game.hero_entities.get(&h.id) {
            Some(&(e, a)) if a == animated && same => (e, a),
            old => {
                if let Some(&(e, _)) = old {
                    game.fight.drop_gun(world, e);
                    world.despawn(e);
                }
                let e = match &model {
                    Some(m) => {
                        let e = world.spawn_animated_shared(m.clone(), place)?;
                        if let Some(morphs) = game.model_morphs.get(&who) {
                            hw_client::metahuman::apply_initial_morphs(world, e, morphs);
                        }
                        let _ = world.insert(e, hw_client::poses::RigModel(m.clone()));
                        world.set_animation_blend(e, 0.2)?;
                        if matches!(who, Who::Hero(_) | Who::Look(_) | Who::NpcHero(_)) {
                            let _ = world.set_eyes(e, Some(Eyes::new()));
                        }
                        anim.shown = "";
                        anim.upper_seq = 0;
                        if h.kind.is_ranged() {
                            game.fight.arm(world, e);
                        } else if h.kind.wields() {
                            game.fight.wield(world, e, h.kind);
                        }
                        game.fight.crown(world, e, h.kind);
                        e
                    }
                    None if villain => {
                        world.place(fightview::villain_placeholder(h.kind), place)?
                    }
                    None => world.place(citymesh::hero_mesh(mine == Some(h.id)), place)?,
                };
                game.hero_entities.insert(h.id, (e, animated));
                game.hero_who.insert(h.id, who.clone());
                (e, false)
            }
        };
        if !animated {
            world.set_place(e, place)?;
            continue;
        }
        // A ragdoll moves the body itself; afterwards the drawn body
        // eases back to where the server has it.
        if world.ragdoll_state(e).is_some() {
            let at = world
                .world_transform(e)
                .map(|m| m.w_axis.truncate())
                .unwrap_or(feet);
            game.settle.insert(h.id, (at - feet, true));
            continue;
        }
        let mut offset = Vec3::ZERO;
        if let Some((o, _)) = game.settle.get_mut(&h.id) {
            *o *= (-frame.dt * 4.0).exp();
            offset = *o;
            if o.length() < 0.02 {
                game.settle.remove(&h.id);
            }
        }
        // A blow rocks the struck one back for a moment.
        if let Some((push, lean)) = game.fight.recoil(h.id) {
            offset += push;
            d.pitch += lean;
        }
        let o = tipped_origin(feet + offset, &d);
        let (yaw, pitch, roll) = d.place_angles();
        world.set_place(
            e,
            Place::new(o.x, o.y, o.z)
                .with_yaw_deg(yaw)
                .with_pitch_deg(pitch)
                .with_roll_deg(roll)
                .with_scale(size),
        )?;
        // Fighting clips over walking; a stance while squaring up.
        let in_fight = h.combat.is_some_and(|c| c.target.is_some()) && slow && villain;
        // Someone hurt in the arms: carried in a cradle of both.
        let carry = game
            .radio
            .is_carrying(h.id.0)
            .then(|| hw_client::poses::carry_clip(d.clip))
            .flatten();
        // A lamp post, a tree or a car held overhead: both arms up
        // under it.
        let carry = carry.or_else(|| {
            h.combat
                .is_some_and(|c| c.effects & hw_net::EFFECT_CARRYING != 0)
                .then(|| hw_client::poses::heave_clip(d.clip))
                .flatten()
        });
        // Combat/cast clips played while running or flying go on the
        // upper-body layer so locomotion and Foot IK keep running underneath.
        let fly_now = matches!(d.clip, "hover" | "fly");
        let upper_action = action_seq.filter(|&(clip, _)| {
            (d.clip != "idle" || fly_now)
                && matches!(
                    clip,
                    "spell cast"
                        | "punch jab"
                        | "punch cross"
                        | "hook"
                        | "pistol shoot"
                        | "pistol aim"
                        | "visor tap"
                )
        });
        let base_action = if upper_action.is_some() { None } else { action };
        let (clip, once) = match base_action {
            Some(a) => (a, a != "cuffed" && a != "hover"),
            None if in_fight && h.kind.is_ranged() && d.clip == "idle" => ("pistol idle", false),
            None if in_fight && d.clip == "idle" => ("fight stance", false),
            // Villains at a call nobody has stopped yet go about
            // their crime: menacing their victims, waving guns.
            None if villain && d.clip == "idle" && game.radio.menacing(feet) => {
                if h.kind.is_ranged() {
                    ("pistol aim", false)
                } else {
                    ("threaten", false)
                }
            }
            // Villains standing about are never statues: each has its
            // own way of killing time, changing now and then.
            None if villain
                && d.clip == "idle"
                && carry.is_none()
                && h.combat.is_none_or(|c| c.target.is_none()) =>
            {
                (hw_client::crimeview::idle_act(h.id.0, frame.time), false)
            }
            // Officers and bystanders on their feet make a call, take
            // a coffee, talk: never statues.
            None if matches!(
                h.kind,
                hw_net::EntityKind::Officer | hw_net::EntityKind::Bystander
            ) && d.clip == "idle"
                && !bystander
                && carry.is_none()
                && h.combat.is_none_or(|c| c.target.is_none()) =>
            {
                (hw_client::crimeview::watch_act(h.id.0, frame.time), false)
            }
            None if trick.is_some() => trick.expect("a trick"),
            // The one being mugged cowers until it is over.
            None if bystander && d.clip == "idle" => ("hands up", false),
            // Signing an autograph book.
            None if mine == Some(h.id) && fame_sign.is_some() && d.clip == "idle" => {
                ("sign", false)
            }
            // A level up: a fist to the sky, standing or hovering.
            None if mine == Some(h.id)
                && frame.time < game.power_pose_until
                && matches!(d.clip, "idle" | "hover") =>
            {
                ("power pose", true)
            }
            // Switching the police visor: a hand to the temple.
            None if mine == Some(h.id)
                && frame.time < game.visor_tap_until
                && carry.is_none()
                && matches!(d.clip, "idle" | "walk") =>
            {
                if d.clip == "walk" {
                    ("visor tap walk", true)
                } else {
                    ("visor tap", true)
                }
            }
            None => match carry {
                Some(c) => (c, false),
                None => (d.clip, d.once),
            },
        };
        if anim.shown != clip {
            // A clip a character lacks is skipped, not fatal.
            let played = if once {
                world.play_animation_once(e, clip)
            } else {
                world.play_animation(e, clip)
            };
            if let Err(err) = played {
                eprintln!("{who:?}: {err}");
            }
            // Feet find the ground when standing on it.
            let on_ground = base_action.is_none()
                && matches!(
                    clip,
                    "idle"
                        | "walk"
                        | "jog"
                        | "sprint"
                        | "jump land"
                        | "fight stance"
                        | "pistol idle"
                        | "lounge"
                        | "lookout"
                        | "count"
                        | "laugh"
                        | "carry idle"
                        | "carry walk"
                        | "carry jog"
                        | "carry sprint"
                        | "heave idle"
                        | "heave walk"
                        | "heave jog"
                        | "heave sprint"
                )
                || (matches!(
                    clip,
                    "power pose"
                        | "sign"
                        | "visor tap"
                        | "visor tap walk"
                        | "wave"
                        | "look around"
                        | "polish"
                        | "head tilt"
                ) && h.grounded);
            let _ = world.set_foot_ik(e, on_ground.then(FootIk::default));
            anim.shown = clip;
        }
        if let Some((upper_clip, seq)) = upper_action {
            if anim.upper_seq != seq {
                let _ = world.play_layer(
                    e,
                    "upper",
                    upper_clip,
                    LayerPlay::once().upper_body().fade(0.1),
                );
                anim.upper_seq = seq;
            }
        }
        let look_target = foe.or_else(|| {
            (mine == Some(h.id))
                .then(|| game.fight.target.and_then(at_of))
                .flatten()
        });
        if let Some(target_feet) = look_target.filter(|p| {
            let d2 = p.distance_squared(feet);
            d2 > 0.25 && d2 < 45.0 * 45.0
        }) {
            let _ = world.set_look_at(e, Some(LookAt::at(target_feet + Vec3::Y * 1.55).spine(0.2)));
            let aiming = matches!(action, Some("spell cast" | "pistol shoot" | "pistol aim"))
                || (in_fight && h.kind.is_ranged());
            let _ = world.set_aim(
                e,
                aiming.then(|| Aim::at(target_feet + Vec3::Y * 1.15).limits(55.0, 45.0)),
            );
        } else {
            let _ = world.set_look_at(e, None);
            let _ = world.set_aim(e, None);
        }
        let rate = if game.fight.frozen(h.id) {
            0.0
        } else if base_action.is_some() {
            1.0
        } else {
            d.rate
        };
        world.set_animation_speed(e, rate)?;
    }
    game.settle
        .retain(|id, _| heroes.iter().any(|h| h.id == *id));
    // Knocks, defeats, cuffs and drones follow the fighters' status;
    // then what happened in fights this frame.
    game.fight.statuses(world, heroes, &mut game.hero_entities);
    Ok(())
}

/// Who the server sends this frame, which of them is ours, and the team; what left is forgotten.
pub(crate) fn who_is_here(
    game: &mut Game,
    session: &mut Session,
    world: &mut World,
    frame: &Frame,
) -> EngineResult<Present> {
    hw_client::hitch::mark("heroes");
    // Draw heroes.
    let heroes = session.entities(frame.dt as f64, game.tick_clock.frac());
    game.anims
        .retain(|id, _| heroes.iter().any(|h| h.id == *id));
    game.tricks
        .retain(|id, _| heroes.iter().any(|h| h.id == *id));
    game.hero_entities.retain(|id, (e, _)| {
        let keep = heroes.iter().any(|h| h.id == *id);
        if !keep {
            world.despawn(*e);
        }
        keep
    });
    game.hero_who
        .retain(|id, _| game.hero_entities.contains_key(id));
    game.canopies.retain(|id, (e, _)| {
        let keep = game.hero_entities.contains_key(id);
        if !keep {
            world.despawn(*e);
        }
        keep
    });
    let mine = session.my_hero();
    // The other heroes of the session, with names (maps, visor).
    let mates = session.team(&heroes, mine);
    game.team.set_mates(&mates);
    game.powers.augments.others = mates.iter().map(|m| (m.player, m.name.clone())).collect();
    // The heroes near enough to swap augments with (Herobots too:
    // they lay out all they could not use themselves).
    let near_heroes: Vec<(hw_net::PlayerId, String)> = {
        let me = heroes.iter().find(|e| Some(e.id) == mine);
        let near = |e: &&hw_net::EntityState| {
            me.is_some_and(|me| {
                glam::DVec3::from_array(e.pos).distance(glam::DVec3::from_array(me.pos))
                    <= hw_sim::swaps::REACH
            })
        };
        heroes
            .iter()
            .filter(|e| e.kind == hw_net::EntityKind::Hero && Some(e.id) != mine)
            .filter(near)
            .filter_map(|e| e.owner)
            .map(|p| {
                let name = session.player_name(p).unwrap_or_else(|| "Teammate".into());
                (p, name)
            })
            .collect()
    };
    game.powers.augments().set_near(near_heroes);
    // HW_SWAP=1: a second hero at a swap's table (screenshots).
    if game.swap_demo {
        session.debug_swap();
    }
    Ok(Present {
        heroes,
        mine,
        mates,
    })
}
