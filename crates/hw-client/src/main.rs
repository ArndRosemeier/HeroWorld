//! HeroWorld: the game client, with the server built in for single player.
//!
//! The world is one generated town on its hills, rivers and coast: Engine
//! streams the ground and water, the town's roads and buildings are built
//! in cells around the camera. Buildings around a focus point can be cut
//! open to show their rooms.
//!
//! Controls: you play your hero in third person. Hold the right mouse button
//! (or press P to lock the pointer) and move the mouse to look, WASD to run,
//! Space to jump, R to run on by itself (autorun: the mouse steers, A/D
//! step aside, S or R stops), the mouse wheel zooms in and out (all the way
//! in is first person).
//! V to fly once you have Flight: steer with WASD and the camera, Space
//! climbs, Ctrl sinks, Shift goes faster; V again drops you. K knocks the people around you
//! over (a test of ragdolls; they get up again).
//! Buildings are open: walk in through a door, and in the lift (the core in
//! the middle) hold Space to rise and Ctrl to sink; step out at any floor.
//! Left mouse (or 1) punches, Q (or 2) fires an energy bolt: at the villain
//! you have picked with Tab, else where you look, breaking glass, plaster
//! and brick at level 1 (higher levels break more).
//! G hails a flying taxi: pick a stand under "Where to?", walk up to the
//! taxi when it lands beside you, and it flies you there above the roofs
//! (G again hops out). Cars drive the streets; hover cars and taxis fly
//! lanes over the main roads.
//! N hides or shows the minimap (bottom right; it turns with the camera),
//! M opens the whole town map.
//! The menu button (top right) opens the menu (settings, controls, quit; see
//! `settings.rs`); Escape only frees the mouse and closes windows.
//! O switches to a free-flying camera and back. C cuts buildings open
//! around where you look (F moves the cut there), Z/X pick the floor.
//!
//! Fighting (see `fightview.rs`): Tab picks the villain nearest the
//! crosshair (again for the next one), 1 strikes, 2 fires an energy bolt,
//! 3 to 6 binding hold, force shield, lift and throw, and shockwave once
//! bought. B opens the powers window (`powersview.rs`): karma from beaten
//! villains raises your level and buys powers; your hero file is kept in
//! the profile. Hold E next to a downed teammate to revive them; H calls the medical
//! drone when you are down. The mad scientist's minions wait a short run
//! down the street from where you start.
//!
//! By default the server runs inside the game (single player). `HW_HOST=1`
//! also opens it to friends: on UDP port 7777, and listed on GameHub with a
//! six-letter room code (shown top right) that works from anywhere through
//! GameHub's relay. `HW_JOIN=<code>` or `HW_JOIN=host:port` joins someone
//! else's world instead.
//!
//! The game opens on the title screen (the town at golden hour behind it,
//! built while you look); `HW_VIEW`, `HW_HOST` or `HW_JOIN` skip it,
//! `HW_TITLE=0` too, and `HW_VIEW=title` forces it (`HW_TITLE_TIME=<s>` sets
//! its clock, for screenshots; `HW_TITLE_PANEL=creator` opens the hero
//! creator, `=city` the city window, `HW_CREATOR_SECTION=face|costume|colours` and
//! `HW_CREATOR_DETAILED=1` pick its tab). Your name, looks, world and sound
//! levels are remembered between runs (see `profile.rs`).
//!
//! Environment: `HW_SEED` (world seed, default 1, or the one you last played); `HW_POP` (people in the
//! town: 300 a hamlet, 40000 the default, millions a metropolis; by default
//! the city picked in the title's city window; joining players get the host's); `HW_NAME`; `HW_VIEW` =
//! `hero` (default), `inside`, `sky`, `overview`, `street`, `river`, `cutaway`, `park`, `pad`, `spire`, `plinth` (the spire plaza's edge and steps close up), `lighthouse`, `quay`, `wrecked`, `traffic`, `signals`, `market`, `skylanes`, `lift` (a stair pavilion), `stairs` (part way down its spiral), `tunnel`, `molehaven`, `molegate` (its gate on the street), `molesign` (a signpost to it), `moleramp` (the sign over the ramp down from the tunnels), `moleroom` (a side chamber), `tube` (a tube station's street pavilion), `station`, `tubeline`, `capsule`, `ruin`, `lab`, `kiosk`, `grotto`, `comet`, `cometlobby`, `cometgallery`, `cometstairs`, `comethall`, `cometlift` (a Comet building with its game-scale interior; `HW_COMET=0|1|2` picks the atrium, grand hall or split-level one), `hospital`, `ward`, `pods`, `hospitaldoor` (the nearest hospital: across its plaza, in its Recovery Hall, at its pods, at its door), `rocket`, `rocketpad`, `rocketarm`, `rocketboard` (the rocket port; `HW_ROCKET_T=<s>` freezes its first launch that many seconds in: 5 venting, 25 counting, 31 lit, 40 climbing, 290 landing), `call` (the first call on the police visor, with `HW_INCIDENT`; `HW_VISOR=1` keeps the visor down, `HW_VISOR=0.4` freezes it part way in), `far` (a main road across town, where people and traffic must follow) or
//! town: 300 a hamlet, 40000 the default, millions a metropolis; joining
//! players get the host's); `HW_NAME`; `HW_VIEW` =
//! `hero` (default), `inside`, `sky`, `overview`, `street`, `river`, `cutaway`, `park`, `pad`, `spire`, `plinth` (the spire plaza's edge and steps close up), `lighthouse`, `weather` (the weather tower and its shower; `weathertop`, `weatherfoot`, `weatherstreet` close up; `HW_WEATHER=brew|rain|storm|clear|bow|fair` picks the moment), `quay`, `wrecked`, `traffic`, `signals`, `market`, `skylanes`, `lift` (a stair pavilion), `stairs` (part way down its spiral), `tunnel`, `molehaven`, `molegate` (its gate on the street), `molesign` (a signpost to it), `moleramp` (the sign over the ramp down from the tunnels), `moleroom` (a side chamber), `tube` (a tube station's street pavilion), `station`, `tubeline`, `capsule`, `ruin`, `lab`, `kiosk`, `grotto`, `far` (a main road across town, where people and traffic must follow) or
//! `props` picks the starting camera (handy with `ENGINE_SCREENSHOT`; `props` looks at the
//! nearest prop whose kind contains `HW_PROP`, a car by default); `HW_CUT_LEVEL` the floor shown
//! cut open; `HW_WALK=1` makes the hero run forward on its own (for tests);
//! `HW_LEVEL=n` plays a level-n hero with karma to spend, `HW_POWERS=1`
//! with the whole tree bought (the first of each fork; `HW_ORIGIN=n` picks
//! the origin, `HW_ELEMENT=n` the element, 1-6);
//! `HW_VIEW=indoor HW_PLACE=<Type|Browse|Cook|...>` looks at someone doing that in the nearest
//! building of halls that has a place for it;
//! `HW_VIEW=stoop` looks at the tallest stairs up to a street door near the start (`HW_DOOR_SKIP=n`: the n-th),
//! `HW_VIEW=powers` opens the powers window, `HW_VIEW=origin` shows a new
//! hero's origin card.
//! `HW_VIEW=fight` starts in front of the minions, `HW_AUTOFIGHT=1` (or a list of power codes)
//! fights them on its own (both for screenshots);
//! `HW_SMASH=<frames>` blasts the building `HW_SMASH_AT` metres (4) in front
//! of the camera that many frames in;
//! `HW_WRECK=<frames>` wrecks the cars near the camera that many frames in;
//! `HW_HEAVE=<frames>` has the hero lift the nearest parked car then
//! (`HW_HEAVE_WHAT=post`: a lamp post) and `HW_HEAVE_THROW=<frames>` later
//! throw it the way the camera looks; `HW_FELL=<frames>` fells the water
//! tower nearest the camera (`HW_VIEW=prop HW_PROP=WaterTower
//! HW_PROP_DIST=34 HW_PROP_PITCH=10` looks at one);
//! `HW_VIEW=riders` looks in at the driver of the nearest car
//! (`HW_RIDER=cruiser|bubble|hover|taxi` picks the kind, `HW_RIDER_CAM=front`
//! looks in through the windscreen);
//! `HW_TAXI=<stand>` hails a taxi at the start and `HW_TAXI_SECS=<s>` runs
//! the world on that far (screenshots of a ride);
//! `HW_WAIT_PEOPLE=1` waits at the start until every character is built
//! (for screenshots); `HW_PACKS` points at the Actors packs (default
//! `assets/packs`, fetched by `scripts/fetch-packs`);
//! Ctrl+Shift+F12 opens the debug menu (`debugmenu.rs`; `HW_DEBUG=<tab>`
//! opens it at start);
//! `ENGINE_ZFIGHT=1` marks z-fighting with magenta posts (the `zfight` tool
//! checks a whole city without the game).
//! Stutters are written to `logs/hitches.log` (see `hitch.rs`; `HW_HITCH_LOG`,
//! `HW_HITCH_MS`); `HW_AT=x,y,z` with `HW_YAW` starts the hero at a spot a
//! report names; `HW_CAM_DIST`, `HW_CAM_PITCH` and `HW_CAM_YAW` set the hero camera.
//! `HW_TRICK=wave` (or another of `tricks::TRICKS`) has a standing sidekick do that trick.

mod session;
mod setup;
mod steps;

use engine::prelude::*;
use glam::{DVec2, DVec3, Vec3};
use hw_client::citybuild::{City, CityBuilds};
use hw_client::citymesh;
use hw_client::crowdview::CrowdView;
use hw_client::damageview::DamageView;
use hw_client::extras::{ExtrasLoad, TownExtras};
use hw_client::fightview::{self, FightView};
use hw_client::heroview::{tipped_origin, HeroAnim};
use hw_client::looks;
use hw_client::people::{self, People, VillainKind, Who};
use hw_client::powersview::{PowerAction, PowersView};
use hw_client::profile::Profile;
use hw_client::robotview::RobotView;
use hw_client::title::{self, Choice, Title};
use hw_client::townmesh::TownView;
use hw_core::Seed;
use hw_sim::collision::{Obstacles, BODY_HEIGHT};
use hw_sim::GeneratedTown;
use session::Session;
use std::collections::{BTreeMap, BTreeSet};

/// Milliseconds per frame for putting town cells, drawn on worker threads,
/// into the world as you move.
/// People indoors are shown within this distance of the camera...
const INDOOR_SHOWN_M: f64 = 70.0;
/// ...and at most this many (the nearest).
const INDOOR_SHOWN_MAX: usize = 120;
/// The tube's folk are shown this far from the camera, this many at most.
const TUBE_FOLK_SHOWN_M: f64 = 90.0;
const TUBE_FOLK_SHOWN_MAX: usize = 48;
const BUILD_BUDGET_MS: f64 = 6.0;
/// Milliseconds per frame for putting cells drawn on worker threads into
/// the world behind the title (and for its props).
const TITLE_BUILD_MS: f64 = 5.0;
/// Milliseconds per frame for putting the town's extras into the world.
const EXTRAS_MS: f64 = 4.0;
/// The hour the game is played at: mid-afternoon, a sun low enough to
/// model the facades and throw long shadows (the title is at golden hour).
const GAME_HOUR: f32 = hw_sim::clock::START_HOUR as f32;

/// `HW_HOUR` (0 to 24, e.g. 22 for night): the hour stands still there
/// (for screenshots).
fn fixed_hour() -> Option<f32> {
    static HOUR: std::sync::OnceLock<Option<f32>> = std::sync::OnceLock::new();
    *HOUR.get_or_init(|| {
        hw_core::switch::number::<f32>("HW_HOUR").filter(|h| (0.0..=24.0).contains(h))
    })
}

/// Hours the debug menu moved the clock by (f32 bits).
/// With `--features heapwatch` the game counts and samples its own heap (see
/// `heapwatch.rs`); without it the system allocator stays.
#[cfg(feature = "heapwatch")]
#[global_allocator]
static HEAP: hw_client::heapwatch::Watch = hw_client::heapwatch::Watch;

static HOUR_SHIFT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
/// The hour last shown (f32 bits; `u32::MAX`: none yet).
static HOUR_NOW: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(u32::MAX);

fn hour_shift() -> f32 {
    f32::from_bits(HOUR_SHIFT.load(std::sync::atomic::Ordering::Relaxed))
}

/// The hour of day now: the last one [`hour_now`] worked out, or the
/// start (`HW_HOUR` or [`GAME_HOUR`]) before the first frame.
fn game_hour() -> f32 {
    match HOUR_NOW.load(std::sync::atomic::Ordering::Relaxed) {
        u32::MAX => (fixed_hour().unwrap_or(GAME_HOUR) + hour_shift()).rem_euclid(24.0),
        bits => f32::from_bits(bits),
    }
}

/// The hour after `seconds` of game clock: the day runs (see
/// `hw_sim::clock`) unless `HW_HOUR` holds it; the debug menu shifts it.
fn hour_now(seconds: f64) -> f32 {
    let base = fixed_hour().unwrap_or_else(|| hw_sim::clock::hour_at(seconds) as f32);
    let h = (base + hour_shift()).rem_euclid(24.0);
    HOUR_NOW.store(h.to_bits(), std::sync::atomic::Ordering::Relaxed);
    h
}

/// Moves the clock so that it reads `h` now, and runs on from there.
fn set_game_hour(h: f32) {
    use std::sync::atomic::Ordering;
    let shift = hour_shift() + h - game_hour();
    HOUR_SHIFT.store(shift.rem_euclid(24.0).to_bits(), Ordering::Relaxed);
    HOUR_NOW.store(h.to_bits(), Ordering::Relaxed);
}
/// Seconds of the power pose our hero strikes on a level up.
const POWER_POSE_SECONDS: f32 = 2.6;
/// Cells within this distance of the cut focus are redrawn when it changes.
const CUT_REACH: f64 = hw_client::townmesh::CUT_RADIUS + 120.0;

/// The camera that follows the hero: orbit angles and distance.
struct HeroCamera {
    yaw: f32,
    pitch: f32,
    distance: f32,
    /// Degrees per pixel of mouse, and -1 for inverted up and down.
    look: (f32, f32),
    /// The boom as drawn, kept out of walls (see `camclip`).
    boom: hw_client::camclip::Boom,
    /// The yaw the camera looked with last frame (degrees): `yaw`, or
    /// turned when looking from beyond a portal.
    view_yaw: f32,
}

impl HeroCamera {
    const MAX_DISTANCE: f32 = 14.0;
    /// Metres of zoom per point the wheel scrolls (a notch is about 50).
    const ZOOM_PER_POINT: f32 = 0.02;

    /// `open_above`: height above which nothing is drawn (the hero's floor
    /// ceiling when inside a building), so the camera may go there.
    fn update(
        &mut self,
        world: &mut World,
        frame: &Frame,
        target: Vec3,
        solids: &Obstacles,
        open_above: Option<f64>,
        gates: &[hw_sim::gates::Pair],
    ) {
        let input = &frame.input;
        if input.mouse_down(MouseButton::Right) || world.pointer_lock() {
            let (yaw, pitch) = input.look_delta(self.look.0);
            self.yaw = (self.yaw + yaw).rem_euclid(360.0);
            self.pitch = (self.pitch + pitch * self.look.1).clamp(-80.0, 80.0);
        }
        // The mouse wheel zooms (not while it scrolls a window).
        let ctx = frame.ui.ctx();
        if !ctx.is_pointer_over_area() {
            let wheel = ctx.input(|i| i.smooth_scroll_delta.y);
            self.distance =
                (self.distance - wheel * Self::ZOOM_PER_POINT).clamp(0.0, Self::MAX_DISTANCE);
        }
        use hw_client::camclip;
        let head = target + Vec3::Y * (BODY_HEIGHT as f32 - 0.15);
        let dir = Camera::direction(self.yaw, self.pitch);
        // Short of walls between the camera and the hero, near plane included.
        let clear = camclip::clear_length(solids, head, dir, self.distance, open_above);
        let length = self.boom.follow(clear, frame.dt);
        let eye = camclip::eye(head, dir, length);
        // A boom reaching back through a portal looks from beyond its twin,
        // so the hero just through never vanishes behind the rift.
        if let Some((eye, turn)) = hw_client::gateview::eye_through(gates, head, eye) {
            self.view_yaw = self.yaw + turn;
            world.look_first_person(eye, self.view_yaw, self.pitch);
            return;
        }
        self.view_yaw = self.yaw;
        world.look_first_person(eye, self.yaw, self.pitch);
    }
}

/// `HW_PORTAL=1`: the portal power on its own, for screenshots. Half a
/// second in the hero marks home behind it (facing back the way the
/// camera looks from); walks on `HW_PORTAL_WALK` seconds (1.2); opens a
/// portal ahead (seen through: the street behind, out of home); and walks
/// through it. With `HW_PORTAL_SHOT=<dir>`
/// it saves `open.png` (the portal open, seen through) and `through.png`
/// (just out at home), then quits.
#[derive(Default)]
struct PortalScript {
    /// Frame times (s, count) standing before the portal opens and
    /// standing looking at it open: printed at the end.
    before: (f32, u32),
    open: (f32, u32),
    told: bool,
    last: Option<std::time::Instant>,
    /// Aim behind the hero this frame (marking home).
    back: bool,
    clock: f32,
    stage: u8,
    shots: u8,
}

impl PortalScript {
    fn walk_secs() -> f32 {
        hw_core::switch::number("HW_PORTAL_WALK").unwrap_or(1.2)
    }

    fn walking(&self) -> bool {
        let w = Self::walk_secs();
        (1.0..1.0 + w).contains(&self.clock) || (w + 6.0..w + 7.6).contains(&self.clock)
    }

    /// The power to press now.
    fn press(&mut self) -> Option<hw_net::PowerId> {
        let w = Self::walk_secs();
        match self.stage {
            0 if self.clock >= 0.5 => {
                self.stage = 1;
                self.back = true;
                Some(hw_net::PowerId::GATE_MARK)
            }
            1 if self.clock >= w + 1.8 => {
                self.stage = 2;
                Some(hw_net::PowerId::GATE_OPEN)
            }
            _ => None,
        }
    }

    /// `HW_PORTAL_ORBIT=<degrees>`: while the portal stands open, the
    /// camera swings that far round the hero and pulls back (to see it
    /// from behind).
    fn orbit(&self) -> Option<f32> {
        let w = Self::walk_secs();
        let deg = hw_core::switch::number("HW_PORTAL_ORBIT")?;
        (w + 4.0..w + 5.8).contains(&self.clock).then_some(deg)
    }

    /// A screenshot to take now: `open.png` (open, seen through),
    /// `orbit.png` (with `HW_PORTAL_ORBIT`), `walking.png` (walking up to
    /// it) and `through.png` (just out at home).
    fn shot(&mut self) -> Option<std::path::PathBuf> {
        let dir = std::path::PathBuf::from(hw_core::switch::text("HW_PORTAL_SHOT")?);
        let w = Self::walk_secs();
        const SHOTS: [(f32, &str); 4] = [
            (3.8, "open.png"),
            (5.6, "orbit.png"),
            (6.35, "walking.png"),
            (9.5, "through.png"),
        ];
        let &(at, name) = SHOTS.get(self.shots as usize)?;
        if self.clock < w + at {
            return None;
        }
        self.shots += 1;
        if name == "orbit.png" && !hw_core::switch::set("HW_PORTAL_ORBIT") {
            return None;
        }
        Some(dir.join(name))
    }

    /// Counts a frame's time in the window it falls in (printed once both
    /// are over).
    fn time_frame(&mut self, _dt: f32) {
        // Wall-clock time: the frame's dt is capped (slow software GPUs).
        let now = std::time::Instant::now();
        let dt = self.last.map_or(0.0, |l| (now - l).as_secs_f32());
        self.last = Some(now);
        let w = Self::walk_secs();
        let c = self.clock;
        if !self.told && c >= w + 5.9 {
            self.told = true;
            let ms = |s: (f32, u32)| s.0 * 1000.0 / s.1.max(1) as f32;
            println!(
                "portal frame time: {:.1} ms before it opens, {:.1} ms with it open",
                ms(self.before),
                ms(self.open)
            );
        }
        let slot = if (w + 1.0..w + 1.8).contains(&c) {
            &mut self.before
        } else if (w + 3.7..w + 5.9).contains(&c) {
            &mut self.open
        } else {
            return;
        };
        slot.0 += dt;
        slot.1 += 1;
    }

    fn done(&self) -> bool {
        self.clock > Self::walk_secs() + 10.5
    }
}

/// Is a text field taking the keys (so letters are not game keys)?
fn on_ui_keys(frame: &Frame) -> bool {
    frame.ui.ctx().wants_keyboard_input()
}

/// Where an autorunning hero goes: ahead, plus any step aside (A/D) from
/// the keys, `keys` being the keys' direction on the ground.
fn autorun_dir(keys: Vec3, ahead: Vec3) -> Vec3 {
    let aside = keys - ahead * keys.dot(ahead);
    (ahead + aside).normalize_or_zero()
}

/// The saves below only queue the change: a saving thread writes it (see
/// `heroslots`), so none of them can hitch a frame.
///
/// Keeps the hero's looks in the played hero's slot on this PC.
fn save_look(look: &actors_generator::CharacterConfig) {
    Profile::update(|p| p.look = Some(look.clone()));
}

/// Keeps the hero file in the profile on this PC.
///
/// Lifetime karma only ever grows, so a sheet with less than the file has
/// (a default sheet that arrived before the host had ours) never replaces it.
fn save_hero(hero: Option<hw_net::Sheet>) {
    Profile::update(|p| {
        let kept = p.hero.as_ref().map_or(0, |h| h.lifetime);
        match &hero {
            Some(h) if h.lifetime < kept => eprintln!(
                "Not saving a hero with less karma ({}) than the file has ({kept})",
                h.lifetime
            ),
            _ => p.hero = hero,
        }
    });
}

/// Keeps the cabinet of closed cases in the profile on this PC.
fn save_cabinet(cabinet: &[hw_client::missionview::Filed]) {
    Profile::update(|p| p.cabinet = cabinet.to_vec());
}

/// Keeps the hero's press cuttings in the profile on this PC.
fn save_cuttings(cuttings: &[hw_client::headlines::Edition]) {
    Profile::update(|p| p.cuttings = cuttings.to_vec());
}

/// Keeps the trophies of the hero's base in the profile on this PC.
fn save_trophies(shelf: &hw_client::trophies::Shelf) {
    Profile::update(|p| p.trophies = shelf.clone());
}

/// Keeps the power tray in the profile on this PC.
fn save_tray(tray: &hw_client::tray::Tray) {
    Profile::update(|p| p.tray = tray.clone());
}

/// Who the server sends in a frame of play.
struct Present {
    /// Everyone: heroes, villains, taxis, capsules, things torn loose.
    heroes: Vec<hw_net::EntityState>,
    /// Which of them is our hero, once the host has said so.
    mine: Option<hw_core::NetId>,
    /// The other heroes of the session, with their names.
    mates: Vec<hw_client::minimap::Mate>,
}

/// When and from where a frame of play is seen, before its camera moves.
#[derive(Clone, Copy)]
struct Moment {
    /// The hour of the day.
    hour: f32,
    /// No hero yet: one is being made.
    creating: bool,
    /// The game's time in seconds, and how much of it this frame took.
    game_time: f64,
    dt: f64,
    /// The camera's eye, and the same on the ground plan.
    eye: Vec3,
    eye2: DVec2,
}

/// Everything the game remembers from frame to frame.
struct Game {
    view: String,
    profile: Profile,
    quality_log: hw_client::diag::QualityLog,
    name: String,
    auto_walk: bool,
    /// `HW_PORTAL=1` (screenshots): the hero marks a portal home, walks on,
    /// opens a portal and walks through it (see `PortalScript`).
    portal_script: Option<PortalScript>,
    /// R: the hero runs on by itself until S or R.
    autorun: bool,
    auto_fight: bool,
    carry_all: bool,
    /// `HW_CLING=<element 1-6>`: that element clings to every villain, so
    /// our hero's blows set combos off (screenshots).
    cling_all: Option<u8>,
    show_combo: Option<u8>,
    swap_demo: bool,
    /// `HW_AUTOFIGHT=17,20` uses those powers in turn (codes, see `Power`;
    /// `1` alone keeps the usual round of every power).
    auto_turn: Vec<u8>,
    /// When the program started.
    t0: std::time::Instant,
    /// Cities planned behind the title (see `citybuild.rs`).
    builds: CityBuilds,
    /// A big city takes a while: the title opens at once on a hamlet behind
    /// its cover while the real one is planned on a worker.
    stand_in: bool,
    generated: GeneratedTown,
    session: Option<Session>,
    world_people: f64,
    world_seed: u64,
    solids: std::sync::Arc<Obstacles>,
    traffic: hw_sim::traffic::Traffic,
    /// The airships a joined player's hero bumps into (the host sets its own).
    airships: hw_sim::airships::Airships,
    citizens: std::sync::Arc<hw_sim::citizens::Citizens>,
    /// Street performers, odd folk and night life round the camera.
    street: hw_client::streetview::StreetView,
    /// `HW_VIEW=act`: where the act it looks at plays.
    act_spot: Option<(Vec3, DVec2)>,
    act_try: u64,
    /// `HW_SPEECH=1`: speech bubbles round the hero to look at.
    speech_demo: bool,
    speech_demo_at: Option<Vec3>,
    /// `HW_VIEW=crime`: the crime it looks at (where, the way to look from)
    /// and tries; `HW_VIEW=getaway`: where crooks are making off.
    crime_spot: Option<(Vec3, Vec3, f64)>,
    crime_try: u64,
    getaway_at: Option<Vec3>,
    /// `HW_VIEW=act` jumps the street acts' clock on (`HW_ACT_SKIP` seconds,
    /// 150 by default: the middle of a two-hour slot) so acts are set up
    /// in the first frames; play leaves it at 0.
    act_skip: f64,
    /// Taxi stands of the town, the "Where to?" list (G), and where we asked to go.
    stands: Vec<hw_sim::taxi::Stand>,
    taxi_menu: bool,
    taxi_dest: Option<usize>,
    taxi_seen: bool,
    /// The Aether Tube's "Where to?" list (T, in a station), and where we
    /// asked to go.
    tube_menu: Option<(usize, Vec<usize>)>,
    tube_dest: Option<usize>,
    tube_seen: bool,
    /// HW_TAXI=<stand> hails a taxi at the start and HW_TAXI_SECS runs the
    /// world on that far (for screenshots of a ride).
    taxi_demo: Option<(usize, u64)>,
    traffic_view: hw_client::trafficview::TrafficView,
    riders: hw_client::riderview::RiderView,
    bus_folk: hw_client::busview::BusView,
    /// Hero taxis this frame, for their cabbies.
    cabs: Vec<hw_sim::traffic::Vehicle>,
    /// The square with people and traffic follows the heroes: when the
    /// server moves it, the next one is made on a worker thread, and the
    /// traffic news for it waits until it is in.
    area_job: Option<std::sync::mpsc::Receiver<NextArea>>,
    area_held: Vec<hw_net::ToClient>,
    /// Trouble bystanders notice, as the server tells it.
    alarms: hw_sim::alarms::Alarms,
    /// HW_WRECK=<frames>: that many frames in, the cars near the camera are
    /// wrecked (for screenshots).
    wreck_demo: Option<u64>,
    /// HW_SMASH=<frames>: that many frames in, a blast `HW_SMASH_AT` metres
    /// (4) in front of the camera breaks what stands there (for screenshots).
    smash_demo: Option<u64>,
    /// HW_HEAVE=<frames>: that many frames in, the hero lifts the nearest
    /// parked car (`HW_HEAVE_WHAT=post`: the nearest lamp post), and
    /// HW_HEAVE_THROW=<frames> after that throws it the way the camera looks
    /// (for screenshots; see `hw_sim::heave`).
    heave_demo: Option<u64>,
    heave_throw: Option<u64>,
    fell_demo: Option<u64>,
    /// People from Actors, built on a worker thread from the packs.
    actors: Option<People>,
    models: BTreeMap<Who, std::sync::Arc<engine::AnimatedModel>>,
    model_morphs: BTreeMap<Who, Vec<(String, f32)>>,
    asked: BTreeSet<Who>,
    /// Our hero's looks (None until made, or dressed by name once the hero
    /// catalog is in), the catalog, and whether the others have them yet.
    my_look: Option<actors_generator::CharacterConfig>,
    my_metahuman: Option<hw_client::metahuman::MetaHumanLook>,
    hero_catalog: Option<actors_generator::CharacterCatalog>,
    look_sent: bool,
    /// Which model each hero was drawn with (a look can arrive later).
    hero_who: BTreeMap<hw_core::NetId, Who>,
    /// Characters built while the title showed, for when the game starts.
    held: Vec<hw_client::people::Built>,
    /// The fight: targets, effects, the screen.
    fight: FightView,
    team: hw_client::team::Team,
    robots: RobotView,
    safes: hw_client::safeview::SafeView,
    police_view: hw_client::policeview::PoliceView,
    getaways: hw_client::getawayview::GetawayView,
    safe_shown: bool,
    radio: hw_client::radioview::Radio,
    /// The police visor: marks the radio's calls in front of the hero's eyes.
    visor: hw_client::visor::Visor,
    /// `HW_HOLD=1` (screenshots): the help key is held down all along.
    hold_help: bool,
    signal: hw_client::dispatchview::Signal,
    /// City events: the mothership, the borer, the sirens and the star shells.
    city_events: hw_client::eventview::EventView,
    story: hw_client::storyview::StoryView,
    cases: hw_client::missionview::MissionView,
    cabinet_saved: Vec<hw_client::missionview::Filed>,
    /// Fame: the townsfolk who stop for our hero, the fans in their colours
    /// and the paper. The press cuttings live in the hero's file.
    fame: hw_client::fameview::FameView,
    /// The hero's nemesis: their voice on the radio, their name, the feud's
    /// turns for the paper. `HW_NEMESIS=<gang 0-3>[,<times beaten>]` makes
    /// one who strikes at once and `HW_NEMESIS_UI=1` shows the radio and
    /// the name card (screenshots).
    nemesis: hw_client::nemesisview::NemesisView,
    force_nemesis: Option<(u8, u8)>,
    demo_nemesis: bool,
    cuttings_saved: Vec<hw_client::headlines::Edition>,
    /// The hero's base: the trophies under its glass bells live in the
    /// hero's file. `HW_TROPHIES=all|<n>` fills the first n plinths (16
    /// with `all`) for screenshots, and is never saved.
    base: hw_client::baseview::BaseView,
    demo_trophies: Option<usize>,
    trophies_saved: hw_client::trophies::Shelf,
    base_sited: bool,
    demo_headline: bool,
    /// Where our hero stood last frame (the news comes before the heroes).
    fame_hero: Option<Vec3>,
    case_file: hw_client::casefile::CaseFile,
    /// The chat window (bottom left): what is said near the hero.
    chat: hw_client::chat::ChatLog,
    /// Team voice: push-to-talk. The microphone is only opened while someone
    /// else is in the session (and voice is on).
    voice_profile: hw_client::voice::VoiceProfile,
    voice: Option<(hw_net::VoiceBox, hw_client::voice::Voice)>,
    voice_ui: hw_client::voice::VoiceUi,
    /// The pointer was locked when the chat line opened: lock it again after.
    chat_relock: bool,
    /// The window was out of focus: the click that brings it back is not a punch.
    focus_click: bool,
    /// Always-on mouselook: when the pointer is pinned and when it is freed.
    mouselook: hw_client::mouselook::Mouselook,
    /// What was drawn last frame (for targeting), and a power key pressed
    /// but not yet sent with a tick.
    drawn: Vec<hw_net::EntityState>,
    pending_power: u8,
    /// The left button went down on a villain out of punching reach (it
    /// picked it): no punching until it is let go.
    click_picked: bool,
    /// Karma, levels and powers: the hero file from this PC (None until a new
    /// hero picks an origin), the sheet as the host last confirmed it, and
    /// the powers window.
    powers: PowersView,
    /// Until when our hero strikes the level-up power pose.
    power_pose_until: f32,
    /// The hand goes to the temple to switch the police visor until then.
    visor_tap_until: f32,
    /// The police computer (Y, or the monitor in the HUD), and a visor
    /// switch asked of it.
    police: hw_client::police::Police,
    visor_asked: bool,
    hero_file: Option<hw_net::Sheet>,
    /// HW_LEVEL=n starts a hero at level n with karma to spend (for trying
    /// powers out); it is not saved.
    cheat_level: Option<u8>,
    /// HW_STORY=n starts with n chapters of the Doctor's story done
    /// (HW_BRIEFED=1: briefed on the next); not saved either.
    cheat_story: Option<u8>,
    my_sheet: hw_net::Sheet,
    /// Our file went to the host; the host confirmed it (from then on its
    /// sheets are saved).
    sheet_sent: bool,
    sheet_synced: bool,
    sheet_saved_at: f32,
    sheet_dirty: bool,
    /// Characters a ragdoll moved, and how far from where the server has
    /// them when they got up (faded out).
    settle: BTreeMap<hw_core::NetId, (Vec3, bool)>,
    crowd: CrowdView,
    sweepers: hw_client::sweeperview::SweeperView,
    /// The town's animals (`HW_CRITTERS=0` leaves them out, to measure without).
    critters: hw_client::critterview::CritterView,
    cats: hw_client::catview::CatView,
    critters_on: bool,
    ambient_critters: Option<engine::critters::Critters>,
    anims: BTreeMap<hw_core::NetId, HeroAnim>,
    /// Sidekicks' little tricks while their heroes stand about.
    tricks: BTreeMap<hw_core::NetId, hw_client::tricks::Tricks>,
    force_trick: Option<&'static str>,
    town: TownView,
    /// Doors near the camera, swinging as the server opens and shuts them.
    door_view: hw_client::doorview::DoorView,
    /// The minimap (N) and the town's sounds and music.
    minimap: hw_client::minimap::Minimap,
    /// The town map (M).
    town_map: hw_client::townmap::TownMap,
    sounds: hw_client::soundscape::Soundscape,
    hero_was: Option<(Vec3, f32)>,
    hero_speed: f32,
    spawn: DVec2,
    /// `HW_BENCH=street|flight`: a measured run along the main roads (see `bench.rs`).
    bench: Option<hw_client::bench::Bench>,
    /// `HW_HEAP_AT=60,300`: who holds the heap at those game times (a build
    /// with the heap watch only, see `heapwatch.rs`).
    heap_times: Vec<f32>,
    /// Occlusion culling over the measured part: frames, meshes tested, hidden.
    bench_occlusion: (u64, u64, u64),
    fly: FlyCamera,
    flying: bool,
    menu: hw_client::settings::GameMenu,
    /// The comic look for the game's windows and HUD, set on the first
    /// frame of play (the title keeps its own).
    ui_styled: bool,
    still_ui: bool,
    /// The debug menu (Ctrl+Shift+F12). A hero it changed (or one from
    /// HW_LEVEL) is not saved; weak points of the colossus it broke.
    debug: hw_client::debugmenu::DebugMenu,
    cheated: bool,
    colossus_breaks: u8,
    /// The world the crash reporter last noted.
    crash_noted: Option<u64>,
    hero_cam: HeroCamera,
    /// Each hero's entity, and whether it is the Actors character yet.
    hero_entities: BTreeMap<hw_core::NetId, (engine::EntityId, bool)>,
    /// Every kind of street prop, in the order the server numbers them.
    prop_kinds: Vec<hw_gen::urban::props::PropKind>,
    /// Taxi canopies: the hinged part, and how far open (0 shut, 1 up).
    canopies: BTreeMap<hw_core::NetId, (engine::EntityId, f32)>,
    tick_clock: hw_sim::hostthread::TickClock,
    /// The hero's flight toggle (V); sent with every input.
    hero_flies: bool,
    /// HW_WHATS_NEW=1 opens the list at start (for screenshots).
    whats_new: bool,
    /// A warning about a graphics driver known to draw wrongly, until closed.
    driver_note: bool,
    /// A reflection probe over the street around the camera, moved along in
    /// steps, so chrome and glass reflect the buildings around them.
    street_probe: Option<(engine::reflections::ReflectionProbeId, (i32, i32))>,
    /// The title screen, while it shows; a town being generated for another
    /// world (a new hero's, or a friend's); a joined session waiting for it.
    /// The title shows the city we start in (`HW_SEED`, `HW_POP` too).
    title_screen: Option<hw_client::title::Title>,
    waiting: Option<Waiting>,
    /// Props and landmarks of the current town.
    extras: TownExtras,
    /// Behind the title the props, trees and ground come in once the logo
    /// has landed (they take a moment), not on the first frame.
    extras_loaded: bool,
    extras_load: Option<ExtrasLoad>,
    /// From the title down to the hero: waits for the hero's surroundings,
    /// then flies an arc (see `startflight.rs`).
    swoop: Option<hw_client::startflight::StartFlight>,
    flight_frames: u32,
    music_fade_at: Option<f32>,
    /// Broken buildings, once a game is on.
    damage: Option<DamageView>,
    shooting: bool,
    /// Dedicated-thread loading screen state:
    /// `direct_load`: 0 = done, 1 = build town, 2 = spawn extras (direct launch without title).
    /// `swap_loading`: true while waiting for a post-Play/Join city swap off the title.
    direct_load: u8,
    swap_loading: bool,
    hitch_noted: f32,
    /// `HW_AT=x,y,z` (and `HW_YAW`): the hero starts there, as a hitch
    /// report's `repro` line gives it.
    start_at: Option<DVec3>,
    /// `HW_HUD=0`: no HUD, menus or labels on screen (clean shots for the
    /// website and the press; the game runs as usual underneath).
    hide_hud: bool,
}

/// A whole number from a switch of the environment.
fn env_num(name: &str) -> Option<u64> {
    hw_core::switch::number::<u64>(name)
}

/// A file error as an error of Engine's.
fn io(e: std::io::Error) -> EngineError {
    EngineError::InvalidValue(e.to_string())
}

fn main() -> EngineResult<()> {
    // A crash leaves a report beside the profile (see `crash.rs`).
    hw_client::crash::install();
    // A switch that is set and that nothing reads is a typo or one that has gone.
    for (name, nearest) in hw_core::switch::unknown() {
        eprintln!("{name} is set, but no such switch is read. Nearest: {nearest}");
    }
    let view = hw_core::switch::text("HW_VIEW").unwrap_or_else(|| "hero".into());
    let profile = Profile::load();
    hw_client::diag::load_env_file();
    let quality_log = hw_client::diag::QualityLog::open();
    let title_mode = !hw_core::switch::is("HW_TITLE", "0")
        && (view == "title"
            || (!hw_core::switch::set("HW_VIEW")
                && !hw_core::switch::set("HW_JOIN")
                && !hw_core::switch::set("HW_AT")
                && !hw_core::switch::set("HW_BENCH")
                && !hw_core::switch::set("HW_HOST")));
    let name = hw_core::switch::text("HW_NAME").unwrap_or_else(|| profile.name.clone());
    let auto_walk = hw_core::switch::set("HW_WALK");
    let portal_script = hw_core::switch::set("HW_PORTAL").then(PortalScript::default);
    let autorun = false;
    let auto_fight = hw_core::switch::set("HW_AUTOFIGHT");
    let carry_all = hw_core::switch::set("HW_CARRY");
    let cling_all: Option<u8> = hw_core::switch::number("HW_CLING");
    let show_combo: Option<u8> = hw_core::switch::number("HW_COMBO_SHOW");
    let swap_demo = hw_core::switch::set("HW_SWAP");
    let auto_turn: Vec<u8> = hw_core::switch::text("HW_AUTOFIGHT")
        .unwrap_or_default()
        .split(',')
        .filter_map(|c| c.trim().parse().ok())
        .filter(|&c| c > 1)
        .collect();

    let t0 = std::time::Instant::now();
    // A joining player learns the world seed from the host first.
    // On the title there is no session yet: the player starts one there.
    let people = env_num("HW_POP")
        .map(|p| p as f64)
        .unwrap_or(profile.people);
    let mut builds = CityBuilds::default();
    let mut stand_in = false;
    let (mut session, generated, world_seed, world_people) = match hw_core::switch::text("HW_JOIN")
    {
        Some(addr) if !title_mode => {
            let (mut session, seed, people) = Session::join(&addr, &name).map_err(io)?;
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
                stand_in = true;
                (None, generated, seed.0, small)
            } else {
                let generated = GeneratedTown::generate_on_planet(seed, people);
                let open = hw_core::switch::set("HW_HOST");
                let session = if title_mode {
                    None
                } else {
                    Some(
                        Session::single(seed, &generated, &name, open, profile.karma_rate)
                            .map_err(io)?,
                    )
                };
                (session, generated, seed.0, people)
            }
        }
    };
    let solids = generated.obstacles.clone();
    let traffic = hw_sim::traffic::Traffic::new(generated.area.clone());
    let airships = hw_sim::airships::Airships::new(&generated.world);
    let citizens = std::sync::Arc::new(hw_sim::citizens::Citizens::new(
        generated.area.clone(),
        traffic.signals(),
    ));
    let street = hw_client::streetview::StreetView::new(generated.area.clone());
    let act_spot: Option<(Vec3, DVec2)> = None;
    let act_try = 0u64;
    let speech_demo = hw_core::switch::is("HW_SPEECH", "1");
    let speech_demo_at: Option<Vec3> = None;
    let crime_spot: Option<(Vec3, Vec3, f64)> = None;
    let crime_try = 0u64;
    let getaway_at: Option<Vec3> = None;
    let act_skip = if view == "act" {
        env_num("HW_ACT_SKIP").unwrap_or(150) as f64
    } else {
        0.0
    };
    citizens.set_hour(game_hour() as f64);
    let stands = hw_sim::taxi::stands(&generated.area);
    let taxi_menu = false;
    let taxi_dest: Option<usize> = None;
    let taxi_seen = false;
    let tube_menu: Option<(usize, Vec<usize>)> = None;
    let tube_dest: Option<usize> = None;
    let tube_seen = false;
    let taxi_demo = env_num("HW_TAXI").map(|d| (d as usize, env_num("HW_TAXI_SECS").unwrap_or(0)));
    let traffic_view = hw_client::trafficview::TrafficView::new();
    let riders = hw_client::riderview::RiderView::new();
    let bus_folk = hw_client::busview::BusView::new();
    let cabs: Vec<hw_sim::traffic::Vehicle> = Vec::new();
    let area_job: Option<std::sync::mpsc::Receiver<NextArea>> = None;
    let area_held: Vec<hw_net::ToClient> = Vec::new();
    let alarms = hw_sim::alarms::Alarms::default();
    let wreck_demo = env_num("HW_WRECK");
    let smash_demo = env_num("HW_SMASH");
    let heave_demo = env_num("HW_HEAVE");
    let heave_throw = env_num("HW_HEAVE_THROW");
    let fell_demo = env_num("HW_FELL");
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
                None => p.request(Who::Hero(name.clone()), 0),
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
    let models: BTreeMap<Who, std::sync::Arc<AnimatedModel>> = BTreeMap::new();
    let model_morphs: BTreeMap<Who, Vec<(String, f32)>> = BTreeMap::new();
    let mut asked: BTreeSet<Who> = [match &profile.look {
        Some(l) => Who::Look(looks::key_with(l, profile.metahuman.as_ref())),
        None => Who::Hero(name.clone()),
    }]
    .into();
    let my_look: Option<actors_generator::CharacterConfig> = profile.look.clone();
    let my_metahuman: Option<hw_client::metahuman::MetaHumanLook> = profile.metahuman.clone();
    let hero_catalog: Option<actors_generator::CharacterCatalog> = None;
    let look_sent = false;
    let hero_who: BTreeMap<hw_core::NetId, Who> = BTreeMap::new();
    let held: Vec<people::Built> = Vec::new();
    for kind in VillainKind::ALL {
        for look in 0..people::VILLAIN_LOOKS {
            asked.insert(Who::Villain(kind, look));
        }
    }
    // The citizens' looks were asked for above, with the world's seed:
    // never again (a bystander in a crime waits for its look like the rest).
    for look in 0..hw_sim::citizens::LOOKS + hw_sim::citizens::MOLE_LOOKS {
        asked.insert(Who::Citizen(look));
    }
    let fight = FightView::new();
    let team = hw_client::team::Team::default();
    let robots = RobotView::new();
    let safes = hw_client::safeview::SafeView::default();
    let police_view = hw_client::policeview::PoliceView::default();
    let getaways = hw_client::getawayview::GetawayView::default();
    let safe_shown = false;
    let radio = hw_client::radioview::Radio::default();
    let visor = hw_client::visor::Visor::from_env();
    let hold_help = hw_core::switch::set("HW_HOLD");
    let signal = hw_client::dispatchview::Signal::default();
    let city_events = hw_client::eventview::EventView::default();
    let story = hw_client::storyview::StoryView::default();
    let mut cases = hw_client::missionview::MissionView::default();
    // The cabinet of closed cases lives in the profile on this PC.
    cases.filed = profile.cabinet.clone();
    let cabinet_saved = cases.filed.clone();
    let mut fame = hw_client::fameview::FameView::default();
    fame.load(profile.cuttings.clone());
    let nemesis = hw_client::nemesisview::NemesisView::default();
    let force_nemesis: Option<(u8, u8)> = hw_core::switch::text("HW_NEMESIS").map(|v| {
        let mut n = v.split(',').map(|x| x.trim().parse::<u8>().unwrap_or(0));
        (n.next().unwrap_or(0), n.next().unwrap_or(0))
    });
    let demo_nemesis = hw_core::switch::set("HW_NEMESIS_UI");
    let cuttings_saved = fame.cuttings.clone();
    let mut base = hw_client::baseview::BaseView::default();
    base.load(profile.trophies.clone());
    let demo_trophies = hw_core::switch::text("HW_TROPHIES").map(|v| {
        v.parse::<usize>()
            .unwrap_or(hw_client::trophies::Trophy::ALL.len())
    });
    if let Some(n) = demo_trophies {
        base.load(hw_client::trophies::Shelf::sample(n));
        // With `HW_PLINTH=<slot>` that plinth's plate shows too.
        base.demo_plate = hw_core::switch::number("HW_PLINTH");
    }
    let trophies_saved = base.shelf.clone();
    let base_sited = false;
    // `HW_SCRAPBOOK=1` opens the press cuttings at start, `HW_HEADLINE=1`
    // prints a front page (screenshots).
    fame.scrapbook.open = hw_core::switch::set("HW_SCRAPBOOK");
    let demo_headline = hw_core::switch::set("HW_HEADLINE");
    let fame_hero: Option<Vec3> = None;
    let mut case_file = hw_client::casefile::CaseFile::default();
    // `HW_CASEFILE=case|doctor|closed`: the case file open on that tab
    // (screenshots).
    if let Some(tab) = hw_core::switch::text("HW_CASEFILE") {
        case_file.toggle();
        case_file.tab = match tab.as_str() {
            "doctor" => hw_client::casefile::Tab::Doctor,
            "closed" => hw_client::casefile::Tab::Closed,
            _ => hw_client::casefile::Tab::Case,
        };
    }
    let chat = hw_client::chat::ChatLog::new();
    let voice_profile = profile.voice.clone();
    let voice: Option<(hw_net::VoiceBox, hw_client::voice::Voice)> = None;
    let voice_ui = hw_client::voice::VoiceUi::default();
    let chat_relock = false;
    let focus_click = false;
    let mouselook = hw_client::mouselook::Mouselook::default();
    let drawn: Vec<hw_net::EntityState> = Vec::new();
    let pending_power = 0u8;
    let click_picked = false;
    let mut powers = PowersView::new();
    // `HW_POWERS_WINDOW=1` opens the powers window at start (screenshots).
    powers.open = hw_core::switch::set("HW_POWERS_WINDOW");
    // `HW_POWERS_WINDOW=combos`: with its list of combos unfolded.
    powers.combos_open = hw_core::switch::is("HW_POWERS_WINDOW", "combos");
    let power_pose_until = f32::NEG_INFINITY;
    let visor_tap_until = f32::NEG_INFINITY;
    let mut police = hw_client::police::Police::default();
    let visor_asked = false;
    // `HW_POLICE=desktop|crimes`: the police computer open (screenshots).
    match hw_core::switch::text("HW_POLICE").as_deref() {
        Some("desktop") => police.desktop = true,
        Some("crimes") => police.crimes = true,
        _ => {}
    }
    powers.tray = profile.tray.clone();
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
    let my_sheet = hero_file.clone().unwrap_or_else(hw_sim::progress::starter);
    let sheet_sent = false;
    let sheet_synced = false;
    let sheet_saved_at = 0.0f32;
    let sheet_dirty = false;
    if view == "powers" {
        powers.open = true;
    }
    let settle: BTreeMap<hw_core::NetId, (Vec3, bool)> = BTreeMap::new();
    let crowd = CrowdView::new();
    let sweepers = hw_client::sweeperview::SweeperView::new();
    let critters = hw_client::critterview::CritterView::new();
    let cats = hw_client::catview::CatView::new();
    let critters_on = !hw_core::switch::is("HW_CRITTERS", "0");
    let ambient_critters: Option<Critters> = if critters_on {
        Critters::new(CritterSettings::default(), generated.world.seed.0).ok()
    } else {
        None
    };
    let anims: BTreeMap<hw_core::NetId, HeroAnim> = BTreeMap::new();
    let tricks: BTreeMap<hw_core::NetId, hw_client::tricks::Tricks> = BTreeMap::new();
    let force_trick: Option<&'static str> = hw_core::switch::text("HW_TRICK").and_then(|t| {
        hw_client::tricks::TRICKS
            .iter()
            .find(|k| k.0 == t)
            .map(|k| k.0)
    });
    let mut town = TownView::new(generated.world.clone());
    let door_view = hw_client::doorview::DoorView::new();
    let minimap = hw_client::minimap::Minimap::new(generated.world.clone());
    let mut town_map = hw_client::townmap::TownMap::new(generated.world.clone());
    town_map.open = view == "map";
    let sounds = hw_client::soundscape::Soundscape::new();
    let hero_was: Option<(Vec3, f32)> = None;
    let hero_speed = 0.0f32;
    if view == "cutaway" {
        town.cut_on = true;
    }
    if let Some(level) = env_num("HW_CUT_LEVEL") {
        town.cut_level = level as u32;
    }
    println!(
        "HeroWorld {}: a town of {:.0} people, {} buildings around the start, planned in {:.1} s. Right mouse to look, WASD to run, Space to jump, V to fly, Tab for the free camera.",
        hw_core::version(),
        generated.population(),
        generated.area.buildings.len(),
        t0.elapsed().as_secs_f64()
    );
    let (spawn, spawn_dir) = generated.world.spawn_line();
    let bench = hw_client::bench::Bench::from_env(&generated.world, spawn);
    let heap_times = hw_client::heapwatch::asked_times();
    let bench_occlusion = (0u64, 0u64, 0u64);
    let mut hero_cam_yaw = 30.0f32;
    if portal_script.is_some() {
        // Down the street, where there is room for a portal.
        hero_cam_yaw = engine::flat::yaw_of(spawn_dir) as f32;
    }
    let setup::opening::Opening {
        fly,
        flying,
        hero_cam_yaw,
    } = setup::opening::open_view(
        &view,
        (spawn, spawn_dir),
        hero_cam_yaw,
        &generated,
        &mut session,
        &mut town,
    )?;
    let menu = hw_client::settings::GameMenu::new(&profile);
    let ui_styled = false;
    let still_ui = profile.reduced_motion;
    let mut debug = hw_client::debugmenu::DebugMenu::new();
    // `HW_DEBUG=<tab>` opens it at start (screenshots).
    if let Some(tab) = hw_core::switch::text("HW_DEBUG") {
        debug.open_on(&tab);
    }
    let cheated = cheat_level.is_some() || cheat_story.is_some();
    let colossus_breaks = 0u8;
    let crash_noted: Option<u64> = None;
    let mut hero_cam = HeroCamera {
        look: menu.look,
        yaw: hero_cam_yaw,
        pitch: match view.as_str() {
            "inside" => -35.0,
            "sky" | "far" => -22.0,
            _ => -12.0,
        },
        distance: 7.0,
        boom: Default::default(),
        view_yaw: hero_cam_yaw,
    };
    // `HW_CAM_DIST` and `HW_CAM_PITCH` set the hero camera (close-up screenshots),
    // `HW_CAM_TURN` turns it (degrees, to the left).
    let cam_env = |k: &str| hw_core::switch::number::<f32>(k);
    if let Some(t) = cam_env("HW_CAM_TURN") {
        hero_cam.yaw += t;
    }
    if let Some(d) = cam_env("HW_CAM_DIST") {
        hero_cam.distance = d.clamp(0.0, HeroCamera::MAX_DISTANCE);
    }
    if let Some(p) = cam_env("HW_CAM_PITCH") {
        hero_cam.pitch = p.clamp(-80.0, 80.0);
    }
    // `HW_CAM_YAW`: turned round the hero by that many degrees (its face).
    if let Some(y) = cam_env("HW_CAM_YAW") {
        hero_cam.yaw += y;
    }
    let hero_entities: BTreeMap<hw_core::NetId, (EntityId, bool)> = BTreeMap::new();
    let prop_kinds = hw_gen::urban::props::PropKind::all();
    let canopies: BTreeMap<hw_core::NetId, (EntityId, f32)> = BTreeMap::new();
    let tick_clock = hw_sim::hostthread::TickClock::default();
    let hero_flies = hw_core::switch::set("HW_FLY") || view == "sky" || view == "far";

    let whats_new = hw_core::switch::set("HW_WHATS_NEW");
    let driver_note = true;
    let street_probe: Option<(engine::reflections::ReflectionProbeId, (i32, i32))> = None;
    let mut title_screen = title_mode.then(|| {
        Title::new(Profile {
            seed: world_seed,
            people: if stand_in { people } else { world_people },
            ..profile.clone()
        })
    });
    // Closed unexpectedly last time: say where the report is.
    if let Some(report) = hw_client::crash::take_unseen() {
        let line = format!(
            "HeroWorld closed unexpectedly last time. A report is in {}: please send it to Arnd.",
            report.display()
        );
        eprintln!("{line}");
        if let Some(t) = title_screen.as_mut() {
            t.status = Some((line, true));
        }
    }
    hw_client::crash::note("view", &view);
    let waiting: Option<Waiting> = None;
    let extras = TownExtras::default();
    let extras_loaded = false;
    let extras_load: Option<ExtrasLoad> = None;
    let swoop: Option<hw_client::startflight::StartFlight> = None;
    let flight_frames = 0u32;
    let music_fade_at: Option<f32> = None;
    let damage: Option<DamageView> = None;
    let shooting = hw_core::switch::set("ENGINE_SCREENSHOT");
    let direct_load: u8 = 0;
    let swap_loading = false;
    let hitch_noted = f32::NEG_INFINITY;
    let start_at = hw_core::switch::text("HW_AT").and_then(|s| {
        let v: Vec<f64> = s.split(',').filter_map(|p| p.trim().parse().ok()).collect();
        (v.len() == 3).then(|| DVec3::new(v[0], v[1], v[2]))
    });
    hw_client::hitch::install(&[
        ("world", format!("seed {world_seed}, {world_people} people")),
        (
            "settings",
            format!(
                "quality {}, smooth {}, vsync {}, fov {}",
                profile.quality, profile.smooth, profile.vsync, profile.fov
            ),
        ),
        ("start", format!("view {view}, title {title_mode}")),
    ]);
    // Screenshots keep full detail (no frame-rate tuner).
    let mut startup = profile.clone();
    startup.smooth &= !shooting;
    let startup = hw_client::settings::startup(&startup);
    let hide_hud = hw_core::switch::is("HW_HUD", "0");
    // `HW_ARRANGE=1` starts with the screen arrangement showing (screenshots).
    if hw_core::switch::set("HW_ARRANGE") {
        hw_client::layout::set_editing(true);
    }
    let mut game = Game {
        view,
        profile,
        quality_log,
        name,
        auto_walk,
        portal_script,
        autorun,
        auto_fight,
        carry_all,
        cling_all,
        show_combo,
        swap_demo,
        auto_turn,
        t0,
        builds,
        stand_in,
        generated,
        session,
        world_people,
        world_seed,
        solids,
        traffic,
        airships,
        citizens,
        street,
        act_spot,
        act_try,
        speech_demo,
        speech_demo_at,
        crime_spot,
        crime_try,
        getaway_at,
        act_skip,
        stands,
        taxi_menu,
        taxi_dest,
        taxi_seen,
        tube_menu,
        tube_dest,
        tube_seen,
        taxi_demo,
        traffic_view,
        riders,
        bus_folk,
        cabs,
        area_job,
        area_held,
        alarms,
        wreck_demo,
        smash_demo,
        heave_demo,
        heave_throw,
        fell_demo,
        actors,
        models,
        model_morphs,
        asked,
        my_look,
        my_metahuman,
        hero_catalog,
        look_sent,
        hero_who,
        held,
        fight,
        team,
        robots,
        safes,
        police_view,
        getaways,
        safe_shown,
        radio,
        visor,
        hold_help,
        signal,
        city_events,
        story,
        cases,
        cabinet_saved,
        fame,
        nemesis,
        force_nemesis,
        demo_nemesis,
        cuttings_saved,
        base,
        demo_trophies,
        trophies_saved,
        base_sited,
        demo_headline,
        fame_hero,
        case_file,
        chat,
        voice_profile,
        voice,
        voice_ui,
        chat_relock,
        focus_click,
        mouselook,
        drawn,
        pending_power,
        click_picked,
        powers,
        power_pose_until,
        visor_tap_until,
        police,
        visor_asked,
        hero_file,
        cheat_level,
        cheat_story,
        my_sheet,
        sheet_sent,
        sheet_synced,
        sheet_saved_at,
        sheet_dirty,
        settle,
        crowd,
        sweepers,
        critters,
        cats,
        critters_on,
        ambient_critters,
        anims,
        tricks,
        force_trick,
        town,
        door_view,
        minimap,
        town_map,
        sounds,
        hero_was,
        hero_speed,
        spawn,
        bench,
        heap_times,
        bench_occlusion,
        fly,
        flying,
        menu,
        ui_styled,
        still_ui,
        debug,
        cheated,
        colossus_breaks,
        crash_noted,
        hero_cam,
        hero_entities,
        prop_kinds,
        canopies,
        tick_clock,
        hero_flies,
        whats_new,
        driver_note,
        street_probe,
        title_screen,
        waiting,
        extras,
        extras_loaded,
        extras_load,
        swoop,
        flight_frames,
        music_fade_at,
        damage,
        shooting,
        direct_load,
        swap_loading,
        hitch_noted,
        start_at,
        hide_hud,
    };
    let run = Engine::run_with_settings(
        format!("HeroWorld {}", hw_core::version()),
        startup,
        move |world, frame| frame_step(&mut game, world, frame),
    );
    if let Err(e) = &run {
        hw_client::crash::engine_error(e);
    }
    // Whatever the saving thread still holds goes to disk before the end (and
    // before a restart reads it).
    Profile::flush();
    if run.is_ok() && RESTART_AT_TITLE.load(std::sync::atomic::Ordering::SeqCst) {
        restart_at_title();
    }
    if run.is_ok() {
        // Everything is on disk: end now. Returning from `main` would wait
        // for libraries' exit code, which can keep the terminal busy.
        hw_client::heroslots::hard_exit(0);
    }
    run
}

/// One frame of the game.
fn frame_step(game: &mut Game, world: &mut World, frame: &Frame) -> EngineResult<()> {
    // Notices late frames and writes what went on (see `hitch.rs`).
    let _hitch = hw_client::hitch::begin(world, frame.time);
    if game.hide_hud {
        // Every layer egui knows of is moved far off screen.
        use engine::ui::egui::{emath::TSTransform, vec2};
        let ctx = frame.ui.ctx();
        let layers: Vec<_> = ctx.memory(|m| m.layer_ids().collect());
        for l in layers {
            ctx.set_transform_layer(l, TSTransform::from_translation(vec2(1.0e6, 1.0e6)));
        }
    }
    game.quality_log
        .note(world, game.t0.elapsed().as_secs_f32());
    if steps::loading::first_frame(game, world, frame)? {
        return Ok(());
    }
    if steps::loading::direct_loading(game, world)? {
        return Ok(());
    }

    steps::loading::extras_and_packs(game, world)?;
    if game.title_screen.is_some() {
        // The title shows: the frame is its.
        return steps::title::title_frame(game, world, frame);
    }
    hw_client::hitch::mark("menus");
    if !game.ui_styled {
        let ctx = frame.ui.ctx();
        if !ctx.fonts(|f| {
            f.families()
                .contains(&engine::ui::egui::FontFamily::Name("hw-ui".into()))
        }) {
            // Started straight into the street: the fonts arrive
            // with the next frame, the style after them.
            hw_client::title::install_fonts(ctx);
        } else {
            hw_client::uikit::install(ctx);
            hw_client::uikit::set_reduced_motion(ctx, game.still_ui);
            game.ui_styled = true;
        }
    }
    if game.music_fade_at.is_some_and(|at| frame.time > at) {
        // The title theme fades, unless a colossus fight took over.
        if !game.robots.music_on() {
            world.stop_music(8.0);
        }
        game.music_fade_at = None;
    }
    // The session is ours for the frame, so that the game and the session
    // can be handed on side by side.
    let Some(mut session) = game.session.take() else {
        return Ok(());
    };
    let played = play(game, &mut session, world, frame);
    game.session = Some(session);
    played?;
    if game.hide_hud {
        // Painters on their own layers never show up in the layer list
        // above, so everything painted this frame is dropped as well.
        frame.ui.ctx().graphics_mut(|g| *g = Default::default());
    }
    Ok(())
}

/// A frame of play: a session is on (ours, or a friend's we joined).
fn play(
    game: &mut Game,
    session: &mut Session,
    world: &mut World,
    frame: &Frame,
) -> EngineResult<()> {
    steps::menus::menus(game, session, world, frame)?;
    steps::debug::debug_menu(game, session, world, frame)?;
    steps::host::tell_the_host(game, session)?;
    let creating = game.hero_file.is_none();
    let hour = steps::landmarks::day_and_landmarks(game, session, world, frame)?;
    steps::demos::keys_and_demos(game, session, world, frame)?;
    let ride = steps::rides::rides(game, session, world, frame)?;

    let mut hero_input = steps::input::hero_input(game, session, world, frame, creating)?;

    steps::bench::bench_run(game, session, world, frame, &mut hero_input)?;

    steps::ticks::server_ticks(game, session, frame, hero_input)?;
    steps::news::news(game, session, world, frame)?;

    steps::people::people_built(game, world, frame)?;

    let who = steps::heroes::who_is_here(game, session, world, frame)?;
    steps::heroes::draw_heroes(game, session, world, frame, &who)?;
    steps::fight::effects_and_robots(game, session, world, frame, &who)?;
    steps::closeups::villain_closeups(game, session, world, &who)?;
    steps::fight::fight_and_sheet(game, session, world, frame, &who)?;

    // From here on the steps see the frame from one place and time.
    let eye = world.camera().eye();
    let at = Moment {
        hour,
        creating,
        game_time: session.time(game.tick_clock.frac()),
        dt: frame.dt as f64,
        eye,
        eye2: DVec2::new(eye.x as f64, eye.z as f64),
    };
    let (traffic_plan, survey) = steps::crowd::crowd_and_traffic(game, session, world, &who, at)?;
    steps::streetlife::street_life(game, session, world, frame, &who, at)?;
    steps::closeups::street_closeups(game, world, at)?;
    steps::traffic::traffic_and_riders(game, session, world, frame, &who, at, traffic_plan)?;

    let me = steps::camera::camera(game, session, world, frame, &who, at, ride)?;
    steps::hud::hud(game, session, world, frame, &who, at, &survey)?;
    game.drawn = who.heroes;

    steps::hitchnote::note_place(game, session, world, frame, at)?;
    steps::town::town_around(game, world, frame, me)?;
    Ok(())
}

/// Set by the menu button's "Back to the title screen".
static RESTART_AT_TITLE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Starts the game again, as if from the launcher, once this one has
/// released its window, sound, server port and threads (`main` calls it after
/// the engine loop returned). Debug switches that skip the title are dropped.
fn restart_at_title() {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let mut cmd = std::process::Command::new(exe);
    cmd.args(std::env::args_os().skip(1));
    for var in [
        "HW_VIEW", "HW_JOIN", "HW_HOST", "HW_AT", "HW_BENCH", "HW_TITLE", "HW_STORY",
    ] {
        cmd.env_remove(var);
    }
    if let Err(e) = cmd.spawn() {
        eprintln!("could not start the title screen again: {e}");
    }
}

/// Tells the hitch log where the hero and the camera are, and how to
/// start a game right there.
fn note_for_hitches(
    hero: Option<DVec3>,
    eye: Vec3,
    (yaw, pitch): (f32, f32),
    (seed, people): (u64, f64),
    (hour, hero_flies, free_cam): (f32, bool, bool),
) {
    use hw_client::hitch::context;
    let at = hero.unwrap_or(eye.as_dvec3());
    context(
        "where",
        format!(
            "hero {}, camera {:.0}, {:.0}, {:.0} looking {yaw:.0} deg, pitch {pitch:.0}{}{}",
            hero.map_or("-".into(), |p| format!(
                "{:.1}, {:.1}, {:.1}",
                p.x, p.y, p.z
            )),
            eye.x,
            eye.y,
            eye.z,
            if hero_flies { ", flying" } else { "" },
            if free_cam { ", free camera" } else { "" },
        ),
    );
    context("hour", format!("{hour:.2}"));
    context(
        "repro",
        format!(
            "HW_SEED={seed} HW_POP={people} HW_HOUR={hour:.1} HW_AT={:.1},{:.1},{:.1} HW_YAW={yaw:.0}{}",
            at.x,
            at.y,
            at.z,
            if hero_flies { " HW_FLY=1" } else { "" }
        ),
    );
}

/// Someone waiting on the title for another world's town to be generated.
enum Waiting {
    /// A new hero: plays alone once the town is there.
    Single,
    /// Opens the world to friends once the town is there.
    Host,
    /// Joined a friend whose world is not ours yet.
    Joined(Box<Session>),
}

/// The planet's two moons: a big pale one and a small quick one.
fn moons() -> Vec<engine::sky::MoonSpec> {
    use engine::sky::MoonSpec;
    vec![
        MoonSpec::new(1.7, 29.5, 0.5).tilt(14.0).brightness(0.65),
        MoonSpec::new(0.7, 9.0, 0.44).tilt(-26.0).brightness(0.45),
    ]
}

/// "Where to?": the town's taxi stands as buttons. Returns the one picked.
fn taxi_panel(
    ui: &engine::ui::UiFrame,
    open: &mut bool,
    stands: &[hw_sim::taxi::Stand],
) -> Option<usize> {
    use engine::ui::egui;
    if !*open {
        return None;
    }
    let mut picked = None;
    egui::Area::new(egui::Id::new("taxi"))
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .show(ui.ctx(), |ui| {
            hw_client::googie::plate(ui, false, |ui| {
                ui.set_min_width(280.0);
                ui.label(
                    egui::RichText::new("TAXI! Where to?")
                        .color(egui::Color32::from_rgb(255, 214, 70))
                        .strong()
                        .size(20.0),
                );
                ui.add_space(6.0);
                for (i, s) in stands.iter().enumerate() {
                    let b = egui::Button::new(egui::RichText::new(&s.name).size(15.0))
                        .min_size(egui::vec2(260.0, 26.0));
                    if ui.add(b).clicked() {
                        picked = Some(i);
                    }
                }
                ui.add_space(4.0);
                if ui.button("Never mind (G)").clicked() {
                    *open = false;
                }
            });
        });
    if picked.is_some() {
        *open = false;
    }
    picked
}

/// "Aether Tube: where to?": the stations the lines reach from this one.
/// Returns the one picked.
fn tube_panel(
    ui: &engine::ui::UiFrame,
    menu: &mut Option<(usize, Vec<usize>)>,
    net: &hw_gen::urban::deep::TubeNet,
) -> Option<usize> {
    use engine::ui::egui;
    let (from, list) = menu.as_ref()?;
    let mut picked = None;
    let mut close = false;
    egui::Area::new(egui::Id::new("tube"))
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .show(ui.ctx(), |ui| {
            hw_client::googie::plate(ui, true, |ui| {
                ui.set_min_width(300.0);
                ui.label(
                    egui::RichText::new("AETHER TUBE")
                        .color(egui::Color32::from_rgb(232, 196, 96))
                        .strong()
                        .size(20.0),
                );
                ui.label(
                    egui::RichText::new(format!("{}: where to?", net.stations[*from].name))
                        .color(egui::Color32::from_rgb(236, 228, 206))
                        .size(14.0),
                );
                ui.add_space(6.0);
                if list.is_empty() {
                    ui.label("No line runs on from here yet.");
                }
                egui::ScrollArea::vertical()
                    .max_height(360.0)
                    .show(ui, |ui| {
                        for &i in list {
                            let s = &net.stations[i];
                            let d = s.pos.distance(net.stations[*from].pos);
                            let text = format!("{}  ·  {:.1} km", s.name, d / 1000.0);
                            let b = egui::Button::new(egui::RichText::new(text).size(15.0))
                                .min_size(egui::vec2(280.0, 26.0));
                            if ui.add(b).clicked() {
                                picked = Some(i);
                            }
                        }
                    });
                ui.add_space(4.0);
                if ui.button("Never mind (G)").clicked() {
                    close = true;
                }
            });
        });
    if picked.is_some() || close {
        *menu = None;
    }
    picked
}

/// A line at the top in a tube station, and while a capsule comes for you
/// or takes you somewhere.
fn tube_status(
    ui: &engine::ui::UiFrame,
    capsule: bool,
    riding: bool,
    to: Option<&str>,
    in_station: bool,
) {
    use engine::ui::egui;
    let text = match (capsule, riding, to) {
        (true, true, Some(to)) => format!("Aether Tube to {to}  ·  G to get out"),
        (true, true, None) => "In a capsule  ·  G to get out".into(),
        (true, false, _) => "Your capsule is coming: wait here  ·  G sends it away".into(),
        (false, _, _) if in_station => "Aether Tube station  ·  G: where to?".into(),
        _ => return,
    };
    egui::Area::new(egui::Id::new("tube status"))
        // Words only: the pointer over it must not take the keys.
        .interactable(false)
        .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 44.0))
        .show(ui.ctx(), |ui| {
            hw_client::googie::plate(ui, false, |ui| {
                ui.label(
                    egui::RichText::new(text)
                        .color(egui::Color32::from_rgb(232, 196, 96))
                        .size(15.0),
                );
            });
        });
}

/// Down in the tube: which way the nearest way up to the street is, from
/// where the camera looks, and how far.
fn way_up_hint(ui: &engine::ui::UiFrame, eye: Vec3, look: Vec3, to: Option<DVec2>) {
    use engine::ui::egui;
    let Some(to) = to else {
        return;
    };
    let here = DVec2::new(eye.x as f64, eye.z as f64);
    let d = to - here;
    let dist = d.length();
    let fwd = DVec2::new(look.x as f64, look.z as f64).normalize_or(DVec2::Y);
    // Angle from straight ahead, positive to the right: the screen's right
    // is `forward x up` (right-handed, Y up).
    let right = DVec2::new(-fwd.y, fwd.x);
    let (a, r) = (d.dot(fwd), d.dot(right));
    let ang = r.atan2(a).to_degrees();
    let way = if dist < 6.0 {
        "here".to_string()
    } else {
        let w = match ang {
            x if x.abs() <= 30.0 => "ahead",
            x if x.abs() >= 150.0 => "behind",
            x if x > 0.0 => "to the right",
            _ => "to the left",
        };
        format!("{:.0} m {w}", (dist / 5.0).round() * 5.0)
    };
    egui::Area::new(egui::Id::new("way up"))
        .interactable(false)
        .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -150.0))
        .show(ui.ctx(), |ui| {
            hw_client::googie::plate(ui, false, |ui| {
                ui.label(
                    egui::RichText::new(format!("Way up to the street: {way}"))
                        .color(egui::Color32::from_rgb(130, 255, 160))
                        .size(14.0),
                );
            });
        });
}

/// A line at the top while a taxi comes for you or takes you somewhere.
fn taxi_status(ui: &engine::ui::UiFrame, cab: bool, riding: bool, to: Option<&str>) {
    use engine::ui::egui;
    if !cab {
        return;
    }
    let text = match (riding, to) {
        (true, Some(to)) => format!("Taxi to {to}  ·  G to hop out"),
        (true, None) => "In a taxi  ·  G to hop out".into(),
        (false, _) => "Your taxi is coming: walk up to it to get in  ·  G sends it away".into(),
    };
    egui::Area::new(egui::Id::new("taxi status"))
        .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 14.0))
        .show(ui.ctx(), |ui| {
            hw_client::googie::plate(ui, false, |ui| {
                ui.label(
                    egui::RichText::new(text)
                        .color(egui::Color32::from_rgb(255, 214, 70))
                        .size(15.0),
                );
            });
        });
}

/// Below the version: Engine's warning when the graphics driver is known to
/// draw wrongly (an old NVIDIA driver drew far houses over near walls).
fn driver_notice(ui: &engine::ui::UiFrame, world: &World, open: &mut bool) {
    use engine::ui::egui;
    if !*open {
        return;
    }
    let Some(warning) = world.gpu_info().and_then(|g| g.driver_warning()) else {
        return;
    };
    egui::Area::new(egui::Id::new("driver notice"))
        .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-10.0, 44.0))
        .show(ui.ctx(), |ui| {
            hw_client::googie::plate(ui, true, |ui| {
                ui.set_max_width(360.0);
                ui.label(egui::RichText::new(warning).color(egui::Color32::WHITE));
                if ui.button("OK").clicked() {
                    *open = false;
                }
            });
        });
}

/// The version at the top right, with a "What's new" button and its list.
fn version_corner(
    ui: &engine::ui::UiFrame,
    open: &mut bool,
    room: Option<&str>,
    address: Option<&str>,
) {
    use engine::ui::egui;
    egui::Area::new(egui::Id::new("version"))
        .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-10.0, 10.0))
        .show(ui.ctx(), |ui| {
            // A dark backing keeps it readable against a bright sky.
            hw_client::googie::plate(ui, false, |ui| {
                ui.horizontal(|ui| {
                    if let Some(code) = room {
                        // What friends type to join this world (or its
                        // address, when the router forwards our port).
                        let text = match address {
                            Some(a) => format!("Room {code} · {a}"),
                            None => format!("Room {code}"),
                        };
                        ui.label(
                            egui::RichText::new(text)
                                .color(egui::Color32::from_rgb(255, 214, 90))
                                .strong(),
                        );
                    }
                    ui.label(
                        egui::RichText::new(format!("HeroWorld {}", hw_core::version()))
                            .color(egui::Color32::WHITE),
                    );
                    if ui.button("What's new").clicked() {
                        *open = true;
                    }
                });
            });
        });
    hw_client::googie::modal(ui, "What's new", open, |ui, open| {
        egui::ScrollArea::vertical()
            .max_height(420.0)
            .show(ui, |ui| {
                ui.set_max_width(520.0);
                for line in hw_core::WHATS_NEW
                    .lines()
                    .skip_while(|l| !l.starts_with("## "))
                {
                    if let Some(h) = line.strip_prefix("## ") {
                        ui.add_space(8.0);
                        ui.label(
                            egui::RichText::new(h)
                                .font(hw_client::uikit::ui_font(ui.ctx(), 16.0))
                                .color(hw_client::uikit::GOLD),
                        );
                    } else if let Some(item) = line.strip_prefix("- ") {
                        ui.label(format!("•  {item}"));
                    } else if !line.trim().is_empty() {
                        ui.label(line);
                    }
                }
            });
        ui.add_space(8.0);
        if ui.button("Close").clicked() {
            *open = false;
        }
    });
}

/// The next square with people and traffic, made on a worker thread: the
/// square, its traffic, its people and its taxi stands.
type NextArea = (
    std::sync::Arc<hw_gen::urban::area::Area>,
    hw_sim::traffic::Traffic,
    hw_sim::citizens::Citizens,
    Vec<hw_sim::taxi::Stand>,
);

/// Dedicated-thread loading screen in HeroWorld's retro-future navy & gold
/// atomic style. Used only for direct-launch and post-Play city-swap waits
/// (never covers the interactive Title Screen, and skipped during screenshots).
fn heroworld_loading_screen(caption: &'static str) -> LoadingScreen {
    LoadingScreen::new(move |ui, f| {
        use engine::ui::egui::{pos2, vec2, Align2, Color32, FontId, LayerId, Stroke};
        let ctx = ui.ctx();
        let screen = ctx.screen_rect();
        let painter = ctx.layer_painter(LayerId::background());
        let a = (f.alpha.clamp(0.0, 1.0) * 255.0) as u8;
        painter.rect_filled(screen, 0.0, Color32::from_rgba_unmultiplied(14, 20, 42, a));
        let c = pos2(screen.center().x, screen.center().y - 24.0);
        let r = (screen.height() * 0.16).clamp(48.0, 120.0);
        // Three tilted atomic orbits spinning around a glowing cyan/gold core.
        for orbit in 0..3 {
            let tilt = orbit as f32 * std::f32::consts::FRAC_PI_3;
            let (st, ct) = tilt.sin_cos();
            let pts: Vec<_> = (0..=48)
                .map(|j| {
                    let th = j as f32 / 48.0 * std::f32::consts::TAU;
                    let lx = th.cos() * r;
                    let ly = th.sin() * r * 0.38;
                    c + vec2(lx * ct - ly * st, lx * st + ly * ct)
                })
                .collect();
            painter.line(
                pts,
                Stroke::new(
                    2.0_f32,
                    Color32::from_rgba_unmultiplied(232, 196, 110, (a as f32 * 0.55) as u8),
                ),
            );
            let e_th = f.time * (1.8 + orbit as f32 * 0.45) + orbit as f32 * 2.1;
            let ex = e_th.cos() * r;
            let ey = e_th.sin() * r * 0.38;
            let ep = c + vec2(ex * ct - ey * st, ex * st + ey * ct);
            painter.circle_filled(ep, 5.0, Color32::from_rgba_unmultiplied(110, 232, 255, a));
        }
        painter.circle_filled(
            c,
            r * 0.13,
            Color32::from_rgba_unmultiplied(250, 224, 140, a),
        );
        painter.text(
            pos2(c.x, c.y + r + 38.0),
            Align2::CENTER_CENTER,
            caption,
            FontId::proportional(20.0),
            Color32::from_rgba_unmultiplied(245, 234, 200, a),
        );
        let bar_w = 280.0_f32;
        let left = pos2(c.x - bar_w * 0.5, c.y + r + 68.0);
        painter.line_segment(
            [left, left + vec2(bar_w, 0.0)],
            Stroke::new(4.0_f32, Color32::from_rgba_unmultiplied(45, 58, 92, a)),
        );
        painter.line_segment(
            [left, left + vec2(bar_w * f.progress.clamp(0.0, 1.0), 0.0)],
            Stroke::new(4.0_f32, Color32::from_rgba_unmultiplied(240, 198, 96, a)),
        );
    })
    .clear(rgb(14, 20, 42))
}
