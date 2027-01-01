/*
    Copyright (C) 2026 The AiQuokkaWannabe Authors <https://github.com/ai-quokka-wannabe/master-control>

    This program is free software: you can redistribute it and/or modify it under the terms of
    the GNU General Public License as published by the Free Software Foundation, either version
    3 of the License, or (at your option) any later version.

    This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY;
    without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.
    See the GNU General Public License for more details.

    You should have received a copy of the GNU General Public License along with this program.
    If not, see <https://www.gnu.org/licenses/>.
*/

//! The heartbeat: dt is sacred, the wall clock is the degree of freedom, and this loop is the
//! single place in the process where a wall clock exists (the keepalive constants being the one
//! other permitted glance - both taken here).
//!
//! The pacing mechanism is Fiedler's: a fixed-dt accumulator with a clamp on the ticks stepped
//! per iteration, because without the clamp one long stall becomes an unbounded catch-up burst.
//! Falling behind is loud - an overrun counter and a "can't keep up" line - and when the clamp
//! fires the unpaid debt is dropped rather than carried: later ticks run late, simulation time
//! never stretches, and the log is tick-indexed either way.

// The one clock rule, stated where it is kept: this module owns the wall clock - the pacing
// accumulator, the keepalive, the Disk header's start time - and nothing else in the crate may
// touch one (clippy.toml). The allow is the visible, greppable exception the rule wants.
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

use crate::link_dll::{
    Actions, Connection, Derez, Hello, LNK_OK, LinkDll, Listener, Message, PROTOCOL_VERSION,
    ROLE_CREATURE_HOST, ROLE_SPECTATOR, Refused, TickStateHeader, Welcome,
};
use crate::physics::{BodyBounds, FIRST_BODY, TICK_SECONDS, state_hash, world_definition};
use crate::record::InputLog;
use crate::roster::{Admission, DerezRefusal, Model, Roster};
use crate::script::{blinker_derezzes_at, set_dressing};
use crate::stager::{ActionStager, Applied, Intent, Verdict};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// The knobs, defaulted to the published contract. Tests shrink the keepalive numbers; the
/// binary never does.
pub struct Config {
    pub keepalive_ping: Duration,
    pub keepalive_dead: Duration,
    /// Messages processed per connection per tick - the minimal flood posture. A peer with more
    /// to say than this keeps it queued in its own socket; a runaway local host cannot buy more
    /// of this loop than the quota sells.
    pub quota_per_tick: u32,
    /// Ticks stepped at most per loop iteration - the clamp on the accumulator.
    pub max_catch_up: u32,
    /// How long an accepted knock may take to finish its handshake. Short, deliberately: the
    /// handshake blocks this loop, so a slow talker stalls the world for at most this long - a
    /// quarter second by default, eight ticks, paid back loudly as overruns and never silently.
    pub handshake_timeout: Duration,
    pub verbose: bool,
    /// Where to write the Disk - the state log, what the world said in the wire's own bytes.
    /// None records nothing.
    pub disk: Option<std::path::PathBuf>,
    /// The size at which a Disk rolls over to the next file, in bytes: the named file first,
    /// then `<stem>.0002.disk`, `.0003` and on, each one whole - a file opens at the tick the
    /// one before it closed with and with the live roster's REZ at its head, as a late joiner
    /// is told, so any one of them replays alone. Zero never rolls. A full world writes about
    /// fifty-five megabytes an hour; the default rolls a little more often than hourly.
    pub disk_roll_bytes: u64,
    /// Where to write the input log - every intent judged and applied, and the periodic hash.
    pub input_log: Option<std::path::PathBuf>,
    /// Ticks between hashes in the input log: 32 is once a second.
    pub hash_every: u32,
    /// The run's master seed (`--seed`, zero by default): the root of every seeded draw - the
    /// smell's counting noise here, the food's placement and taste through [`Config::food`]'s
    /// seed, which the caller derives from it ([`crate::food::FoodSettings::new`]). In the input
    /// log's header, so Clu draws the same.
    pub master_seed: u64,
    /// How much food the world holds and which: written into the input log's header so Clu
    /// re-places the same orbs. Placed at world start, eaten by the mouths, told in every
    /// TICK_STATE.
    pub food: crate::food::FoodSettings,
    /// The fraction of radiance and acoustic energy a surface returns per bounce: told to every
    /// client in `WELCOME`, recorded in the Disk's header and the input log's.
    pub reflection_attenuation: f32,
    /// The floor's solutes' leach rate and fade (solutes.rs): world settings, outside the state
    /// hash, in the input log's header so Clu lays the same floor.
    pub solutes: crate::solutes::SoluteSettings,
    /// The floor's thermal map and the pillars' heat: the world's temperature field (heat.rs),
    /// in the input log's header so Clu warms the same air.
    pub heat: crate::heat::HeatSettings,
}

impl Config {
    /// The settings the world opens with, as the input log's header carries them.
    #[must_use]
    pub fn launch(&self) -> crate::record::Launch {
        crate::record::Launch {
            master_seed: self.master_seed,
            food: self.food,
            reflection_attenuation: self.reflection_attenuation,
            heat: self.heat,
            solutes: self.solutes,
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Config {
            keepalive_ping: Duration::from_millis(crate::link_dll::KEEPALIVE_PING_MILLIS),
            keepalive_dead: Duration::from_millis(crate::link_dll::KEEPALIVE_DEAD_MILLIS),
            quota_per_tick: 64,
            max_catch_up: 4,
            handshake_timeout: Duration::from_millis(250),
            verbose: false,
            disk: None,
            disk_roll_bytes: 48 * 1024 * 1024,
            input_log: None,
            hash_every: 32,
            master_seed: crate::DEFAULT_MASTER_SEED,
            food: crate::food::FoodSettings::new(
                crate::food::DEFAULT_DENSITY,
                crate::DEFAULT_MASTER_SEED,
            ),
            reflection_attenuation: crate::DEFAULT_REFLECTION_ATTENUATION,
            solutes: crate::solutes::SoluteSettings::default(),
            heat: crate::heat::HeatSettings::default(),
        }
    }
}

struct Citizen {
    connection: Connection,
    client_id: u64,
    role: u8,
    last_heard: Instant,
    last_pinged: Instant,
    /// What this citizen may still say before the next tick, across all polls.
    remaining: u32,
}

/// The world server: one listener, the citizens, the scripted world, the stager, the counters.
pub struct Heartbeat {
    listener: Listener,
    config: Config,
    citizens: Vec<Citizen>,
    stager: ActionStager,
    roster: Roster,
    tick: u64,
    next_client_id: u64,
    overruns: u64,
    /// This world's fingerprint, as the DLL computed it: the door judges by it, WELCOME says it.
    world_fingerprint: u64,
    /// The Disk: a citizen whose socket is a file, told everything every citizen is told.
    disk: Option<Disk>,
    /// The input log, when one was asked for.
    input_log: Option<InputLog>,
    /// The wire, kept for the Disk's rollover: the next file opens through it.
    wire: LinkDll,
    /// A rollover failed and has not succeeded since: it is retried on every judged tick, but
    /// said once rather than four times a second.
    disk_roll_failing: bool,
}

/// One change to the roster, in the order it happened - the order is the record. A DEREZ
/// followed by a REZ of the same identity in one drain is a body swapped, and told the other
/// way round it is a body gone; the log, the Disk and every citizen hear the changes in the
/// one order the world made them.
enum Change {
    /// A body rezzed or adopted, with the bounds it was admitted under - captured then, because
    /// the resident may be gone again by the time the change is told.
    Rez { model: Model, bounds: BodyBounds },
    /// A body that left.
    Derez(u32),
    /// An orphan taken up by steering: the log's business alone, ownership being nothing the
    /// wire carries.
    Claim(u32),
}

/// The Disk being written: the file's connection, and what the rollover needs to name the next.
struct Disk {
    connection: Connection,
    /// The file being written.
    path: std::path::PathBuf,
    /// The path the operator named; the numbered files derive from it.
    named: std::path::PathBuf,
    /// This file's number: the named file is 1, and the rollovers count from 2.
    number: u32,
}

impl Disk {
    /// An earlier run's first rolled file beside `named`, if one is there. A new recording beside
    /// it would roll onto it - and onto every later one - and leave one set of numbered files
    /// that is half this life and half another, so the world refuses to start one there. It
    /// never deletes what an operator recorded: moving it is the operator's call.
    fn stale_roll(named: &std::path::Path) -> Option<std::path::PathBuf> {
        let first_roll = Disk::path_for(named, 2);
        first_roll.exists().then_some(first_roll)
    }

    /// `<stem>.NNNN.disk` beside the named file, for number two and on.
    fn path_for(named: &std::path::Path, number: u32) -> std::path::PathBuf {
        if number <= 1 {
            return named.to_path_buf();
        }
        let stem = named
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_default();
        named.with_file_name(format!("{stem}.{number:04}.disk"))
    }

    /// The file's size on disk, as the rollover judges it; zero when it cannot be read, which
    /// merely postpones the roll rather than forcing one.
    fn bytes(&self) -> u64 {
        std::fs::metadata(&self.path)
            .map(|metadata| metadata.len())
            .unwrap_or(0)
    }
}

impl Heartbeat {
    /// Listen and stand ready. Port 0 asks the operating system; [`Heartbeat::port`] answers.
    pub fn new(wire: &LinkDll, port: u16, config: Config) -> Result<Heartbeat, String> {
        let world_fingerprint = wire.world_fingerprint(&world_definition());
        let start_unix_seconds = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|since| since.as_secs())
            .unwrap_or(0);

        // The Disk opens with the world's own facts, as a WELCOME would state them; the roster
        // as it opens - the guest - is told to it first, exactly as to a late joiner.
        // The world opens from its launch settings - the food placed once, the smell's noise
        // seeded from the master seed, the air warmed, the floor laid - as Clu opens it again
        // from the input log's header.
        let launch = config.launch();
        let roster = launch.roster()?;
        log_info(&format!(
            "the world holds {} orbs of food (density {} per 100 m^2, master seed {}).",
            roster.food().len(),
            config.food.density,
            config.master_seed
        ));
        let disk = match &config.disk {
            Some(path) => {
                if let Some(stale) = Disk::stale_roll(path) {
                    return Err(format!(
                        "an earlier recording's rolled Disk file {} sits beside {}, and this run would roll onto it - move the old files away or name another Disk; the world never overwrites a recording",
                        stale.display(),
                        path.display()
                    ));
                }
                let connection = open_disk(
                    wire,
                    path,
                    world_fingerprint,
                    0,
                    config.reflection_attenuation,
                    &roster,
                )?;
                log_info(&format!("recording the world to {}.", path.display()));
                Some(Disk {
                    connection,
                    path: path.clone(),
                    named: path.clone(),
                    number: 1,
                })
            }
            None => None,
        };
        let input_log = match &config.input_log {
            Some(path) => {
                let mut fingerprint = [0u8; 32];
                (wire.vtable().protocol_fingerprint)(fingerprint.as_mut_ptr());
                let mut log = InputLog::create(
                    path,
                    PROTOCOL_VERSION,
                    &fingerprint,
                    world_fingerprint,
                    0,
                    start_unix_seconds,
                    config.hash_every,
                )
                .map_err(|error| {
                    format!(
                        "could not open the input log at {}: {error}",
                        path.display()
                    )
                })?;
                log.launch(&launch);
                log_info(&format!("logging every intent to {}.", path.display()));
                Some(log)
            }
            None => None,
        };

        Ok(Heartbeat {
            listener: wire.listen(port, world_fingerprint)?,
            world_fingerprint,
            disk,
            input_log,
            wire: *wire,
            disk_roll_failing: false,
            config,
            citizens: Vec::new(),
            stager: ActionStager::default(),
            roster,
            tick: 0,
            next_client_id: 1,
            overruns: 0,
        })
    }

    #[must_use]
    pub fn port(&self) -> u16 {
        self.listener.port()
    }

    #[must_use]
    pub fn overruns(&self) -> u64 {
        self.overruns
    }

    /// Turn the world until `stop` says otherwise. The pacing clock lives in this function; the
    /// module's other wall-clock reads are the keepalive's and the log and Disk headers' start
    /// time, none of which reaches the simulated state.
    pub fn run(&mut self, stop: &AtomicBool) {
        let dt = Duration::from_secs_f64(f64::from(TICK_SECONDS));
        let mut next_tick_time = Instant::now() + dt;

        while !stop.load(Ordering::Relaxed) {
            self.admit();
            self.listen_to_citizens();
            self.keepalive();

            let now = Instant::now();
            if now < next_tick_time {
                std::thread::sleep((next_tick_time - now).min(Duration::from_millis(2)));
                continue;
            }

            // The accumulator: step every tick the wall clock owes, up to the clamp.
            let mut stepped: u32 = 0;
            while Instant::now() >= next_tick_time && stepped < self.config.max_catch_up {
                self.step_one_tick();
                next_tick_time += dt;
                stepped += 1;
            }
            if stepped == self.config.max_catch_up && Instant::now() >= next_tick_time {
                // The clamp fired with debt still owed: drop the debt loudly. Later ticks run
                // late; simulation time never stretches; the spiral of death stays closed.
                self.overruns += 1;
                log_warn(&format!(
                    "can't keep up - tick {} ran long; {} overrun(s) so far, the unpaid time is dropped",
                    self.tick, self.overruns
                ));
                next_tick_time = Instant::now() + dt;
            }
        }
        if let Some(log) = self.input_log.as_mut() {
            log.end(self.tick);
        }
        log_info("the world stops on request - Master Control out.");
    }

    /// One knock per turn is plenty; the handshake blocks, so the timeout is the whole budget.
    fn admit(&mut self) {
        #[allow(clippy::cast_possible_truncation)]
        let timeout_ms = self.config.handshake_timeout.as_millis() as u32;
        if let Some((mut connection, hello)) = self.listener.accept(timeout_ms) {
            let client_id = self.next_client_id;
            self.next_client_id += 1;

            let welcome = Welcome {
                current_tick: self.tick,
                nominal_dt_seconds: TICK_SECONDS,
                #[allow(clippy::cast_possible_truncation)]
                client_id: client_id as u32,
                world_fingerprint: self.world_fingerprint,
                reflection_attenuation: self.config.reflection_attenuation,
                reserved0: [0; 4],
            };
            // The late joiner is told every body before its first tick, verbatim - the same
            // REZ the first citizen heard, so an hour's lateness costs nothing but the hour.
            let mut told = connection.send_welcome(&welcome) == LNK_OK;
            for model in self.roster.models() {
                told = told && send_model(&mut connection, model);
            }
            if told && connection.flush().is_ok() {
                log_info(&format!(
                    "client {client_id} joined as {} and was told {} body(ies).",
                    role_name(&hello),
                    self.roster.len()
                ));
                let now = Instant::now();
                self.citizens.push(Citizen {
                    connection,
                    client_id,
                    role: hello.role,
                    last_heard: now,
                    last_pinged: now,
                    remaining: self.config.quota_per_tick,
                });
            }
        }
    }

    /// Drain every citizen up to the quota; judge ACTIONS, REZ and DEREZ; answer PINGs; note
    /// who spoke. Relays owed to everyone (a body rezzed, a creature gone) are collected and
    /// sent after the drain, so a citizen is never written to while another is being read.
    fn listen_to_citizens(&mut self) {
        let next_tick = self.tick + 1;
        let verbose = self.config.verbose;
        let tick = self.tick;
        let stager = &mut self.stager;
        let roster = &mut self.roster;
        let input_log = &mut self.input_log;
        let disk = &mut self.disk;
        let mut changes: Vec<Change> = Vec::new();

        self.citizens.retain_mut(|citizen| {
            while citizen.remaining > 0 {
                match citizen.connection.poll() {
                    Ok(None) => return true,
                    Ok(Some(message)) => {
                        citizen.remaining -= 1;
                        citizen.last_heard = Instant::now();
                        match message {
                            // The role guard is belt on top of the wire's braces: a spectator's
                            // ACTIONS or REZ never reach here, because the DLL's server half
                            // already refused them and the poll error dropped the connection.
                            Message::Actions(actions) if citizen.role == ROLE_CREATURE_HOST => {
                                let sender = citizen.client_id;
                                match roster.owner_of(actions.creature_id) {
                                    None => {
                                        let verdict = Verdict::RefusedNotEmbodied {
                                            creature_id: actions.creature_id,
                                            sender,
                                        };
                                        if let Some(log) = input_log.as_mut() {
                                            log_judged(log, sender, &actions, next_tick, &[verdict]);
                                        }
                                        record_verdict(sender, verdict, verbose);
                                    }
                                    Some(owner) => {
                                        // An orphan is taken up by steering it - by a word the
                                        // world accepts, not by one it refuses: the stream is
                                        // claimed first so the verdicts are the new owner's.
                                        let claiming = owner.is_none();
                                        if claiming {
                                            stager.reassign(actions.creature_id, sender);
                                        }
                                        let verdicts = stager.feed(sender, &actions, next_tick);
                                        if claiming {
                                            if verdicts
                                                .iter()
                                                .any(|verdict| matches!(verdict, Verdict::Accepted { .. }))
                                                && roster.claim(actions.creature_id, sender)
                                            {
                                                log_info(&format!(
                                                    "client {sender} took up creature {} by steering it.",
                                                    actions.creature_id
                                                ));
                                                changes.push(Change::Claim(actions.creature_id));
                                            } else {
                                                stager.release(actions.creature_id);
                                            }
                                        }
                                        if let Some(log) = input_log.as_mut() {
                                            log_judged(log, sender, &actions, next_tick, &verdicts);
                                        }
                                        for verdict in verdicts {
                                            record_verdict(sender, verdict, verbose);
                                        }
                                    }
                                }
                            }
                            Message::Rez {
                                header,
                                vertices,
                                triangles,
                                materials,
                            } if citizen.role == ROLE_CREATURE_HOST => {
                                let sender = citizen.client_id;
                                let creature_id = header.creature_id;
                                let model = Model {
                                    header,
                                    vertices,
                                    triangles,
                                    materials,
                                };
                                let owner_before = roster.owner_of(creature_id).flatten();
                                let admission = roster.rez(sender, model.clone());
                                // A refusal is a letter to the one host that was refused -
                                // by name, the same name the log gets - and the Disk hears
                                // it as it hears every letter. It changes nothing else.
                                if let Some(reason) = admission.wire_reason() {
                                    let letter = Refused {
                                        tick,
                                        creature_id,
                                        reason,
                                        reserved0: [0; 3],
                                    };
                                    let _ = citizen.connection.send_refused(&letter);
                                    if let Some(disk) = disk.as_mut() {
                                        let _ = disk.connection.send_refused(&letter);
                                    }
                                }
                                match admission {
                                    Admission::Embodied => {
                                        stager.reassign(creature_id, sender);
                                        log_info(&format!(
                                            "client {sender} rezzed creature {creature_id} ({} vertices, {} triangles, {} materials) - embodied at tick {tick}.",
                                            model.header.vertex_count, model.header.triangle_count, model.header.material_count
                                        ));
                                        let bounds = roster.resident(creature_id).map_or(FIRST_BODY, |resident| resident.body.bounds);
                                        changes.push(Change::Rez { model, bounds });
                                    }
                                    Admission::Adopted => {
                                        // A new owner gets a fresh stream; the same owner
                                        // keeps what it staged - a new body is not a new mind.
                                        if owner_before != Some(sender) {
                                            stager.reassign(creature_id, sender);
                                        }
                                        log_info(&format!(
                                            "client {sender} rezzed creature {creature_id} again - taken up where it stands, wearing the new body."
                                        ));
                                        let bounds = roster.resident(creature_id).map_or(FIRST_BODY, |resident| resident.body.bounds);
                                        changes.push(Change::Rez { model, bounds });
                                    }
                                    Admission::RefusedOwned { owner } => log_info(&format!(
                                        "client {sender} tried to rez creature {creature_id}, which client {owner} wears - refused."
                                    )),
                                    Admission::RefusedFull => log_info(&format!(
                                        "client {sender} tried to rez creature {creature_id} into a full world ({} bodies) - refused.",
                                        roster.len()
                                    )),
                                    Admission::RefusedCrowded => log_info(&format!(
                                        "client {sender} tried to rez creature {creature_id} onto a crowded spawn pad ({} bodies, no free spot) - refused.",
                                        roster.len()
                                    )),
                                    Admission::RefusedBounds(reason) => log_info(&format!(
                                        "client {sender} tried to rez creature {creature_id} with bounds outside the world - {reason} - refused."
                                    )),
                                }
                            }
                            Message::Derez(derez) if citizen.role == ROLE_CREATURE_HOST => {
                                let sender = citizen.client_id;
                                match roster.derez(sender, derez.creature_id) {
                                    Ok(()) => {
                                        stager.release(derez.creature_id);
                                        log_info(&format!(
                                            "client {sender} derezzed creature {} - it leaves the world at tick {tick}.",
                                            derez.creature_id
                                        ));
                                        changes.push(Change::Derez(derez.creature_id));
                                    }
                                    Err(DerezRefusal::NotResident) => log_info(&format!(
                                        "client {sender} tried to derez creature {}, which nobody wears - ignored.",
                                        derez.creature_id
                                    )),
                                    Err(DerezRefusal::NotOwner { owner }) => log_info(&format!(
                                        "client {sender} tried to derez creature {}, which it does not own (owner {owner:?}) - refused.",
                                        derez.creature_id
                                    )),
                                }
                            }
                            Message::Ping(ping) => {
                                let _ = citizen.connection.send_pong(ping.nonce);
                            }
                            Message::Bye => {
                                // A leave, not a crash: the host's creatures leave with it,
                                // and every citizen hears each DEREZ.
                                let leaving = roster.leave(citizen.client_id);
                                for id in &leaving {
                                    stager.release(*id);
                                }
                                log_info(&format!(
                                    "client {} said BYE - {} creature(s) leave with it.",
                                    citizen.client_id,
                                    leaving.len()
                                ));
                                changes.extend(leaving.into_iter().map(Change::Derez));
                                stager.owner_died(citizen.client_id);
                                return false;
                            }
                            Message::Unknown(type_byte) => {
                                log_warn(&format!("client {} spoke type {type_byte}, which this build does not know - the mirror is older than the wire.", citizen.client_id));
                            }
                            _ => {}
                        }
                    }
                    Err(status) => {
                        // A crash, not a leave: the creatures stay embodied on the neutral
                        // reflex, ownerless, for the next host that rezzes them.
                        let orphaned = roster.orphan(citizen.client_id);
                        log_info(&format!(
                            "client {} is gone (status {status}) - {} creature(s) stay embodied, ownerless.",
                            citizen.client_id,
                            orphaned.len()
                        ));
                        stager.owner_died(citizen.client_id);
                        return false;
                    }
                }
            }
            true
        });

        self.relay(&changes);
    }

    /// Tell every citizen what changed in the roster, in the order it changed: each rezzed
    /// body verbatim, each leave as a DEREZ stamped with the current tick; the log hears the
    /// claims too. A citizen that cannot be told is dropped.
    fn relay(&mut self, changes: &[Change]) {
        if changes.is_empty() {
            return;
        }
        let tick = self.tick;
        if let Some(log) = self.input_log.as_mut() {
            for change in changes {
                match change {
                    Change::Rez { model, bounds } => {
                        let vertices: Vec<[f32; 3]> = model
                            .vertices
                            .iter()
                            .map(|vertex| vertex.position)
                            .collect();
                        log.rez(
                            tick,
                            model.header.creature_id,
                            bounds,
                            &vertices,
                            model.header.segment_count,
                            model.header.segment_spacing,
                        );
                    }
                    Change::Derez(creature_id) => log.derez(tick, *creature_id),
                    Change::Claim(creature_id) => log.claim(tick, *creature_id),
                }
            }
        }
        if let Some(disk) = self.disk.as_mut() {
            let disk = &mut disk.connection;
            let told = tell_changes(disk, changes, tick);
            if !(told && disk.flush().is_ok()) {
                log_warn("the Disk could not be written - recording stops here.");
                self.disk = None;
            }
        }
        let roster = &mut self.roster;
        let stager = &mut self.stager;
        let mut late_leaves: Vec<u32> = Vec::new();
        self.citizens.retain_mut(|citizen| {
            let mut alive = tell_changes(&mut citizen.connection, changes, tick);
            alive = alive && citizen.connection.flush().is_ok();
            if !alive {
                let leaving = part_with(citizen, roster, "could not be told the roster");
                stager.owner_died(citizen.client_id);
                for id in &leaving {
                    stager.release(*id);
                }
                late_leaves.extend(leaving);
            }
            alive
        });
        if !late_leaves.is_empty() {
            // A leave discovered through a failed send still owes everyone its DEREZ.
            let leaves: Vec<Change> = late_leaves.into_iter().map(Change::Derez).collect();
            self.relay(&leaves);
        }
    }

    /// The keepalive contract, this end's half: PING the quiet, reap the dead. A reaped host's
    /// creatures fall to the neutral reflex and stay embodied - the world never waits.
    fn keepalive(&mut self) {
        let now = Instant::now();
        let ping_after = self.config.keepalive_ping;
        let dead_after = self.config.keepalive_dead;
        let stager = &mut self.stager;
        let roster = &mut self.roster;

        self.citizens.retain_mut(|citizen| {
            let silence = now.duration_since(citizen.last_heard);
            if silence >= dead_after {
                let orphaned = roster.orphan(citizen.client_id);
                log_info(&format!("client {} fell silent for {silence:?} - reaped; {} creature(s) stay embodied on the neutral reflex.", citizen.client_id, orphaned.len()));
                stager.owner_died(citizen.client_id);
                return false;
            }
            if silence >= ping_after && now.duration_since(citizen.last_pinged) >= ping_after {
                citizen.last_pinged = now;
                let _ = citizen.connection.send_ping(u64::from(citizen.connection_nonce()));
                let _ = citizen.connection.flush();
            }
            true
        });
    }

    /// One tick: intents settle, every body steps by its own bounds, the set dressing moves,
    /// and every subscriber hears it.
    fn step_one_tick(&mut self) {
        self.tick += 1;
        let tick = self.tick;

        // The validator is the only path into the world: whatever the stager applied is
        // sanitised and clamped against each body's own bounds inside the roster's step.
        let stager = &mut self.stager;
        let input_log = &mut self.input_log;
        let telling = self.roster.step(tick, |creature_id| {
            let applied = stager.intent_for(creature_id, tick);
            if let Some(log) = input_log.as_mut() {
                log.applied(tick, creature_id, applied);
            }
            match applied {
                Applied::Fresh(intent) | Applied::Repeated(intent) => intent,
                Applied::Coasted => Intent::default(),
            }
        });
        if let Some(log) = input_log.as_mut() {
            if self.config.hash_every > 0 && tick.is_multiple_of(u64::from(self.config.hash_every))
            {
                log.hash(tick, state_hash(self.roster.named_bodies()));
            }
            log.flush();
        }
        let dressing = set_dressing(tick);
        let mut rows = dressing.rows;
        rows.extend(telling.rows);
        let mut events = dressing.events;
        events.extend(telling.events);
        let letters = telling.letters;
        let foods = telling.foods;

        #[allow(clippy::cast_possible_truncation)]
        let header = TickStateHeader {
            tick,
            creature_count: rows.len() as u32,
            food_count: foods.len() as u32,
        };
        let derez = blinker_derezzes_at(tick).then_some(Derez {
            tick,
            creature_id: 3,
            reserved0: [0; 4],
        });

        // The Disk first: it is told everything, every letter included - the record is whole.
        if let Some(disk) = self.disk.as_mut() {
            let disk = &mut disk.connection;
            let mut told = disk.send_tick_state(&header, &rows, &foods) == LNK_OK;
            if told && let Some(derez) = &derez {
                told = disk.send_derez(derez) == LNK_OK;
            }
            for event in &events {
                told = told && disk.send_event(event) == LNK_OK;
            }
            for letter in &letters {
                told = told && disk.send_proprioception(&letter.header, &letter.contacts) == LNK_OK;
            }
            if !(told && disk.flush().is_ok()) {
                log_warn("the Disk could not be written - recording stops here.");
                self.disk = None;
            }
        }
        // Per-subscriber sends, per the composable-broadcast rule: the loop is the seam
        // interest management drops into, even while everyone still hears everything.
        let roster = &mut self.roster;
        let mut late_leaves: Vec<u32> = Vec::new();
        self.citizens.retain_mut(|citizen| {
            citizen.remaining = self.config.quota_per_tick;
            let mut alive = citizen.connection.send_tick_state(&header, &rows, &foods) == LNK_OK;
            if alive && let Some(derez) = &derez {
                alive = citizen.connection.send_derez(derez) == LNK_OK;
            }
            for event in &events {
                if alive {
                    alive = citizen.connection.send_event(event) == LNK_OK;
                }
            }
            // The owner's letter, after the tick it belongs to: composed per subscriber, which
            // is the seam this loop was built as.
            for letter in letters
                .iter()
                .filter(|letter| letter.owner == citizen.client_id)
            {
                if alive {
                    alive = citizen
                        .connection
                        .send_proprioception(&letter.header, &letter.contacts)
                        == LNK_OK;
                }
            }
            alive = alive && citizen.connection.flush().is_ok();
            if !alive {
                let leaving = part_with(
                    citizen,
                    roster,
                    &format!("could not be told tick {}", header.tick),
                );
                stager.owner_died(citizen.client_id);
                for id in &leaving {
                    stager.release(*id);
                }
                late_leaves.extend(leaving);
            }
            alive
        });
        if !late_leaves.is_empty() {
            // A leave discovered through a failed send still owes everyone its DEREZ.
            let leaves: Vec<Change> = late_leaves.into_iter().map(Change::Derez).collect();
            self.relay(&leaves);
        }
        // Last, once everything this tick owed the Disk is on it - the late leaves included.
        self.roll_the_disk_if_due(tick);
    }
}

/// A citizen whose socket failed while being written to is either gone (a crash: its creatures
/// stay embodied, ownerless) or had already said BYE and hung up before this end read it (a
/// leave: its creatures leave with it). Only a BYE within the remaining allowance counts.
/// If it is further back in the queue, the failed send counts as a crash. Returns the ids
/// that leave.
fn part_with(citizen: &mut Citizen, roster: &mut Roster, what_failed: &str) -> Vec<u32> {
    // Looking for a farewell spends the same allowance as the ordinary drain. The world
    // still owes the other citizens their tick if this one keeps talking after a failed send.
    let mut said_bye = false;
    for _ in 0..citizen.remaining {
        match citizen.connection.poll() {
            Ok(Some(Message::Bye)) => {
                said_bye = true;
                break;
            }
            Ok(Some(_)) => {}
            Ok(None) | Err(_) => break,
        }
    }
    if said_bye {
        let leaving = roster.leave(citizen.client_id);
        log_info(&format!(
            "client {} {what_failed} - it had said BYE; {} creature(s) leave with it.",
            citizen.client_id,
            leaving.len()
        ));
        leaving
    } else {
        let orphaned = roster.orphan(citizen.client_id);
        log_info(&format!(
            "client {} {what_failed} - dropped; {} creature(s) stay embodied, ownerless.",
            citizen.client_id,
            orphaned.len()
        ));
        Vec::new()
    }
}

impl Heartbeat {
    /// The rollover: once the file has reached the configured size, this tick - already told to
    /// it whole - is the last it holds. It closes with BYE as a world does, and the next file
    /// opens at this tick with the live roster at its head, so either replays alone. Judged
    /// every eighth tick, because a size is a syscall and a quarter second of overshoot is
    /// nothing against the limit.
    fn roll_the_disk_if_due(&mut self, tick: u64) {
        if self.config.disk_roll_bytes == 0 || !tick.is_multiple_of(8) {
            return;
        }
        let Some(disk) = self.disk.as_ref() else {
            return;
        };
        let bytes = disk.bytes();
        if bytes < self.config.disk_roll_bytes {
            return;
        }
        let number = disk.number + 1;
        let next_path = Disk::path_for(&disk.named, number);
        match open_disk(
            &self.wire,
            &next_path,
            self.world_fingerprint,
            tick,
            self.config.reflection_attenuation,
            &self.roster,
        ) {
            Ok(connection) => {
                let previous = self.disk.replace(Disk {
                    connection,
                    path: next_path.clone(),
                    named: disk.named.clone(),
                    number,
                });
                // Dropping the old connection closes it: BYE, then the file.
                drop(previous);
                self.disk_roll_failing = false;
                log_info(&format!(
                    "the Disk rolled over at tick {tick}: {} ({bytes} bytes) closed, {} opened.",
                    Disk::path_for(&self.disk.as_ref().expect("just placed").named, number - 1)
                        .display(),
                    next_path.display()
                ));
            }
            Err(reason) => {
                if !self.disk_roll_failing {
                    log_warn(&format!(
                        "the Disk could not roll over - {reason} - recording continues in the current file, and the rollover is retried quietly every eighth tick."
                    ));
                }
                self.disk_roll_failing = true;
            }
        }
    }
}

/// A Disk opened at `start_tick` with the live roster at its head: what a late joiner is told,
/// so the file replays alone.
fn open_disk(
    wire: &LinkDll,
    path: &std::path::Path,
    world_fingerprint: u64,
    start_tick: u64,
    reflection_attenuation: f32,
    roster: &Roster,
) -> Result<Connection, String> {
    let start_unix_seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|since| since.as_secs())
        .unwrap_or(0);
    let mut disk = wire.record_open(
        path,
        world_fingerprint,
        start_tick,
        TICK_SECONDS,
        reflection_attenuation,
        start_unix_seconds,
    )?;
    for model in roster.models() {
        if !send_model(&mut disk, model) {
            return Err("the Disk refused the opening roster".to_string());
        }
    }
    disk.flush()
        .map_err(|status| format!("the Disk could not be written: status {status}"))?;
    Ok(disk)
}

/// The changes, in order, on one connection: REZ and DEREZ as the wire carries them; a claim
/// is nothing the wire says.
fn tell_changes(connection: &mut Connection, changes: &[Change], tick: u64) -> bool {
    for change in changes {
        let told = match change {
            Change::Rez { model, .. } => send_model(connection, model),
            Change::Derez(creature_id) => {
                connection.send_derez(&Derez {
                    tick,
                    creature_id: *creature_id,
                    reserved0: [0; 4],
                }) == LNK_OK
            }
            Change::Claim(_) => true,
        };
        if !told {
            return false;
        }
    }
    true
}

/// One body over one connection, the host's own rows. Queued, not flushed: the caller
/// flushes once it has said everything.
fn send_model(connection: &mut Connection, model: &Model) -> bool {
    connection.send_rez(
        &model.header,
        &model.vertices,
        &model.triangles,
        &model.materials,
    ) == LNK_OK
}

impl Citizen {
    /// A nonce with the citizen's identity in it, so a PONG in a log names its ping.
    fn connection_nonce(&self) -> u32 {
        #[allow(clippy::cast_possible_truncation)]
        {
            self.client_id as u32
        }
    }
}

fn role_name(hello: &Hello) -> &'static str {
    match hello.role {
        ROLE_SPECTATOR => "a spectator",
        ROLE_CREATURE_HOST => "a creature host",
        _ => "an unknown role the wire should have refused",
    }
}

/// The judged records for one ACTIONS message: the piggybacked previous (when the message
/// carries one) and the current, in the order the stager judged them.
fn log_judged(
    log: &mut InputLog,
    sender: u64,
    actions: &Actions,
    next_tick: u64,
    verdicts: &[Verdict],
) {
    let mut verdict = verdicts.iter().copied();
    if actions.tick > 0
        && verdicts.len() == 2
        && let Some(previous) = verdict.next()
    {
        log.judged(
            sender,
            actions.creature_id,
            actions.tick - 1,
            next_tick,
            Intent {
                forward_speed: actions.previous_forward_speed,
                turn_rate: actions.previous_turn_rate,
                vocalisation: actions.previous_vocalisation,
                joint_targets: actions.previous_joint_targets,
            },
            previous,
        );
    }
    if let Some(current) = verdict.next() {
        log.judged(
            sender,
            actions.creature_id,
            actions.tick,
            next_tick,
            Intent {
                forward_speed: actions.desired_forward_speed,
                turn_rate: actions.desired_turn_rate,
                vocalisation: actions.vocalisation_strength,
                joint_targets: actions.joint_targets,
            },
            current,
        );
    }
}

fn record_verdict(sender: u64, verdict: Verdict, verbose: bool) {
    match verdict {
        Verdict::AlreadyApplied { .. } | Verdict::BeforeFirstIntent { .. } => {
            // The resend of an applied intent, or the first word's piggyback naming the step
            // before any word could land: silence is the record, because nothing was lost.
        }
        Verdict::Accepted {
            creature_id,
            intent_tick,
        } => {
            if verbose {
                log_info(&format!(
                    "client {sender}: intent for creature {creature_id} accepted, applies at tick {intent_tick}."
                ));
            }
        }
        Verdict::RefusedStale {
            creature_id,
            intent_tick,
            next_tick,
        } => {
            log_info(&format!(
                "client {sender}: intent for creature {creature_id} tagged tick {intent_tick} arrived stale (next tick {next_tick}) - refused, on the record."
            ));
        }
        Verdict::RefusedFuture {
            creature_id,
            intent_tick,
            next_tick,
        } => {
            log_info(&format!(
                "client {sender}: intent for creature {creature_id} tagged tick {intent_tick} is beyond the window (next tick {next_tick}) - refused, never queued."
            ));
        }
        Verdict::RefusedNotOwner {
            creature_id,
            sender: refused,
        } => {
            log_info(&format!(
                "client {refused}: creature {creature_id} has one intent stream and this is not it - refused."
            ));
        }
        Verdict::RefusedNotEmbodied {
            creature_id,
            sender: refused,
        } => {
            log_info(&format!(
                "client {refused}: creature {creature_id} is nobody's body - rez it first; intent refused."
            ));
        }
    }
}

fn log_info(message: &str) {
    println!("[INFO] {message}");
}

fn log_warn(message: &str) {
    println!("[WARN] {message}");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scratch::Scratch;

    // A replay gives the drain a complete queue, independent of socket timing. It also
    // refuses every send, so a relay through it takes the real failed-send path.
    fn queued_host(wire: &LinkDll, path: &std::path::Path, ping: bool, remaining: u32) -> Citizen {
        let mut disk = wire
            .record_open(path, 0, 0, TICK_SECONDS, 0.9, 0)
            .expect("record");
        if ping {
            // Identify the recording by the same process number as its scratch file.
            assert_eq!(disk.send_ping(u64::from(std::process::id())), LNK_OK);
        }
        drop(disk); // BYE follows the optional PING
        let (connection, _) = wire.replay_open(path, 0).expect("replay");
        let now = Instant::now();
        Citizen {
            connection,
            client_id: 1,
            role: ROLE_CREATURE_HOST,
            last_heard: now,
            last_pinged: now,
            remaining,
        }
    }

    #[test]
    fn an_empty_poll_leaves_room_for_bye_in_the_same_tick() {
        let wire = LinkDll::beside_executable().expect("wire");
        let tape = Scratch::new("waiting-bye.disk");
        let empty = Scratch::new("empty-poll.disk");
        let mut world = Heartbeat::new(
            &wire,
            0,
            Config {
                quota_per_tick: 1,
                ..Config::default()
            },
        )
        .expect("world");
        let guest = crate::roster::GUEST_CREATURE_ID;
        assert!(world.roster.claim(guest, 1));
        let mut host = queued_host(&wire, &tape.0, false, 1);
        // Recording handles always return Ok(None). Keep the same citizen and allowance
        // when the next poll can finally read the farewell.
        let idle = wire
            .record_open(&empty.0, 0, 0, TICK_SECONDS, 0.9, 0)
            .expect("record");
        let farewell = std::mem::replace(&mut host.connection, idle);
        world.citizens.push(host);
        world.listen_to_citizens();
        assert_eq!(world.roster.owner_of(guest), Some(Some(1)));
        world.citizens[0].connection = farewell;
        world.listen_to_citizens();
        assert_eq!(world.tick, 0);
        assert!(world.citizens.is_empty());
        assert_eq!(world.roster.owner_of(guest), None);
    }

    #[test]
    fn two_drains_without_a_step_share_one_allowance() {
        let wire = LinkDll::beside_executable().expect("wire");
        let tape = Scratch::new("two-drains.disk");
        let mut world = Heartbeat::new(
            &wire,
            0,
            Config {
                quota_per_tick: 1,
                ..Config::default()
            },
        )
        .expect("world");
        let guest = crate::roster::GUEST_CREATURE_ID;
        assert!(world.roster.claim(guest, 1));
        world.citizens.push(queued_host(&wire, &tape.0, true, 1));
        world.listen_to_citizens();
        assert_eq!(world.citizens[0].remaining, 0, "the PING was read");
        world.listen_to_citizens();
        assert_eq!(
            world.roster.owner_of(guest),
            Some(Some(1)),
            "the BYE must wait"
        );
        world.step_one_tick();
        assert_eq!(world.tick, 1);
        assert!(world.citizens.is_empty());
        assert_eq!(
            world.roster.owner_of(guest),
            None,
            "the failed tick send found the BYE"
        );
    }

    #[test]
    fn a_failed_relay_looks_for_bye_only_within_the_allowance() {
        let wire = LinkDll::beside_executable().expect("wire");
        let guest = crate::roster::GUEST_CREATURE_ID;
        for (ping, remaining, leaves) in [
            (false, 1, true),
            (true, 1, false),
            (false, 0, false),
            (true, 2, true),
        ] {
            let tape = Scratch::new("failed-relay.disk");
            let log = Scratch::new("failed-relay.log");
            let mut world = Heartbeat::new(
                &wire,
                0,
                Config {
                    input_log: Some(log.0.clone()),
                    ..Config::default()
                },
            )
            .expect("world");
            assert!(world.roster.claim(guest, 1));
            world
                .citizens
                .push(queued_host(&wire, &tape.0, ping, remaining));
            world.relay(&[Change::Derez(7)]);
            assert!(world.citizens.is_empty());
            assert_eq!(
                world.roster.owner_of(guest),
                if leaves { None } else { Some(None) }
            );
            drop(world);
            let log = std::fs::read_to_string(&log.0).expect("log");
            assert_eq!(
                log.lines().any(|line| line == format!("derez 0 {guest}")),
                leaves
            );
        }
    }

    #[test]
    fn a_disk_beside_an_earlier_runs_rolled_files_is_refused_and_nothing_is_deleted() {
        let named = Scratch::new("roll-guard.disk");
        assert!(
            Disk::stale_roll(&named.0).is_none(),
            "no earlier rolls: the world may record"
        );

        let first_roll = Scratch(Disk::path_for(&named.0, 2));
        std::fs::write(&first_roll.0, b"an earlier life").expect("write");
        assert_eq!(
            Disk::stale_roll(&named.0).as_deref(),
            Some(first_roll.0.as_path())
        );
        assert!(first_roll.0.exists(), "refusing deletes nothing");
    }

    #[test]
    fn the_rolled_names_count_from_two_beside_the_named_file() {
        let named = std::path::Path::new("lives/world.disk");
        assert_eq!(Disk::path_for(named, 1), named);
        assert_eq!(
            Disk::path_for(named, 2),
            std::path::Path::new("lives/world.0002.disk")
        );
    }
}
