//! Power combos, headless: two heroes of different elements set a reaction
//! off on a villain, one hero surges on their third different power, and
//! neither goes off more often than its rest allows.

use glam::{DVec2, DVec3};
use hw_core::{NetId, Seed};
use hw_net::{combo_bits, Fx, FxKind, InputState, PlayerId, PowerId};
use hw_sim::balance::hero_sheet;
use hw_sim::collision::{Body, Obstacles};
use hw_sim::combos::{self, Combo};
use hw_sim::powers::Element;
use hw_sim::{Sim, GROUND_Y, TICK_HZ};
use std::sync::Arc;

const STRIKE: PowerId = PowerId(1);
const RAY: PowerId = PowerId(10);
const CUFFS: PowerId = PowerId(13);

fn ground(x: f64, z: f64) -> DVec3 {
    DVec3::new(x, GROUND_Y, z)
}

/// Heroes of `elements` (players 1, 2, ...) in a row, each with an Atomic
/// Ray and Gravity Cuffs, and a group of villains: the first 3 m in front
/// of the heroes with health to spare, the rest far away.
fn street(elements: &[Element]) -> (Sim, Vec<NetId>, Vec<NetId>) {
    let mut sim = Sim::with_solids(Seed(5), Arc::new(Obstacles::flat(GROUND_Y)));
    sim.set_spawn((DVec2::new(35.0, 35.0), DVec2::X));
    let mut heroes = Vec::new();
    for (k, &e) in elements.iter().enumerate() {
        let mut sheet = hero_sheet(20, &[RAY, CUFFS]);
        sheet.element = e.code();
        let at = ground(0.0, 1.2 * k as f64);
        heroes.push(sim.spawn_hero_with(PlayerId(1 + k as u16), at, sheet));
    }
    sim.step();
    sim.add_fight_spot(ground(60.0, 0.0), DVec2::new(-1.0, 0.0));
    sim.step();
    let foes: Vec<NetId> = sim.enemies().iter().map(|e| e.0).collect();
    let mut f = sim.fighter(foes[0]).unwrap();
    f.health = 1e6;
    f.max_health = 1e6;
    sim.set_fighter(foes[0], f);
    put(&mut sim, foes[0], ground(1.5, 0.0));
    (sim, heroes, foes)
}

fn put(sim: &mut Sim, id: NetId, at: DVec3) {
    sim.set_body(
        id,
        Body {
            pos: at,
            vel: DVec3::ZERO,
            grounded: true,
        },
    );
}

/// Player `who` uses `power` on `foe` (held where it stands); returns the
/// combo events of the next half second.
fn fire(sim: &mut Sim, who: u16, power: PowerId, foe: NetId) -> Vec<Fx> {
    let mut seen = Vec::new();
    for k in 0..TICK_HZ as u64 / 2 {
        put(sim, foe, ground(1.5, 0.0));
        let input = InputState {
            power: if k == 0 { power.0 } else { 0 },
            target: Some(foe),
            aim: [1.0, 0.0, 0.0],
            ..Default::default()
        };
        sim.set_input(PlayerId(who), input);
        sim.step();
        seen.extend(
            sim.fx()
                .iter()
                .filter(|e| e.kind == FxKind::Combo && e.theme != combos::SPLASH)
                .copied(),
        );
    }
    sim.set_input(PlayerId(who), InputState::default());
    seen
}

fn wait(sim: &mut Sim, seconds: f64, foe: NetId) {
    for _ in 0..(seconds * TICK_HZ as f64) as u64 {
        put(sim, foe, ground(1.5, 0.0));
        sim.step();
    }
}

fn clings(sim: &mut Sim, foe: NetId) -> Element {
    let tick = sim.tick;
    let f = sim.fighter(foe).unwrap();
    let seen = Element::from_code(combo_bits(f.view(tick).effects));
    assert_eq!(seen, f.combo.clings(tick), "clients see what clings");
    seen
}

#[test]
fn two_elements_meeting_on_a_villain_react_once_and_then_rest() {
    let (mut sim, heroes, foes) = street(&[Element::Fire, Element::Frost]);
    let foe = foes[0];
    assert_eq!(clings(&mut sim, foe), Element::None);
    // Fire clings; the same hero again changes nothing.
    assert!(fire(&mut sim, 1, RAY, foe).is_empty());
    assert_eq!(clings(&mut sim, foe), Element::Fire);
    // Frost meets it: steam, set off by the second hero, and nothing clings.
    let health = sim.fighter(foe).unwrap().health;
    let fx = fire(&mut sim, 2, RAY, foe);
    assert_eq!(fx.len(), 1, "{fx:?}");
    assert_eq!(Combo::from_code(fx[0].element), Some(Combo::SteamBurst));
    assert_eq!((fx[0].from, fx[0].to), (heroes[1], foe));
    assert!(fx[0].amount > 0);
    assert_eq!(clings(&mut sim, foe), Element::None);
    let ray = hw_sim::powers::def_of(RAY).fields.damage * hw_sim::combat::level_scale(20);
    let lost = health - sim.fighter(foe).unwrap().health;
    assert!(
        lost > ray * (1.0 + combos::STEAM_DAMAGE) * 0.95,
        "the blow and the steam: {lost} of a {ray} ray"
    );
    assert!(sim.fighter(foe).unwrap().chilled(sim.tick), "steam slows");
    // At once again: fire clings, frost only takes its place (the rest).
    assert!(fire(&mut sim, 1, CUFFS, foe).is_empty());
    assert!(fire(&mut sim, 2, CUFFS, foe).is_empty());
    assert_eq!(clings(&mut sim, foe), Element::Frost);
    // After the rest the next meeting reacts again.
    wait(&mut sim, combos::REACTION_REST, foe);
    let fx = fire(&mut sim, 1, RAY, foe);
    assert_eq!(fx.len(), 1, "{fx:?}");
    assert_eq!(fx[0].from, heroes[0]);
    // What clings fades when nobody comes.
    fire(&mut sim, 2, RAY, foe);
    assert_eq!(clings(&mut sim, foe), Element::Frost);
    wait(&mut sim, combos::CLING_SECONDS, foe);
    assert_eq!(clings(&mut sim, foe), Element::None);
}

#[test]
fn heroes_of_one_element_never_react() {
    let (mut sim, _heroes, foes) = street(&[Element::Energy, Element::Energy]);
    for _ in 0..3 {
        assert!(fire(&mut sim, 1, RAY, foes[0]).is_empty());
        assert!(fire(&mut sim, 2, RAY, foes[0]).is_empty());
        wait(&mut sim, 2.0, foes[0]);
    }
}

#[test]
fn the_third_different_power_in_a_row_surges() {
    let (mut sim, heroes, foes) = street(&[Element::Necrotic]);
    let foe = foes[0];
    let chain = |sim: &mut Sim| {
        let tick = sim.tick;
        combo_bits(sim.fighter(heroes[0]).unwrap().view(tick).effects)
    };
    // One power over and over is no chain.
    for _ in 0..3 {
        assert!(fire(&mut sim, 1, STRIKE, foe).is_empty());
    }
    assert_eq!(chain(&mut sim), 1);
    assert!(fire(&mut sim, 1, RAY, foe).is_empty());
    assert_eq!(chain(&mut sim), 2);
    // The third: the hero's own element at full strength.
    let mut hurt = sim.fighter(heroes[0]).unwrap();
    hurt.health = 10.0;
    sim.set_fighter(heroes[0], hurt);
    let fx = fire(&mut sim, 1, CUFFS, foe);
    assert_eq!(fx.len(), 1, "{fx:?}");
    assert_eq!(Combo::from_code(fx[0].element), Some(Combo::Leech));
    assert!(sim.fighter(heroes[0]).unwrap().health > 10.0 + fx[0].amount as f32 * 0.9);
    assert_eq!(chain(&mut sim), 0, "a surge starts the chain anew");
    // Three different ones again at once: not before the hero has rested.
    assert!(fire(&mut sim, 1, STRIKE, foe).is_empty());
    assert!(fire(&mut sim, 1, RAY, foe).is_empty());
    wait(&mut sim, 2.0, foe);
    assert!(fire(&mut sim, 1, CUFFS, foe).is_empty());
    // A pause breaks the chain (the cuffs may have waited for their
    // recharge and landed late).
    wait(
        &mut sim,
        hw_sim::combat::RECHARGE_WAIT + combos::CHAIN_GAP + 0.1,
        foe,
    );
    assert_eq!(chain(&mut sim), 0);
    // Rested, it surges again.
    wait(&mut sim, combos::SURGE_REST, foe);
    assert!(fire(&mut sim, 1, STRIKE, foe).is_empty());
    assert!(fire(&mut sim, 1, RAY, foe).is_empty());
    wait(&mut sim, 2.5, foe);
    assert_eq!(fire(&mut sim, 1, CUFFS, foe).len(), 1);
}
