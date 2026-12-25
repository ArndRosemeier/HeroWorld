//! The host: the simulation plus players, local and remote.
//!
//! In single player the host runs inside the game with one local player and
//! no socket. Opening it to friends adds a UDP socket (and the GameHub relay
//! for friends who cannot reach it directly); remote players join with a
//! hello and play by sending input every tick.
//!
//! Each tick every remote player gets one update: the entities near their
//! hero (within [`INTEREST_RADIUS`] or inside their bubble) that changed
//! since they last confirmed them, nearest first, within a byte budget that
//! keeps a client under [`hw_net::BANDWIDTH_BUDGET`]. Joins, leaves, chat and
//! the end of the session go out reliably in the same packets.

use crate::save::WorldSave;
use crate::{Sim, TICK_HZ};
use glam::DVec3;
use hw_core::Seed;
use hw_net::look::LookParts;
use hw_net::protocol::UPDATE_HEADER_BYTES;
use hw_net::reliable::{ReliableReceiver, ReliableSender};
use hw_net::{
    Candidate, ClientMsg, ClientView, InputState, PeerAddr, PlayerId, ServerEvent, ServerLink,
    ServerMsg, ServerSocket, ToClient, ToServer, Traffic,
};
use std::collections::{BTreeMap, VecDeque};
use std::net::{SocketAddr, ToSocketAddrs};
use std::path::Path;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// A Herobot that has been woken: its thread, and who it is once it joined.
struct BotRun {
    ctl: Arc<crate::herobot::Ctl>,
    handle: std::thread::JoinHandle<()>,
    player: Option<PlayerId>,
    started: Instant,
}

/// How long a woken Herobot has to join before the host gives up on it.
const BOT_JOIN_WITHIN: Duration = Duration::from_secs(8);

/// Most players in one world.
pub const MAX_PLAYERS: usize = hw_net::MAX_PLAYERS;
/// A client hears about everything within this distance of its hero.
pub const INTEREST_RADIUS: f64 = 500.0;
/// Bytes of entities and removals per update; the rest of the per-tick
/// budget is left for reliable messages and the header.
pub const UPDATE_BUDGET: usize =
    hw_net::BANDWIDTH_BUDGET / TICK_HZ as usize - UPDATE_HEADER_BYTES - 120;
/// Inputs a remote player may have waiting; more means they run ahead, and
/// the oldest are dropped.
const INPUT_QUEUE: usize = 6;
/// Most bytes of reliable news in one update (damage after a big hit, or
/// the whole city's damage for a joining player, spreads over a few ticks).
const RELIABLE_BYTES: usize = 360;
/// What [`UPDATE_BUDGET`] leaves for reliable news.
const RELIABLE_RESERVE: usize = 120;
/// Ticks before an unconfirmed reliable message goes out again.
const RESEND_TICKS: u64 = 6;
/// How often the world's save goes to the relay, for a player to take over
/// from if the host leaves.
pub const PUBLISH_TICKS: u64 = 10 * TICK_HZ as u64;

#[derive(Clone, Debug, PartialEq)]
pub struct PlayerInfo {
    pub name: String,
    /// The hero's looks (see `hw_net::look`), empty until sent.
    pub look: Vec<u8>,
    /// Last input sequence applied (remote players).
    pub ack: u32,
    pub remote: bool,
}

/// Something worth telling the person at the host.
#[derive(Clone, Debug, PartialEq)]
pub enum HostEvent {
    Joined {
        player: PlayerId,
        name: String,
    },
    Left {
        player: PlayerId,
        name: String,
    },
    Chat {
        player: PlayerId,
        name: String,
        text: String,
    },
    /// A line on the Team channel.
    TeamChat {
        player: PlayerId,
        name: String,
        text: String,
    },
}

/// What the host keeps per remote player.
#[derive(Default)]
struct Remote {
    view: ClientView,
    inputs: VecDeque<(u32, InputState)>,
    /// Newest input sequence queued.
    newest: u32,
    rel_out: ReliableSender<ToClient>,
    rel_in: ReliableReceiver<ToServer>,
    /// Pieces of this player's looks on their way in.
    look: LookParts,
}

/// An augment a player offers another (it stays in the giver's bag until
/// taken).
#[derive(Clone, Copy, Debug)]
struct AugmentOffer {
    from: PlayerId,
    to: PlayerId,
    augment: hw_net::Augment,
    /// The tick it was made.
    at: u64,
}

/// How far apart two heroes may stand to trade, in metres.
pub const TRADE_REACH: f64 = 30.0;
/// How long an offer stands, in seconds.
const OFFER_SECONDS: u64 = 60;

pub struct Host {
    pub sim: Sim,
    socket: Option<ServerSocket>,
    players: BTreeMap<PlayerId, PlayerInfo>,
    remotes: BTreeMap<PlayerId, Remote>,
    next_player: u16,
    /// World news (damage, impacts) for the player at this machine.
    local_news: Vec<ToClient>,
    /// Augments one player has offered another, waiting for an answer.
    offers: Vec<AugmentOffer>,
    /// Fight events since the local player last took them.
    fx: Vec<hw_net::Fx>,
    /// What the server did with power keys, in words (the debug log).
    power_log: Vec<String>,
    /// The local player's hero file, when it changed.
    local_sheet: Option<hw_net::Sheet>,
    /// Where heroes were in a loaded save, by name: a player of that name
    /// starts there.
    arrivals: BTreeMap<String, DVec3>,
    /// Team voice: what the local player says and what the others said.
    voice: hw_net::VoiceBox,
    /// Frames each remote player has used of their voice allowance.
    voice_budget: BTreeMap<PlayerId, hw_net::voice::FrameBudget>,
    /// The local player (the person at this machine), once they joined.
    local_player: Option<PlayerId>,
    voice_clock: Instant,
    /// The Herobots that are out, by slot (see [`crate::herobot`]).
    bots: BTreeMap<u8, BotRun>,
    /// The loopback port the Herobots join by.
    port: Option<u16>,
}

impl Host {
    /// A host for single player: no socket.
    pub fn new(seed: Seed) -> Self {
        Self::with_sim(Sim::new(seed))
    }

    /// A host around an existing simulation.
    pub fn with_sim(sim: Sim) -> Self {
        Self {
            sim,
            socket: None,
            players: BTreeMap::new(),
            remotes: BTreeMap::new(),
            next_player: 1,
            local_news: Vec::new(),
            offers: Vec::new(),
            fx: Vec::new(),
            power_log: Vec::new(),
            local_sheet: None,
            arrivals: BTreeMap::new(),
            voice: hw_net::VoiceBox::new(),
            voice_budget: BTreeMap::new(),
            local_player: None,
            voice_clock: Instant::now(),
            bots: BTreeMap::new(),
            port: None,
        }
    }

    /// A host that takes over a world whose host left: the same town,
    /// restored from the save the old host published (`state`, if any).
    /// Players start where their heroes were.
    pub fn taking_over(sim: Sim, state: Option<&str>) -> Self {
        let mut host = Self::with_sim(sim);
        match state.map(WorldSave::from_text) {
            Some(Ok(save)) => {
                if let Err(e) = host.restore(&save) {
                    println!("Could not take the world over as it was: {e}");
                }
            }
            Some(Err(e)) => println!("The world's save did not read: {e}"),
            None => host.sim.place_starter_crates(),
        }
        host
    }

    fn restore(&mut self, save: &WorldSave) -> Result<(), String> {
        self.sim.restore(save)?;
        self.arrivals = save.heroes.iter().cloned().collect();
        Ok(())
    }

    /// The world's save, with where every player's hero is.
    pub fn world_save(&mut self) -> WorldSave {
        let mut save = self.sim.save();
        let players: Vec<(PlayerId, String)> = self
            .players
            .iter()
            .map(|(p, i)| (*p, i.name.clone()))
            .collect();
        for (p, name) in players {
            if let Some(at) = self.sim.hero_of(p).and_then(|h| self.sim.position(h)) {
                save.heroes.push((name, at));
            }
        }
        save
    }

    /// Opens the world to remote players on `addr` (port 0 picks a free one).
    pub fn listen(&mut self, addr: impl ToSocketAddrs) -> std::io::Result<SocketAddr> {
        let bound = self
            .socket
            .get_or_insert_with(ServerSocket::without_udp)
            .open_udp(addr)?;
        self.port = Some(bound.port());
        Ok(bound)
    }

    /// Also takes players through `link` (the GameHub relay).
    pub fn add_link(&mut self, link: Box<dyn ServerLink>) {
        self.socket
            .get_or_insert_with(ServerSocket::without_udp)
            .add_link(link);
    }

    pub fn players(&self) -> &BTreeMap<PlayerId, PlayerInfo> {
        &self.players
    }

    /// Adds the player sitting at this machine.
    pub fn join_local(&mut self, name: &str) -> PlayerId {
        let id = self
            .add_player(name, false)
            .expect("room for the local player");
        self.local_player = self.local_player.or(Some(id));
        id
    }

    /// Bytes and packets exchanged with a remote player so far.
    pub fn traffic(&self, player: PlayerId) -> Option<Traffic> {
        self.socket.as_ref()?.traffic(player)
    }

    fn tell_all(&mut self, msg: ToClient) {
        for r in self.remotes.values_mut() {
            r.rel_out.push(msg.clone());
        }
    }

    fn add_player(&mut self, name: &str, remote: bool) -> Option<PlayerId> {
        if self.players.len() >= MAX_PLAYERS {
            return None;
        }
        let id = PlayerId(self.next_player);
        self.next_player = self.next_player.checked_add(1)?;
        self.tell_all(ToClient::Joined {
            player: id,
            name: name.to_string(),
        });
        if remote {
            // The newcomer hears who is here already, then about itself.
            let mut r = Remote::default();
            for (p, info) in &self.players {
                r.rel_out.push(ToClient::Joined {
                    player: *p,
                    name: info.name.clone(),
                });
                for m in look_news(*p, &info.look) {
                    r.rel_out.push(m);
                }
            }
            r.rel_out.push(ToClient::Joined {
                player: id,
                name: name.to_string(),
            });
            // The damage done so far, so a late joiner sees the same city.
            for m in crate::doors::Doors::snapshot(&self.sim.solids()) {
                r.rel_out.push(m);
            }
            r.rel_out.push(self.sim.gates_snapshot());
            for m in self.sim.damage.snapshot() {
                r.rel_out.push(m);
            }
            for m in self.sim.street.snapshot() {
                r.rel_out.push(m);
            }
            if let Some(m) = self.sim.area_news() {
                r.rel_out.push(m);
            }
            for m in self.sim.wrecks.traffic_sync() {
                r.rel_out.push(m);
            }
            for m in self.sim.wrecks.snapshot() {
                r.rel_out.push(m);
            }
            for m in self.sim.incidents.snapshot() {
                r.rel_out.push(m);
            }
            for m in self.sim.events.snapshot() {
                r.rel_out.push(m);
            }
            for m in self.sim.crimes.snapshot() {
                r.rel_out.push(m);
            }
            for m in self.sim.story.snapshot() {
                r.rel_out.push(m);
            }
            for m in self.sim.missions.snapshot() {
                r.rel_out.push(m);
            }
            for m in self.sim.nemesis.snapshot(&mut self.sim.world) {
                r.rel_out.push(m);
            }
            for m in self.sim.alarms.snapshot() {
                r.rel_out.push(m);
            }
            self.remotes.insert(id, r);
        }
        self.players.insert(
            id,
            PlayerInfo {
                name: name.to_string(),
                look: Vec::new(),
                ack: 0,
                remote,
            },
        );
        // Where they were before the host changed, else in a row along
        // the central street.
        // (New heroes move on to the rookies' street once their hero file
        // is in: see [`Sim::spawn_at_start`].)
        match self.arrivals.remove(name) {
            Some(p) => {
                self.sim.spawn_hero(id, p + DVec3::Y * 0.2);
            }
            None => {
                self.sim.spawn_at_start(id);
            }
        }
        Some(id)
    }

    fn remove_player(&mut self, id: PlayerId) -> Option<HostEvent> {
        let info = self.players.remove(&id)?;
        self.remotes.remove(&id);
        self.voice_budget.remove(&id);
        self.sim.remove_hero(id);
        // A Herobot that leaves is back on the plaza.
        let slot = self
            .bots
            .iter()
            .find(|(_, b)| b.player == Some(id))
            .map(|(s, _)| *s);
        if let Some(slot) = slot {
            self.bots.remove(&slot);
            self.sim.herobot_stand(slot);
        }
        if let Some(s) = self.socket.as_mut() {
            s.kick(id);
        }
        self.tell_all(ToClient::Left {
            player: id,
            name: info.name.clone(),
        });
        Some(HostEvent::Left {
            player: id,
            name: info.name,
        })
    }

    /// Sets a player's looks (the local player's, or a remote one's once
    /// all its pieces are in) and tells everyone else.
    pub fn set_look(&mut self, player: PlayerId, look: Vec<u8>) {
        if look.len() > hw_net::look::MAX_LOOK {
            return;
        }
        let Some(info) = self.players.get_mut(&player) else {
            return;
        };
        if info.look == look {
            return;
        }
        info.look = look;
        let news = look_news(player, &info.look);
        for (p, r) in self.remotes.iter_mut() {
            if *p != player {
                for m in &news {
                    r.rel_out.push(m.clone());
                }
            }
        }
    }

    /// The local player says something to everyone.
    pub fn chat(&mut self, from: PlayerId, text: &str) {
        self.tell_all(ToClient::Chat {
            from,
            text: text.to_string(),
        });
    }

    /// A player says something on the Team channel: every remote player
    /// hears it (the local player gets it from the [`HostEvent::TeamChat`]).
    pub fn team_chat(&mut self, from: PlayerId, text: &str) {
        self.tell_all(ToClient::TeamChat {
            from,
            text: text.to_string(),
        });
    }

    fn welcome(&mut self, addr: PeerAddr, player: Option<PlayerId>) {
        let msg = match player.and_then(|p| self.sim.hero_of(p).map(|h| (p, h))) {
            Some((player, hero)) => ServerMsg::Welcome {
                player,
                hero,
                world_seed: self.sim.seed.0,
                town_population: self.sim.town_population,
                tick_hz: TICK_HZ as u16,
            },
            None => ServerMsg::Reject {
                reason: "this world is full".into(),
            },
        };
        if let Some(s) = self.socket.as_mut() {
            s.send_to(addr, &msg);
        }
    }

    /// The mailbox for team voice at this machine: the local player's
    /// speech goes in ([`hw_net::VoiceBox::send`]), the others' comes out
    /// ([`hw_net::VoiceBox::take_heard`]).
    pub fn voice_box(&self) -> hw_net::VoiceBox {
        self.voice.clone()
    }

    /// Passes a player's speech on to everyone else, the local player
    /// included. The host never decodes it.
    fn relay_voice(&mut self, from: PlayerId, packet: hw_net::VoicePacket) {
        for p in self.remotes.keys().copied().collect::<Vec<_>>() {
            if p != from {
                if let Some(s) = self.socket.as_mut() {
                    s.send(
                        p,
                        &ServerMsg::Voice {
                            from,
                            seq: packet.seq,
                            frames: packet.frames.clone(),
                        },
                    );
                }
            }
        }
        if self.local_player.is_some_and(|l| l != from) {
            self.voice.hear(packet);
        }
    }

    /// Team voice: what the local player said goes to the remote players.
    fn send_local_voice(&mut self) {
        let Some(me) = self.local_player else { return };
        for (seq, frames) in self.voice.take_outgoing() {
            self.relay_voice(
                me,
                hw_net::VoicePacket {
                    from: me,
                    seq,
                    frames,
                },
            );
        }
    }

    fn on_input(&mut self, player: PlayerId, msg: ClientMsg, out: &mut Vec<HostEvent>) {
        if let ClientMsg::Voice { seq, frames } = msg {
            let packet = hw_net::VoicePacket {
                from: player,
                seq,
                frames,
            };
            let now = self.voice_clock.elapsed().as_secs_f64();
            let allowed = self
                .voice_budget
                .entry(player)
                .or_default()
                .allow(now, packet.frames.len());
            if packet.is_sane() && allowed {
                self.relay_voice(player, packet);
            }
            return;
        }
        let ClientMsg::Input {
            seq,
            inputs,
            ack_tick,
            ack_bits,
            rel_ack,
            reliable,
        } = msg
        else {
            return;
        };
        let Some(r) = self.remotes.get_mut(&player) else {
            return;
        };
        r.view.on_ack(ack_tick, ack_bits);
        r.rel_out.ack(rel_ack);
        let n = inputs.len() as u32;
        for (k, input) in inputs.into_iter().enumerate() {
            let s = seq.wrapping_sub(n - 1 - k as u32);
            let newer = s.wrapping_sub(r.newest) as i32 > 0;
            if newer {
                r.inputs.push_back((s, input));
                r.newest = s;
            }
        }
        while r.inputs.len() > INPUT_QUEUE {
            r.inputs.pop_front();
        }
        let mut said = Vec::new();
        for (id, m) in reliable {
            said.extend(r.rel_in.receive(id, m));
        }
        for m in said {
            match m {
                ToServer::Chat { text } => {
                    let name = self
                        .players
                        .get(&player)
                        .map(|p| p.name.clone())
                        .unwrap_or_default();
                    self.chat(player, &text);
                    out.push(HostEvent::Chat { player, name, text });
                }
                ToServer::TeamChat { text } => {
                    let name = self
                        .players
                        .get(&player)
                        .map(|p| p.name.clone())
                        .unwrap_or_default();
                    self.team_chat(player, &text);
                    out.push(HostEvent::TeamChat { player, name, text });
                }
                ToServer::Taxi { dest } => self.sim.hail_taxi(player, dest),
                ToServer::Tube { dest } => self.sim.ride_tube(player, dest),
                ToServer::Door {
                    building,
                    key,
                    open,
                } => self.sim.use_door(player, building, key, open),
                ToServer::TakeCase { number } => self.sim.missions.take_case(number),
                ToServer::Sheet(sheet) => self.sim.set_sheet(player, sheet),
                ToServer::Herobot { slot } => self.herobot(player, slot),
                ToServer::Buy { power } => {
                    // A refused buy changes nothing; the client checks first.
                    let _ = self.sim.buy(player, power);
                }
                ToServer::GiveUp { power } => {
                    let _ = self.sim.give_up(player, power);
                }
                ToServer::SetAugment { bag, power, slot } => {
                    // Refused: nothing changes; the client checks first.
                    let _ = self.sim.set_augment(player, bag as usize, power, slot);
                }
                ToServer::TradeAugment { bag } => {
                    let _ = self.sim.trade_augment(player, bag as usize);
                }
                ToServer::OfferAugment { bag, to } => self.offer_augment(player, bag as usize, to),
                ToServer::AnswerOffer { from, accept } => self.answer_offer(player, from, accept),
                ToServer::SwapOffer { with, give } => self.sim.swap_offer(player, with, give),
                ToServer::SwapYes { rev } => self.sim.swap_yes(player, rev),
                ToServer::SwapOff => self.sim.swap_off(player),
                ToServer::SwapPutBack { augment } => self.sim.swap_put_back(player, augment),
                ToServer::Look { part, parts, bytes } => {
                    let whole = self
                        .remotes
                        .get_mut(&player)
                        .and_then(|r| r.look.add(part, parts, bytes));
                    if let Some(look) = whole {
                        self.set_look(player, look);
                    }
                }
            }
        }
    }

    /// One tick: read the network, advance the simulation, send updates.
    pub fn tick(&mut self) -> Vec<HostEvent> {
        let mut out = Vec::new();
        let events = self.socket.as_mut().map(|s| s.poll()).unwrap_or_default();
        for e in events {
            match e {
                ServerEvent::Hello { addr, name } => {
                    let known = self.socket.as_ref().and_then(|s| s.player_at(addr));
                    let player = match known {
                        Some(p) => Some(p),
                        None => {
                            let p = self.add_player(&name, true);
                            if let (Some(p), Some(s)) = (p, self.socket.as_mut()) {
                                s.accept(addr, p);
                                // A woken Herobot arriving?
                                if let Some(slot) = crate::herobots::slot_of_name(&name) {
                                    if let Some(b) =
                                        self.bots.get_mut(&slot).filter(|b| b.player.is_none())
                                    {
                                        b.player = Some(p);
                                        self.sim.tag_herobot(p, slot);
                                    }
                                }
                                out.push(HostEvent::Joined { player: p, name });
                            }
                            p
                        }
                    };
                    self.welcome(addr, player);
                }
                ServerEvent::Message { player, msg } => self.on_input(player, msg, &mut out),
                ServerEvent::Left { player } => out.extend(self.remove_player(player)),
            }
        }
        self.send_local_voice();
        // Each remote hero takes its next input; with none waiting it keeps
        // doing what it did.
        let mut take = Vec::new();
        for (p, r) in self.remotes.iter_mut() {
            if let Some((seq, input)) = r.inputs.pop_front() {
                take.push((*p, seq, input));
            }
        }
        for (p, seq, input) in take {
            self.sim.set_input(p, input);
            if let Some(info) = self.players.get_mut(&p) {
                info.ack = seq;
            }
        }
        self.mind_herobots();
        self.mind_offers();
        self.sim.step();
        self.tell_mates();
        let news = self.sim.take_news();
        if self.players.values().any(|p| !p.remote) {
            self.local_news.extend(news.iter().cloned());
        }
        for m in news {
            self.tell_all(m);
        }
        self.share_fx();
        let lines = &self.sim.fights().power_log;
        if !lines.is_empty() {
            if self.power_log.len() > 400 {
                self.power_log.clear();
            }
            self.power_log.extend(lines.iter().cloned());
        }
        let here: Vec<PlayerId> = self
            .players
            .iter()
            .filter(|(_, i)| !i.remote)
            .map(|(p, _)| *p)
            .collect();
        let local = |p: PlayerId| here.contains(&p);
        for (p, swap) in self.sim.take_swap_news() {
            let msg = ToClient::Swap(swap);
            match self.remotes.get_mut(&p) {
                Some(r) => {
                    r.rel_out.push(msg);
                }
                None if local(p) => self.local_news.push(msg),
                None => {}
            }
        }
        for (p, sheet) in self.sim.take_sheets() {
            match self.remotes.get_mut(&p) {
                Some(r) => {
                    r.rel_out.push(ToClient::Sheet(sheet));
                }
                None if local(p) => self.local_sheet = Some(sheet),
                // A hero without a player (tests, screenshots).
                None => {}
            }
        }
        self.send_updates();
        if self.sim.tick.is_multiple_of(PUBLISH_TICKS)
            && self.socket.as_ref().is_some_and(|s| s.has_links())
        {
            let text = self.world_save().to_text();
            if let Some(s) = self.socket.as_mut() {
                s.publish(&text);
            }
        }
        out
    }

    /// World news (damage, repairs, impacts) for the player at this machine
    /// since the last call.
    pub fn take_local_news(&mut self) -> Vec<ToClient> {
        std::mem::take(&mut self.local_news)
    }

    /// The local player's hero file if it changed since the last call (to
    /// save it).
    pub fn take_local_sheet(&mut self) -> Option<hw_net::Sheet> {
        self.local_sheet.take()
    }

    /// What the server did with power keys since the last call, in words.
    pub fn take_power_log(&mut self) -> Vec<String> {
        std::mem::take(&mut self.power_log)
    }

    /// Fight events since the last call (for the player at this machine).
    pub fn take_fx(&mut self) -> Vec<hw_net::Fx> {
        std::mem::take(&mut self.fx)
    }

    /// This tick's fight events: kept for the local player, and sent
    /// (reliably) to each remote player near enough to see them.
    fn share_fx(&mut self) {
        let events = self.sim.fx().to_vec();
        if events.is_empty() {
            return;
        }
        // Nobody reads them in a dedicated server; keep only the newest.
        if self.fx.len() > 256 {
            self.fx.clear();
        }
        self.fx.extend(events.iter().copied());
        let players: Vec<PlayerId> = self.remotes.keys().copied().collect();
        for p in players {
            let Some(at) = self.sim.hero_of(p).and_then(|h| self.sim.position(h)) else {
                continue;
            };
            let r = self.remotes.get_mut(&p).expect("remote");
            for e in &events {
                let d = DVec3::new(e.at[0] as f64, e.at[1] as f64, e.at[2] as f64).distance(at);
                if d <= INTEREST_RADIUS {
                    r.rel_out.push(ToClient::Fx(*e));
                }
            }
        }
    }

    fn send_updates(&mut self) {
        let Some(socket) = self.socket.as_mut() else {
            return;
        };
        if self.remotes.is_empty() {
            socket.flush();
            return;
        }
        let all = self.sim.replicated();
        let tick = self.sim.tick;
        for (p, r) in self.remotes.iter_mut() {
            let me = all.iter().find(|(e, _)| e.owner == Some(*p));
            let Some(&(me, _)) = me else { continue };
            let at = DVec3::from_array(me.pos);
            let bubble = self.sim.bubbles.of(*p);
            let candidates: Vec<Candidate> = all
                .iter()
                .filter_map(|(e, changed)| {
                    let pos = DVec3::from_array(e.pos);
                    let d = pos.distance(at);
                    let near = d <= INTEREST_RADIUS || bubble.is_some_and(|b| b.contains(pos));
                    near.then_some(Candidate {
                        state: *e,
                        changed: *changed,
                        priority: if e.id == me.id { 0.0 } else { d.max(1.0) },
                    })
                })
                .collect();
            // Reliable news first, at most RELIABLE_BYTES a packet (the rest
            // goes out again soon); entities fill what is left.
            let mut reliable = r.rel_out.due(tick, RESEND_TICKS);
            let mut used = 0;
            let fit = reliable
                .iter()
                .take_while(|(_, m)| {
                    used += 4 + m.wire_size();
                    used <= RELIABLE_BYTES
                })
                .count();
            reliable.truncate(fit.max(1).min(reliable.len()));
            let rel_bytes: usize = reliable.iter().map(|(_, m)| 4 + m.wire_size()).sum();
            let budget = (UPDATE_BUDGET + RELIABLE_RESERVE)
                .saturating_sub(rel_bytes)
                .max(200);
            let (entities, removed) = r.view.build(tick, &candidates, budget);
            let ack = self.players.get(p).map_or(0, |i| i.ack);
            socket.send(
                *p,
                &ServerMsg::Update {
                    tick,
                    ack,
                    rel_ack: r.rel_in.ack(),
                    reliable,
                    entities,
                    removed,
                },
            );
        }
        socket.flush();
    }

    /// Ends the session cleanly: every remote player is told (reliably) and
    /// leaves; waits up to `wait` for them to confirm.
    pub fn end_session(&mut self, reason: &str, wait: Duration) {
        self.tell_all(ToClient::SessionEnd {
            reason: reason.to_string(),
        });
        let start = Instant::now();
        while start.elapsed() < wait && self.remotes.values().any(|r| r.rel_out.unconfirmed() > 0) {
            self.tick();
            std::thread::sleep(Duration::from_millis(5));
        }
        for b in self.bots.values() {
            b.ctl.stop.store(true, Ordering::Relaxed);
        }
        for slot in std::mem::take(&mut self.bots).into_keys() {
            self.sim.herobot_stand(slot);
        }
        self.socket = None;
        self.remotes.clear();
        let remote: Vec<PlayerId> = self
            .players
            .iter()
            .filter(|(_, i)| i.remote)
            .map(|(p, _)| *p)
            .collect();
        for p in remote {
            self.players.remove(&p);
            self.sim.remove_hero(p);
        }
    }

    /// A player wakes the Herobot of `slot` (standing near them on the
    /// plaza), or sends a woken one home.
    pub fn herobot(&mut self, by: PlayerId, slot: u8) {
        if slot as usize >= crate::herobots::SLOTS {
            return;
        }
        let near = |sim: &mut Sim, at: DVec3| {
            sim.hero_of(by)
                .and_then(|h| sim.position(h))
                .is_some_and(|p| p.distance(at) <= crate::herobots::REACH)
        };
        if let Some(b) = self.bots.get(&slot) {
            // Out already: sent home by someone near it.
            let hero = self
                .sim
                .herobots_out()
                .into_iter()
                .find(|(s, _)| *s == slot)
                .map(|(_, id)| id);
            let close = hero
                .and_then(|id| self.sim.position(id))
                .is_some_and(|at| near(&mut self.sim, at));
            if close || hero.is_none() {
                b.ctl.home.store(true, Ordering::Relaxed);
            }
            return;
        }
        let Some(at) = self.sim.herobot_idle_at(slot) else {
            return;
        };
        if !near(&mut self.sim, at) {
            return;
        }
        // The team has ten places, Herobots included.
        if self.players.len() + self.bots.values().filter(|b| b.player.is_none()).count()
            >= MAX_PLAYERS
        {
            self.tell_player(by, "The team is full: no room for a Herobot.");
            return;
        }
        let Some(lifetime) = self.sim.sheet(by).map(|s| s.lifetime) else {
            return;
        };
        let Some((home, _)) = self.sim.herobot_home(slot) else {
            return;
        };
        // Single player has no socket: open one on loopback, for the
        // Herobots only.
        if self.port.is_none() && self.listen(("127.0.0.1", 0)).is_err() {
            return;
        }
        let Some(port) = self.port else { return };
        let name = crate::herobots::name(slot);
        let ctl = Arc::new(crate::herobot::Ctl::default());
        let params = crate::herobot::Params {
            addr: SocketAddr::from(([127, 0, 0, 1], port)),
            name: name.clone(),
            slot,
            lifetime,
            seed: self.sim.seed.0 ^ (self.sim.tick << 8) ^ slot as u64,
            taken: self.sim.elements(),
            home,
            solids: self.sim.solids(),
            ctl: ctl.clone(),
        };
        self.sim.herobot_leave(slot);
        self.arrivals.insert(name, at + DVec3::Y * 0.2);
        self.bots.insert(
            slot,
            BotRun {
                ctl,
                handle: crate::herobot::spawn(params),
                player: None,
                started: Instant::now(),
            },
        );
    }

    /// About once a second every remote player hears where the others'
    /// heroes are, so teammates stay on the maps however far away.
    fn tell_mates(&mut self) {
        if self.remotes.is_empty() || !self.sim.tick.is_multiple_of(TICK_HZ as u64) {
            return;
        }
        let all = self.sim.hero_positions();
        for (p, r) in self.remotes.iter_mut() {
            // Still catching up on a join's news: the next one will do.
            if r.rel_out.unconfirmed() > 24 {
                continue;
            }
            let mates: Vec<(PlayerId, [f32; 3])> = all
                .iter()
                .filter(|(q, _)| q != p)
                .take(hw_net::protocol::MAX_MATES)
                .map(|(q, at)| (*q, [at.x as f32, at.y as f32, at.z as f32]))
                .collect();
            r.rel_out.push(ToClient::Mates { mates });
        }
    }

    /// What an augment is called in a line of chat.
    fn augment_words(a: hw_net::Augment) -> String {
        let name = crate::augments::Effect::of(a).map_or("augment", |e| e.name());
        format!(
            "{} {name} augment (+{}%)",
            crate::augments::Grade::of(a).name().to_lowercase(),
            a.percent
        )
    }

    fn name_of(&self, player: PlayerId) -> String {
        self.players
            .get(&player)
            .map_or_else(|| "another hero".to_string(), |p| p.name.clone())
    }

    fn stand_apart(&mut self, a: PlayerId, b: PlayerId) -> f64 {
        let all = self.sim.hero_positions();
        let at = |p: PlayerId| all.iter().find(|(q, _)| *q == p).map(|(_, v)| *v);
        match (at(a), at(b)) {
            (Some(x), Some(y)) => x.distance(y),
            _ => f64::MAX,
        }
    }

    /// `from` offers the augment at `bag` to `to`: it is theirs to take
    /// within a minute, and meanwhile it stays in the bag. One offer at a
    /// time per giver; the receiver sees it as a prompt.
    pub fn offer_augment(&mut self, from: PlayerId, bag: usize, to: PlayerId) {
        let Some(sheet) = self.sim.sheet(from) else {
            return;
        };
        let Some(&augment) = sheet.bag.get(bag) else {
            return;
        };
        if to == from || !self.players.contains_key(&to) {
            self.tell_player(from, "There is nobody to give that to.");
            return;
        }
        if self.stand_apart(from, to) > TRADE_REACH {
            let name = self.name_of(to);
            self.tell_player(from, &format!("{name} is too far away to trade with."));
            return;
        }
        self.withdraw_offers(|o| o.from == from);
        self.offers.push(AugmentOffer {
            from,
            to,
            augment,
            at: self.sim.tick,
        });
        let (mine, theirs) = (self.name_of(from), self.name_of(to));
        let words = Self::augment_words(augment);
        self.tell_player(from, &format!("You offered {theirs} a {words}."));
        self.tell_player(to, &format!("{mine} offers you a {words}."));
        self.tell(
            to,
            ToClient::AugmentOffer {
                from,
                augment,
                open: true,
            },
        );
    }

    /// `by` answers the offer `from` made.
    pub fn answer_offer(&mut self, by: PlayerId, from: PlayerId, accept: bool) {
        let Some(i) = self
            .offers
            .iter()
            .position(|o| o.from == from && o.to == by)
        else {
            return;
        };
        let offer = self.offers.remove(i);
        self.tell(
            by,
            ToClient::AugmentOffer {
                from,
                augment: offer.augment,
                open: false,
            },
        );
        let (giver, taker) = (self.name_of(from), self.name_of(by));
        let words = Self::augment_words(offer.augment);
        if !accept {
            self.tell_player(from, &format!("{taker} turned down your {words}."));
            return;
        }
        if self.stand_apart(from, by) > TRADE_REACH {
            self.tell_player(by, &format!("{giver} is too far away now."));
            self.tell_player(from, &format!("{taker} is too far away to take it."));
            return;
        }
        match self.sim.pass_augment(from, by, offer.augment) {
            Ok(()) => {
                self.tell_player(from, &format!("{taker} took your {words}."));
                self.tell_player(by, &format!("You took {giver}'s {words}."));
            }
            Err(why) => {
                self.tell_player(from, &format!("The trade with {taker} failed: {why}"));
                self.tell_player(by, &format!("The trade with {giver} failed: {why}"));
            }
        }
    }

    /// Ends the offers `which` picks, telling their receivers.
    fn withdraw_offers(&mut self, which: impl Fn(&AugmentOffer) -> bool) {
        let (gone, kept): (Vec<_>, Vec<_>) = std::mem::take(&mut self.offers)
            .into_iter()
            .partition(&which);
        self.offers = kept;
        for o in gone {
            self.tell(
                o.to,
                ToClient::AugmentOffer {
                    from: o.from,
                    augment: o.augment,
                    open: false,
                },
            );
            let words = Self::augment_words(o.augment);
            self.tell_player(o.from, &format!("Your offer of a {words} ended."));
        }
    }

    /// Offers that timed out, or whose players left, end.
    fn mind_offers(&mut self) {
        if self.offers.is_empty() {
            return;
        }
        let now = self.sim.tick;
        let live: Vec<PlayerId> = self.players.keys().copied().collect();
        self.withdraw_offers(|o| {
            now.saturating_sub(o.at) > OFFER_SECONDS * TICK_HZ as u64
                || !live.contains(&o.from)
                || !live.contains(&o.to)
        });
    }

    /// Tells one player a message of its own.
    fn tell(&mut self, player: PlayerId, msg: ToClient) {
        match self.remotes.get_mut(&player) {
            Some(r) => {
                r.rel_out.push(msg);
            }
            None => self.local_news.push(msg),
        }
    }

    /// Tells one player something (a line in their chat).
    fn tell_player(&mut self, player: PlayerId, text: &str) {
        let msg = ToClient::Chat {
            from: player,
            text: text.to_string(),
        };
        match self.remotes.get_mut(&player) {
            Some(r) => {
                r.rel_out.push(msg);
            }
            None => self.local_news.push(msg),
        }
    }

    /// Looks after the Herobots: one whose thread ended without ever
    /// joining (or after leaving) gives its place back.
    fn mind_herobots(&mut self) {
        if self.bots.is_empty() || !self.sim.tick.is_multiple_of(TICK_HZ as u64) {
            return;
        }
        let gone: Vec<u8> = self
            .bots
            .iter()
            .filter(|(_, b)| match b.player {
                None => b.handle.is_finished() || b.started.elapsed() > BOT_JOIN_WITHIN,
                Some(p) => !self.players.contains_key(&p),
            })
            .map(|(s, _)| *s)
            .collect();
        for slot in gone {
            if let Some(b) = self.bots.remove(&slot) {
                b.ctl.stop.store(true, Ordering::Relaxed);
            }
            self.sim.herobot_stand(slot);
        }
    }

    /// Saves the world to `path`.
    pub fn save_world(&mut self, path: &Path) -> std::io::Result<()> {
        self.world_save().write(path)
    }

    /// Loads a save into this host's world (same seed).
    pub fn load_world(&mut self, path: &Path) -> std::io::Result<()> {
        let save = WorldSave::read(path)?;
        self.restore(&save).map_err(std::io::Error::other)
    }
}

/// A player's looks as news for the others, in pieces.
fn look_news(player: PlayerId, look: &[u8]) -> Vec<ToClient> {
    hw_net::look::pieces(look)
        .into_iter()
        .map(|(part, parts, bytes)| ToClient::Look {
            player,
            part,
            parts,
            bytes,
        })
        .collect()
}
