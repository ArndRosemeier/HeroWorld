//! The hero the game starts with.

use crate::*;

/// The hero's file as the game starts with it: the one from this PC, with what `HW_LEVEL` and `HW_STORY` give a hero to try things out (never saved), or the starter hero on a run straight into the game. With it, the two cheats as they were asked for.
pub(crate) fn starting_hero(
    profile: &Profile,
    title_mode: bool,
    view: &str,
) -> (Option<hw_net::Sheet>, Option<u8>, Option<u8>) {
    let mut hero_file: Option<hw_net::Sheet> = profile.hero.clone();
    let cheat_level = hw_core::switch::number::<u8>("HW_LEVEL");
    if let Some(level) = cheat_level {
        let mut s = hero_file.clone().unwrap_or_else(hw_sim::progress::starter);
        s.lifetime = s
            .lifetime
            .max(hw_sim::progress::karma_for_level(level.clamp(1, 20)));
        s.karma = s.karma.max(20_000);
        // HW_ORIGIN and HW_ELEMENT pick those; HW_POWERS=1 buys the whole
        // tree (the first of each fork).
        if let Some(o) = env_num("HW_ORIGIN") {
            let element = hw_sim::powers::Element::from_code(s.element);
            let karma = s.karma;
            s = hw_sim::progress::sanitize(hw_net::Sheet {
                origin: o.min(4) as u8,
                ..s
            });
            hw_sim::progress::refund_all(&mut s);
            s.element = element.code();
            s.karma = s.karma.max(karma);
        }
        if let Some(e) = env_num("HW_ELEMENT") {
            s.element = hw_sim::powers::Element::from_code(e.min(6) as u8).code();
        }
        if hw_core::switch::set("HW_POWERS") {
            s = hw_client::debugmenu::buy_all(s);
        }
        // HW_AUGMENTS=1: a bag of augments of every grade, and a few set
        // into the hero's powers (screenshots, trying them out).
        if hw_core::switch::set("HW_AUGMENTS") {
            hw_client::debugmenu::give_augments(&mut s, level.clamp(1, 20));
        }
        hero_file = Some(s);
    }
    let cheat_story =
        env_num("HW_STORY").map(|n| n.min(hw_sim::story::CHAPTERS.len() as u64) as u8);
    if let Some(n) = cheat_story {
        let mut s = hero_file.clone().unwrap_or_else(hw_sim::progress::starter);
        s.story = n;
        s.briefed = hw_core::switch::set("HW_BRIEFED");
        hero_file = Some(s);
    }
    if hero_file.is_none() && !title_mode && view != "origin" {
        // Runs straight into the game (tools, screenshots): the starter hero.
        hero_file = Some(hw_sim::progress::starter());
    }
    (hero_file, cheat_level, cheat_story)
}
