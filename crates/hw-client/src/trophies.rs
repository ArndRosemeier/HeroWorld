//! What stands under the glass bells in a hero's base (`baseview` draws
//! it, `hw_gen::urban::herobase` plans the room): one trophy per plinth,
//! each won by a kind of deed and counted every time the deed is done
//! again.
//!
//! The shelf lives in the hero's file, like the press cuttings: it is the
//! hero's own, on any world. It is written from the same deeds the Daily
//! Comet prints (`headlines::Deed`) and from the city events' endings.

use crate::headlines::{Deed, Grudge};
use crate::missionview::Filed;
use hw_net::Sheet;
use hw_sim::events::EventKind;
use hw_sim::fame::Fame;
use hw_sim::incidents::IncidentKind;
use serde_json::{json, Value};

/// A trophy. Its number is its plinth: the first twelve stand round the
/// wall (from the right of the doorway round the back to its left), the
/// last four round the roof's stem.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Trophy {
    /// People pulled out of fires, wrecks and rubble.
    Medal,
    /// A case closed against the Doctor's technicians.
    SentryEye,
    /// ... against the Chrome Jackets and the Velvet Syndicate.
    Strongbox,
    /// ... against the sky pirates.
    ShipsWheel,
    /// The mothership turned back.
    Saucer,
    /// The colossus stopped on its march.
    ColossusEye,
    /// The Doctor brought in.
    DoctorsHelmet,
    /// The borer stopped at its breach.
    DrillBit,
    /// The pirate fleet driven off.
    Airship,
    /// A case closed against the Iron-Masked Empire.
    IronMask,
    /// ... against the invaders from Zorrak.
    RayGun,
    /// The town's favourite.
    CityKey,
    /// The pirate radio set a nemesis taunted over (beaten once).
    Radio,
    /// The storm projector they came back with (beaten twice).
    StormRod,
    /// Their leap boots (beaten three times).
    LeapBoots,
    /// Their mask and hat: put away for good.
    Mask,
}

impl Trophy {
    pub const ALL: [Trophy; 16] = [
        Trophy::Medal,
        Trophy::SentryEye,
        Trophy::Strongbox,
        Trophy::ShipsWheel,
        Trophy::Saucer,
        Trophy::ColossusEye,
        Trophy::DoctorsHelmet,
        Trophy::DrillBit,
        Trophy::Airship,
        Trophy::IronMask,
        Trophy::RayGun,
        Trophy::CityKey,
        Trophy::Radio,
        Trophy::StormRod,
        Trophy::LeapBoots,
        Trophy::Mask,
    ];

    /// What a nemesis leaves behind, in the order it is taken off them.
    pub const GADGETS: [Trophy; 3] = [Trophy::Radio, Trophy::StormRod, Trophy::LeapBoots];

    /// Its plinth in the base (`hw_gen::urban::herobase::slot`).
    pub fn slot(self) -> usize {
        self as usize
    }

    pub fn from_slot(slot: usize) -> Option<Self> {
        Self::ALL.get(slot).copied()
    }

    /// Does it come from a nemesis (and carry their name)?
    pub fn personal(self) -> bool {
        self.slot() >= Trophy::Radio.slot()
    }

    /// The name on its brass plate; `whose` is the nemesis it was taken
    /// from, for those that have one.
    pub fn title(self, whose: &str) -> String {
        let of = |thing: &str| {
            if whose.is_empty() {
                format!("A nemesis's {thing}")
            } else {
                format!("{whose}'s {thing}")
            }
        };
        match self {
            Trophy::Medal => "The Lifesaver's Medal".into(),
            Trophy::SentryEye => "A robo-sentry's eye".into(),
            Trophy::Strongbox => "The Syndicate's strongbox".into(),
            Trophy::ShipsWheel => "A sky pirate's ship's wheel".into(),
            Trophy::Saucer => "The mothership, to scale".into(),
            Trophy::ColossusEye => "The colossus's eye".into(),
            Trophy::DoctorsHelmet => "The Doctor's thinking helmet".into(),
            Trophy::DrillBit => "The borer's drill point".into(),
            Trophy::Airship => "The pirate flagship, to scale".into(),
            Trophy::IronMask => "A legionary's iron mask".into(),
            Trophy::RayGun => "A Zorrak ray gun".into(),
            Trophy::CityKey => "The key to the city".into(),
            Trophy::Radio => of("pirate radio"),
            Trophy::StormRod => of("storm projector"),
            Trophy::LeapBoots => of("leap boots"),
            Trophy::Mask => of("mask and hat"),
        }
    }

    /// What was done for it, `count` times.
    pub fn story(self, count: u32) -> String {
        let times = |one: &str, many: &str| {
            if count <= 1 {
                one.to_string()
            } else {
                many.replace("{n}", &count.to_string())
            }
        };
        match self {
            Trophy::Medal => times(
                "For someone pulled out alive.",
                "For {n} rescues from fires, wrecks and rubble.",
            ),
            Trophy::SentryEye => times(
                "From a case closed against the Doctor's technicians.",
                "{n} cases closed against the Doctor's technicians.",
            ),
            Trophy::Strongbox => times(
                "From a case closed against the Jackets and the Syndicate.",
                "{n} cases closed against the Jackets and the Syndicate.",
            ),
            Trophy::ShipsWheel => times(
                "From a case closed against the sky pirates.",
                "{n} cases closed against the sky pirates.",
            ),
            Trophy::Saucer => times(
                "The day the mothership turned back.",
                "The mothership turned back {n} times.",
            ),
            Trophy::ColossusEye => times(
                "The day the colossus stopped marching.",
                "The colossus stopped {n} times.",
            ),
            Trophy::DoctorsHelmet => "The Doctor does not need it where he is now.".into(),
            Trophy::DrillBit => times(
                "The day the borer went no further.",
                "The borer stopped {n} times.",
            ),
            Trophy::Airship => times(
                "The day the pirate fleet was driven off.",
                "The pirate fleet driven off {n} times.",
            ),
            Trophy::IronMask => times(
                "From a case closed against the Iron-Masked Empire.",
                "{n} cases closed against the Iron-Masked Empire.",
            ),
            Trophy::RayGun => times(
                "From a case closed against the invaders from Zorrak.",
                "{n} cases closed against the invaders from Zorrak.",
            ),
            Trophy::CityKey => times(
                "Given to the town's favourite.",
                "Given to the town's favourite, and gilded for a legend.",
            ),
            Trophy::Radio => times(
                "Taken the first time they were beaten.",
                "Taken the first time they were beaten. Nemeses beaten so far: {n}.",
            ),
            Trophy::StormRod => "Taken the second time. They came back anyway.".into(),
            Trophy::LeapBoots => "Taken the third time. One meeting was left.".into(),
            Trophy::Mask => times(
                "Put away for good.",
                "Put away for good. Nemeses locked up so far: {n}.",
            ),
        }
    }

    /// What an empty bell is waiting for.
    pub fn hint(self) -> &'static str {
        match self {
            Trophy::Medal => "Pull someone out of a fire, a wreck or the rubble.",
            Trophy::SentryEye => "Close a case against the Doctor's technicians.",
            Trophy::Strongbox => "Close a case against the Jackets and the Syndicate.",
            Trophy::ShipsWheel => "Close a case against the sky pirates.",
            Trophy::Saucer => "Turn the mothership back when it comes.",
            Trophy::ColossusEye => "Stop the colossus on its march.",
            Trophy::DoctorsHelmet => "Bring the Doctor in.",
            Trophy::DrillBit => "Stop the borer when it breaks through.",
            Trophy::Airship => "Drive the pirate fleet off.",
            Trophy::IronMask => "Close a case against the Iron-Masked Empire.",
            Trophy::RayGun => "Close a case against the invaders from Zorrak.",
            Trophy::CityKey => "Become the town's favourite.",
            Trophy::Radio => "Kept for a nemesis: beat yours once.",
            Trophy::StormRod => "Kept for a nemesis: beat yours twice.",
            Trophy::LeapBoots => "Kept for a nemesis: beat yours three times.",
            Trophy::Mask => "Kept for a nemesis: put yours away for good.",
        }
    }

    /// The trophy a closed case against gang `gang` (an index into
    /// `hw_sim::missions::GANGS`) is worth.
    pub fn of_gang(gang: usize) -> Option<Self> {
        [
            Trophy::SentryEye,
            Trophy::Strongbox,
            Trophy::ShipsWheel,
            Trophy::IronMask,
            Trophy::RayGun,
        ]
        .get(gang)
        .copied()
    }

    /// The trophy a city event won is worth.
    pub fn of_event(kind: EventKind) -> Self {
        match kind {
            EventKind::Invasion => Trophy::Saucer,
            EventKind::SkyRaid => Trophy::Airship,
            EventKind::March => Trophy::ColossusEye,
            EventKind::Breach => Trophy::DrillBit,
        }
    }
}

/// How fine a trophy's collar is: by how often it was won.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tier {
    Bronze,
    Silver,
    Gold,
}

impl Tier {
    /// Won this often: silver, gold.
    pub const SILVER: u32 = 3;
    pub const GOLD: u32 = 10;

    pub fn of(count: u32) -> Self {
        if count >= Self::GOLD {
            Tier::Gold
        } else if count >= Self::SILVER {
            Tier::Silver
        } else {
            Tier::Bronze
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Tier::Bronze => "bronze",
            Tier::Silver => "silver",
            Tier::Gold => "gold",
        }
    }
}

/// One trophy a hero has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Won {
    pub trophy: Trophy,
    /// How often it was won (at least 1).
    pub count: u32,
    /// The nemesis it was taken from (empty for the others).
    pub whose: String,
}

impl Won {
    pub fn tier(&self) -> Tier {
        // A nemesis's things are one of a kind: gold from the start.
        if self.trophy.personal() {
            Tier::Gold
        } else {
            Tier::of(self.count)
        }
    }

    pub fn to_json(&self) -> Value {
        json!({ "slot": self.trophy.slot(), "count": self.count, "whose": self.whose })
    }

    pub fn from_json(v: &Value) -> Option<Self> {
        Some(Self {
            trophy: Trophy::from_slot(v["slot"].as_u64()? as usize)?,
            count: v["count"].as_u64()?.clamp(1, u32::MAX as u64) as u32,
            whose: v["whose"].as_str().unwrap_or("").chars().take(40).collect(),
        })
    }
}

/// A hero's trophies, at most one of each, in the order of their plinths.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Shelf {
    won: Vec<Won>,
}

impl Shelf {
    pub fn won(&self) -> &[Won] {
        &self.won
    }

    pub fn get(&self, t: Trophy) -> Option<&Won> {
        self.won.iter().find(|w| w.trophy == t)
    }

    /// The first `n` trophies, on mixed steps, for screenshots.
    pub fn sample(n: usize) -> Self {
        let mut shelf = Self::default();
        for (k, t) in Trophy::ALL.into_iter().take(n).enumerate() {
            let times = [1, Tier::SILVER, Tier::GOLD][k % 3];
            for _ in 0..if t.personal() { 1 } else { times } {
                shelf.win(t, "Madame Midnight");
            }
        }
        shelf
    }

    pub fn is_empty(&self) -> bool {
        self.won.is_empty()
    }

    /// Wins `t` once more (from `whose`, for a nemesis's things: a new
    /// nemesis's takes the old one's place). True if it is new on the
    /// shelf, or now someone else's.
    pub fn win(&mut self, t: Trophy, whose: &str) -> bool {
        let whose: String = if t.personal() {
            whose.chars().take(40).collect()
        } else {
            String::new()
        };
        match self.won.iter_mut().find(|w| w.trophy == t) {
            Some(w) => {
                w.count = w.count.saturating_add(1);
                let other = w.whose != whose;
                w.whose = whose;
                other
            }
            None => {
                self.won.push(Won {
                    trophy: t,
                    count: 1,
                    whose,
                });
                self.won.sort_by_key(|w| w.trophy);
                true
            }
        }
    }

    /// A deed was done: the trophy it is worth, if any, and whether it is
    /// new on the shelf.
    pub fn note(&mut self, deed: &Deed) -> Option<(Trophy, bool)> {
        let (t, whose) = match deed {
            Deed::Incident(
                IncidentKind::Fire | IncidentKind::CarCrash | IncidentKind::Collapse,
            ) => (Trophy::Medal, ""),
            Deed::Case(gang) => {
                let k = hw_sim::missions::GANGS
                    .iter()
                    .position(|g| g.name == gang)?;
                (Trophy::of_gang(k)?, "")
            }
            Deed::Chapter(done, of) if done >= of => {
                // Once: the Doctor is brought in one time only.
                if self.get(Trophy::DoctorsHelmet).is_some() {
                    return None;
                }
                (Trophy::DoctorsHelmet, "")
            }
            Deed::Fame(f) if *f >= Fame::Favourite => (Trophy::CityKey, ""),
            Deed::Nemesis(Grudge::Caught, name) => {
                // The first of their things not on the shelf yet.
                let next = Trophy::GADGETS
                    .into_iter()
                    .find(|g| self.get(*g).is_none_or(|w| w.whose != *name))
                    .unwrap_or(Trophy::LeapBoots);
                (next, name.as_str())
            }
            Deed::Nemesis(Grudge::Locked, name) => (Trophy::Mask, name.as_str()),
            _ => return None,
        };
        let new = self.win(t, whose);
        Some((t, new))
    }

    /// A city event was won.
    pub fn event_won(&mut self, kind: EventKind) -> (Trophy, bool) {
        let t = Trophy::of_event(kind);
        (t, self.win(t, ""))
    }

    /// The shelf of a hero from before there were bases: what their file
    /// already tells of them (closed cases, the Doctor's story, fame, and
    /// how their feud stands; `nemesis` is their nemesis's name).
    pub fn from_past(cabinet: &[Filed], sheet: Option<&Sheet>, nemesis: &str) -> Self {
        let mut s = Shelf::default();
        for f in cabinet {
            if let Some(t) = Trophy::of_gang(f.gang) {
                s.win(t, "");
            }
        }
        let Some(sheet) = sheet else {
            return s;
        };
        if sheet.story as usize >= hw_sim::story::CHAPTERS.len() {
            s.win(Trophy::DoctorsHelmet, "");
        }
        let fame = Fame::of(sheet);
        for step in [Fame::Favourite, Fame::Legend] {
            if fame >= step {
                s.win(Trophy::CityKey, "");
            }
        }
        // The one at large now: their things so far. Those put away
        // before left their masks (their names are not kept).
        for g in Trophy::GADGETS
            .into_iter()
            .take(sheet.nemesis.beaten.min(3) as usize)
        {
            s.win(g, nemesis);
        }
        for _ in 0..sheet.nemesis.locked {
            s.win(Trophy::Mask, "");
        }
        s
    }

    pub fn to_json(&self) -> Value {
        Value::Array(self.won.iter().map(Won::to_json).collect())
    }

    /// The shelf from a hero file, or None if the file has none yet.
    pub fn from_json(v: &Value) -> Option<Self> {
        let mut won: Vec<Won> = v.as_array()?.iter().filter_map(Won::from_json).collect();
        won.sort_by_key(|w| w.trophy);
        won.dedup_by_key(|w| w.trophy);
        Some(Self { won })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_trophy_has_its_own_plinth_in_the_base() {
        assert_eq!(Trophy::ALL.len(), hw_gen::urban::herobase::SLOTS);
        for (k, t) in Trophy::ALL.iter().enumerate() {
            assert_eq!(t.slot(), k);
            assert_eq!(Trophy::from_slot(k), Some(*t));
            assert!(!t.title("Vex").is_empty() && !t.hint().is_empty());
            assert!(!t.story(1).contains("{n}") && !t.story(4).contains("{n}"));
            // A nemesis's things stand round the stem.
            assert_eq!(t.personal(), k >= hw_gen::urban::herobase::WALL_SLOTS);
        }
        assert!(Trophy::from_slot(16).is_none());
    }

    #[test]
    fn every_gang_and_every_event_is_worth_a_trophy() {
        let mut seen = std::collections::BTreeSet::new();
        for k in 0..hw_sim::missions::GANGS.len() {
            assert!(seen.insert(Trophy::of_gang(k).expect("a trophy per gang")));
        }
        for e in EventKind::ALL {
            assert!(seen.insert(Trophy::of_event(e)));
        }
    }

    #[test]
    fn deeds_fill_the_shelf_and_count_up() {
        let mut s = Shelf::default();
        let gang = hw_sim::missions::GANGS[2].name.to_string();
        assert_eq!(
            s.note(&Deed::Case(gang.clone())),
            Some((Trophy::ShipsWheel, true))
        );
        assert_eq!(s.note(&Deed::Case(gang)), Some((Trophy::ShipsWheel, false)));
        assert_eq!(s.get(Trophy::ShipsWheel).map(|w| w.count), Some(2));
        assert_eq!(s.note(&Deed::StreetCrime), None);
        assert_eq!(s.note(&Deed::Incident(IncidentKind::Mugging)), None);
        assert_eq!(
            s.note(&Deed::Incident(IncidentKind::Fire)),
            Some((Trophy::Medal, true))
        );
        assert_eq!(s.note(&Deed::Chapter(3, 7)), None);
        assert_eq!(
            s.note(&Deed::Chapter(7, 7)),
            Some((Trophy::DoctorsHelmet, true))
        );
        assert_eq!(s.note(&Deed::Chapter(7, 7)), None);
        assert_eq!(s.note(&Deed::Fame(Fame::Local)), None);
        assert_eq!(
            s.note(&Deed::Fame(Fame::Favourite)),
            Some((Trophy::CityKey, true))
        );
        assert_eq!(s.event_won(EventKind::Breach), (Trophy::DrillBit, true));
        assert_eq!(s.event_won(EventKind::Breach), (Trophy::DrillBit, false));
        // In the order of the plinths, and silver from three on.
        let slots: Vec<usize> = s.won().iter().map(|w| w.trophy.slot()).collect();
        assert!(slots.windows(2).all(|w| w[0] < w[1]));
        s.event_won(EventKind::Breach);
        assert_eq!(s.get(Trophy::DrillBit).map(Won::tier), Some(Tier::Silver));
        assert_eq!(Shelf::from_json(&s.to_json()), Some(s));
        assert_eq!(Shelf::from_json(&Value::Null), None);
    }

    #[test]
    fn a_nemesis_loses_their_things_one_at_a_time() {
        let mut s = Shelf::default();
        let caught = |n: &str| Deed::Nemesis(Grudge::Caught, n.to_string());
        assert_eq!(s.note(&caught("Vex")), Some((Trophy::Radio, true)));
        assert_eq!(s.note(&caught("Vex")), Some((Trophy::StormRod, true)));
        assert_eq!(s.note(&caught("Vex")), Some((Trophy::LeapBoots, true)));
        assert_eq!(
            s.note(&Deed::Nemesis(Grudge::Locked, "Vex".into())),
            Some((Trophy::Mask, true))
        );
        assert_eq!(s.note(&Deed::Nemesis(Grudge::Lost, "Vex".into())), None);
        // The next one's things take the first one's places.
        assert_eq!(s.note(&caught("Madame Zero")), Some((Trophy::Radio, true)));
        let radio = s.get(Trophy::Radio).expect("a radio");
        assert_eq!((radio.whose.as_str(), radio.count), ("Madame Zero", 2));
        assert_eq!(
            s.get(Trophy::StormRod).map(|w| w.whose.as_str()),
            Some("Vex")
        );
        assert!(Trophy::Radio
            .title("Madame Zero")
            .starts_with("Madame Zero's"));
        assert_eq!(radio.tier(), Tier::Gold);
    }

    #[test]
    fn an_old_hero_gets_what_their_file_tells_of() {
        let filed = |gang| Filed {
            number: 1,
            kind: hw_sim::missions::CaseKind::Hostages,
            gang,
            building: "A house".into(),
        };
        let mut sheet = hw_sim::progress::starter();
        sheet.story = hw_sim::story::CHAPTERS.len() as u8;
        sheet.nemesis.beaten = 2;
        sheet.nemesis.locked = 1;
        let s = Shelf::from_past(&[filed(1), filed(1), filed(4)], Some(&sheet), "Vex");
        assert_eq!(s.get(Trophy::Strongbox).map(|w| w.count), Some(2));
        assert_eq!(s.get(Trophy::RayGun).map(|w| w.count), Some(1));
        assert!(s.get(Trophy::DoctorsHelmet).is_some());
        assert_eq!(s.get(Trophy::Radio).map(|w| w.whose.as_str()), Some("Vex"));
        assert!(s.get(Trophy::StormRod).is_some());
        assert!(s.get(Trophy::LeapBoots).is_none());
        assert!(s.get(Trophy::Mask).is_some());
        assert!(Shelf::from_past(&[], None, "").is_empty());
    }
}
