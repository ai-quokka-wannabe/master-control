# Changelog

All notable changes to master-control are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- **The mouth and the amphids share one settled head.** The field sampler places each organ
  from the body that the host sees in this tick's row. Smell is its first user. The two
  amphids keep their order and each receptor keeps its own noise stream. Link stays at v14.

- **One walk over the orbs feeds both fields.** The air and the floor each used to make a
  list of sources every tick. Each present orb now gives its odour and solutes straight to
  the two solvers in placement order. An orb emptied this tick still gives both until the
  next tick. The two field digests and each reading in the letter are held to their old bits
  across a last bite.

- **The periodic hash includes the food.** Two lives with the same bodies could agree even if
  the mouths had eaten different amounts. Every orb now counts, including the last bite's tick
  for a gone orb. On disagreement Clu compares the Disk's food rows as well as its bodies.
  The chain golden is re-recorded. Check an older input log with the build that wrote it.

- **A master seed worth the name, and every launch setting in the input log's header.** `--seed <u64>` (and the
  `seed` config key) sets the run's master seed, 0 by default so a default world is unchanged; every seeded draw
  comes from it - the food's placement and taste, the smell's counting noise. The header now carries every launch
  setting, one line each and floats as their bits: `seed`, `food`, `reflection`, `heat` (the ambient, the floor's
  gradient and its direction, the pillars' heat) and `solutes` (the leach rate and the fade). The heartbeat and Clu
  open their world through one function, `record::Launch::roster`, so Clu re-simulates with the temperature field
  and the floor's solutes the world ran with. Clu refuses a header short of any setting, saying one twice, a launch
  line after the life began, or a food seed that is not the master seed's: the format is 0.0.0, with no backwards
  compatibility. The chain golden is re-recorded for the new header - 1,075 ticks, 33 hashes, every intent on its
  tick, Clu agreeing to the last hash. TODO.md: the terraces' odour shadow is marked done by the air grid (mc#88),
  and the three odour constants are still unverified in place.
- **The rotation sense in the letter (protocol v14).** The flagship's ruling of 2026-11-04 (its `docs/PERCEPTION.md`
  § Imperfection at the body's own senses): the Grid no longer derives `angular_velocity` from the rows' yaw rate,
  the world composes it. `external/link` moves to v14 (link#59) and the mirror to client ABI 12: the letter gains
  `angular_velocity` after `specific_force`, loses `reserved1` and is 168 bytes. It is composed beside the force, at
  the head and in the same body frame, right-handed, from the yaw and pitch the head actually turned through over
  the tick; roll is held at zero by the model. Exact - its noise comes later, with sourced figures - and in the
  bodies' hash. The chain golden is re-recorded at protocol 14: 1,075 ticks, 33 hashes, every intent on its tick.
- **A deep audit: honest warnings, a sturdier Clu, comments that agree with the code.** Asked for by the owner:
  every issue, even a cosmetic one, and every warning an executable prints. Clu's note that a log came from
  another build while the two agreed is now `[INFO]`, not `[WARN]` - agreement is not a problem - and a full or
  crowded world refusing a `REZ` is `[INFO]` like the other refusals, the host being told `REFUSED` already. A
  failed Disk rollover warns once rather than every eighth tick. Clu refuses what no world writes instead of
  wrapping or panicking on it - an identity past 32 bits, a vertex count whose arithmetic overflows, any record
  after the end line, extra words after `clu <log> [<disk>]` - and its Disk messages name the rollover file to
  bring. The input log's legend lists `claim` and `end`. Tests no longer leave files in the temp directory when
  they fail (a scratch directory removed on drop), two assertions that could not fail now can (the golden life
  is checked for servo targets, the stopped world for `applied` lines), the twin tests hold every mirrored wire
  constant to `lnk_protocol.h`, and a new test pins the runners' documented across-to-along friction of 2.65.
  Some twenty stale comments are corrected (the friction ratio said "six times", food was "not yet on the
  wire", the chain "followed a recorded path"); `Chain::pivots` and `Roster::bodies`, called by nothing, are
  gone. The docs follow: TODO.md's protocol version and its done food wire, DEV_ENV_SETUP.md's food note,
  build-failure text and editor notes, CLAUDE.md's CI summary, a cargo-shaped pull-request template, and the
  tests in CONTRIBUTING.md's checklist. No simulated bit, golden or wire byte moved.
- **On the wire at protocol 12, with no food yet.** `external/link` moves to v12 and `link_dll.rs`'s mirror follows
  client ABI 10: `TickStateHeader.food_count`, `FoodState` rows, `send_tick_state` with the food rows, and the
  letter's `intake` and `odour[16]` (160 bytes). The world sends no food rows and a letter with nothing eaten and
  nothing smelt, so every behaviour is the same; Clu reads the rows past. The chain golden is re-recorded at protocol
  12 with the Grid, as a protocol bump requires (Clu refuses a log from another protocol by design): 1,182 ticks, 36
  hashes, Clu agreeing.
- **`external/link` at link's month-end tidy (5a1c6b0).** The pointer moves from the protocol-v11
  commit; the wire is unchanged - protocol 11, client ABI 9, the headers differing only by their
  notices and one comment - and every suite, the golden life included, passes against it.
- **Rust 1.99.1.** The pin in `rust-toolchain.toml` moves from 1.98.0 (the Tool Updates watcher's
  #53); rustfmt, clippy, every suite and rustdoc are clean under it without a change to the code.
  The guides say 1.99.1 where they said 1.98.0; the README and `.claude/CLAUDE.md` name the exact
  pin where they said "stable".
- **The Long Arc has six copies.** The organisation's open research lab,
  [iso-lab](https://github.com/ai-quokka-wannabe/iso-lab), carries the block in its own
  `docs/VISION.md`, so the guard comment above the block in `docs/VISION.md` now says "Change all six
  together". The block's words are unchanged.
- **Rust 1.98.0.** The pin in `rust-toolchain.toml` moves from 1.95.0 (the Tool Updates watcher's
  #42); rustfmt, clippy, every suite and rustdoc are clean under it without a change to the code.
  The guides say 1.98.0 where they said 1.95.0.

### Added

- **The floor's solutes: food has a taste, the floor carries it.** The world's half of the flagship's ruling on
  taste (CHEMORECEPTION.md "Taste (ruled 2026-11-04)"); no sense reads it yet. Every orb carries a taste profile
  over sugar, salt, acid and bitter, drawn from its own stream of the food's seed (`food::taste_seed`), so no
  earlier draw moved and the chain golden replays unchanged, and taste says nothing of odour. `src/solutes.rs`
  is a 2D field on the floor's 2 m cells, the air's columns: each present orb leaches its profile into the cell
  under it, each compound diffuses within its terrace (a riser is a wall, the floor's edge sealed) by
  Douglas-Rachford ADI, and fades; an eaten orb's trace lingers and fades. Diffusivities in free water at
  25 degrees C, read: sucrose 0.5228e-9 and acetic acid 1.21e-9 m^2/s (Cussler 1997, Snell 1965, via the Case
  Western transport table), salt 1.611e-9 by Nernst-Hartley from the same document's ionic conductances; bitter
  0.659e-9 assumed, not measured (tryptophan's, standing in for caffeine). All scaled by the air's
  `LENGTH_SCALE` squared: salt spreads 2.8 m in a minute. `--leach-rate` and `--solute-fade` (config keys
  `leach-rate`, `solute-fade`; defaults 1 unit/s and 5e-4 /s) are chosen world settings. Outside the state
  hash; 0.15 ms a tick. A new figure, `docs/figures/taste.svg`, shows the rings.

- **Heat: the temperature field.** Step 2 of the flagship's `docs/THERMORECEPTION.md` (ruled 2026-11-04): the
  temperature is a second tenant of the Grid's air (`src/heat.rs`), by the same solver with the risers as walls -
  `Air` is now generic over its channels and takes a `Medium` (diffusivity, loss, the open edges' decay length, a
  floor that is a wall or a reservoir), and gains held cells; the odour holds nothing and steps the same bits as
  before. Air's thermal diffusivity at 300 K (22.5e-6 m^2/s, Incropera Table A.4) is scaled as the odour's, to
  451.6 m^2/s. The floor holds its thermal map, under four new flags and config keys: `--ambient` (20 °C by
  default, the worm's cultivation temperature after Brenner 1974), `--floor-gradient` in °C per centimetre of the
  worm's world (0 by default; 0.5 is the thermotaxis assay's) and `--floor-gradient-direction`, and `--pillar-heat`,
  the kelvin the six energy pillars are held above the ambient (10 by default - a chosen setting, since a pillar
  has no physical counterpart). The top and sides relax to the ambient. The heartbeat's world steps it every
  tick, outside the state hash, and the chain golden replays unchanged; it adds 0.80 ms a tick in release to the
  odour's 1.46. `docs/figures/heat-map.svg` draws the settled field. Bodies as sources and the thermoreceptors are
  next.

- **The air: odour on a grid, risers as walls.** The flagship's ruling of 2026-11-04 (tron-grid-lite#186): Master
  Control owns the air. `src/air.rs` is a numerical diffusion field on 64 x 64 columns of 2 m over the floor, in 12
  layers - a terrace step (5/6 m) thick to a step above the highest terrace, then doubling to 110 m - solid below the
  local floor, every air-solid face a wall, the sides and top open to the far field. Douglas-Gunn ADI (`theta = 1`),
  unconditionally stable, f64 in a fixed order: 1.47 ms a tick in release on the owner's desk. Each orb emits into the
  cell holding its centre while it has food and stops when it is gone; `sense` samples the field at each amphid,
  trilinear over the air and never across a wall, with the receptor population and the counting noise as they were.
  The field steps in every roster step, so the heartbeat and Clu step it alike; it stays outside the state hash
  (odour moves no body) and the chain golden replays unchanged. On an open floor the settled field is within 8% of
  the closed form from 4 m to 40 m; 16 m behind a riser of five steps it reads 0.64 of the open side. The figures are
  regenerated, and the dev profile now optimises at level 1, since unoptimised the air outran the tick.

- **The world owns its reflection attenuation (protocol v13).** One number, the fraction of radiance and acoustic
  energy a surface - the Grid's or a body's - returns at each bounce, so a creature can tell a wall from open space
  (tron-grid-lite#177, ruled in its `docs/TOPOLOGY.md`). `--reflection-attenuation` and the config key
  `reflection-attenuation` set it (0.9 by default, refused unless finite and in [0, 1]); `WELCOME` tells every
  client, the Disk's header carries it for a replay, and the input log's header records it as a `reflection` line
  Clu reads back. The physics never reads it. `external/link` moves to v13 and the mirror to client ABI 11; the
  chain golden is re-recorded at protocol 13: 1,730 ticks, 54 hashes, every intent on its tick.

- **Claude skills, shared across the org.** `.claude/skills/` gains live-world, windows-build and org-pr-flow - how to run, drive and stop a
  live world, how to build and check on the Windows desk, and the way from a change to a PR - each mirrored verbatim
  in every repo that uses it and improved every time it is used, so no session reinvents them.
- **Figures, and a README that starts with them.** `cargo run --example figures` (`examples/figures.rs`, std
  only) draws three SVGs into `docs/figures/` from the world's own code - `food::place`, `physics::floor` and
  `odour.rs`, nothing re-modelled - byte-identical on every run: the food map (every orb at densities 0.1, 0.25 and
  0.43 on the terraced floor, with the spawn pad), smell against distance and against time after an orb is eaten,
  and the settled smell over the whole floor. The last two make the open saturation problem visible with numbers:
  at the default density no reading on the floor falls below 0.44 and 43% are 0.9 or more, and at 0.43 every
  reading is 0.91 or more. The README now opens with one plain sentence, the food map, a Start Here block (build,
  test, run, good first issues, CONTRIBUTING) and a Mermaid flowchart of one tick taken from `heartbeat.rs` and
  `roster.rs`; the duplicated run and setup notes are folded together. Asked for because the organisation's pages
  read as text-heavy.
- **Food in the world's tick.** The orbs are placed at world start from `--food-density` / `--config`, every body's
  mouth eats in pumps each tick in roster order, an emptied orb goes with a pew (`EVENT_FOOD_GONE`: the eater, the
  orb's centre, the strength), each owner's letter carries what it swallowed and what its two amphids smell, and the
  orbs still standing ride in every TICK_STATE. Clu places the same orbs again from the log's `food` line. A new
  test holds the pumps, the smell and the pew, each red with its wiring switched off.
- **Food and smell, the world's half (no wire yet).** The first step of the flagship's
  CHEMORECEPTION.md. `src/trig.rs` gains the world's own `exp` and `erfc`, fdlibm's `e_exp.c` and
  `s_erf.c` in f64 - `exp` within an ulp of the platform's across its whole range, `erfc` held to
  1e-12 against an independent quadrature and to published values; `clippy.toml` now bans
  `f64::exp` beside `f32::exp`. `src/food.rs`: bright white orbs of a quarter metre, placed at
  world start by the RNG of record (SplitMix64, a food substream of the master seed beside
  `creature_seed`'s) on open floor - a diameter clear of every riser and the floor's edge,
  judged exactly from the world's own ground function - at a density in orbs per 100 m^2 of it;
  the mouth at the head's nose tip; a pump every ninth tick (3.56 Hz, the nearest the tick allows
  to the measured 3.46 Hz) swallowing a 256th of an orb, so an orb lasts 72 seconds of feeding;
  an orb eaten to nothing goes with a `FoodGone` (its id, where, who, when, and a pew at half a
  call's loudness) and keeps its gone tick for its odour. `src/odour.rs`: the field in closed
  form - a continuous point source with first-order loss, its mirror image below the floor, a
  gone orb's equal negative source from its gone tick - proven against a numerical integral of
  the instantaneous source at distances from 0.3 m to 150 m and times from 10 ms to ten minutes,
  with and without loss; D scaled from air's (1e-5 m^2/s, unverified in place) by the worm's
  4,480-fold size, a loss of a tenth per second (a decay length of exactly ten body lengths), and
  an emission that binds half the receptors at that length. Each orb smells of its own pattern
  over eight receptor types; two amphids a body's width apart at the nose report bound fractions
  `c / (c + K)` from a counted concentration whose noise is Berg and Purcell's, one over the root
  of the molecules counted, drawn per tick, creature, amphid and receptor. Nothing calls them from
  the tick yet: the rows, the event and the letter wait for link v12, and no golden moved.
- **`--food-density` and Master Control's first config file.** `--food-density <orbs per 100
  m^2>` (0.1 by default, fifteen orbs; a density past the 64 orbs a tick carries is refused in
  words), and `--config <file>`: `key = value` lines naming the long flags without their dashes
  (`food-density`, `disk`, `disk-roll`, `log`, `verbose`), `#` comments, std only, a flag on the
  command line winning over the file, an unknown key, a repeated one or a bad value refused with
  its line. The input log's header gains `food <density_bits> <seed_hex>`; Clu reads it back and
  refuses a malformed one, and a log from before food still replays, with none.
- **Every contributor credited, and their copyright kept.** README.md gains a Contributors section that
  lists everyone who helps, for any kind of contribution - code, documentation, bug reports, reviews,
  ideas, answers in Discussions - following the All Contributors specification and its emoji key, kept by
  hand. CONTRIBUTING.md gains Credit and Copyright: how to add yourself to the table, and that contributors
  keep the copyright of what they write - no contributor licence agreement, no assignment, contributions
  licensed under GPL-3.0-or-later like everything else. The copyright notices follow: every source
  file's header and the README's licence line name The AiQuokkaWannabe Authors, not one person.
- **The long arc, in public: `docs/VISION.md`.** The owner's decision (2026-10-10): the
  organisation's whole vision is written into every repository and onto its landing page, told
  in full and as the multi-year arc it is - one persistent Grid where AI creatures live and
  human Users enter with avatars to meet them, every creature and every User on a client of
  their own, Master Control holding the world state and keeping every client in sync, a level
  editor, and minds as high as an animal goes - feeling beings, true animal AGI - and never
  human-level. The server-authoritative half stands today, on one machine; there are no
  avatars, no level editor, no AI minds and no persistence yet, and all of it is taken in baby
  steps. The shared section is mirrored verbatim in all five places; around it, this server's
  part in the arc and what stands here today. The README says creature hosts and spectators
  are today's clients rather than the only ones and points at the vision beside the four
  repositories, and the contributing guide's documentation table lists it.
- **Etape 8 movement 5: every segment meets the world for itself.** The chain is solved in
  three dimensions: every segment has a height and a pitch under gravity, the pivots are
  points in space - ball joints, as two spike tips touching are; the servo drives the yaw,
  nothing drives the pitch, roll is locked and written down - and every vertex of every
  segment's hull is held above its own floor and stopped at a riser too tall to climb, the
  head's rules since Etape 5 now every segment's. A segment over a terrace edge droops from
  its pivot, a chain descending a step pitches by the step over the spacing, a chain that
  walks off a cliff falls, and a body driven into a wall bends at its joints and springs
  back when it relaxes - the squeeze the owner asked for, nothing added for it (3.1 rad in
  all against the wall, 0.35 left when relaxed: a weak-servoed robot's few degrees, reported
  not tuned). The head is segment zero of the same solver. Link v11: every pose carries its
  pitch, and the letter every servo's torque beside its angle and every segment's contacts
  in the head's frame. The deep tier holds pitch, floor and torque invariants; the chain
  golden is re-recorded at protocol 11 with the whole ecosystem.
- **Etape 8 movement 4: the joints back as proprioception.** Link v10's letter carries
  `joint_angles[7]`, and the world fills it from the chain: `Chain::joint_angle` is the
  encoder's reading - the neighbours' yaw difference brought within a turn, the yaws being
  unbounded - and `Chain::joint_angles` the row, the joints the chain has and zero beyond,
  seven zeros for a body of one segment. What the joint did rather than what it was asked,
  so a Program can close its gait on what it feels. The letter reports it rather than the
  Grid subtracting yaws because the letter is the body's one channel of self-report and
  movement 5's servo load cannot be derived from poses. The chain golden is re-recorded at
  protocol 10 with the whole ecosystem, as movement 3's was.
- **Etape 8, movement 3: the gait is the creature's - the servos on the wire.** Link v9:
  `REZ` declares a body's servos by bound (`max_joint_angle`, `max_joint_torque`; zero is no
  such actuator, so a chain declares servos and no velocity actuator and a point proxy the
  reverse - refused by name otherwise) and `ACTIONS` carries `joint_targets[7]`, the angle
  each servo is asked to hold. The world clamps each to the body's swing, drives the chain by
  them, and holds every servo with no more than its declared torque - XPBD's lambda
  accumulated per servo per substep and clamped, the published form - so a servo stalls past
  its torque and a body squeezed against a wall gives at its joints. The gait bridge is gone.
  A servo is stiff position control that saturates (a hundred newton-metres per radian; the
  muscle-soft draft lagged and barely moved). Measured: the worm's own wave carries it 1.0 m
  in ten seconds, straight, symmetric in reverse. The log's `applied` and `rez` lines carry the
  servos and Clu reads them; the random walk thrashes them. Golden re-recorded.
- **Etape 8, movement 2: the keels - the worm moves.** The owner's mandate: as realistically
  as possible. A sharp spike on a hard floor rubs the same every way and propels nothing; what
  a spiky body rests on is its tubes, and a tube along the floor is a runner that glides along
  itself and ploughs across itself. `Hull::keels()` reads the runners from the hull at rez -
  the real worm rests on two, thirty degrees either side of its axis, a V-keel - and the
  chain's friction is Coulomb's per runner, component by component (glide 0.1, plough 2.0),
  the force leaning away from the slide: that lean is the thrust. The same wave that wriggled
  in place carries the worm 1.3 m in ten seconds, straight, and as far backwards in reverse;
  the bridge's amplitude is about fifty degrees now. Carried with it: the chain lies in the
  head's plane (the terrace-edge tear the first deep tier found, missed by movement 1's merge),
  and the random walk's speed line is a sanity bound - a tick's yank is dynamics. The head's
  scratch is heard again; the chain golden is re-recorded.
- **Etape 8, movement 1: the articulated chain - the undulation propels.** The owner's third
  ruling (2026-08-28): the worm seemed pushed by an invisible force rather than propelled by
  its undulation; model it physically, and think of the pivots where the spikes touch as servo
  motors. `src/chain.rs` is rewritten: every segment, the head included, is a rigid body;
  consecutive segments share a joint tip held by a position constraint; a servo at every joint
  holds a commanded angle through a spring of a muscle's stiffness; each segment's spikes rub
  on the floor with Coulomb friction. XPBD, four substeps of sixteen sweeps, motors then
  pivots, IEEE and `trig.rs` only - replay per build any machine holds, and the deep tier
  walks it. On the ground the command is no longer the velocity: the intent is the gait - a
  travelling wave of servo targets, bounded so the wave's phase speed is the declared top
  speed, amplitude and bias eased - until movement 3 puts the Program's own gait on the wire.
  A head the world moved pulls its chain after it within the tick; proprioception reports the
  head's displacement over the tick. Friction is isotropic in this movement, so the wave
  wriggles in place (held under 0.3 m in ten seconds); movement 2's anisotropy is what makes
  it move. A single body keeps the traction it always had; the physics goldens hold; the chain
  golden is re-recorded. The random walk's chain invariants are the articulated body's: joints
  held within five millimetres, a chord at most the spacing plus that, the head's speed
  within twice its top speed, its wag unbounded by the old turn clamp.
- **The guides.** The owner's ask (2026-08-27): every repository of the organisation gets a
  development-environment guide a contributor can follow without struggling. Here:
  `docs/DEV_ENV_SETUP.md` (the short version, the pins - Rust 1.95.0 through `rust-toolchain.toml`,
  a linker for the wire, nothing else - Windows and Linux step by step, what CI runs and how to
  run every leg at home, the deep tier, the goldens and why they are re-recorded rather than
  edited, the rules `clippy.toml` keeps, running and stopping the world, Clu, troubleshooting)
  and a `CONTRIBUTING.md` in the organisation's shape, which this repository lacked. The README
  points at both and at the flagship's `RUNNING_THE_GRID.md`.
- **A refused REZ is answered by name (Link v8).** Until now a host whose `REZ` the world
  refused learned of it only by never hearing its body relayed; the refusal was a line in the
  world's own log. The world now sends the wire's new `REFUSED` letter to that one host - the
  tick it was judged at, the creature the `REZ` named, and the reason by name: owned, full,
  crowded, bounds (`Admission::wire_reason`) - and the Disk hears it as it hears every
  letter. Nothing else changes: the roster, the stager and the input log are untouched, so
  Clu re-simulates exactly as before. The Link mirror moves to protocol 8 and client ABI 8
  (`MSG_REFUSED`, `Refused`, `send_refused`, the `REFUSED_*` reasons, all held to the headers
  by the twin tests). Proven over the wire: a second host that tries to wear an identity the
  first wears hears `REFUSED` with the reason `owned` on its own connection.
- **The world owns its transcendentals.** The owner's ruling (2026-08-27), after the chain
  golden life found the edge on its first run: the arc's and the wave's sines were the
  platform's libm, glibc rounds some arguments a last ulp differently from MSVC's UCRT, and a
  life recorded on the Windows desk diverged on the Linux runner at the first hash after the
  rez. `src/trig.rs` now provides `sin`, `cos`, `sin_cos` and `atan2` built from IEEE basic
  arithmetic alone - fdlibm's reduction and kernels in f64, rounded once to f32; exactly odd
  and even, the sign of zero and the axes' conventions kept, within two ulps of the platform's;
  and everything that reaches state uses them: the physics' facing, frames, exact arc and
  specific force, the chain's wave, facings, right hand and path yaw, the set dressing's
  circle. `clippy.toml` bans the platform's transcendentals beside the hidden-state rules.
  The replay promise is now **per build, any machine**: the golden life's verdict is required
  on every platform (it needed no re-recording - the world's own arithmetic lands on the same
  bits as the desk's UCRT for everything that life produced), and the Linux runner agreeing bit
  for bit with the Windows desk is the proof on every push. Elsewhere a state hash may move by
  a last ulp against the platform's trigonometry, which 0.0.0 allows.
- **The chain golden life.** `tests/data/chain_life.log` is a real life, recorded once on the
  owner's desk (rc-worm's chain of eight driven from its panel: straight while the wave swells,
  a call, a weave, a stop; 320 hosted ticks; Master Control asked to stop the proper way, so
  the log ends with its end line) and re-simulated by Clu in `tests/golden_lives.rs` on every
  push. Every hash on the beat must agree on whatever machine runs the test (see the entry
  above: the golden's first run found the platform's libm in the way, and the world now owns
  its transcendentals). Goldens are regenerated, never hand-merged:
  `.gitattributes` now refuses to merge a `.log` golden as it did the `.txt` ones.
- **The scrape** (Etape 7, the world's part). The owner's ruling: as it undulates, the sharp
  spikes of the icosahedra scrape against the Grid floor, and the worm hears itself. The
  undulation is authored motion, said so: a lateral wave laid over the chain's recorded path,
  fixed to the path by arc length (each recorded sample carries the arc length the head had
  walked when it stood there), amplitude a function of the head's speed - nothing at rest,
  0.35 spacings at top speed, approached a share of the way each tick so a launch swells the
  wave rather than snapping the tail - and the head itself never moved. The trail is walked
  along the wavy path by arc length, so the joints stay joined. The amplitude and the arc
  lengths are hashed. Every trailing segment, dragged across the floor as the trail moves,
  now scrapes by the head's own scratch rule - its drag speed against the load the head
  stands with, capped at one, under the same threshold - an `EVENT` of kind scratch from the
  floor under the segment: a worm of eight walking is eight scratches a tick, each at its
  own place. No wire change.
- **The stop on request** (issue #31). Until now the only way to end a world was to kill it,
  and every log ended without its end line and every Disk without its farewell - Clu said so
  after every life. Ctrl+C (and Ctrl+Break, the console closing, logoff and shutdown on
  Windows; SIGINT, SIGTERM and SIGHUP on Unix) now sets the flag the tick loop already polled
  for the tests: the tick in hand finishes, the log gets its `end` line, the Disk closes with
  `BYE`, every citizen is hung up on, and the exit is 0. A second request while the first is
  being honoured ends the process at once, the old way. Std only: `src/stop.rs` declares
  `SetConsoleCtrlHandler` and `signal` itself and is the second of the two modules allowed
  `unsafe`. The binary is tested end to end with the real signal (Ctrl+Break to its own
  process group on Windows, SIGINT on Unix): it exits clean, the log's last line is `end`, and
  Clu agrees with the log and the Disk without missing an end line.
- **The chain.** Etape 6, the owner's ruling (2026-08-26): a worm is a chain of icosahedra
  joined spike to spike, and it undulates. The world's part: the head stays the one rigid body
  physics steps, and every trailing segment is kinematic trail placed one spacing further back
  along the path the head actually walked - a ring of past head poses per creature, sampled by
  distance, fixed at rez, seeded straight behind the spawn pose, hashed whole in logical order
  with the poses beside it. Placement walks back from the head's own pose accumulating arc
  length and interpolates within the hop that crosses each segment's distance, facing along
  the path there; segments touch nothing and the pair loop never sees them, so TOPOLOGY.md's
  deferred solver stays deferred. Link v7 carries it: `REZ` names `segment_count` and
  `segment_spacing` (refused by name outside 1..=8 and (0, 4] m), a row carries the poses. The
  input log's `rez` line ends with the count and spacing (an older line is a chain of one) and
  Clu's Disk diff names a segment that disagrees. One catch on the way: the random walk found
  the first segment measured from the last recorded sample rather than the head, a sixteenth
  of a spacing long on a moving head - placement now starts at the head itself.
- **`/check-coherence`.** A documentation audit for contradictions between clauses that were
  each right when written, orphaned claims about the tree, facts stated twice against the
  single-source-of-truth table, scope drift and stale "today" sections - and one that is willing
  to conclude the documents are coherent. Adopted from the owner's `setonix-os`; the same file
  in every repository of the organisation.
- **A refusal changes nothing, proven against a twin.** Adopted from the owner's
  `queen-of-towers-game`: `tests/refusals_change_nothing.rs` tries every way the world says
  no (a body another host wears, a body reaching past the world or made of subnormals, a derez
  by a stranger or of nobody, a claim on a worn identity, an intent that is stale, from the
  future or from a stranger) on one world and not on its twin, then steps both for forty
  ticks: the same steering applied to every creature, the same state hash at every step. Not
  "the hash did not move" at the refusal, but "nothing was remembered".
- **The binary, stood up.** Adopted from the owner's `setonix-os`: `tests/the_world_stands_up.rs`
  spawns the real `master-control` on port 0, reads its stdout on a thread until it greets the
  Programs and names the port it got, dials that port once, and reaps it however the test
  ends - telling a world that died (its stdout closed) from one that went silent (no greeting
  within the budget) by name.
- **The toolchain is pinned in one place, and CI says so.** Adopted from the owner's
  `setonix-os`: `.github/scripts/check-toolchain-pin.sh` refuses a `rust-toolchain.toml` that
  floats and any workflow that installs a toolchain of its own (a third-party toolchain action,
  `rustup toolchain install`, a curl of rustup) - a second source of truth for the compiler
  version is the kind of drift that leaves everything building.
- **The goldens never merge.** `tests/data/*.txt` carry `-merge` in `.gitattributes`: a
  line-by-line merge of two generations of a recorded golden would be a file that is neither,
  so a conflict there is regenerated deliberately, never hand-merged. Diffs stay on. Adopted
  from the owner's `queen-of-towers-game`.
- **The pins Dependabot cannot see are watched weekly.** Adopted from the owner's `arm-dev-env`:
  `tool-updates.yml` reads each pinned tool version out of the tree, resolves the latest
  release from the tool's own feed, and opens one tracking issue per tool that is behind -
  edited on later runs, closed by itself when the pin catches up. An issue, not a pull
  request: a bump is installed on the desk and its checksum re-recorded, a decision rather
  than a merge button.
- **The markdown linter is pinned and every job has a timeout.** Adopted from the owner's
  `arm-cmake-toolchains` and `claude-chats-browser`: `package.json` + `package-lock.json` pin
  markdownlint-cli2 to the byte, `npm ci` installs exactly that, the cache is keyed on the lock
  file, and Dependabot proposes the bumps - a lint run is reproducible and a new linter release
  can no longer redden an unrelated pull request. Every job carries a `timeout-minutes`, so
  nothing can hang for the six-hour default.
- **Determinism hardening, the second half: the random walk and the build stamp.** Adopted from
  the owner's `queen-of-towers-game` and another of the owner's projects. `tests/random_walk.rs` walks the
  world at random from a seeded generator of its own (SplitMix64, std only) - hosts rezzing
  boxed bodies, derezzing, claiming the guest, orphaning, and intents that are mostly sane and
  sometimes NaN, infinite, subnormal or the largest float - and holds every invariant after
  every step: every number finite, nobody through the floor, every body inside its own bounds
  and its contact budget, every contact normal unit; then walks the same seed again and demands
  the same state hash at every step. Four seeds of 250 steps on every run; twenty-four of two
  thousand behind `--include-ignored` (eight minutes, 48,000 steps, clean). Every failure prints
  its seed and step. And the build stamps itself: `build.rs` hashes every source it was built
  from (std `DefaultHasher`, fixed walk, the file count mixed in, git-independent), `--version`
  prints `build=<stamp>`, the input log records it in its header, and Clu reports a log made by
  another build - on agreement as a warning, on divergence as the first line of the diff, so
  "a different binary" is said before "a simulation bug". The real binary is asked `--version`
  by a test.
- **Determinism hardening, the first half: the hash, the lint, the profile, the diagnostic.**
  Adopted from the owner's `queen-of-towers-game` and another of the owner's projects. The state hash is
  rebuilt by the rules a replay hash needs: a domain tag, the body count and every creature's
  identity (two worlds with the same bodies under swapped names hashed alike), every sequence
  length-prefixed and every choice tagged, and the hidden state covered at last - `grounded`,
  the bounds, the hull's every vertex (a re-simulation that lost the mesh now disagrees, as it
  must), and the contacts the owner is told. `clippy.toml` bans `HashMap`, `HashSet`, `Instant`
  and `SystemTime` from the crate, with the heartbeat's single visible allow for the one clock,
  and the stager's maps became `BTreeMap`s so the ban has no other exception. A
  `release-check` profile - release codegen with overflow checks and debug assertions on - runs
  the whole suite in CI beside the debug run, because a wrap that only happens at optimised
  speed is a replay divergence the debug suite cannot see; `codegen-units = 1` for release.
  And Clu became a diagnostic: the input log ends with an `end` line the heartbeat writes on a
  requested stop (a log without one says the world ended some other way, and Clu says so);
  the protocol line is judged, not skipped; an intent for a creature that is not embodied is
  refused by name; a tick that goes backwards, or a record after the end line, is refused as a
  rearranged or appended log. Tested: a hash that tells apart everything a lazier one would
  not; a clock smuggled into the physics caught by the lint; and a matrix of seven ways a log
  can lie, each named.
- **Every internal link and anchor is checked per pull request, the external ones weekly.**
  Adopted from the owner's `altium-designer-mcp`: `lychee --offline --include-fragments` in
  quick-checks, installed from its pinned release with a checksum rather than through a
  third-party action, so a dead anchor is a red pull request; and `links.yml`, a scheduled
  workflow that follows the external links too, never blocking a merge on a site elsewhere.
- **The toolchain is pinned, the lock file is honoured, the docs must build clean, and main
  caches the build.** Adopted from the owner's `altium-designer-mcp`: `rust-toolchain.toml`
  pins rustc 1.95.0 with rustfmt and clippy, locally and in CI alike, so a new release never
  turns a green build red on its own timetable; every cargo step runs `--locked`; `cargo doc
  --document-private-items` runs with warnings as errors in quick-checks - and found two doc
  links to private items at once; and main saves a cargo cache that pull requests restore.
- **The spawn rule: every body gets a spot of its own.** `Roster::spawn_spot` walks a fixed
  square spiral out from the pad - half a metre apart, eight rings on the pad's own terrace,
  289 spots - and seats the newcomer on the first where its footprint (the hull's extents, or
  the point proxy's half length) overlaps nobody's; a crowded pad refuses by name
  (`Admission::RefusedCrowded`, a warning at the server) rather than stacking bodies, and a
  crowd of point proxies fills the roster before it crowds the pad. The walk is fixed, so the
  same roster seats the same body on the same spot on every run. Two Etape 5 items once owed
  are closed by written argument instead: edges against faces (every face here is horizontal
  or vertical, and a convex hull's deepest point against a plane is a vertex) and the vertical
  time of impact on a terrace edge (resolved at the end-of-tick pose, an error bounded by one
  tick's travel that never accumulates). Tested: three bodies, three spots on one terrace; a
  wide body keeps its row; the spiral replays; a crowd of wide bodies is refused, a crowd of
  points fills the roster. One breakage round (the spiral blind to the taken) caught.
- **The Disk rolls over.** `--disk-roll <MiB>` (48 by default, 0 never): once the file reaches
  the size, the tick just told is its last - it closes with `BYE` as a world does - and
  `<stem>.0002.disk`, `.0003` and on open at that very tick with the live roster's `REZ` at
  their head, exactly as a late joiner is told, so any one file replays alone through the same
  DLL. Judged every eighth tick, a size being a syscall. Clu, handed a later file than the
  divergence, names it and asks for the earlier one rather than claiming the Disk ends early.
  The roll is logged with the tick, the bytes, the file closed and the file opened. Tested:
  a 4 KiB limit over sixty ticks yields four files, each ending in `BYE`, each beginning at the
  tick the one before ended with, each opening with the roster and its first row the tick
  after its header; one breakage round (rollover files opened bare) caught.
- **Etape 3, validation: the adversarial suite, and the three things it found.** Subnormals are
  finite, so `is_finite` let them through, and a machine stepping with flush-to-zero reads
  them as zero where another reads them as themselves - a world that replays bit for bit on
  both can afford neither, so the validator flushes them from intents (negative zero too: one
  bit pattern for "still") and the roster refuses a body carrying one. A vertex at 1e30 m was
  admitted, and would have overflowed the hull into infinities: `BODY_MAX_EXTENT`, four metres
  on every axis, refuses it in a word. The stager's window wrapped at the top of u64. And a
  citizen could send the world its own WELCOME and be quietly ignored - that one is Link's
  (every message now flows its own way only), taken up here with the submodule. The suite:
  subnormal, negative-zero and largest-finite intents; replayed ticks, tick 0, `u64::MAX`; a
  body past its extent, a subnormal one, a thousand copies of one point (a point proxy, no
  panic), a body at every cap stepped without stalling; and a citizen that speaks raw bytes at
  the world's door. Since protocol 13 the wire refuses non-finite intents. The loopback
  suite checks sixteen refused frames, including a NaN and an infinity, and the velocity
  bits on the tick a finite subnormal reached the validator. The honest spectator keeps
  hearing ticks. Breakage rounds on the flush and the extent check, each caught.
- **The point proxy's foot slips too.** A bodiless creature's one floor contact reported no
  slip, so a bodiless walker never scratched; it now carries the walk in the body's frame like
  any foot, and the first live walker's footsteps reached the spectator (63 scratches in 64
  ticks at strength 0.15). The goldens, which record no slip, are untouched.
- **Exact contacts, third movement: friction, and the scratch (Link v6).** A walk into a riser
  no longer stops dead: the part of the move into the face is arrested and the part along it
  slides on, less what Coulomb takes of it (`FRICTION`, half of what the face arrested); the
  same between two bodies, the loss split half each. Every contact the owner's letter carries
  now names its face - the normal, the depth, the slip - as protocol v6 has it. And a slide
  makes a sound: each body's loudest slide per tick is a `SCRATCH` event, strength the slip
  against the normal impulse capped at one, sounded from the contact point on the floor, the
  riser or the other body - so footsteps are scratches, quiet ones. Tests: a diagonal walk
  slides along the riser at exactly the tangential speed less friction's share, a sidestep
  along another body loses the coefficient's share half from each, a walking body scratches
  from its foot and a standing one is silent; four breakage rounds discriminated.
- **Exact contacts, second movement: creatures feel each other.** `physics::separate` is the
  separating-axis test between two hulls - both hulls' face normals and every edge-pair cross
  product, in a fixed order, because the axes are replayed state - run from the roster's step
  over every pair whose bounding boxes touch, in id order, after every body has stepped alone
  against the world. The least overlap stands the pair apart half each (kinematic, no solver),
  arrests the closing velocity, stops a walk into the other body, and each feels a contact at
  its deepest vertex: the world normal pushing it back, the depth, the arrested velocity plus
  the push itself as the impulse (a resting contact is not a zero one - the ABI reports no
  zero contacts, and the budget would have discarded it as faintest, which the first live run
  taught), and the relative tangential velocity as the slip. A body rests *on* another only
  when its lowest point is above the other's middle; two bodies standing in one spot overlap
  least through their height, and stacking them would be a lie, so they go apart on the floor
  along the least horizontal overlap. Tests: overlapping cubes stood apart with mirrored
  contacts (and mirrored again, so the axis is oriented by where the other stands and never by
  which normal came first), a walk stopped at a face with no slip, a sidestep whose slip is the
  sidestep, a landing that stacks, two slabs in one spot that do not; five breakage rounds
  discriminated. Live: two modelled hosts on one spawn pad stand apart on the floor.
- **Exact contacts, first movement: a shaped body collides as its convex hull.** `src/hull.rs`
  builds the hull of a REZ mesh at rez - incremental, in row order, so the same rows give the
  same hull bit for bit; a flat mesh has no hull and keeps the point proxy, as does every
  bodiless creature, which is what keeps the goldens the law. A hull stands on whichever vertex
  reaches lowest over its own cell, every resting vertex is a contact of its own - the foot,
  its world normal, its share of the support, its depth and its slip along the floor in the
  body's frame - and a riser is met by the vertex that reaches it first, at the exact fraction
  of the tick where its sweep crosses the lattice line, the body keeping the part of its move
  before it and feeling the stop at that vertex. `Contact` gains `normal`, `depth` and `slip`
  (the wire's letter still carries position and impulse; the protocol grows when the scratch
  lands). Tests: a cube stands on four feet sharing the support, a keeled body on its keel, a
  walk meets the riser 0.64 of the way through the tick and not a step short; four breakage
  rounds, one of which first caught a test that could not tell a sign on a symmetric body.
- **Clu: `master-control clu <log> [<disk>]` re-simulates a log and checks its hashes.** The
  input log now also records every `rez` with the body's bounds and every `derez`, so it is
  self-sufficient: Clu drives a roster from it alone - the same physics under the same build -
  and compares its hashes with the logged ones on the beat. Agreement is the replay claim made
  good; at the first disagreement Clu names the tick and, given the Disk, which body and which
  field moved differently, floats as their bits. A log from another world is refused in words.
  Proven on a real run (328 ticks, 10 hashes agreed) and on the same run with one intent lied
  about by a quarter of a metre a second (`creature 256 pz: recorded 408C0000 (4.375)
  re-simulated 408BC000 (4.3671875)`); an integration test pins both verdicts and the refusal;
  three breakage rounds discriminated. One ulp of a lie on a slow intent moves a body below
  float resolution at five metres - an honest agreement, noted so nobody mistakes it for a gap.
- **The two logs: a Disk and an input log (Etape 4).** `--disk <path>` records the world to a
  Disk - a client whose socket is a file, opened through Link's `record_open` and told
  everything every citizen is told, the owners' letters included, from the same per-subscriber
  loop - so the state log is what was said in the wire's own bytes, and a replay viewer is a
  spectator that opened it. The Disk opens with the roster as it stood (the late joiner's
  replay) and ends with `BYE`. `--log <path>` writes the input log: every intent judged, with
  sender, creature, tick, the three floats as bit patterns and the verdict - refusals too -
  every intent applied with the tick it applied to and how it came to be (fresh, repeated,
  coasted), and a hash over every body every `hash_every` ticks (32, once a second). An
  integration test runs a short life with both, replays the Disk through the same DLL and finds
  the body's whole life on it bit for bit, and reads the log's verdicts, applied intents and
  hashes on the beat; three breakage rounds discriminated. `link_dll.rs` mirrors ABI v6.
- **The owner's letter: PROPRIOCEPTION, every tick, to the one host that owns the body (Link
  v5).** `link_dll.rs` mirrors the message, its contact rows and `LNK_CONTACTS_MAX` (now the
  world's own contact cap). The roster's step tells, beside the rows and events for everyone,
  a `Letter` per owned body - specific force, grounded, the tick's contacts as the physics
  produced them - and the heartbeat sends each to its owner after that tick's `TICK_STATE`:
  the first message composed per subscriber, through the seam built for it. An integration
  test reads eight letters at the host (grounded on the spawn pad, a floor contact, an upward
  specific force, each stamped with its own tick) while the spectator hears ticks and never a
  letter. Found along the way, fixed in Link: a host's polite `BYE` was lost to the TCP reset
  its slammed socket answered the server's next write with - and, belt and braces here, a
  citizen whose socket fails while being written to is asked for a waiting `BYE` before it is
  declared a crash.
- **The roster of record: bodies arrive over the wire, and Etape 2 closes.** `src/roster.rs`
  keeps who is embodied, with what body, owned by whom - in creature-id order, so every telling
  lists them the same way on every run. A host's `REZ` is judged against the world's own bounds
  (`WORLD_MAX_*`, refused by name rather than clamped), then embodied on the spawn pad or,
  for an identity a dead host left behind, taken up where it stands; it is relayed to every
  citizen - the host's own copy being its acknowledgement - and replayed to every late joiner
  before its first tick, verbatim. A host's `DEREZ` or `BYE` is a leave, broadcast as `DEREZ`;
  a crash or a reap orphans the body on the neutral reflex, embodied. Intents for an identity
  nobody wears are refused (`RefusedNotEmbodied`); steering an orphan takes it up. Every body
  now steps by real physics under its own bounds - `FIRST_BODY` is only the guest's - and the
  script keeps just the set dressing. Three integration tests walk the lifecycle end to end
  (relay, late-join replay, own-bound clamp, BYE; refused second host and unrezzed identity;
  reap then adoption by re-rez); five breakage rounds discriminated.
- **Link v4: the door judges worlds, and bodies can arrive.** The submodule advances to
  protocol v4 and `link_dll.rs` mirrors it field for field: `WorldDefinition`, the `REZ` header
  and its three row types with their caps (twin-checked against the header), the
  `world_fingerprint` and `send_rez` vtable entries, `Hello`/`Welcome` carrying the fingerprint,
  `Message::Rez` with its rows copied out. `physics::world_definition()` states this server's
  world — the floor it steps against, its tick, its body height — and the DLL fingerprints it;
  the heartbeat listens as that world and says it in every `WELCOME`, so a client built from a
  different floor or tick is refused at the door in words. A new integration test knocks from
  another world and is refused, then proves the next honest citizen is still welcomed.
- **The physics comes home: Etape 2's first half, the placement ruling executed on this side.**
  The flagship's `stepBody` and `sanitiseAndClamp` now live here, in Rust, as the one
  implementation of the simulated world — the companion flagship movement deletes the C++ copy.
  The ground arrives as a **contract function**: `grid_mesh_height` and the analytic relief
  beneath it, ported operation for operation and held to the flagship by golden vectors the C++
  side itself generated (`tools/generate_physics_goldens.cpp`) — compared **bit-exactly**,
  because the arithmetic is an integer hash, a smoothstep and a floor, with no libm anywhere to
  disagree in. The step is held by a golden *life*: 256 ticks of fall, landing, walk, arc,
  garbage intent and reverse, compared with tolerances because the arc goes through sin and
  cos. The guest stops gliding and starts **walking**: gravity, traction, exact arc turns,
  climb-limit walls felt on the front face, foot contacts every standing tick, specific force
  in the body frame — spawned at a cell centre whose flatness is a checked promise, not a
  remembered one. Every intent now passes through the server-side validator before physics sees
  it (sanitise-then-clamp, comparison-based so a NaN becomes zero and never a legal-looking
  bound — the flagship's mutation-testing lesson, kept), and the per-tick FNV state hash — the
  flagship's Etape 16 determinism check — joins this suite as the authoritative process's own
  guard, with per-creature seed substreams ready for the roster of record. Twenty-three tests;
  five properties broken deliberately once — the lattice hash constant, the arc replaced by the
  chord it refuses to be, the walls switched off, injected wall-clock nondeterminism (whose
  first attempt injected exactly zero, because Windows nanoseconds are multiples of a hundred —
  the breakage round itself needed a breakage round), and the wall-arrest clause the golden
  life happened never to reach, which therefore got its own cliff. Proven live against the
  flagship's window. The REZ/DEREZ wire lifecycle — Etape 2's other half — waits on the REZ
  payload (Link Etape 6), recorded in TODO.md.

- **The heartbeat: Master Control lives, and the constellation is real.** Etape 1, in Rust with
  the link repository's discipline (stable, edition 2024, `std` only, zero crates, fmt and
  clippy as law). The wire arrives exactly as ruled: the pinned `external/link` submodule is
  built by `build.rs` and its cdylib copied beside every executable — the residence rule held
  in the build system — then loaded at run time through a few dozen lines of hand-written
  `extern "C"` loader, `lnkGetClientVTable`, the ABI version refusal and the `vtable_bytes`
  check; every mirrored constant and status is pinned to the submodule's own header text by
  twin tests, the same mechanism link applies to itself. The loop is the blueprint's: a
  fixed-dt accumulator against the wall clock with a max-steps clamp and a loud "can't keep up"
  counter — dt is sacred, unpaid time is dropped, the spiral of death stays closed — and the
  tick loop is the one place in the process a wall clock exists. Around it: the acceptance
  window (`next_tick` and one past it; stale refused on the record, future refused rather than
  queued) with idempotent (creature, tick) dedupe that makes the ACTIONS piggyback free; the
  three silence rules exactly as written — a silent Program's zeroes brake, a silent network
  repeats for `LNK_ACTIONS_REPEAT_TICKS` then coasts, a reaped host's creature falls to the
  neutral reflex and **stays embodied**, its intent stream freed for a successor; keepalive on
  the published constants; a per-connection per-tick message quota; and per-subscriber send
  loops, the seam interest management one day drops into. The world it tells is a **script,
  explicitly not physics** — the understudy's two orbiters and blinker inherited so spectators
  keep exercising snapshot removal, plus one guest a creature host steers by direct kinematic
  glide — because the simulated world arrives at Etape 2 as the port of the flagship's
  `stepBody`, and a second physics grown meanwhile is what the founding rule forbids. Sixteen
  tests: stager, script and twin units, and four integration tests that stand the whole world
  up on an OS-chosen port and dial it through the very DLL every TronGrid Lite loads. Five
  properties broken deliberately once — pacing, repeat budget, window, reaping (twice: the
  first break exposed that the test's polite BYE exercised the disconnect path instead, so the
  test learnt to fall silent with the socket open), and the discriminating successor-claim.
  The integration caught a real cross-repository bug on its first day: the flagship's spectator
  ignored PING, so the first true Master Control reaped it at ten seconds — fixed in
  tron-grid-lite beside the v3 submodule bump. Proven live: this server, the flagship's
  `--window`, sixteen seconds across the keepalive threshold, the blinker turning and the guest
  embodied, clean shutdowns both sides. Greetings, Programs.

- **The repository's first contents: the flagship's settings and an honest face.** Everything
  `tron-grid-lite` has settled about how a repository in this organisation behaves, mirrored
  here — editor and lint configuration, `.clang-format` and `.clang-tidy` for the C++ that will
  arrive, CODEOWNERS, Dependabot, issue and pull-request templates, the code of conduct, the
  security policy, the cache-cleanup workflow, and CI reduced to what a code-less repository can
  honestly run: the markdown and stray-carriage-return checks behind the `CI Success` gate the
  branch ruleset requires by name, with the build matrix arriving alongside the first code. The
  GPL v3 text keeps its content and takes the organisation's `LICENCE` name. The README states
  what Master Control is, what lives here today (documentation and settings, deliberately
  nothing else), the doctrine, and the family under the shared **The Four Repositories** heading
  pointing at the flagship's `docs/TOPOLOGY.md` — one table, kept in one place. TODO.md stages
  the four server-side etapes the flagship's seam extractions will unlock. The GitHub-side
  settings (rulesets, merge policy, Actions lockdown, CodeQL) were already replicated through
  the API and verified byte-identical to the flagship's.

### Fixed

- **A full turn of pitch leaves the servo as strong as it was.** Averaging two angles put
  level neighbours at zero and a full turn upside down. The solver now averages their two
  vertical projections. After several neighbours push the same body, the roster settles it
  against the floor once all the pairs have moved. The chain golden is re-recorded.

- **The loopback citizen speaks today's wire.** Short ACTIONS and REZ payloads masked the
  actual fields under test. The citizen reads the whole WELCOME, sends both sets of joint
  targets and the chain declaration, and waits for its own PONG. A few old bytes still in the
  socket could once pass for a reply. Since protocol 13 the wire refuses a NaN or infinity,
  while a finite subnormal reaches the world's validator.

- **A tilted head sounds from the contact it felt.** The letter gives the point in the
  head's frame. Restoring only the yaw put the scratch above or below the point drawn.
  The return to world coordinates now restores the pitch as well.

- **Clu reads the tick on every roster change.** A misplaced claim could alter a replay,
  a second intent for one resident could overwrite the first, and a missing one was silently
  replaced with a coast. Clu now checks the order, asks for one applied intent per resident
  and holds a recorded body's vertex count to the limit the wire allows.
  A hash must precede roster changes at its tick. A mistyped date after the last resident
  left could keep Clu stepping the fields for years. Clu counts an empty tail directly and
  limits other empty gaps to 1,024 ticks apiece unless the operator sets `--max-empty-ticks`.

- **A replacement body keeps its own limits and posture.** A subnormal actuator bound could
  put a subnormal back into a clamped intent. All five bounds are checked before a body changes.
  A single body starts level even where the previous host left a chain with its head tipped up.
  Passive chains settle and step under gravity too, so no trailing foot is left inside a terrace.

- **A citizen has one allowance per tick.** The heartbeat polls more than once between ticks.
  Each poll used to grant another 64 messages. The allowance now lasts until the world steps,
  including the search for a farewell after a failed send. An empty poll costs nothing.

- **The server checks the Link it loaded.** A stale library could return a table of the right size
  and still speak a different protocol. Master Control checks the returned ABI before calling the
  table, then the version and fingerprint against the Link this build used. A mismatch stops the
  world before it opens a recording or accepts a client. A tick leaving the server also has
  to declare exactly as many creature and food rows as the caller supplied.

- **Smell a body can climb (#76).** Each receptor type is now a population of 21 affinities, log-uniform over five
  decades centred on the old K - the 100,000-fold range over which the real worm follows a point source of diacetyl,
  reached partly with receptors of different affinity (ODR-10 in AWA, another in ASH). A reading is the population's
  mean bound fraction: still saturating at both ends and never a concentration, roughly the logarithm in between,
  exactly a half at K. At the default density the floor now reads from 0.48 (median 0.67) with no reading saturated,
  where it read from 0.44 (median 0.89) with 43% at 0.9 or more; even at the densest setting every orb stands out as
  its own peak (`docs/figures/smell-map.svg`). No adaptation in the sense, and no wire or physics bit moves.

- **A new recording never rolls onto an earlier one.** `--disk life.disk` rolled to `life.0002.disk`, `life.0003.disk`
  and on without asking whether an earlier run had left files of those names, so a long life recorded where an older
  one had been overwrote it file by file and left one numbered set that was half of each. The world now refuses to
  start a Disk beside an earlier run's first rolled file, naming it and saying to move the old files or name another
  Disk; it deletes nothing. Found by the deep dive (#79).

- **The shared skills learn the day's lessons.** `windows-build` says how to catch a stale CMake cache that turns
  Release into an unoptimised validation build, `org-pr-flow` how parallel PRs, self-filed dismissals and
  `temp_dir()` in tests go wrong, and `live-world` (where present) how to measure a life's timing - mirrored
  verbatim across the repositories.

- **One licence notice, the full one, everywhere.** Every file now carries the FSF's three-paragraph GPL notice
  (the copyright line, the grant, the warranty disclaimer and "You should have received a copy"), the form most files
  already used; the short two-paragraph variant and the one file without a notice are gone. Comments only.

- **Shell scripts keep LF.** `.gitattributes` gains `*.sh text eol=lf`, as link and `.github` now carry: with
  `core.autocrlf` on Windows a script would otherwise check out with CRLF, which bash refuses.

- **One master seed, Clu compares pitch, the stamp covers Link's headers - no simulated bit moves.** The master seed was
  a constant in `main.rs` and a literal `0` in three other places (the default food, the world's roster and Clu's
  re-simulation), so a seed drawn one day would have reached the food but not the smell's counting noise or the replay;
  it is now `master_control::MASTER_SEED`, read everywhere (still zero). Clu's diff now compares the head's pitch and
  every segment's, so a pitch drift is named rather than missed. The build stamp now hashes `external/link/include`
  too, so a header-only Link change is a different build. Two tests no longer print a read-back log in their failure
  message (CodeQL `rust/log-injection`, alert #80). Found by the deep dive (#79).

- **The world's step is three times faster, so a hosted creature's intents land on time.** The floor is piecewise
  constant - one level per cell - but every query recomputed its cell's level from the terrain noise, and the chain's
  solver asks for thousands of floor heights a tick (every hull vertex, every one of up to 384 sweeps). One 8-segment
  worm cost 17.7-22 ms of the 31.25 ms tick, and `TICK_STATE` goes out only after the step, so a creature host was
  left about 13.5 ms to sense, think and answer; past that every intent arrived a tick late, was refused stale, and
  the body coasted (tron-grid-lite#170). The world's own floor now reads its 4,096 cell levels from a table built
  once by the same function: the same bits (a test compares every cell, and every golden holds), the step down to
  about 6 ms, and in a live 45 s life 1,549 intents of 1,553 landed on their tick (was about 72%, falling to almost
  none). Any other floor configuration is computed as before.

- **The linter's regular expressions are the patched ones.** markdownlint 0.42.0 pins re2js 2.8.6, which has a
  quadratic-time denial of service in lookbehind matching (Dependabot #9 in link, #8 in master-control and the
  siblings' own); `package.json` overrides it to 2.8.7, the patch release. The linter passes as before.
- **A substep ends with the pivots and the world agreeing, a servo pushes only as far as it stands, and a chain is
  laid settled.** Three changes the seed hunt made on the way to the riser below. The world's eight extra sweeps
  after each substep (the entry "The world has the last word", further down) opened joints by what they moved - 11 mm
  on seed 102 - so a substep now ends in `converge_world`: pivots and world together, until every joint is closed to
  a tenth of a millimetre and the world pushes nothing, or 64 passes have gone. A servo's torque is projected on the
  vertical, by the cosine of its joint's mean pitch and none past upright - a simplification, written down beside the
  code. And a chain rezzed - embodied or adopted - is settled against the world before its first tick, the same
  settle a separation gets: seed 120's chain had been laid with its tail inside a terrace and thrown at 14 m/s.
- **A riser is solid only up to its top, and a vertex leaves it by the nearer face.** The deep
  tier's seed 120 threw a chain backwards off a terrace edge at step 975. `touch_world` measured
  a riser from the cell under the segment's origin and never compared the vertex with the higher
  cell's top, so every riser was infinitely tall: a segment whose origin overhung a drop had the
  vertices resting on the terrace shoved sideways by a wall that was not there, and a chain laid
  across an edge was asked for poses no pivot allows - its REZ settle ran out its 256 passes
  with joints 24 mm open. A vertex above the terrace it overhangs is now in open air, and one
  inside the terrace block leaves by the nearer face, up onto the top or back out through the
  riser: the least-penetration rule body pairs already obey. The top alone was not enough - a
  vertex just under it still took the full horizontal shove, and seed 102 outran its wave. The
  random walk's riser invariant follows the geometry. Two tests hold it, each red under the old
  rule: a segment above a terrace edge is not moved sideways, and a vertex five millimetres
  inside one is lifted onto the top rather than shoved back further than its whole overhang. The deep tier
  (seeds 100-123) is green with it. The chain golden is re-recorded: a scripted life on the desk,
  1,786 ticks, 55 hashes, Clu agreeing.
- **The linter's math renderer is the patched one.** markdownlint reaches KaTeX through
  `micromark-extension-math`, whose `^0.16` range cannot reach the prototype-pollution fix in 0.18.2
  (Dependabot #7), so `package.json` overrides it to 0.18.2. The linter loads it and passes as before.
- **Every code file carries its notice.** `src/chain.rs` lost its GPL header when Etape 8
  movement 1 rewrote it, so the notices pass missed it; it has it back, and the two CI scripts
  (`check-toolchain-pin.sh`, `cleanup-caches.js`) carry it too, in their own comment syntax. A
  comment in `src/roster.rs` that still waited on Etape 5 for a spawn rule names the lattice that
  rule became.
- **The world's last word follows separation too.** Standing two bodies apart knows nothing
  of the terrain: a chain's head shoved sideways by a neighbour - the deep tier's seed 100
  found eight bodies crowded against the riser at x = 6 - ended the tick with a corner
  7.7 mm inside the wall, after its own solver step had ended clean. The roster now gives
  the world the last word after the pairs are stood apart and the chains carried: the same
  contact passes the solver ends every substep with, on the tick's final pose, so the row
  and the letter never describe a body standing inside a wall. (Sixteen contact sweeps were
  measured first and changed nothing - the penetration never came from the solver.) The
  chain golden is re-recorded.
- **The README and `TODO.md` tell today's world.** Found while the vision was written: the
  README's chain was still Etape 6's kinematic trail at protocol 7 - the head the one rigid
  body, the segments placed along its path, an authored wave laid over it - and now tells Etape
  8's articulated chain: every segment a rigid body in three dimensions, ball-joint pivots, a
  servo driving each yaw within its declared torque, pitch free and roll locked, the runners'
  friction the propulsion, the letter's angles, torques and contacts, and segments that do not
  yet touch one another. `TODO.md` says protocol 11 where it said 6 today, and a note after its
  Etape 5 list, which stays as written, says that the solver it kept deferred met its trigger
  in Etape 8 and that the scratches it owed the ears are played - the spectator's by the
  flagship's #106, the creatures' by its #119, which Etape 7 still called next.
- **The deep tier's pitch invariant is sanity, not a right angle.** Seed 102's tail, airborne
  and falling off an edge, pitched to 98 degrees - a segment hanging on its ball joint swings
  past the vertical as a dangling rod does, and nothing there was running away. The bound is
  four turns, against a runaway; the design note says what a hanging segment does.
- **The world has the last word.** A sweep pushes every vertex out of the world one at a time,
  and each later push turns the segment and can drive an earlier vertex back in; behind a head
  hammered by a hostile hundred-newton-metre servo the last sweep's own vertices left 13.8 mm
  inside a riser (the deep tier's seed 101, third finding). After each substep's joint sweeps
  the vertices alone are swept eight more times - `Chain::touch_world`, the contact pass lifted
  into a method both loops call - so nothing ends a substep inside a wall or under a floor; the
  joints absorb what that moves within the millimetres the deep tier holds them to. Propulsion
  and the squeeze measure the same as before; the chain golden is re-recorded.
- **The deep tier's floor invariant knows a wall from a floor.** It measured a vertex 0.86 mm
  inside a riser's cell - a Gauss-Seidel residual of the wall solve, the class of the joint's
  5 mm tolerance - as 0.83 m under its floor, because the floor lookup there is the terrace
  above, which is not that vertex's floor. A vertex whose cell is more than a climb above its
  body's own floor is now held to 5 mm past the cell line; every other vertex to a centimetre
  above its own floor. Seed 101 again, seven steps past the hair; the physics was right.
- **The hair before a riser is a tenth of a millimetre, in metres.** It was a share of the sweep
  (1e-5 of it), which near the floor's far edge is below single precision's resolution: the
  movement-5 deep tier's seed 101 stood a vertex at x = 5.999998 against the line at 6 and the
  floor lookup rounded it into the cell beyond, so the letter would have reported the vertex
  0.83 m under a floor it stood beside. The motion was right - the wall rule keeps the vertex out
  of the cell - and the report was wrong, which the new floor invariant refused. An absolute hair
  holds at any coordinate the floor has; the exact-crossing test states it.
- **The cache cleanup runs itself.** `cleanup_caches.yml` was manual-only and had never been
  dispatched here, and its script knew only the Vulkan, markdownlint and CodeQL key families, so
  every `cargo-*`, `npm-*-lock-*` and `qt-*` generation fell into the never-delete fail-safe: a
  changed lock file, toolchain pin or SDK version left the old entry behind until GitHub's own
  eviction. Now, after every green `CI - Main Branch` run, the script prunes `refs/heads/main`
  to the newest entry per family - cargo, npm, npm-markdownlint, Qt (per kit), Vulkan SDK (per
  platform), CodeQL overlay base - and only there, so an open pull request's newer cache can
  never evict main's live one; a closed pull request's caches are reclaimed by a second job;
  the manual dry run stays. The pattern is the owner's arm-dev-env workflow. Verified by a dry
  run on the branch before merging; the same files land in all four repositories.
- **The chain golden is re-recorded against rc-worm's pitched body** (its #20: the spikes
  themselves on the axis, the body standing on one spike rather than flat on a face). The
  contacts change with the posture, so the hashes do: 426 ticks, 13 hashes, ended on request.
  Nothing in the world's code moves.
- **The chain's segments share their tips.** The owner's report (2026-08-28): the neighbours
  of the chain were not touching. Placed by arc length along the wavy path and faced along the
  local tangent, two neighbours' tips coincided only on a dead-straight run; on any bend the
  chord between origins fell short of the spacing and the two stubs pointed along different
  tangents. Every trailing segment is now one rigid rod of the chain - nose tip to tail tip
  exactly the spacing - and consecutive rods share a tip, a pivot the chain bends around: the
  walk starts at the head's own tail tip and finds, hop by hop along the wavy path, the first
  point a whole spacing away in a straight line; a segment stands at the midpoint of its two
  pivots facing from the rear one to the front one. The pivots lie on the path, the origins a
  little inside its bends, as a chain of rods laid on a curve does. Held by a test on a tight
  half circle at full speed: every tail tip is the next nose tip to a millimetre. The chain
  golden is re-recorded, as any physics change re-records it. rc-worm's companion puts the
  body's two tips exactly on its axis, where the world's pivots are.
- **Clu tells the truth: the log carries the mesh, the claim, and the order.** A bug hunt
  found three ways the record could disagree with the world. The input log wrote a rez as
  bounds alone, so Clu re-simulated every shaped body as a point - and the hull is simulation
  state (where a body stands, how it is seated, what it touches); the `rez` line now carries
  every vertex as bits and Clu builds the same hull, older logs still reading as bodiless. A
  `DEREZ` then a `REZ` of one identity in one drain - a body swapped - was told to every
  citizen, the Disk and the log as `REZ` then `DEREZ`, a body gone: the roster's changes are
  now one ordered list, told in the order the world made them, and a rez's bounds are captured
  at admission so a body that left in the same breath is still logged as having come. An
  orphan taken up by steering - the guest, in every early test - changed owner with no line
  in the log, so Clu refused its later derez as nobody's: `claim` is a line now, and Clu
  applies it. Beside those: the set dressing's identities (0 to 3) are refused to any `REZ`, a
  body wearing one having shared rows with the scenery and been derezzed by its blinks; an
  orphan is claimed by a word the world *accepts*, never by one it refuses; an owner rezzing
  its own creature again keeps what it staged, a new body not being a new mind; infinity in a
  vertex is refused as "not a normal number", not as a subnormal; and the handshake timeout's
  comment now says what it costs (a quarter second, eight ticks, loud). Tested: the Clu life
  now holds a cube and the guest claimed by steering; a swap in one breath is heard in order
  and re-simulates; both red on the old code.

- **The first word's piggyback is not a loss.** A host learns of a tick from its telling, so
  its first `ACTIONS` is always about the tick after the first it was told, and the previous
  intent riding beside it names a step the creature rightly coasted through before any word
  could have reached it. The stager judged that resend stale and the log called it a refusal
  at every embody; it is now `Verdict::BeforeFirstIntent`, recorded as `before_first_intent`
  and logged as silence, with the grace the piggyback's alone - a first word that is itself
  late is still refused stale, and once any intent has been accepted, stale is stale. Tested
  both ways; one breakage round (the grace widened to the current intent) caught.
- **The resend is silence.** The piggybacked previous intent - the honest host's every message
  carries one - was judged stale and logged as a refusal every tick once the first real host
  connected, burying the refusals that matter. The stager now remembers the tick it last
  applied a fresh intent for: a resend of that intent is `AlreadyApplied`, recorded by saying
  nothing; a stale intent that never landed is still `RefusedStale`, on the record.
