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
    let ground = {
        let w = generated.world.clone();
        move |p: DVec2| w.ground(p).max(hw_gen::urban::world::WATER_LEVEL)
    };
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
    let mut fly = match view.as_str() {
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
            let back = match view.as_str() {
                "park" => 22.0,
                "lawn" => 10.0,
                _ => 9.0,
            };
            let p = c + side * back + side.perp() * back * 0.5;
            let d = c - p;
            let yaw = engine::flat::yaw_of(d) as f32;
            let (up, pitch) = match view.as_str() {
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
                    let (p, eye, to, to_y) = match view.as_str() {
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
                    let (from, up, at, at_y) = match view.as_str() {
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
            let kind = match view.as_str() {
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
                    let (from, up, at, at_y) = match view.as_str() {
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
            match hw_client::exploreview::view(&generated.world, &view) {
                Some((e, yaw, pitch)) => FlyCamera::new((e.x, e.y, e.z), yaw, pitch),
                None => FlyCamera::new((spawn.x as f32, 40.0, spawn.y as f32), 0.0, -20.0),
            }
        }
        "works" | "worksline" | "worksdock" | "workshall" => {
            // The robot works: the yard, the welders, the tank, the hall.
            match hw_client::worksview::view(&generated.world, &view, spawn) {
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
                    let (eye, look) = match view.as_str() {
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
                    let (eye, look) = match view.as_str() {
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
                    match view.as_str() {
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
            let (p, eye, target) = match view.as_str() {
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
                .and_then(|s| s.wreck_demo(&generated))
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
                    let top = hw_sim::quarter::perch(&solids, l)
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
            match (view.as_str(), lift, tunnel, &u.cavern) {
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
            hw_client::deepview::view_camera(&generated.world, view.as_str(), spawn).unwrap_or_else(
                || {
                    FlyCamera::new(
                        (spawn.x as f32, ground(spawn) as f32 + 6.0, spawn.y as f32),
                        0.0,
                        -10.0,
                    )
                },
            )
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
                let (at, look_at, above, pitch) = match view.as_str() {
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
    let mut flying = !matches!(
        view.as_str(),
        "hero" | "inside" | "sky" | "title" | "fight" | "hangout" | "far"
    );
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
            fly = FlyCamera::new((eye.x as f32, eye.y as f32, eye.z as f32), yaw, pitch);
            flying = true;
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
            fly = FlyCamera::new((eye.x as f32, eye.y as f32, eye.z as f32), yaw, pitch);
            flying = true;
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
            fly = FlyCamera::new((eye.x as f32, eye.y as f32, eye.z as f32), yaw, pitch);
            flying = true;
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
                hero_cam_yaw = engine::flat::yaw_of(along) as f32;
            }
        }
    }
    if view == "fight" {
        // Down the street, facing the mad scientist's minions, in the open.
        let (mid, way) = hw_sim::first_fight_way(&solids, (spawn, spawn_dir));
        let p = mid + way * hw_sim::FIRST_FIGHT_HERO;
        let p = hw_client::camclip::open_spot(&solids, p, 2.0, ground(p));
        if let Some(s) = session.as_mut() {
            s.teleport(glam::DVec3::new(p.x, ground(p) + 0.3, p.y));
        }
        hero_cam_yaw = engine::flat::yaw_of(way) as f32 + 18.0;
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
            hero_cam_yaw = engine::flat::yaw_of(ahead) as f32;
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
            hero_cam_yaw = engine::flat::yaw_of(along) as f32;
        }
    }
    if view == "sky" {
        // Hovering above the town centre (with HW_FLY or V held on).
        let p = spawn + DVec2::new(-40.0, 40.0);
        if let Some(s) = session.as_mut() {
            s.teleport(glam::DVec3::new(p.x, ground(p) + 260.0, p.y));
        }
        hero_cam_yaw = 135.0;
    }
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
    if frame.first {
        hw_client::hitch::mark("first frame");
        hw_client::hitch::line(format!(
            "first frame, {:.1} s after the start (the town was planned before the window opened)",
            game.t0.elapsed().as_secs_f64()
        ));
        // The power effects' WGSL materials (bubble film, ice):
        // added now so Engine builds their pipelines at the start.
        hw_client::powerfx::install_materials(world)?;
        // Meshes live on the graphics card only: Engine lets go of
        // its RAM copy once uploaded (feet still stand on them).
        // Robot parts are shattered the frame they are made, before
        // that. `HW_KEEP_MESHES=1` keeps the copies (to compare).
        if !hw_core::switch::set("HW_KEEP_MESHES") {
            world.set_cpu_meshes(engine::CpuMeshes::Release);
        }
        // The player's settings (screenshots keep full detail).
        let mut p = game.profile.clone();
        p.smooth &= !game.shooting;
        hw_client::settings::apply(world, &p);
        hw_client::settings::apply_volumes(world, &p);
        // Escape frees a pinned mouse and closes open panels; never quit.
        world.set_escape_quits(false);
        // `HW_SHADING=<flags>`: Engine's drawing checks from the start.
        if let Some(f) = hw_core::switch::number("HW_SHADING") {
            world.set_debug_shading(f);
        }
        // `HW_CRASH_TEST=1`: crash at once (tries the crash reporter).
        if hw_core::switch::set("HW_CRASH_TEST") {
            panic!("HW_CRASH_TEST asked for a crash");
        }
        hw_client::lighting::set_sky(world, game_hour());
        world.set_moons(moons())?;
        if let Some(t) = game.title_screen.as_mut() {
            t.enter(world);
            let (eye, yaw, pitch) = t.camera(&game.generated.world, &game.solids);
            world.look_first_person(eye, yaw, pitch);
        }
        // Behind the title the town builds bit by bit while you look.
        // On a direct launch (no title, interactive), hand the window to
        // Engine's dedicated loading-screen thread first so it animates
        // smoothly while `town.build_all` and `extras::spawn_now` run on
        // the following frames. Headless screenshots skip the screen.
        if game.title_screen.is_none() && !game.shooting {
            world.show_loading(heroworld_loading_screen("Entering the city..."));
            world.set_loading_progress(0.05);
            game.direct_load = 1;
            return Ok(());
        }
        let eye = world.camera().eye();
        let eye = DVec2::new(eye.x as f64, eye.z as f64);
        let all_now = game.title_screen.is_none() || game.shooting;
        if all_now {
            game.town.build_all(world, eye);
            game.extras = hw_client::extras::spawn_now(
                world,
                game.generated.world.clone(),
                game.town.green.clone(),
            )?;
            game.extras_loaded = true;
            // `HW_VIEW=capsule`: a tube capsule standing at the
            // nearest platform, for a close-up.
            if game.view == "capsule" {
                if let Some((p, d)) = hw_client::deepview::capsule_spot(
                    &game.generated.world,
                    game.generated.world.spawn_line().0,
                ) {
                    let place = Place::new(p.x as f32, p.y as f32, p.z as f32)
                        .with_yaw_deg(engine::flat::yaw_of(d) as f32);
                    let e = world.place(hw_client::deepview::capsule_mesh(), place)?;
                    game.extras.entities.push(e);
                }
            }
            if let Some(v) = game.extras.props.as_mut() {
                v.update(eye, f64::INFINITY);
                v.flush(world)?;
            }
            if let Some(w) = game.extras.waterfront.as_mut() {
                w.update(world, eye, false);
            }
        }
    }
    if game.direct_load == 1 {
        let eye = world.camera().eye();
        let eye = DVec2::new(eye.x as f64, eye.z as f64);
        world.set_loading_progress(0.15);
        game.town.build_all(world, eye);
        world.set_loading_progress(0.55);
        game.direct_load = 2;
        return Ok(());
    } else if game.direct_load == 2 {
        let eye = world.camera().eye();
        let eye = DVec2::new(eye.x as f64, eye.z as f64);
        game.extras = hw_client::extras::spawn_now(
            world,
            game.generated.world.clone(),
            game.town.green.clone(),
        )?;
        game.extras_loaded = true;
        if game.view == "capsule" {
            if let Some((p, d)) = hw_client::deepview::capsule_spot(
                &game.generated.world,
                game.generated.world.spawn_line().0,
            ) {
                let place = Place::new(p.x as f32, p.y as f32, p.z as f32)
                    .with_yaw_deg(engine::flat::yaw_of(d) as f32);
                let e = world.place(hw_client::deepview::capsule_mesh(), place)?;
                game.extras.entities.push(e);
            }
        }
        if let Some(v) = game.extras.props.as_mut() {
            v.update(eye, f64::INFINITY);
            v.flush(world)?;
        }
        if let Some(w) = game.extras.waterfront.as_mut() {
            w.update(world, eye, false);
        }
        world.set_loading_progress(1.0);
        world.hide_loading(0.35);
        world.reset_eye_adaptation();
        game.direct_load = 0;
    }

    hw_client::hitch::mark("extras");
    // The town's extras, made on a worker and put in a few per frame
    // (see `extras.rs`); on the title and, if it was left early, in
    // the game.
    if let Some(l) = game.extras_load.as_mut() {
        match l.step(world, EXTRAS_MS)? {
            Some(e) => {
                hw_client::hitch::event("props, trees and ground are in");
                hw_client::hitch::line(format!(
                    "props, trees and ground are in, {:.1} s after the start",
                    game.t0.elapsed().as_secs_f64()
                ));
                hw_client::hitch::job("town extras", None);
                game.extras = e;
                game.extras_loaded = true;
                game.extras_load = None;
            }
            None => hw_client::hitch::job("town extras", Some(l.state())),
        }
    }
    hw_client::hitch::mark("packs");
    // What heroes can be made of, once the packs are loaded.
    if game.hero_catalog.is_none() {
        if let Some(c) = game.actors.as_ref().and_then(|p| p.take_catalog()) {
            if let Some(t) = game.title_screen.as_mut() {
                t.set_catalog(c.clone());
            }
            game.hero_catalog = Some(c);
        }
    }
    hw_client::hitch::mark("title");
    if let Some(t) = game.title_screen.as_mut() {
        t.no_people = game.actors.is_none();
        // The hero in the foreground: built on the worker, the
        // creator's newest looks first.
        if let Some(p) = &game.actors {
            if let Some((key, look, mh)) = t.wanted_look() {
                p.request_look_with(key, look, mh, true);
            }
            let want = t.wanted_key();
            for b in p.finished() {
                match b.who {
                    Who::Look(k) => {
                        t.hero_built(world, k, b.model.clone(), &b.initial_morphs)?;
                        if Some(k) == want {
                            game.asked.insert(b.who.clone());
                            if !b.initial_morphs.is_empty() {
                                game.model_morphs.insert(b.who.clone(), b.initial_morphs);
                            } else {
                                game.model_morphs.remove(&b.who);
                            }
                            game.models.insert(b.who.clone(), b.model);
                        }
                    }
                    _ => game.held.push(b),
                }
            }
            // Looks left behind in the creator are not kept.
            let mine = game
                .my_look
                .as_ref()
                .map(|l| looks::key_with(l, game.my_metahuman.as_ref()));
            game.models.retain(|w, _| match w {
                Who::Look(k) => Some(*k) == want || Some(*k) == mine,
                _ => true,
            });
            game.model_morphs.retain(|w, _| game.models.contains_key(w));
            game.asked.retain(|w| match w {
                Who::Look(k) => game.models.contains_key(w) || Some(*k) == mine,
                _ => true,
            });
        }
        // Another city finished planning: swap it in.
        if let Some((city, g)) = game.builds.poll() {
            hw_client::hitch::event(format!(
                "world {} ({} people) swapped in behind the title",
                city.seed, city.people
            ));
            hw_client::hitch::job("new world", None);
            game.stand_in = false;
            game.town.clear(world);
            game.extras.despawn(world);
            game.world_seed = city.seed;
            game.world_people = city.people;
            // A big city takes a while to free: not on this thread.
            hw_client::citybuild::dispose(std::mem::replace(&mut game.generated, g));
            game.solids = game.generated.obstacles.clone();
            game.town = TownView::new(game.generated.world.clone());
            game.minimap = hw_client::minimap::Minimap::new(game.generated.world.clone());
            game.town_map = hw_client::townmap::TownMap::new(game.generated.world.clone());
            game.sounds.stop(world);
            game.traffic = hw_sim::traffic::Traffic::new(game.generated.area.clone());
            game.citizens = std::sync::Arc::new(hw_sim::citizens::Citizens::new(
                game.generated.area.clone(),
                game.traffic.signals(),
            ));
            game.street.clear(world);
            game.street = hw_client::streetview::StreetView::new(game.generated.area.clone());
            game.citizens.set_hour(game_hour() as f64);
            game.stands = hw_sim::taxi::stands(&game.generated.area);
            game.area_job = None;
            game.area_held.clear();
            game.traffic_view.clear(world);
            game.radio.clear(world);
            game.city_events.clear(world);
            game.signal.clear(world);
            game.story.clear(world);
            game.cases.clear(world);
            game.riders.clear(world, &game.crowd);
            game.bus_folk.clear(world, &game.crowd);
            game.fame.clear(world, &mut game.crowd);
            game.base.clear(world);
            game.nemesis.clear();
            game.crowd.clear(world);
            game.sweepers.clear(world);
            game.critters.clear(world);
            game.cats.clear(world);
            if let Some(ac) = game.ambient_critters.as_mut() {
                ac.clear(world);
            }
            game.ambient_critters = if game.critters_on {
                Critters::new(CritterSettings::default(), game.generated.world.seed.0).ok()
            } else {
                None
            };
            game.fight.clear_vfx(world);
            // The new town's extras come in like the first ones.
            if let Some(l) = game.extras_load.take() {
                l.abandon(world);
            }
            game.extras_loaded = false;
        }
        if !game.extras_loaded
            && game.extras_load.is_none()
            && t.wants_heavy()
            && !game.builds.busy()
        {
            hw_client::hitch::event("props, trees and ground start loading behind the title");
            hw_client::hitch::line("props, trees and ground start loading behind the title");
            game.extras_load = Some(ExtrasLoad::start(
                game.generated.world.clone(),
                game.town.green.clone(),
            ));
        }
        let eye = world.camera().eye();
        let eye = DVec2::new(eye.x as f64, eye.z as f64);
        hw_client::hitch::mark("title town");
        // A hamlet standing in behind the cover is never seen.
        if !(game.stand_in && game.builds.busy()) {
            game.town.update_background(world, eye, TITLE_BUILD_MS);
        }
        if let Some(v) = game.extras.props.as_mut() {
            v.update(eye, TITLE_BUILD_MS * 0.5);
            v.flush(world)?;
        }
        if let Some(w) = game.extras.waterfront.as_mut() {
            w.update(world, eye, true);
        }
        let (built, wanted) = game.town.progress(eye);
        let building = game.builds.coming();
        // While a plan runs, the bar is the plan's own progress and
        // its stage; the town's cells count once it is there.
        let planning = game.builds.progress();
        let what = match (building, planning) {
            (Some(c), Some((_, stage))) if !stage.is_empty() => format!(
                "Building the {}: {}...",
                hw_client::citybuild::size_of(c.people).name.to_lowercase(),
                stage.to_lowercase()
            ),
            (Some(c), _) => format!(
                "Building the {}...",
                hw_client::citybuild::size_of(c.people).name.to_lowercase()
            ),
            (None, _) if wanted == 0 => String::new(),
            (None, _) => "Building the city...".into(),
        };
        // Planning the city is the first PLAN_SHARE of the bar and
        // drawing its cells the rest, so it never jumps back.
        const PLAN_SHARE: f32 = 0.8;
        let cells = if wanted == 0 {
            1.0
        } else {
            built as f32 / wanted as f32
        };
        let done = if game.builds.busy() {
            // Waiting to start (an older plan still stopping) shows
            // nothing yet.
            planning.map_or(0.0, |(f, _)| f * PLAN_SHARE)
        } else if wanted == 0 {
            1.0
        } else {
            PLAN_SHARE + (1.0 - PLAN_SHARE) * cells
        };
        t.set_world_ready(game.extras_loaded && !game.builds.busy(), cells);
        if game.swap_loading {
            world.set_loading_progress(done);
        }
        hw_client::hitch::mark("title screen");
        let mut choice = t.frame(
            world,
            frame,
            &game.generated.world,
            &game.solids,
            (done, &what),
        )?;
        // A joined world (or a new hero's) waits for its town.
        if choice.is_none() && !game.builds.busy() && done >= 1.0 {
            match game.waiting.take() {
                Some(Waiting::Joined(mut s)) => {
                    s.attach_town(&game.generated);
                    game.session = Some(*s);
                }
                Some(Waiting::Single) => choice = Some(Choice::Continue),
                Some(Waiting::Host) => choice = Some(Choice::Host),
                None => {}
            }
        }
        let live = City {
            seed: game.world_seed,
            people: game.world_people,
        };
        let mine = City {
            seed: t.profile.seed,
            people: t.profile.people,
        };
        // Play in `city` once it is there: Some(then) when it is
        // the one we have, else it is planned and `then` waits.
        let mut want_world = |city: City, then: Waiting| {
            game.builds.want(city, live);
            if city == live {
                return Some(then);
            }
            hw_client::hitch::job(
                "new world",
                Some(format!("seed {}, {} people", city.seed, city.people)),
            );
            game.waiting = Some(then);
            None
        };
        hw_client::hitch::mark("title choice");
        // The hero picked on the title (any of the twenty slots) is
        // the one played: take their name, file, tray and cabinet.
        if matches!(
            choice,
            Some(Choice::Continue | Choice::Host | Choice::Join(_))
        ) {
            t.profile.ensure_hero();
            if !hw_core::switch::set("HW_NAME") {
                game.name = t.profile.name.clone();
            }
            if game.cheat_level.is_none() && game.cheat_story.is_none() {
                game.hero_file = t.profile.hero.clone();
                game.my_sheet = game
                    .hero_file
                    .clone()
                    .unwrap_or_else(hw_sim::progress::starter);
            }
            game.powers.tray = t.profile.tray.clone();
            game.cases.filed = t.profile.cabinet.clone();
            game.cabinet_saved = game.cases.filed.clone();
            game.fame.load(t.profile.cuttings.clone());
            game.cuttings_saved = game.fame.cuttings.clone();
            if game.demo_trophies.is_none() {
                game.base.load(t.profile.trophies.clone());
                game.trophies_saved = game.base.shelf.clone();
            }
        }
        match choice {
            Some(Choice::Continue) => {
                if want_world(mine, Waiting::Single).is_some() {
                    game.session = Some(
                        Session::single(
                            Seed(game.world_seed),
                            &game.generated,
                            &game.name,
                            false,
                            t.profile.karma_rate,
                        )
                        .map_err(io)?,
                    );
                }
            }
            Some(Choice::City(city)) => {
                if matches!(game.waiting, Some(Waiting::Joined(_))) {
                    // A friend's world is on its way: it comes first.
                    t.status = Some((
                        "You are joining a friend: your own city can wait.".into(),
                        true,
                    ));
                } else {
                    game.builds.want(city, live);
                }
            }
            Some(Choice::NewHero { name: n, .. }) => {
                game.name = n;
                t.profile.name = game.name.clone();
                // A new hero picks an origin first, and starts with
                // an empty tray and cabinet. (The title made their
                // slot: see `Title::new_hero`.)
                game.powers.tray = t.profile.tray.clone();
                game.cases.filed = t.profile.cabinet.clone();
                game.cabinet_saved = game.cases.filed.clone();
                game.fame.load(t.profile.cuttings.clone());
                game.cuttings_saved = game.fame.cuttings.clone();
                if game.demo_trophies.is_none() {
                    game.base.load(t.profile.trophies.clone());
                    game.trophies_saved = game.base.shelf.clone();
                }
                game.hero_file = None;
                game.my_sheet = hw_sim::progress::starter();
                if want_world(mine, Waiting::Single).is_some() {
                    game.session = Some(
                        Session::single(
                            Seed(game.world_seed),
                            &game.generated,
                            &game.name,
                            false,
                            t.profile.karma_rate,
                        )
                        .map_err(io)?,
                    );
                }
            }
            Some(Choice::Host) => {
                if want_world(mine, Waiting::Host).is_some() {
                    match Session::single(
                        Seed(game.world_seed),
                        &game.generated,
                        &game.name,
                        true,
                        t.profile.karma_rate,
                    ) {
                        Ok(s) => game.session = Some(s),
                        Err(e) => {
                            t.status = Some((format!("Could not open your world: {e}"), true))
                        }
                    }
                }
            }
            Some(Choice::Join(code)) => match Session::join(&code, &game.name) {
                Ok((mut s, seed, people)) => {
                    let theirs = City { seed, people };
                    if want_world(theirs, Waiting::Single).is_some() {
                        s.attach_town(&game.generated);
                        game.session = Some(s);
                    } else {
                        game.waiting = Some(Waiting::Joined(Box::new(s)));
                    }
                }
                Err(e) => t.status = Some((format!("Could not join: {e}"), true)),
            },
            Some(Choice::Quit) | None => {}
        }
        if game.waiting.is_some() && !game.swap_loading && !game.shooting {
            world.show_loading(heroworld_loading_screen("Building the city..."));
            world.set_loading_progress(done);
            game.swap_loading = true;
        }
        if game.session.is_some() {
            if game.swap_loading {
                world.set_loading_progress(1.0);
                world.hide_loading(0.35);
                game.swap_loading = false;
            }
            // Off we go: the camera swoops down to the hero.
            let (eye, yaw, pitch) = t.camera(&game.generated.world, &game.solids);
            game.swoop = Some(hw_client::startflight::StartFlight::new(eye, yaw, pitch));
            game.quality_log.mark("the game starts (title left)");
            game.hero_cam.yaw = yaw;
            game.music_fade_at = Some(frame.time + 20.0);
            t.profile.played = true;
            t.profile.last_played = hw_client::heroslots::now_secs();
            t.profile.seed = game.world_seed;
            t.profile.people = game.world_people;
            // Nothing else is wanted now.
            game.builds.stop();
            // A hero from before the creator keeps the clothes
            // the game dressed them in.
            if t.profile.look.is_none() {
                if let Some(cat) = &game.hero_catalog {
                    t.profile.look = Some(hw_client::creator::Creator::random_look(
                        cat,
                        people::name_seed(&game.name),
                    ));
                }
            }
            game.my_look = t.profile.look.clone();
            game.my_metahuman = t.profile.metahuman.clone();
            t.profile.save();
            game.menu = hw_client::settings::GameMenu::new(&t.profile);
            game.still_ui = t.profile.reduced_motion;
            t.leave(world);
            let _ = world.set_depth_of_field(None);
            let _ = world.set_motion_blur(None);
            // The game goes on drawing cells on the workers.
            hw_client::hitch::event("left the title");
            game.title_screen = None;
        } else if game.swap_loading && game.waiting.is_none() {
            world.hide_loading(0.35);
            game.swap_loading = false;
        }
        return Ok(());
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
