//! A hero's nemesis on this side (the rules are `hw_sim::nemesis`): their
//! voice breaking into the wrist radio between meetings, their name across
//! the screen when they step out of an alley, what they shout in the
//! street, and the turns of the feud for the paper.
//!
//! Nothing here decides anything: the server says what happened
//! (`ToClient::Nemesis`), this says it to the player.

use crate::chat::{self, Said, Voice};
use crate::fightview::FightView;
use crate::headlines::{Deed, Grudge, Picture};
use crate::speech::Speech;
use crate::{googie, paper, uikit};
use engine::egui::{self, Color32};
use glam::Vec3;
use hw_core::NetId;
use hw_net::PlayerId;
use hw_net::ToClient;
use hw_sim::nemesis::{self, event};

/// Letters a second the radio types their words at.
const TYPING: f32 = 42.0;
/// Seconds a transmission stays up after its last letter.
const HOLD: f32 = 5.0;
/// Seconds their name stands across the screen when they show.
const CARD: f32 = 3.2;

/// Words over the radio.
#[derive(Clone, Debug, PartialEq)]
struct Transmission {
    /// What kind of signal ("PIRATE SIGNAL").
    label: &'static str,
    name: String,
    text: String,
    /// Their colour.
    colour: Color32,
    /// They are about to strike: the frame pulses.
    alarm: bool,
    age: f32,
}

impl Transmission {
    fn life(&self) -> f32 {
        self.text.chars().count() as f32 / TYPING + HOLD
    }
}

/// Their name across the screen as they step out.
#[derive(Clone, Debug, PartialEq)]
struct Card {
    name: String,
    standing: &'static str,
    colour: Color32,
    age: f32,
}

/// What the player sees and hears of nemeses.
#[derive(Default)]
pub struct NemesisView {
    /// Our own: (their name, how often beaten), once the news said so.
    pub mine: Option<(String, u8)>,
    /// On the radio now, and waiting behind it.
    radio: Option<Transmission>,
    waiting: Vec<Transmission>,
    card: Option<Card>,
    /// Turns of our feud for the paper, and where: the caller prints them
    /// (see `FameView::note`).
    pub deeds: Vec<(Deed, Option<Vec3>)>,
}

/// A colour from "#rrggbb".
fn colour(hex: &str) -> Color32 {
    let n = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap_or(0xff_ff_ff);
    Color32::from_rgb((n >> 16) as u8, (n >> 8) as u8, n as u8)
}

impl NemesisView {
    /// Forgets everything (another hero, another world).
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// Takes in a piece of news. `me`: our player; `hero_of`: a player's
    /// hero's name; `hero_at`: where our hero stands. Bubbles and chat
    /// lines go to `fight`.
    pub fn hear(
        &mut self,
        m: &ToClient,
        me: Option<PlayerId>,
        hero_of: impl Fn(PlayerId) -> Option<String>,
        hero_at: Option<Vec3>,
        fight: &mut FightView,
    ) {
        let ToClient::Nemesis {
            owner,
            seed,
            gang,
            beaten,
            event: what,
            line,
            id,
            at,
        } = *m
        else {
            return;
        };
        let ours = me == Some(owner);
        if seed == 0 {
            if ours {
                self.mine = None;
            }
            return;
        }
        let (name, _) = nemesis::name(seed, gang);
        let look = nemesis::look(seed, gang);
        let loud = colour(crate::people::nemesis_colour(look));
        let hero = hero_of(owner).unwrap_or_else(|| "hero".into());
        let text = nemesis::line(what, line)
            .replace("{hero}", &hero)
            .replace("{name}", name);
        if ours {
            self.mine = Some((name.to_string(), beaten));
        }
        let at = Vec3::from_array(at);
        match what {
            // Over the radio: only the one it is meant for hears it.
            event::BORN | event::TAUNT | event::COMING | event::ESCAPED | event::GONE => {
                if !ours {
                    return;
                }
                let label = match what {
                    event::BORN => "UNKNOWN SIGNAL",
                    event::COMING => "SIGNAL VERY CLOSE",
                    event::ESCAPED => "SKY PATROL: PRISONER ESCAPED",
                    _ => "PIRATE SIGNAL",
                };
                self.waiting.push(Transmission {
                    label,
                    name: name.to_string(),
                    text: text.clone(),
                    colour: loud,
                    alarm: what == event::COMING,
                    age: 0.0,
                });
                // In the chat as well, for whoever looked away.
                if let Some(p) = hero_at {
                    fight.said.push(Said {
                        at: p,
                        range: chat::SAY_RANGE,
                        who: format!("{name} (radio)"),
                        text,
                        voice: Voice::Villain,
                    });
                }
                match what {
                    event::BORN => self
                        .deeds
                        .push((Deed::Nemesis(Grudge::Sworn, name.to_string()), hero_at)),
                    event::ESCAPED => self
                        .deeds
                        .push((Deed::Nemesis(Grudge::Escaped, name.to_string()), None)),
                    _ => {}
                }
            }
            // In the street: everyone near hears it.
            event::HERE
            | event::LAST_STAND
            | event::HURT
            | event::BEATEN
            | event::GLOATS
            | event::LOCKED => {
                let mut speech = Speech::shout(at, text.clone(), Voice::Villain);
                if id != 0 {
                    speech = speech.from(NetId(id));
                }
                fight.speech.add(speech);
                fight.said.push(Said {
                    at,
                    range: chat::SHOUT_RANGE,
                    who: name.to_string(),
                    text,
                    voice: Voice::Villain,
                });
                if !ours {
                    return;
                }
                let turn = match what {
                    event::HERE | event::LAST_STAND => {
                        self.card = Some(Card {
                            name: name.to_string(),
                            standing: if what == event::LAST_STAND {
                                "The last stand"
                            } else {
                                nemesis::STANDING[(beaten as usize).min(3)]
                            },
                            colour: loud,
                            age: 0.0,
                        });
                        // They are here: the radio has said its piece.
                        self.waiting.clear();
                        None
                    }
                    event::BEATEN => Some(Grudge::Caught),
                    event::GLOATS => Some(Grudge::Lost),
                    event::LOCKED => Some(Grudge::Locked),
                    _ => None,
                };
                if let Some(t) = turn {
                    self.deeds
                        .push((Deed::Nemesis(t, name.to_string()), Some(at)));
                }
            }
            _ => {}
        }
    }

    /// Is something of theirs on screen (a transmission, their name)?
    pub fn showing(&self) -> bool {
        self.radio.is_some() || self.card.is_some()
    }

    /// Moves time on and draws the radio's transmission and their name.
    pub fn draw(&mut self, ctx: &egui::Context, dt: f32) {
        if let Some(t) = &mut self.radio {
            t.age += dt;
            if t.age > t.life() {
                self.radio = None;
            }
        }
        if self.radio.is_none() && !self.waiting.is_empty() {
            self.radio = Some(self.waiting.remove(0));
        }
        if let Some(c) = &mut self.card {
            c.age += dt;
            if c.age > CARD {
                self.card = None;
            }
        }
        if !self.showing() {
            return;
        }
        let now = uikit::now(ctx);
        let still = uikit::reduced_motion(ctx);
        let screen = ctx.screen_rect();
        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("nemesis"),
        ));
        if let Some(t) = &self.radio {
            transmission(&painter, ctx, screen, t, now, still);
        }
        if let Some(c) = &self.card {
            card(&painter, ctx, screen, c, still);
        }
    }

    /// Screenshots (`HW_NEMESIS_UI=1`): a transmission and their name at
    /// once, as they would show.
    pub fn demo(&mut self, hero: &str) {
        let seed = 77;
        let (name, _) = nemesis::name(seed, 1);
        let loud = colour(crate::people::nemesis_colour(nemesis::look(seed, 1)));
        self.radio = Some(Transmission {
            label: "SIGNAL VERY CLOSE",
            name: name.to_string(),
            text: nemesis::line(event::TAUNT, 2)
                .replace("{hero}", hero)
                .replace("{name}", name),
            colour: loud,
            alarm: true,
            age: 4.0,
        });
        self.card = Some(Card {
            name: name.to_string(),
            standing: nemesis::STANDING[1],
            colour: loud,
            age: 1.2,
        });
    }
}

/// The wrist radio taken over: a round screen with their mask, their name
/// on a plate, and their words typed out.
fn transmission(
    painter: &egui::Painter,
    ctx: &egui::Context,
    screen: egui::Rect,
    t: &Transmission,
    now: f32,
    still: bool,
) {
    let fade = (t.age / 0.25).min(1.0) * ((t.life() - t.age) / 0.6).clamp(0.0, 1.0);
    let w = (screen.width() - 40.0).min(560.0);
    let h = 118.0;
    let r = egui::Rect::from_min_size(
        egui::pos2(screen.center().x - w * 0.5, screen.top() + 132.0),
        egui::vec2(w, h),
    );
    googie::panel(painter, r, 18.0, fade, 913);
    let a = |c: Color32| uikit::with_alpha(c, fade);
    // The edge in their colour: steady, or beating when they are close.
    let beat = if t.alarm && !still {
        0.55 + 0.45 * (now * 9.0).sin()
    } else {
        0.8
    };
    painter.add(egui::Shape::closed_line(
        googie::outline(r, 18.0, 10.0),
        egui::Stroke::new(2.0_f32, a(uikit::mix(uikit::DEEP, t.colour, beat))),
    ));
    // The screen: dark glass, their mask in their colour, scan lines and
    // a line of static rolling down it.
    let c = egui::pos2(r.left() + 62.0, r.center().y + 4.0);
    let rad = 40.0;
    painter.circle_filled(c, rad + 5.0, a(uikit::GOLD_DARK));
    painter.circle_filled(c, rad + 2.0, a(uikit::DEEP));
    let glass = Color32::from_rgb(10, 14, 20);
    painter.circle_filled(c, rad, a(glass));
    let flicker = if still {
        1.0
    } else {
        0.86 + 0.14 * (now * 31.0).sin() * (now * 7.3).cos()
    };
    paper::stamp(
        painter,
        Picture::Mask,
        c,
        rad * 0.78,
        a(uikit::mix(glass, t.colour, flicker)),
        a(glass),
    );
    let clip = painter.with_clip_rect(egui::Rect::from_center_size(
        c,
        egui::vec2(rad * 2.0, rad * 2.0),
    ));
    let mut y = c.y - rad;
    while y < c.y + rad {
        let half = (rad * rad - (y - c.y) * (y - c.y)).max(0.0).sqrt();
        clip.line_segment(
            [egui::pos2(c.x - half, y), egui::pos2(c.x + half, y)],
            egui::Stroke::new(1.0_f32, Color32::from_black_alpha((70.0 * fade) as u8)),
        );
        y += 4.0;
    }
    if !still {
        let roll = c.y - rad + (now * 46.0).rem_euclid(rad * 2.0);
        let half = (rad * rad - (roll - c.y) * (roll - c.y)).max(0.0).sqrt();
        clip.line_segment(
            [egui::pos2(c.x - half, roll), egui::pos2(c.x + half, roll)],
            egui::Stroke::new(2.0_f32, uikit::with_alpha(t.colour, 0.35 * fade)),
        );
    }
    // What kind of signal, their name, their words.
    let x = r.left() + 122.0;
    painter.text(
        egui::pos2(r.right() - 18.0, r.top() + 10.0),
        egui::Align2::RIGHT_TOP,
        t.label,
        uikit::ui_font(ctx, 11.5),
        a(if t.alarm { uikit::HERO_RED } else { uikit::DIM }),
    );
    googie::sign(
        painter,
        egui::pos2(x - 10.0, r.top() - 12.0),
        &t.name,
        googie::sign_font(ctx, 17.0),
        a(uikit::mix(t.colour, Color32::BLACK, 0.45)),
        0.0,
        now,
    );
    let typed = (t.age * TYPING) as usize;
    let shown: String = t.text.chars().take(typed).collect();
    let close = if typed >= t.text.chars().count() {
        "\u{201d}"
    } else {
        ""
    };
    let galley = painter.layout(
        format!("\u{201c}{shown}{close}"),
        uikit::ui_font(ctx, 15.5),
        a(uikit::CREAM),
        r.right() - 18.0 - x,
    );
    painter.galley(egui::pos2(x, r.top() + 30.0), galley, a(uikit::CREAM));
}

/// Their name across the screen: it slams in, holds, and fades.
fn card(painter: &egui::Painter, ctx: &egui::Context, screen: egui::Rect, c: &Card, still: bool) {
    let slam = if still {
        1.0
    } else {
        1.0 + 1.4 * (1.0 - (c.age / 0.22).min(1.0)).powi(2)
    };
    let fade = (c.age / 0.12).min(1.0) * ((CARD - c.age) / 0.7).clamp(0.0, 1.0);
    let mid = egui::pos2(screen.center().x, screen.top() + screen.height() * 0.3);
    let size = (screen.width() / 18.0).clamp(34.0, 68.0) * slam;
    // A dark band behind, so the name reads over any street.
    let band = egui::Rect::from_center_size(
        mid + egui::vec2(0.0, size * 0.2),
        egui::vec2(screen.width(), size * 2.3),
    );
    uikit::vertical_wash(
        painter,
        egui::Rect::from_min_max(band.min, egui::pos2(band.max.x, band.center().y)),
        Color32::TRANSPARENT,
        Color32::from_black_alpha((150.0 * fade) as u8),
    );
    uikit::vertical_wash(
        painter,
        egui::Rect::from_min_max(egui::pos2(band.min.x, band.center().y), band.max),
        Color32::from_black_alpha((150.0 * fade) as u8),
        Color32::TRANSPARENT,
    );
    uikit::shout(
        painter,
        ctx,
        mid,
        &c.name.to_uppercase(),
        size,
        uikit::with_alpha(c.colour, fade),
    );
    uikit::shadow_text(
        painter,
        mid + egui::vec2(0.0, size * 0.78),
        egui::Align2::CENTER_CENTER,
        &format!("{} · YOUR NEMESIS", c.standing.to_uppercase()),
        uikit::ui_font(ctx, (size * 0.3).max(14.0)),
        uikit::with_alpha(uikit::CREAM, fade),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn news(owner: u16, what: u8) -> ToClient {
        ToClient::Nemesis {
            owner: PlayerId(owner),
            seed: 5,
            gang: 2,
            beaten: 1,
            event: what,
            line: 0,
            id: 40,
            at: [3.0, 0.0, 4.0],
        }
    }

    #[test]
    fn the_radio_is_for_the_hero_it_names_and_the_street_for_everyone() {
        let mut fight = FightView::default();
        let mut v = NemesisView::default();
        let name = |_: PlayerId| Some("Captain Comet".to_string());
        let me = Some(PlayerId(1));
        // Someone else's nemesis on the radio: nothing for us.
        v.hear(
            &news(2, event::TAUNT),
            me,
            name,
            Some(Vec3::ZERO),
            &mut fight,
        );
        assert!(v.waiting.is_empty() && fight.said.is_empty() && v.mine.is_none());
        // In the street we hear them, but it is not our headline.
        v.hear(
            &news(2, event::BEATEN),
            me,
            name,
            Some(Vec3::ZERO),
            &mut fight,
        );
        assert_eq!(fight.said.len(), 1);
        assert!(v.deeds.is_empty() && v.card.is_none());
        // Ours: the radio, with the names filled in, and the paper.
        v.hear(
            &news(1, event::BORN),
            me,
            name,
            Some(Vec3::ZERO),
            &mut fight,
        );
        assert_eq!(v.waiting.len(), 1);
        let t = &v.waiting[0];
        assert!(!t.text.contains('{'), "{}", t.text);
        assert!(matches!(v.deeds[0].0, Deed::Nemesis(Grudge::Sworn, _)));
        assert_eq!(v.mine.as_ref().map(|m| m.1), Some(1));
        // They show: their name across the screen, the radio falls silent.
        v.hear(
            &news(1, event::HERE),
            me,
            name,
            Some(Vec3::ZERO),
            &mut fight,
        );
        assert!(v.card.is_some() && v.waiting.is_empty());
    }

    #[test]
    fn every_line_they_say_has_its_names_filled_in() {
        for what in 1..=event::STANDS {
            for k in 0..12 {
                let text = nemesis::line(what, k)
                    .replace("{hero}", "Comet")
                    .replace("{name}", "Midnight");
                assert!(!text.contains('{') && !text.contains('}'), "{what}: {text}");
            }
        }
    }
}
