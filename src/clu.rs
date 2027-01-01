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

//! Clu: the program that reads the record and finds out what really happened.
//!
//! The input log holds everything the world was told and did with it - every body rezzed
//! with its bounds, every leave, every intent applied at its tick, and a periodic hash of
//! the bodies and food. Clu re-simulates the world from that log alone and reports the first
//! checkpoint whose hash differs. Given the Disk of the same run, Clu compares the fields in
//! that tick's rows, floats as hex. The rows list only the orbs still present. An orb's last
//! bite, taste and odour pattern enter the hash but cannot be read from those rows.

use crate::link_dll::{LinkDll, Message};
use crate::physics::{BodyBounds, world_definition};
use crate::record::Launch;
use crate::roster::{Admission, Model, Roster};
use crate::stager::Intent;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// What Clu found.
#[derive(Clone, PartialEq, Debug)]
pub enum Verdict {
    /// Every hash on the beat agreed: the log re-simulates to the world it describes. `ended`
    /// is whether the log carries the world's own end line - without it the world stopped some
    /// other way, and whatever followed the last line was never written.
    Agreed {
        /// The last tick reached, including any empty tail skipped at the end of the log.
        ticks: u64,
        hashes: u32,
        ended: bool,
        /// The build the log was made by, when it differs from this one: a divergence found
        /// later is then "a different binary" before it is "a simulation bug".
        other_build: Option<String>,
    },
    /// The first hash that did not agree, and the diff if a Disk was given.
    Diverged {
        tick: u64,
        logged: u64,
        resimulated: u64,
        diff: Vec<String>,
    },
}

/// One parsed record of the input log.
#[derive(Clone, PartialEq, Debug)]
enum Record {
    Protocol {
        version: u32,
        fingerprint: String,
    },
    Build(String),
    World(u64),
    End {
        tick: u64,
    },
    Rez {
        tick: u64,
        creature_id: u32,
        bounds: BodyBounds,
        vertices: Vec<[f32; 3]>,
        segment_count: u32,
        segment_spacing: f32,
    },
    Derez {
        tick: u64,
        creature_id: u32,
    },
    Claim {
        tick: u64,
        creature_id: u32,
    },
    Applied {
        tick: u64,
        creature_id: u32,
        intent: Intent,
    },
    Hash {
        tick: u64,
        hash: u64,
    },
    /// The run's master seed.
    Seed(u64),
    Food(crate::food::FoodSettings),
    /// The reflection attenuation the world told its clients; the physics never reads it.
    Reflection(f32),
    /// The floor's thermal map and the pillars' heat.
    Heat(crate::heat::HeatSettings),
    /// The floor's solutes' leach rate and fade.
    Solutes(crate::solutes::SoluteSettings),
}

impl Record {
    /// Whether this record is one of the header's launch settings rather than the life's.
    fn is_launch(&self) -> bool {
        matches!(
            self,
            Record::Seed(_)
                | Record::Food(_)
                | Record::Reflection(_)
                | Record::Heat(_)
                | Record::Solutes(_)
        )
    }

    /// Whether this record is the header's statement of the wire, the world or the build, which
    /// may come before the launch settings.
    fn is_identity(&self) -> bool {
        matches!(
            self,
            Record::Protocol { .. } | Record::Build(_) | Record::World(_)
        )
    }
}

/// One launch setting into its slot; one said twice is a log written by hand.
fn once<T>(slot: &mut Option<T>, value: T, name: &str) -> Result<(), String> {
    if slot.is_some() {
        return Err(format!("the header says its {name} line twice"));
    }
    *slot = Some(value);
    Ok(())
}

/// The header's launch settings as they are read, each said once, none yet assumed.
#[derive(Default)]
struct Header {
    seed: Option<u64>,
    food: Option<crate::food::FoodSettings>,
    reflection: Option<f32>,
    heat: Option<crate::heat::HeatSettings>,
    solutes: Option<crate::solutes::SoluteSettings>,
}

impl Header {
    /// Take one launch record.
    fn take(&mut self, record: Record) -> Result<(), String> {
        match record {
            Record::Seed(seed) => once(&mut self.seed, seed, "seed"),
            Record::Food(food) => once(&mut self.food, food, "food"),
            Record::Reflection(value) => once(&mut self.reflection, value, "reflection"),
            Record::Heat(heat) => once(&mut self.heat, heat, "heat"),
            Record::Solutes(solutes) => once(&mut self.solutes, solutes, "solutes"),
            _ => Ok(()),
        }
    }

    /// The whole launch, or the words naming the first setting the header lacks. The input log
    /// is a 0.0.0 format with no backwards compatibility: a log short of a setting is from
    /// another build, and re-simulating it with a guessed default would be another world.
    fn finish(self) -> Result<Launch, String> {
        let missing = |line: &str, what: &str| {
            format!(
                "the log's header has no {line} line ({what}) - Clu builds the world from every launch setting and guesses none; a log without it is from another build, re-simulate it with the build that made it"
            )
        };
        let master_seed = self
            .seed
            .ok_or_else(|| missing("seed", "the master seed"))?;
        let food = self
            .food
            .ok_or_else(|| missing("food", "the food's density and seed"))?;
        let reflection_attenuation = self
            .reflection
            .ok_or_else(|| missing("reflection", "the reflection attenuation"))?;
        let heat = self.heat.ok_or_else(|| {
            missing(
                "heat",
                "the ambient, the floor's gradient and its direction, the pillars' heat",
            )
        })?;
        let solutes = self
            .solutes
            .ok_or_else(|| missing("solutes", "the leach rate and the solute fade"))?;
        // The food's seed is the master seed's food stream, always; another is a header edited
        // by hand, whose food and whose noise would come from two different roots.
        let owed = crate::physics::food_seed(master_seed);
        if food.seed != owed {
            return Err(format!(
                "the food line's seed {:016X} is not master seed {master_seed:016X}'s food stream {owed:016X} - the header was edited by hand",
                food.seed
            ));
        }
        Ok(Launch {
            master_seed,
            food,
            reflection_attenuation,
            heat,
            solutes,
        })
    }
}

/// The launch settings an input log's header carries - what Clu builds its world from
/// ([`Launch::roster`]) - or the words why the header cannot launch one.
///
/// # Errors
/// When a setting is missing, said twice, or one no world could have been launched with.
pub fn launch(text: &str) -> Result<Launch, String> {
    let mut header = Header::default();
    for (line_number, line) in text.lines().enumerate() {
        match parse_line(line) {
            Ok(None) => {}
            Ok(Some(record)) if record.is_identity() => {}
            Ok(Some(record)) if record.is_launch() => header
                .take(record)
                .map_err(|words| format!("line {}: {words}", line_number + 1))?,
            Ok(Some(_)) => break,
            Err(words) => return Err(format!("line {}: {words}", line_number + 1)),
        }
    }
    header.finish()
}

/// The world a log's launch settings open: the food placed again from the same settings, eaten
/// by the same mouths, the smell's noise from the same master seed, the same air warmed the
/// same way and the same floor - so the re-simulated letters are the logged life's. Light and
/// sound are the Grid's: the physics never reads the reflection attenuation, so it is only read
/// back whole.
fn open(launch: &Launch) -> Result<Roster, String> {
    launch
        .roster()
        .map_err(|words| format!("the log's food cannot be placed: {words}"))
}

/// Exactly `count` doubles as their bits after the record's name, or none.
fn doubles(words: &[&str], count: usize) -> Option<Vec<f64>> {
    if words.len() != count + 1 {
        return None;
    }
    words[1..]
        .iter()
        .map(|word| u64::from_str_radix(word, 16).ok().map(f64::from_bits))
        .collect()
}

/// The servo bounds of a rez line: after the vertices, the count and the spacing, `which` is
/// 0 for the swing and 1 for the torque; zero when the line is from before servos.
fn servo_bound(words: &[&str], which: usize) -> Result<f32, String> {
    let count: usize = if words.len() > 7 {
        words[7]
            .parse()
            .map_err(|_| "malformed rez: vertex count".to_string())?
    } else {
        0
    };
    let at = count
        .checked_mul(3)
        .and_then(|values| values.checked_add(10 + which))
        .ok_or_else(|| "malformed rez: vertex count".to_string())?;
    if words.len() > at {
        hex_f32(words[at])
    } else {
        Ok(0.0)
    }
}

fn hex_f32(word: &str) -> Result<f32, String> {
    u32::from_str_radix(word, 16)
        .map(f32::from_bits)
        .map_err(|_| format!("not a float's bit pattern: {word}"))
}

fn parse_line(line: &str) -> Result<Option<Record>, String> {
    let words: Vec<&str> = line.split_whitespace().collect();
    let Some(kind) = words.first() else {
        return Ok(None);
    };
    let number = |at: usize| -> Result<u64, String> {
        words
            .get(at)
            .and_then(|word| word.parse::<u64>().ok())
            .ok_or_else(|| format!("malformed record: {line}"))
    };
    // An identity or a count the world keeps in 32 bits: a wider number is a log written by
    // hand, never one the world wrote.
    let narrow = |at: usize| -> Result<u32, String> {
        number(at)
            .and_then(|wide| u32::try_from(wide).map_err(|_| format!("malformed record: {line}")))
    };
    // Where a field after the mesh sits: `offset` words past the vertex count's three each.
    let after_mesh = |count: u64, offset: usize| -> Result<usize, String> {
        usize::try_from(count)
            .ok()
            .and_then(|count| count.checked_mul(3))
            .and_then(|values| values.checked_add(offset))
            .ok_or_else(|| format!("malformed rez, its vertex count: {line}"))
    };
    match *kind {
        "#" | "start" | "hash_every" => Ok(None),
        "protocol" => Ok(Some(Record::Protocol {
            version: narrow(1)?,
            fingerprint: words
                .get(2)
                .ok_or_else(|| format!("malformed protocol record: {line}"))?
                .to_string(),
        })),
        "end" => Ok(Some(Record::End { tick: number(1)? })),
        "build" => Ok(Some(Record::Build(
            words
                .get(1)
                .ok_or_else(|| format!("malformed build record: {line}"))?
                .to_string(),
        ))),
        "world" => {
            let fingerprint = words
                .get(1)
                .and_then(|word| u64::from_str_radix(word, 16).ok())
                .ok_or_else(|| format!("malformed world record: {line}"))?;
            Ok(Some(Record::World(fingerprint)))
        }
        "rez" => Ok(Some(Record::Rez {
            tick: number(1)?,
            creature_id: narrow(2)?,
            bounds: BodyBounds {
                max_forward_speed: hex_f32(
                    words
                        .get(3)
                        .ok_or_else(|| format!("malformed rez: {line}"))?,
                )?,
                max_turn_rate: hex_f32(
                    words
                        .get(4)
                        .ok_or_else(|| format!("malformed rez: {line}"))?,
                )?,
                max_vocalisation_strength: hex_f32(
                    words
                        .get(5)
                        .ok_or_else(|| format!("malformed rez: {line}"))?,
                )?,
                max_contact_count: narrow(6)? as usize,
                // The servos, after the chain's spacing; a log from before servos declares none.
                max_joint_angle: servo_bound(&words, 0)?,
                max_joint_torque: servo_bound(&words, 1)?,
            },
            vertices: {
                // Older logs end at the contact count: a body without a mesh, as they were.
                let count = if words.len() > 7 { number(7)? } else { 0 };
                if count > u64::from(crate::link_dll::REZ_MAX_VERTICES) {
                    return Err("malformed rez: vertex count exceeds the wire's cap".to_string());
                }
                let mut vertices = Vec::new();
                for index in 0..count {
                    let at = after_mesh(index, 8)?;
                    let mut vertex = [0.0f32; 3];
                    for (axis, slot) in vertex.iter_mut().enumerate() {
                        *slot = hex_f32(words.get(at + axis).ok_or_else(|| {
                            format!("malformed rez, short of its vertices: {line}")
                        })?)?;
                    }
                    vertices.push(vertex);
                }
                vertices
            },
            // The chain, after the mesh; a log from before chains is a chain of one.
            segment_count: {
                let count = if words.len() > 7 { number(7)? } else { 0 };
                let at = after_mesh(count, 8)?;
                if words.len() > at { narrow(at)? } else { 1 }
            },
            segment_spacing: {
                let count = if words.len() > 7 { number(7)? } else { 0 };
                let at = after_mesh(count, 9)?;
                if words.len() > at {
                    hex_f32(words[at])?
                } else {
                    0.0
                }
            },
        })),
        "food" => {
            // The density as its bits and the food's seed in hex, and nothing else; a density
            // the world could not have launched with is a log someone wrote by hand.
            let malformed = || format!("malformed food record: {line}");
            let (Some(density), Some(seed), None) = (words.get(1), words.get(2), words.get(3))
            else {
                return Err(malformed());
            };
            let density = hex_f32(density).map_err(|_| malformed())?;
            let seed = u64::from_str_radix(seed, 16).map_err(|_| malformed())?;
            crate::food::orb_count(density).map_err(|words| format!("food record: {words}"))?;
            Ok(Some(Record::Food(crate::food::FoodSettings {
                density,
                seed,
            })))
        }
        "reflection" => {
            let malformed = || format!("malformed reflection record: {line}");
            let (Some(value), None) = (words.get(1), words.get(2)) else {
                return Err(malformed());
            };
            let value = hex_f32(value).map_err(|_| malformed())?;
            crate::reflection_attenuation(value)
                .map(|value| Some(Record::Reflection(value)))
                .map_err(|words| format!("reflection record: {words}"))
        }
        "seed" => {
            let (Some(seed), None) = (words.get(1), words.get(2)) else {
                return Err(format!("malformed seed record: {line}"));
            };
            u64::from_str_radix(seed, 16)
                .map(|seed| Some(Record::Seed(seed)))
                .map_err(|_| format!("malformed seed record: {line}"))
        }
        "heat" => {
            // Four doubles as their bits, judged as the flags judge them: a thermal map no world
            // could have been launched with is a log someone wrote by hand.
            let values =
                doubles(&words, 4).ok_or_else(|| format!("malformed heat record: {line}"))?;
            let judged = |what: &str, value: f64| {
                crate::heat::finite(what, value).map_err(|words| format!("heat record: {words}"))
            };
            Ok(Some(Record::Heat(crate::heat::HeatSettings {
                ambient_celsius: crate::heat::ambient(values[0])
                    .map_err(|words| format!("heat record: {words}"))?,
                gradient: judged("a floor gradient", values[1])?,
                gradient_direction_degrees: judged("a gradient's direction", values[2])?,
                pillar_excess: judged("a pillar's heat", values[3])?,
            })))
        }
        "solutes" => {
            let values =
                doubles(&words, 2).ok_or_else(|| format!("malformed solutes record: {line}"))?;
            let judged = |what: &str, value: f64| {
                crate::solutes::rate(what, value)
                    .map_err(|words| format!("solutes record: {words}"))
            };
            Ok(Some(Record::Solutes(crate::solutes::SoluteSettings {
                leach_rate: judged("leach-rate", values[0])?,
                fade_rate: judged("solute-fade", values[1])?,
            })))
        }
        "derez" => Ok(Some(Record::Derez {
            tick: number(1)?,
            creature_id: narrow(2)?,
        })),
        "claim" => Ok(Some(Record::Claim {
            tick: number(1)?,
            creature_id: narrow(2)?,
        })),
        "applied" => Ok(Some(Record::Applied {
            tick: number(1)?,
            creature_id: narrow(2)?,
            intent: Intent {
                forward_speed: hex_f32(
                    words
                        .get(4)
                        .ok_or_else(|| format!("malformed applied: {line}"))?,
                )?,
                turn_rate: hex_f32(
                    words
                        .get(5)
                        .ok_or_else(|| format!("malformed applied: {line}"))?,
                )?,
                vocalisation: hex_f32(
                    words
                        .get(6)
                        .ok_or_else(|| format!("malformed applied: {line}"))?,
                )?,
                // The servos, after the three; a log from before servos drove none.
                joint_targets: {
                    let mut targets = [0.0f32; crate::link_dll::TRAILING_SEGMENTS_MAX];
                    for (slot, target) in targets.iter_mut().enumerate() {
                        if let Some(word) = words.get(7 + slot) {
                            *target = hex_f32(word)?;
                        }
                    }
                    targets
                },
            },
        })),
        "hash" => Ok(Some(Record::Hash {
            tick: number(1)?,
            hash: words
                .get(2)
                .and_then(|word| u64::from_str_radix(word, 16).ok())
                .ok_or_else(|| format!("malformed hash record: {line}"))?,
        })),
        // The judged records are testimony, not input to the re-simulation: read past them. A
        // record this Clu does not know is refused, by name.
        "judged" => Ok(None),
        other => Err(format!("a record this Clu does not know: {other}")),
    }
}

/// The longest interval without residents that one record may ask Clu to step by
/// default. The heartbeat normally writes a hash every 32 ticks, even on an empty Grid.
pub const DEFAULT_MAX_EMPTY_TICKS: u64 = 1_024;

/// The re-simulation. `disk`, when given, supplies the rows to diff against at a divergence.
pub fn check(log_path: &Path, disk_path: Option<&Path>, wire: &LinkDll) -> Result<Verdict, String> {
    check_with_gap_limit(log_path, disk_path, wire, DEFAULT_MAX_EMPTY_TICKS)
}

/// Replay a life whose empty stretches may run longer between checkpoints. The limit
/// applies to each gap in turn, never to the length of the life or to an empty tail.
pub fn check_with_gap_limit(
    log_path: &Path,
    disk_path: Option<&Path>,
    wire: &LinkDll,
    max_empty_ticks: u64,
) -> Result<Verdict, String> {
    Ok(replay(log_path, disk_path, wire, max_empty_ticks)?.verdict)
}

/// Retain the last world in tests so that the fields outside the hash can be checked.
struct Replay {
    verdict: Verdict,
    #[cfg(test)]
    roster: Roster,
}

fn replay(
    log_path: &Path,
    disk_path: Option<&Path>,
    wire: &LinkDll,
    max_empty_ticks: u64,
) -> Result<Replay, String> {
    // The operator names the paths; as for a Disk, they never climb.
    for path in std::iter::once(log_path).chain(disk_path) {
        if path
            .components()
            .any(|component| matches!(component, std::path::Component::ParentDir))
        {
            return Err(format!(
                "a path Clu reads never climbs - no .. component: {}",
                path.display()
            ));
        }
    }
    let text = std::fs::read_to_string(log_path)
        .map_err(|error| format!("could not read the log at {}: {error}", log_path.display()))?;
    let own_world = wire.world_fingerprint(&world_definition());

    let own_protocol = wire.protocol_version();
    let own_fingerprint: String = {
        let mut bytes = [0u8; 32];
        (wire.vtable().protocol_fingerprint)(bytes.as_mut_ptr());
        bytes.iter().map(|byte| format!("{byte:02x}")).collect()
    };

    // The roster as the world opened: the guest, whose intents the log names by its id.
    let mut roster = Roster::with_the_guest();
    let mut pending: BTreeMap<u32, Intent> = BTreeMap::new();
    let mut pending_tick: Option<u64> = None;
    let mut ticks_stepped: u64 = 0;
    let mut last_roster_change = None;
    let mut last_hash_tick = None;
    let mut hashes_agreed: u32 = 0;
    let mut ended = false;
    let mut other_build: Option<String> = None;
    // The header's launch settings, until the first record of the life: then the world opens
    // from them, and from then on a launch setting is a log rearranged.
    let mut header = Some(Header::default());

    let step = |roster: &mut Roster, tick: u64, intents: &BTreeMap<u32, Intent>| {
        // Only a coast the world actually recorded is a coast. Filling a hole with zeroes
        // made a missing intent invisible whenever its owner was silent.
        if intents.len() != roster.len() {
            return Err(format!(
                "tick {tick}: missing applied intent for a resident"
            ));
        }
        let _ = roster.step(tick, |creature_id| intents[&creature_id]);
        Ok(())
    };

    for (line_number, line) in text.lines().enumerate() {
        let record = match parse_line(line) {
            Ok(Some(record)) => record,
            Ok(None) => continue,
            Err(words) => return Err(format!("line {}: {words}", line_number + 1)),
        };

        // A step is whole when the next record is not another intent for the same tick.
        if let Some(tick) = pending_tick
            && !matches!(record, Record::Applied { tick: same, .. } if same == tick)
        {
            step(&mut roster, tick, &pending)?;
            ticks_stepped += 1;
            pending.clear();
            pending_tick = None;
        }

        // The log is a life told forwards: a tick that goes backwards is a log that was
        // rearranged, and one that arrives after the end line is one that was appended to.
        let record_tick = match &record {
            Record::Rez { tick, .. }
            | Record::Derez { tick, .. }
            | Record::Claim { tick, .. }
            | Record::Applied { tick, .. }
            | Record::Hash { tick, .. }
            | Record::End { tick } => Some(*tick),
            _ => None,
        };
        if ended {
            return Err(format!(
                "line {}: a record after the world's end line - the log was appended to",
                line_number + 1
            ));
        }
        let at = |words: String| format!("line {}: {words}", line_number + 1);
        if record.is_launch() {
            let Some(header) = header.as_mut() else {
                return Err(at(
                    "a launch setting after the life began - the log was rearranged".to_string(),
                ));
            };
            header.take(record).map_err(at)?;
            continue;
        }
        if !record.is_identity()
            && let Some(launch) = header.take()
        {
            roster = open(&launch.finish().map_err(at)?).map_err(at)?;
        }
        // Only a completed step advances the clock. A later roster change, hash or end
        // cannot account for a missing group of intents while any resident was present.
        if let Some(tick) = record_tick {
            if tick < ticks_stepped {
                return Err(at(format!(
                    "tick {tick} after tick {ticks_stepped} - the log is out of order"
                )));
            }
            if !matches!(record, Record::Applied { .. }) && tick > ticks_stepped {
                if !roster.is_empty() {
                    return Err(at(format!(
                        "missing applied intents after tick {ticks_stepped} before the record at tick {tick}"
                    )));
                }
                match record {
                    // There is nobody left to read the fields, and no later step to take.
                    Record::End { .. } => ticks_stepped = tick,
                    // The roster is empty. Let the usual checks below name the absent
                    // creature without first stepping the world to an impossible date.
                    Record::Claim { .. } | Record::Derez { .. } => {}
                    _ => {
                        // A new resident still needs the air, heat and floor at its own
                        // tick. Check the work before stepping even once.
                        let gap = tick - ticks_stepped;
                        if gap > max_empty_ticks {
                            return Err(at(format!(
                                "{gap} empty ticks before tick {tick} exceed the limit of {max_empty_ticks}. Check the date or use clu --max-empty-ticks {gap} for a genuine gap"
                            )));
                        }
                        while ticks_stepped < tick {
                            ticks_stepped += 1;
                            step(&mut roster, ticks_stepped, &pending)?;
                        }
                    }
                }
            }
            // The heartbeat writes the hash as it completes the step. The next poll
            // can still change the roster under that same date.
            match record {
                Record::Rez { .. } | Record::Claim { .. } | Record::Derez { .. } => {
                    last_roster_change = Some(tick);
                }
                Record::Hash { .. } if tick == 0 => {
                    return Err(at("hash at tick zero, before the first step".to_string()));
                }
                Record::Hash { .. } if last_roster_change == Some(tick) => {
                    return Err(at(format!("hash after a roster change at tick {tick}")));
                }
                Record::Hash { .. } => {
                    if last_hash_tick == Some(tick) {
                        return Err(at(format!("second hash at tick {tick}")));
                    }
                    last_hash_tick = Some(tick);
                }
                _ => {}
            }
        }

        match record {
            Record::Protocol {
                version,
                fingerprint,
            } => {
                if version != own_protocol || fingerprint != own_fingerprint {
                    return Err(format!(
                        "this log was made under Link protocol {version} ({}) and this Master Control speaks {own_protocol} ({}) - re-simulate it with the build it was made with",
                        fingerprint.get(..16).unwrap_or(&fingerprint),
                        &own_fingerprint[..16]
                    ));
                }
            }
            Record::End { .. } => {
                ended = true;
            }
            Record::Build(stamp) => {
                if stamp != crate::build_info::build_hash_hex() {
                    other_build = Some(stamp);
                }
            }
            Record::World(fingerprint) => {
                if fingerprint != own_world {
                    return Err(format!(
                        "this log was made in a different world - world fingerprint {fingerprint:016X} there, {own_world:016X} here - re-simulate it with the world it was made in"
                    ));
                }
            }
            Record::Rez {
                creature_id,
                tick: _,
                bounds,
                vertices,
                segment_count,
                segment_spacing,
            } => {
                let mut model = Model::bodiless(creature_id, &bounds);
                model.header.creature_id = creature_id;
                model.header.segment_count = segment_count;
                model.header.segment_spacing = segment_spacing;
                #[allow(clippy::cast_possible_truncation)]
                {
                    model.header.vertex_count = vertices.len() as u32;
                }
                model.vertices = vertices
                    .into_iter()
                    .map(|position| crate::link_dll::RezVertex { position })
                    .collect();
                match roster.rez(0, model) {
                    Admission::Embodied | Admission::Adopted => {}
                    refused => {
                        return Err(format!(
                            "line {}: the log's rez of creature {creature_id} is refused on re-simulation: {refused:?}",
                            line_number + 1
                        ));
                    }
                }
            }
            Record::Derez { creature_id, .. } => {
                if let Err(refusal) = roster.derez(0, creature_id) {
                    return Err(format!(
                        "line {}: the log derezzes creature {creature_id}, which on re-simulation is {}",
                        line_number + 1,
                        match refusal {
                            crate::roster::DerezRefusal::NotResident => "not embodied".to_string(),
                            crate::roster::DerezRefusal::NotOwner { owner } =>
                                format!("owned by {owner:?}, not the log's host"),
                        }
                    ));
                }
            }
            Record::Claim { creature_id, .. } => {
                if roster.resident(creature_id).is_none() {
                    return Err(at(format!("the log claims absent creature {creature_id}")));
                }
                // An intervening disconnect need not appear in the log. Another claim
                // of a resident can therefore leave the replay's owner unchanged.
                roster.claim(creature_id, 0);
            }
            // The launch settings were taken above, before the life opened.
            Record::Seed(_)
            | Record::Food(_)
            | Record::Reflection(_)
            | Record::Heat(_)
            | Record::Solutes(_) => {}
            Record::Applied {
                tick,
                creature_id,
                intent,
            } => {
                if roster.resident(creature_id).is_none() {
                    return Err(format!(
                        "line {}: the log applies an intent to creature {creature_id}, which is not embodied at tick {tick} on re-simulation",
                        line_number + 1
                    ));
                }
                if pending_tick.is_none() && ticks_stepped.checked_add(1) != Some(tick) {
                    return Err(at(format!(
                        "applied tick {tick} after tick {ticks_stepped} - the log is out of order"
                    )));
                }
                pending_tick = Some(tick);
                if pending.insert(creature_id, intent).is_some() {
                    return Err(at(format!(
                        "the log applies an intent to creature {creature_id} twice at tick {tick}"
                    )));
                }
            }
            Record::Hash { tick, hash } => {
                let resimulated = roster.state_hash();
                if resimulated != hash {
                    let diff = match disk_path {
                        Some(disk) => diff_against_disk(disk, tick, &roster, wire)?,
                        None => vec![
                            "(no Disk given: re-run with the Disk to compare the rows at this checkpoint)".to_string(),
                        ],
                    };
                    let mut diff = diff;
                    if let Some(stamp) = &other_build {
                        diff.insert(
                            0,
                            format!(
                                "the log was made by build {stamp} and this is build {} - a different binary before a different world",
                                crate::build_info::build_hash_hex()
                            ),
                        );
                    }
                    return Ok(Replay {
                        verdict: Verdict::Diverged {
                            tick,
                            logged: hash,
                            resimulated,
                            diff,
                        },
                        #[cfg(test)]
                        roster,
                    });
                }
                hashes_agreed += 1;
            }
        }
    }
    // A log that is all header still owes every launch setting.
    if let Some(header) = header {
        header.finish()?;
    }
    if let Some(tick) = pending_tick {
        step(&mut roster, tick, &pending)?;
        ticks_stepped += 1;
    }
    Ok(Replay {
        verdict: Verdict::Agreed {
            ticks: ticks_stepped,
            hashes: hashes_agreed,
            ended,
            other_build,
        },
        #[cfg(test)]
        roster,
    })
}

/// Compare the bodies and visible orbs at this checkpoint, every float as its bits.
fn diff_against_disk(
    disk: &Path,
    tick: u64,
    roster: &Roster,
    wire: &LinkDll,
) -> Result<Vec<String>, String> {
    let (mut replay, welcome) =
        wire.replay_open(disk, wire.world_fingerprint(&world_definition()))?;
    if welcome.current_tick >= tick {
        // A rolled-over Disk: this file is a later one. The operator is told which to bring.
        return Ok(vec![format!(
            "the Disk {} begins at tick {}, not before tick {tick}: give the earlier file of the rollover",
            disk.display(),
            welcome.current_tick
        )]);
    }
    let mut lines = Vec::new();
    loop {
        match replay.poll() {
            Ok(Some(Message::TickState {
                header,
                states,
                foods,
            })) if header.tick == tick => {
                // A Disk lists only present orbs. Compare by id, since an eaten orb closes
                // the gap in the rows that follow it.
                let mut recorded_ids = BTreeSet::new();
                for row in &foods {
                    let id = row.food_id;
                    if !recorded_ids.insert(id) {
                        lines.push(format!("food {id} repeated on the Disk"));
                        continue;
                    }
                    let Some(orb) = roster
                        .food()
                        .iter()
                        .find(|orb| orb.id == id && orb.present())
                    else {
                        lines.push(format!("food {id} present only on the Disk"));
                        continue;
                    };
                    for (name, recorded, actual) in [
                        ("x", row.position[0], orb.centre[0]),
                        ("y", row.position[1], orb.centre[1]),
                        ("z", row.position[2], orb.centre[2]),
                        ("radius", row.radius, orb.radius),
                        ("quantity", row.quantity, orb.quantity),
                    ] {
                        if recorded.to_bits() != actual.to_bits() {
                            lines.push(format!(
                                "food {id} {name}: recorded {:08X} re-simulated {:08X}",
                                recorded.to_bits(),
                                actual.to_bits()
                            ));
                        }
                    }
                }
                for orb in roster.food().iter().filter(|orb| orb.present()) {
                    if !recorded_ids.contains(&orb.id) {
                        lines.push(format!("food {} present only on re-simulation", orb.id));
                    }
                }
                for state in &states {
                    match roster.resident(state.creature_id) {
                        None => {
                            // Set dressing, or a body the re-simulation does not hold: not a
                            // diff, just not ours to compare.
                        }
                        Some(resident) => {
                            let body = &resident.body;
                            let fields = [
                                ("px", state.position[0], body.position[0]),
                                ("py", state.position[1], body.position[1]),
                                ("pz", state.position[2], body.position[2]),
                                ("yaw", state.yaw, body.yaw),
                                ("pitch", state.pitch, body.pitch),
                                ("vx", state.velocity[0], body.velocity[0]),
                                ("vy", state.velocity[1], body.velocity[1]),
                                ("vz", state.velocity[2], body.velocity[2]),
                                ("yaw_rate", state.yaw_rate, body.turn_rate),
                                ("voice", state.vocalisation, body.vocalisation),
                            ];
                            if state.segment_count != body.chain.segment_count {
                                lines.push(format!(
                                    "creature {} segments: recorded {} re-simulated {}",
                                    state.creature_id,
                                    state.segment_count,
                                    body.chain.segment_count
                                ));
                            }
                            for (slot, (recorded, resimulated)) in state
                                .segments
                                .iter()
                                .zip(body.chain.poses.iter())
                                .enumerate()
                            {
                                for (axis, name) in ["px", "py", "pz"].iter().enumerate() {
                                    if recorded.position[axis].to_bits()
                                        != resimulated.position[axis].to_bits()
                                    {
                                        lines.push(format!(
                                            "creature {} segment {} {name}: recorded {:08X} re-simulated {:08X}",
                                            state.creature_id,
                                            slot + 1,
                                            recorded.position[axis].to_bits(),
                                            resimulated.position[axis].to_bits()
                                        ));
                                    }
                                }
                                for (name, recorded, resimulated) in [
                                    ("yaw", recorded.yaw, resimulated.yaw),
                                    ("pitch", recorded.pitch, resimulated.pitch),
                                ] {
                                    if recorded.to_bits() != resimulated.to_bits() {
                                        lines.push(format!(
                                            "creature {} segment {} {name}: recorded {:08X} re-simulated {:08X}",
                                            state.creature_id,
                                            slot + 1,
                                            recorded.to_bits(),
                                            resimulated.to_bits()
                                        ));
                                    }
                                }
                            }
                            for (name, recorded, resimulated) in fields {
                                if recorded.to_bits() != resimulated.to_bits() {
                                    lines.push(format!(
                                        "creature {} {name}: recorded {:08X} ({recorded}) re-simulated {:08X} ({resimulated})",
                                        state.creature_id,
                                        recorded.to_bits(),
                                        resimulated.to_bits()
                                    ));
                                }
                            }
                        }
                    }
                }
                if lines.is_empty() {
                    lines.push(format!(
                        "no difference found in the rows compared at tick {tick}. The rows omit an orb's last bite, taste and odour pattern"
                    ));
                }
                return Ok(lines);
            }
            Ok(Some(_)) | Ok(None) => {}
            Err(_) => {
                return Ok(vec![format!(
                    "the Disk ends before tick {tick}: if it rolled over, give the later file"
                )]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One real Disk and the same two orbs on replay. The caller can change either
    /// telling independently, including a change invisible in the Disk's rows.
    fn food_diff(
        name: &str,
        change_disk: impl FnOnce(&mut Vec<crate::link_dll::FoodState>),
        change_replay: impl FnOnce(&mut [crate::food::Orb]),
    ) -> Vec<String> {
        use crate::link_dll::{LNK_OK, TickStateHeader};
        let wire = LinkDll::beside_executable().expect("wire");
        let scratch = crate::scratch::Scratch::new(name);
        let mut orbs = crate::food::place(&crate::food::FoodSettings::new(0.014, 0)).expect("food");
        assert_eq!(orbs.len(), 2);
        orbs[1].quantity = 0.75;
        let mut world = Roster::with_the_guest().with_food(orbs, 0);
        let mut told = world.step(1, |_| Intent::default());
        change_disk(&mut told.foods);
        let mut disk = wire
            .record_open(
                &scratch.0,
                wire.world_fingerprint(&world_definition()),
                0,
                crate::physics::TICK_SECONDS,
                crate::DEFAULT_REFLECTION_ATTENUATION,
                0,
            )
            .expect("Disk");
        let header = TickStateHeader {
            tick: 1,
            creature_count: told.rows.len().try_into().expect("guest"),
            food_count: told.foods.len().try_into().expect("food count"),
        };
        assert_eq!(
            disk.send_tick_state(&header, &told.rows, &told.foods),
            LNK_OK
        );
        drop(disk);

        let mut replay = world.food().to_vec();
        change_replay(&mut replay);
        let world = world.with_food(replay, 0);
        diff_against_disk(&scratch.0, 1, &world, &wire).expect("compare the rows")
    }

    #[test]
    fn a_repeated_food_row_does_not_count_as_agreement() {
        let diff = food_diff("clu-repeated.disk", |rows| rows.push(rows[1]), |_| {});
        assert_eq!(diff, ["food 1 repeated on the Disk"]);
    }

    #[test]
    fn after_an_orb_goes_the_next_quantity_is_compared_by_id() {
        let diff = food_diff(
            "clu-one-bit.disk",
            |_| {},
            |orbs| {
                orbs[0].quantity = 0.0;
                orbs[0].gone_tick = Some(1);
                orbs[1].quantity = f32::from_bits(orbs[1].quantity.to_bits() ^ 1);
            },
        );
        assert_eq!(
            diff,
            [
                "food 0 present only on the Disk",
                "food 1 quantity: recorded 3F400000 re-simulated 3F400001",
            ]
        );
    }

    #[test]
    fn a_difference_in_taste_is_outside_the_disks_rows() {
        let diff = food_diff(
            "clu-taste.disk",
            |_| {},
            |orbs| {
                orbs[0].taste[0] = f32::from_bits(orbs[0].taste[0].to_bits() ^ 1);
            },
        );
        assert!(diff[0].contains("taste"), "{diff:?}");
    }

    #[test]
    fn a_climbing_path_is_refused_before_anything_is_read() {
        let wire = LinkDll::beside_executable().expect("wire");
        let refusal =
            check(Path::new("../elsewhere/world.log"), None, &wire).expect_err("climbing");
        assert!(refusal.contains("never climbs"), "{refusal}");
    }

    #[test]
    fn records_parse_and_the_unknown_is_named() {
        assert!(matches!(parse_line("# comment"), Ok(None)));
        assert!(matches!(
            parse_line("judged 1 7 3 3 00000000 00000000 00000000 accepted"),
            Ok(None)
        ));
        assert!(matches!(
            parse_line("world 00000000000000AB"),
            Ok(Some(Record::World(0xAB)))
        ));
        match parse_line("rez 5 7 3F800000 3FC90FDB 3F800000 4") {
            Ok(Some(Record::Rez {
                tick: 5,
                creature_id: 7,
                bounds,
                vertices,
                segment_count,
                segment_spacing,
            })) => {
                assert!((bounds.max_forward_speed - 1.0).abs() < f32::EPSILON);
                assert_eq!(bounds.max_contact_count, 4);
                assert!(vertices.is_empty(), "an older log's rez is a bodiless body");
                assert_eq!(segment_count, 1, "an older log's rez is a chain of one");
                assert_eq!(segment_spacing, 0.0);
            }
            other => panic!("{other:?}"),
        }
        match parse_line(
            "rez 5 7 3F800000 3FC90FDB 3F800000 4 2 00000000 3F800000 00000000 BF800000 00000000 3F000000",
        ) {
            Ok(Some(Record::Rez {
                vertices,
                segment_count,
                ..
            })) => {
                assert_eq!(vertices, vec![[0.0, 1.0, 0.0], [-1.0, 0.0, 0.5]]);
                assert_eq!(segment_count, 1);
            }
            other => panic!("{other:?}"),
        }
        // A chain after the mesh: four segments, 0.3 m apart (3E99999A).
        match parse_line(
            "rez 5 7 3F800000 3FC90FDB 3F800000 4 2 00000000 3F800000 00000000 BF800000 00000000 3F000000 4 3E99999A",
        ) {
            Ok(Some(Record::Rez {
                segment_count,
                segment_spacing,
                ..
            })) => {
                assert_eq!(segment_count, 4);
                assert!((segment_spacing - 0.3).abs() < 1e-6);
            }
            other => panic!("{other:?}"),
        }
        assert!(
            parse_line("rez 5 7 3F800000 3FC90FDB 3F800000 4 2 00000000").is_err(),
            "a rez short of its vertices is malformed"
        );
        assert!(matches!(
            parse_line("claim 9 100"),
            Ok(Some(Record::Claim {
                tick: 9,
                creature_id: 100
            }))
        ));
        assert!(matches!(
            parse_line("end 4242"),
            Ok(Some(Record::End { tick: 4242 }))
        ));
        match parse_line("protocol 6 abcdef") {
            Ok(Some(Record::Protocol {
                version: 6,
                fingerprint,
            })) => assert_eq!(fingerprint, "abcdef"),
            other => panic!("{other:?}"),
        }
        assert!(
            parse_line("protocol 6").is_err(),
            "a protocol line names its fingerprint"
        );
        assert!(
            matches!(parse_line("build 0123456789abcdef"), Ok(Some(Record::Build(stamp))) if stamp == "0123456789abcdef")
        );
        assert!(matches!(
            parse_line("derez 9 7"),
            Ok(Some(Record::Derez {
                tick: 9,
                creature_id: 7
            }))
        ));
        match parse_line("applied 12 7 fresh 3F800000 00000000 00000000") {
            Ok(Some(Record::Applied {
                tick: 12,
                creature_id: 7,
                intent,
            })) => assert!((intent.forward_speed - 1.0).abs() < f32::EPSILON),
            other => panic!("{other:?}"),
        }
        assert!(matches!(
            parse_line("hash 32 00000000DEADBEEF"),
            Ok(Some(Record::Hash {
                tick: 32,
                hash: 0xDEAD_BEEF
            }))
        ));
        assert!(parse_line("teleport 3 7").is_err());
        // Numbers no world writes: an identity past 32 bits, a vertex count past any line.
        assert!(parse_line("derez 9 4294967396").is_err());
        assert!(parse_line("rez 5 7 3F800000 3FC90FDB 3F800000 4 18446744073709551615").is_err());
        assert!(parse_line("applied x 7 fresh 0 0 0").is_err());
    }

    #[test]
    fn a_replayed_model_respects_the_wire_vertex_cap() {
        let count = crate::link_dll::REZ_MAX_VERTICES + 1;
        let vertices = " 00000000 00000000 00000000".repeat(count as usize);
        let line = format!("rez 0 7 3F800000 3FC90FDB 3F800000 4 {count}{vertices}");
        assert!(parse_line(&line).is_err());
    }

    #[test]
    fn a_dated_record_cannot_replace_an_occupied_tick() {
        let wire = LinkDll::beside_executable().expect("wire");
        let scratch = crate::scratch::Scratch::new("clu-skipped.log");
        for life in [
            "end 1",
            "claim 1 100\napplied 2 100 coasted 0 0 0\nend 2",
            "hash 1 0",
            "derez 1 100",
            "rez 1 7 3F800000 3FC90FDB 3F800000 4",
        ] {
            std::fs::write(&scratch.0, format!("{DEFAULT_LAUNCH}{life}\n")).expect("write");
            let refusal = check(&scratch.0, None, &wire).expect_err(life);
            assert!(
                refusal.contains("line 6") && refusal.contains("missing"),
                "{refusal}"
            );
        }
    }

    #[test]
    fn the_clock_runs_even_when_the_last_resident_leaves() {
        let wire = LinkDll::beside_executable().expect("wire");
        let scratch = crate::scratch::Scratch::new("clu-empty.log");
        for (tail, expected) in [
            ("end 5", 5),
            (
                "rez 5 7 3F800000 3FC90FDB 3F800000 4\napplied 6 7 coasted 0 0 0\nend 6",
                6,
            ),
        ] {
            let text = format!("{DEFAULT_LAUNCH}claim 0 100\nderez 0 100\n{tail}\n");
            std::fs::write(&scratch.0, text).expect("write");
            let result = check(&scratch.0, None, &wire).expect("a real gap with no residents");
            assert!(
                matches!(result, Verdict::Agreed { ticks, ended: true, .. } if ticks == expected),
                "{result:?}"
            );
        }
    }

    #[test]
    fn an_arrival_after_five_empty_ticks_finds_five_ticks_of_solutes() {
        let wire = LinkDll::beside_executable().expect("wire");
        let scratch = crate::scratch::Scratch::new("clu-empty-floor.log");
        let text = format!(
            "{DEFAULT_LAUNCH}claim 0 100\nderez 0 100\nrez 5 7 3F800000 3FC90FDB 3F800000 4\nend 5\n"
        );
        std::fs::write(&scratch.0, text).expect("write");
        let replayed = replay(&scratch.0, None, &wire, 5).expect("five empty ticks");
        assert!(replayed.roster.resident(7).is_some());

        // The hash cannot tell a floor still at tick zero from one that has been
        // leaching for five ticks. Step an empty world by hand and compare the fields.
        let mut world = crate::heartbeat::Config::default()
            .launch()
            .roster()
            .expect("world");
        assert!(world.claim(100, 0));
        world.derez(0, 100).expect("the guest leaves");
        let digest = |roster: &Roster| roster.solutes().expect("solutes").digest();
        let initial = digest(&world);
        for tick in 1..=5 {
            world.step(tick, |_| unreachable!("the world is empty"));
        }
        let expected = digest(&world);
        assert_ne!(expected, initial);
        assert_eq!(digest(&replayed.roster), expected);
    }

    #[test]
    fn a_single_date_cannot_demand_an_unbounded_empty_replay() {
        let wire = LinkDll::beside_executable().expect("wire");
        let scratch = crate::scratch::Scratch::new("clu-gap.log");
        let write = |tail: &str| {
            let text = format!("{DEFAULT_LAUNCH}claim 0 100\nderez 0 100\n{tail}\n");
            std::fs::write(&scratch.0, text).expect("write");
        };
        write("rez 5 7 3F800000 3FC90FDB 3F800000 4\nend 5");
        let refusal = check_with_gap_limit(&scratch.0, None, &wire, 4).expect_err("over budget");
        assert!(
            refusal.contains("line 8")
                && refusal.contains("--max-empty-ticks")
                && refusal.contains('5'),
            "{refusal}"
        );
        assert!(matches!(
            check_with_gap_limit(&scratch.0, None, &wire, 5),
            Ok(Verdict::Agreed { ticks: 5, .. })
        ));
        for (tail, reason) in [
            ("claim 18446744073709551615 999", "absent creature 999"),
            ("derez 18446744073709551615 999", "not embodied"),
            ("hash 18446744073709551615 0", "--max-empty-ticks"),
            (
                "rez 18446744073709551615 7 3F800000 3FC90FDB 3F800000 4",
                "--max-empty-ticks",
            ),
        ] {
            write(tail);
            let refusal = check(&scratch.0, None, &wire).expect_err(tail);
            assert!(
                refusal.contains("line 8") && refusal.contains(reason),
                "{refusal}"
            );
        }
        write("end 18446744073709551615");
        assert!(matches!(
            check_with_gap_limit(&scratch.0, None, &wire, 0),
            Ok(Verdict::Agreed {
                ticks: u64::MAX,
                ended: true,
                ..
            })
        ));
    }

    #[test]
    fn the_first_step_must_precede_the_first_hash() {
        let wire = LinkDll::beside_executable().expect("wire");
        let scratch = crate::scratch::Scratch::new("clu-opening.log");
        let replay = |records: &str| {
            let text = format!("{DEFAULT_LAUNCH}{records}end 0\n");
            std::fs::write(&scratch.0, text).expect("write");
            check(&scratch.0, None, &wire)
        };
        assert!(matches!(
            replay("claim 0 100\n"),
            Ok(Verdict::Agreed { hashes: 0, .. })
        ));
        let error = replay("hash 0 0\n").expect_err("no hash before the first step");
        assert!(
            error.contains("line 6") && error.contains("hash at tick zero"),
            "{error}"
        );
    }

    #[test]
    fn a_hash_precedes_roster_changes_at_the_same_tick() {
        let wire = LinkDll::beside_executable().expect("wire");
        let scratch = crate::scratch::Scratch::new("clu-claim-hash.log");
        let write = |tail: &str| {
            let text = format!("{DEFAULT_LAUNCH}applied 1 100 coasted 0 0 0\n{tail}\nend 1\n");
            std::fs::write(&scratch.0, text).expect("write");
            check(&scratch.0, None, &wire)
        };
        // Ask this build for the hash of the step, then move only the claim.
        let Ok(Verdict::Diverged { resimulated, .. }) = write("hash 1 0") else {
            panic!("expected the hash of the first step");
        };
        let hash = format!("hash 1 {resimulated:016X}");
        assert!(matches!(
            write(&format!("{hash}\nclaim 1 100")),
            Ok(Verdict::Agreed { hashes: 1, .. })
        ));
        let repeated = write(&format!("{hash}\n{hash}")).expect_err("duplicate hash");
        assert!(
            repeated.contains("line 8") && repeated.contains("second hash at tick 1"),
            "{repeated}"
        );
        let refusal = write(&format!("claim 1 100\n{hash}")).expect_err("late hash");
        assert!(
            refusal.contains("line 8") && refusal.contains("roster change"),
            "{refusal}"
        );
    }

    #[test]
    fn a_claim_requires_a_resident_but_may_follow_a_disconnect() {
        let wire = LinkDll::beside_executable().expect("wire");
        let scratch = crate::scratch::Scratch::new("clu-claim.log");
        std::fs::write(&scratch.0, format!("{DEFAULT_LAUNCH}claim 0 999\n")).expect("write");
        let refusal = check(&scratch.0, None, &wire).expect_err("absent resident");
        assert!(
            refusal.contains("line 6") && refusal.contains("999"),
            "{refusal}"
        );
        std::fs::write(
            &scratch.0,
            format!("{DEFAULT_LAUNCH}claim 0 100\nclaim 0 100\nend 0\n"),
        )
        .expect("write");
        assert!(matches!(
            check(&scratch.0, None, &wire),
            Ok(Verdict::Agreed { ended: true, .. })
        ));
    }

    #[test]
    fn one_step_needs_exactly_one_intent_per_resident_and_an_ordered_roster() {
        let wire = LinkDll::beside_executable().expect("wire");
        let scratch = crate::scratch::Scratch::new("clu-order.log");
        let applied = "applied 1 100 coasted 00000000 00000000 00000000";
        for (life, reason) in [
            (format!("{applied}\n{applied}\nend 1"), "twice"),
            (
                format!("rez 0 7 3F800000 3FC90FDB 3F800000 4\n{applied}\nend 1"),
                "missing",
            ),
            (format!("{applied}\nclaim 0 100\nend 1"), "out of order"),
            (
                format!("{applied}\nclaim 1 100\n{applied}\nend 1"),
                "out of order",
            ),
        ] {
            std::fs::write(&scratch.0, format!("{DEFAULT_LAUNCH}{life}\n")).expect("write");
            let refusal = check(&scratch.0, None, &wire).expect_err(reason);
            assert!(refusal.contains(reason), "{refusal}");
        }
        for bad in [
            "claim x 100",
            "derez x 100",
            "rez x 7 3F800000 3FC90FDB 3F800000 4",
        ] {
            assert!(parse_line(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn the_reflection_line_is_read_back_and_a_bad_one_refused() {
        match parse_line("reflection 3F666666") {
            Ok(Some(Record::Reflection(value))) => assert_eq!(value.to_bits(), 0x3F66_6666),
            other => panic!("{other:?}"),
        }
        for bad in [
            "reflection",
            "reflection 3F666666 extra",
            "reflection zz",
            "reflection 7FC00000",
            "reflection 3FC00000",
            "reflection BF800000",
        ] {
            assert!(parse_line(bad).is_err(), "{bad} must be refused");
        }
    }

    #[test]
    fn the_food_line_is_read_back_and_a_malformed_one_refused() {
        match parse_line("food 3DCCCCCD 0123456789ABCDEF") {
            Ok(Some(Record::Food(settings))) => {
                assert_eq!(settings.density.to_bits(), 0x3DCC_CCCD);
                assert_eq!(settings.seed, 0x0123_4567_89AB_CDEF);
            }
            other => panic!("{other:?}"),
        }
        for malformed in [
            "food",
            "food 3DCCCCCD",
            "food 3DCCCCCD xyz",
            "food zz 0123456789ABCDEF",
            // Not a number, negative, and more orbs than a tick carries: the world never
            // launched with any of them.
            "food 7FC00000 0123456789ABCDEF",
            "food BF800000 0123456789ABCDEF",
            "food 42C80000 0123456789ABCDEF",
        ] {
            let refusal = parse_line(malformed).expect_err(malformed);
            assert!(refusal.contains("food"), "{malformed}: {refusal}");
        }
    }

    #[test]
    fn clu_reads_a_log_with_food_and_refuses_one_whose_food_is_malformed() {
        let wire = LinkDll::beside_executable().expect("wire");
        let scratch = crate::scratch::Scratch::new("master-control-clu-food-test.log");
        let path = &scratch.0;
        std::fs::write(
            path,
            format!("# master-control input log\n{DEFAULT_LAUNCH}end 0\n"),
        )
        .expect("write");
        assert!(
            matches!(
                check(path, None, &wire),
                Ok(Verdict::Agreed { ended: true, .. })
            ),
            "a log with food replays"
        );
        std::fs::write(
            path,
            format!(
                "# master-control input log\n{}end 0\n",
                DEFAULT_LAUNCH.replace("food 3DCCCCCD 6E3A79B97F4A7C15", "food 3DCCCCCD")
            ),
        )
        .expect("write");
        let refusal = check(path, None, &wire).expect_err("malformed food");
        assert!(
            refusal.contains("line 3") && refusal.contains("food"),
            "{refusal}"
        );
        // Nothing may follow the end line, whatever the record: a rez appended after it is a
        // log someone added to.
        std::fs::write(
            path,
            format!("# master-control input log\n{DEFAULT_LAUNCH}end 0\nderez 1 100\n"),
        )
        .expect("write");
        let refusal = check(path, None, &wire).expect_err("appended");
        assert!(
            refusal.contains("line 8") && refusal.contains("after the world's end line"),
            "{refusal}"
        );
    }

    /// The default world's launch lines, as the heartbeat writes them.
    const DEFAULT_LAUNCH: &str = "seed 0000000000000000
food 3DCCCCCD 6E3A79B97F4A7C15
reflection 3F666666
heat 4034000000000000 0000000000000000 0000000000000000 4024000000000000
solutes 3FF0000000000000 3F40624DD2F1A9FC
";

    /// A launch away from every default, the food's seed its master seed's stream.
    fn unusual_launch() -> Launch {
        let master_seed = 0x0123_4567_89AB_CDEF;
        Launch {
            master_seed,
            food: crate::food::FoodSettings::new(0.3, master_seed),
            reflection_attenuation: 0.5,
            heat: crate::heat::HeatSettings {
                ambient_celsius: 25.0,
                gradient: 0.5,
                gradient_direction_degrees: 90.0,
                pillar_excess: 4.0,
            },
            solutes: crate::solutes::SoluteSettings {
                leach_rate: 2.0,
                fade_rate: 0.001,
            },
        }
    }

    /// A log as the world writes one, its header with this launch, then `life`.
    fn written(scratch: &crate::scratch::Scratch, launch: &Launch, life: &str) -> String {
        let mut log =
            crate::record::InputLog::create(&scratch.0, 14, &[0; 32], 0, 0, 0, 32).expect("create");
        log.launch(launch);
        log.flush();
        drop(log);
        // The wire and the world this test made up are not this build's: Clu would refuse them
        // before it read the launch, so the header keeps only its own lines.
        let mut text: String = std::fs::read_to_string(&scratch.0)
            .expect("read")
            .lines()
            .filter(|line| !line.starts_with("protocol ") && !line.starts_with("world "))
            .map(|line| format!("{line}\n"))
            .collect();
        text.push_str(life);
        std::fs::write(&scratch.0, &text).expect("write");
        text
    }

    #[test]
    fn the_default_launch_lines_are_the_default_worlds() {
        let defaults = crate::heartbeat::Config::default().launch();
        assert_eq!(launch(DEFAULT_LAUNCH), Ok(defaults));
    }

    #[test]
    fn a_header_round_trips_every_launch_setting_away_from_the_defaults() {
        let scratch = crate::scratch::Scratch::new("master-control-clu-launch-round-trip.log");
        let unusual = unusual_launch();
        let text = written(&scratch, &unusual, "end 0\n");
        assert_eq!(
            launch(&text),
            Ok(unusual),
            "every setting back, bit for bit"
        );
        let wire = LinkDll::beside_executable().expect("wire");
        assert!(
            matches!(
                check(&scratch.0, None, &wire),
                Ok(Verdict::Agreed { ended: true, .. })
            ),
            "the log replays"
        );
    }

    #[test]
    fn clu_rebuilds_the_heat_and_the_solutes_the_log_was_recorded_with() {
        let scratch = crate::scratch::Scratch::new("master-control-clu-launch-rebuild.log");
        let unusual = unusual_launch();
        let text = written(&scratch, &unusual, "end 0\n");
        let roster = open(&launch(&text).expect("launches")).expect("opens");
        assert_eq!(
            roster.heat().map(crate::heat::HeatField::settings),
            Some(unusual.heat),
            "the air warmed as the world's was"
        );
        assert_eq!(
            roster.solutes().map(crate::solutes::Floor::settings),
            Some(unusual.solutes),
            "the floor laid as the world's was"
        );
        assert_eq!(
            roster.food(),
            crate::food::place(&unusual.food)
                .expect("places")
                .as_slice(),
            "the same food from the same seed"
        );
        assert_ne!(
            unusual.heat,
            crate::heat::HeatSettings::default(),
            "not the defaults"
        );
        assert_ne!(
            unusual.solutes,
            crate::solutes::SoluteSettings::default(),
            "not the defaults"
        );
    }

    #[test]
    fn clu_refuses_a_header_missing_any_launch_setting() {
        let wire = LinkDll::beside_executable().expect("wire");
        let scratch = crate::scratch::Scratch::new("master-control-clu-launch-missing.log");
        for missing in ["seed", "food", "reflection", "heat", "solutes"] {
            let header: String = DEFAULT_LAUNCH
                .lines()
                .filter(|line| !line.starts_with(&format!("{missing} ")))
                .map(|line| format!("{line}\n"))
                .collect();
            let says = format!("no {missing} line");
            let refusal = launch(&header).expect_err(missing);
            assert!(refusal.contains(&says), "{missing}: {refusal}");
            for life in ["end 0\n", ""] {
                std::fs::write(
                    &scratch.0,
                    format!("# master-control input log\n{header}{life}"),
                )
                .expect("write");
                let refusal = check(&scratch.0, None, &wire).expect_err(missing);
                assert!(
                    refusal.contains(&says) && refusal.contains("another build"),
                    "{missing} {life:?}: {refusal}"
                );
            }
        }
        for (text, says) in [
            (
                format!("{DEFAULT_LAUNCH}seed 0000000000000001\n"),
                "seed line twice",
            ),
            (
                DEFAULT_LAUNCH.replace("seed 0000000000000000", "seed 0000000000000001"),
                "the header was edited by hand",
            ),
            (
                DEFAULT_LAUNCH.replace("heat 4034000000000000", "heat C090000000000000"),
                "heat record",
            ),
            (
                DEFAULT_LAUNCH.replace("solutes 3FF0000000000000", "solutes BFF0000000000000"),
                "solutes record",
            ),
            (
                DEFAULT_LAUNCH.replace("solutes 3FF0000000000000 ", "solutes "),
                "malformed solutes record",
            ),
        ] {
            let refusal = launch(&text).expect_err(says);
            assert!(refusal.contains(says), "{says}: {refusal}");
        }
        std::fs::write(
            &scratch.0,
            format!("{DEFAULT_LAUNCH}claim 0 100\nseed 0000000000000000\n"),
        )
        .expect("write");
        let refusal = check(&scratch.0, None, &wire).expect_err("late");
        assert!(refusal.contains("after the life began"), "{refusal}");
    }
}
