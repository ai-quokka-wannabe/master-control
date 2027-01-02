# TODO

The gates opened on 2026-08-21: the flagship's seams exist (`src/world_definition.hpp` and the
`grid` library) and the wire carries a tick (link protocol v3 then; v14 today). The blueprint is the flagship's
[docs/TOPOLOGY.md](https://github.com/ai-quokka-wannabe/tron-grid-lite/blob/main/docs/TOPOLOGY.md)
— its § Master Control's mechanics and § One tick, across the wire sections carry every
mechanism below with its citation; this file only stages the server-side etapes so they are not
forgotten.

## Etape 1 — the heartbeat

A paced tick loop broadcasting `TICK_STATE` over the wire to whoever is connected — **in Rust**
(the owner's ruling; see CLAUDE.md § Rules), loading Link as the DLL beside the executable
through a hand-written `extern "C"` loader (`src/link_dll.rs`, which grew the full message
mirror beside the loader), never as a crate. The heartbeat
needs no world: a scripted or empty roster broadcast is enough to prove the pacing, the
acceptance window and the silence rules against real spectators. What the audit added to the
original sentence, all of it specified in TOPOLOGY.md:

- The pacing **mechanism**: fixed-dt accumulator against the wall clock with a max-steps clamp
  per iteration — and falling behind is *loud* (an overrun counter and a "can't keep up" line).
- The **acceptance window** `[N, N+1)` with idempotent dedupe by (creature, tick) — ACTIONS
  piggybacks the previous intent, so the dedupe is what makes the resend free.
- The **silence rules**: a silent Program brakes (its zeroes arrive); a silent network repeats
  the last accepted intent for `LNK_ACTIONS_REPEAT_TICKS`, then zeroed coast; a dead host's
  creature falls to the neutral reflex and **stays embodied** — the world never waits, and
  `DEREZ` is for a leave, never a crash.
- **Keepalive reaping** on the published constants (`LNK_KEEPALIVE_*` in `lnk_protocol.h`) —
  the caller owns the clock, and this is the caller.
- **Minimal flood posture**: a per-connection cap on messages processed per tick; the wire's
  write-buffer high-water does the other half.
- Per-subscriber send loops from day one (the wire has no broadcast primitive, deliberately).

## Etape 2 — the roster of record, and the simulated world moves in

The `REZ`/`DEREZ` lifecycle, dynamic from day one — a world that must restart to admit a
newcomer is a session, and the Grid is not a session. A join is a broadcast and a stage rebuild;
a leave is a broadcast; late arrival is not a special case. Added by the audit: per-creature RNG
substreams derived from the master seed; traceable identities on creatures and models; intent
conflicts resolved deterministically against the settled snapshot and logged.

**Done.** The physics port (`src/physics.rs`, `src/ground.rs`, golden vectors), the flagship's
deletion movement, and the wire lifecycle in `src/roster.rs`: a host's `REZ` embodies a creature
on the spawn pad (or takes up an orphan where it stands), is relayed to every citizen and
replayed to every late joiner verbatim; a host's `DEREZ` or `BYE` is a leave and is broadcast; a
crash or a reap is not a leave - the body stays on the neutral reflex, ownerless, until the next
host rezzes the same identity. On a failed send the world looks for a queued `BYE` only within
the allowance left for that client this tick. A farewell beyond it cannot be read in time and
the body stays, just as on a crash. Declared bounds are judged against the world's own (`WORLD_MAX_*`)
and refused by name rather than clamped. The world's own guest remains as the first unowned
resident, claimable by steering it. The spawn rule landed with Etape 5 (see there). One note for
a later etape: a refused `REZ` was a log line at the server only - the host learned by not
hearing its body relayed. **Done (2026-08-27), with Link v8:** the world now sends `REFUSED`
to the one host it refused - the tick, the creature, the reason by name (owned, full, crowded,
bounds; `Admission::wire_reason`) - and the Disk hears it as it hears every letter. The
owner of a worn identity stays in the log, where the operator reads it; the refused host is
told the identity is worn, which is all it can act on. The input log is unchanged: a refusal
changes nothing Clu re-simulates.

## Etape 3 — validation

Server-side clamps as the only path anything enters the world, per-type length caps checked
before any copy, and the twelve-byte action uplink kept as the design's strongest security
property. Added by the audit: REZ's three named caps (vertex, triangle, **material** counts)
plus index-range checks, single-pass O(n) parsing of the model blob, and the validator's own
adversarial tests (NaN, infinities, denormals, replayed ticks, out-of-range indices).

**Done (2026-08-22).** The clamps and caps were already the only path in; the audit's suite is
what landed, and it found three things. Subnormals: finite, so `is_finite` let them through,
and a machine running flush-to-zero steps them differently from one that does not - the
validator now flushes them from intents and the roster refuses them in bodies, so the world
replays bit for bit on both. Extent: a vertex at 1e30 m was admitted; `BODY_MAX_EXTENT` (4 m
on every axis) refuses it in a word. Direction: a raw citizen could send the world a WELCOME
and be quietly ignored - Link now ends the connection for every message arriving at the end
that only sends it. Plus the window's arithmetic at the top of u64, which wrapped. The suite:
subnormal, negative-zero and largest-finite intents; replayed ticks and u64::MAX; a body past
its extent, a subnormal body, a thousand copies of one point (a point proxy, no panic), a body
at every cap stepped without stalling; and a citizen that speaks bytes, not the DLL, at the
world's own door. Since protocol v13 the wire refuses non-finite intents. A finite subnormal
reaches the validator and the host can still get a PONG. The world hangs up on malformed
frames (reserved words, short frames, a spectator's ACTIONS, unknown and reserved types, the
world's own messages sent back at it, out-of-range indices, lying counts, a NaN vertex or a
BYE with a payload). After the last refusal the original spectator must hear the control
host's REZ and then see its new creature in a tick. A tick queued before that refusal proves
nothing about the connection afterwards.

## Etape 3b — determinism hardening

**Done (2026-08-23), the first half.** The state hash by a replay hash's rules (domain tag,
length prefixes, tag bytes, identities, hidden state); `clippy.toml` as the hidden-state rule
made mechanical; the `release-check` profile in CI; Clu as a diagnostic with an `end` line and
seven named refusals. **Done (2026-08-23), the second half:** `tests/random_walk.rs` - seeded, invariants after every
step, replayed bit for bit, a cheap tier on every run and a deep one behind `--include-ignored`;
and the build stamp - `build.rs` hashes the sources, `--version` prints it, the input log
records it, Clu names a log made by another build. The Disk header stays the wire's (Link owns
its layout); the log beside it carries the stamp.

## Etape 4 — the logs

Dual state-and-input logs and the periodic state hash — the flagship's Etape 16 promoted to the
world. The world replays; the minds do not.

**Done (2026-08-22), the two logs.** `--disk <path>` records the world to a **Disk** — a client
whose socket is a file, opened through Link (`record_open`) and told everything every citizen is
told, letters included, from the same per-subscriber loop; its header names the protocol
fingerprint, the world fingerprint and the start, and it ends with `BYE`. A replay viewer is a
spectator that opened it (`replay_open`); the integration test replays a whole life bit for bit.
`--log <path>` writes the input log: every intent judged (sender, creature, tick, the three
floats as bit patterns, the verdict — refusals included), every intent applied (with the tick it
applied to and whether it was fresh, repeated or coasted), and a hash of every body every
`hash_every` ticks. The owner's names: the file is a *Disk*; the program that reads Disks is
*Clu*.

**Done, Clu.** The flagship's `--replay <disk>` plays a Disk back into the window at the
world's own pace. `master-control clu <log> [<disk>]` re-simulates the log - every `rez` with
its bounds, every `derez`, every applied intent at its tick - and compares its hashes with the
logged ones on the beat; an honest log agrees to the last hash, and a lie of half a metre a
second in one intent is named at the first hash after it, with the Disk's rows against the
re-simulated body, floats as bits (`creature 7 pz: recorded 408C0000 (4.375) re-simulated
408BC000 (4.3671875)`). A log from another world is refused in words.

**Done (2026-08-22), rotation.** `--disk-roll <MiB>` (48 by default, 0 never): once the file
reaches the size, the tick just told is its last - it closes with `BYE` as a world does - and
`<stem>.0002.disk`, `.0003` and on open at that very tick with the live roster's `REZ` at their
head, exactly as a late joiner is told, so any one file replays alone and Clu, handed a later
file than the divergence, names it and asks for the earlier one. Judged every eighth tick.

**Done (2026-08-26), the stop on request (issue #31).** rc-worm's first-life rehearsal found
that the only way to end a world was to kill it, so every log lacked its end line and every
Disk its farewell. Ctrl+C is now a request, not a kill: `src/stop.rs` hooks the console
(`SetConsoleCtrlHandler`) or the signals (`signal` for SIGINT, SIGTERM, SIGHUP) with its own
std-only declarations and sets the flag the tick loop polls; the tick in hand finishes, the log
ends, the Disk closes with `BYE`, the citizens are hung up on, the exit is 0. A second request
ends the process at once - the way out of a wedged world stays the operator's. Tested with the
real signal against the real binary; Clu is content with what it leaves.

**Done (2026-11-04), the master seed in the log's header**: `--seed <u64>` (and the `seed` config
key, 0 by default) sets the run's master seed, and the header's `seed` line carries it with every
other launch setting; Clu re-draws the food and the smell's noise from it
([Food and smell](#food-and-smell)'s "A master seed worth the name").

## Etape 5 — contacts, exact

The owner's observation (2026-08-22), ruled in `TOPOLOGY.md` § Master Control's mechanics: the
Grid and every creature are triangles and squares only, so contacts are closed-form and the
capsule-against-height-function body in `src/physics.rs` is a placeholder that `REZ` retires.
Gated on the `REZ` payload (Link protocol v4, now v14) and on Etape 2's roster of record.

- **World collision geometry** = planar faces with adjacency, derived from the same
  world-definition source as the mesh and the reflectors — never from a triangle soup. **A
  square is its own primitive, not two triangles** (owner's ruling): the collision
  representation keeps quads as quads, so no interior diagonal exists to catch on
  (internal-edge catching, the PhysX/Unity ghost-collision class); welding is only ever owed to
  a genuine triangle soup.
- [x] **Sliding, friction, and the scratch**: a walk into a riser or another body slides along
  the face with what Coulomb leaves it (`physics::FRICTION` 0.5 of what the face arrested,
  taken from the slide; the floor keeps the actuators' traction), and every body's loudest
  slide per tick is a *scratch* `EVENT` (`LNK_EVENT_SCRATCH`, strength = slip × normal impulse
  capped at one, above `SCRATCH_THRESHOLD`), sounded from the contact point — footsteps are
  scratches. The letter's contacts carry normal, depth and slip (protocol v6). Owed: the
  spectator's and the creatures' ears playing them (Etape 17 / spectator audio).
- [x] **Creature proxy** = the convex hull of the `REZ` mesh (`src/hull.rs`: incremental, row
  order, bit-for-bit repeatable; a flat mesh has no hull and keeps the point proxy), computed
  once at rez; hull and axis enumeration are replayed state.
- [x] **Body against world**, first half: the hull's vertices against the floor cells (standing
  on the lowest vertex over its own cell; every resting vertex a contact with its normal, its
  share of the support, its depth and its slip) and against the risers (the vertex that reaches
  the wall first, at the exact fraction of the tick where its sweep crosses the lattice line -
  a root, not a tolerance). Two things once listed as owed here are closed by argument, not
  code, and the argument is the record: **edges against faces** - every face of the Grid is a
  horizontal cell or a vertical riser, and the deepest point of a convex hull against a plane
  is always a vertex, so vertex-against-face *is* the exact test for this world (edge-against-
  edge is where a hull meets a hull, and the SAT carries those); **the vertical time of impact
  on a terrace edge** - a landing is resolved at the end-of-tick pose, so a hull that crosses
  a terrace edge in the air in the very tick it lands stands on the cell it ends over, not the
  one it was over at the instant of touch; the error is bounded by one tick's horizontal
  travel (three centimetres at a metre a second, thirty-one at the world's top speed), never
  accumulates (the next tick stands the body on its true cell), and is a bounded, written-down
  approximation rather than a hidden one. Both reopen the day the Grid grows a sloped face.
- [x] **The spawn rule** (`Roster::spawn_spot`): the first free spot of a fixed square spiral
  out from the pad, half a metre apart, eight rings on the pad's own terrace (289 spots, more
  than the roster holds), where the newcomer's footprint - its hull's extents, or the point
  proxy's half length - overlaps nobody's. A crowded pad refuses by name (`RefusedCrowded`)
  rather than stacking bodies; a crowd of point proxies fills the roster before it crowds the
  pad. The spiral is a fixed walk, so the same roster seats the same body on the same spot on
  every run - a decision of the world, replayed like the rest.
- [x] **Body against body**: Separating-Axis Test over both hulls' face normals and every
  edge-pair cross product in a fixed order, pairs culled by a bounding-box test in id order
  (`physics::separate`, called from `Roster::step` after every body has stepped alone). The
  least overlap stands the pair apart half each, arrests the closing velocity, stops a walk
  into the other, and each body feels a contact at its deepest vertex - normal, depth, the
  arrested velocity plus the push as impulse, the relative tangential velocity as slip. A
  body rests *on* another only when its lowest point is above the other's middle (then it is
  stood up whole and grounded); two bodies in one spot go apart on the floor, never stacked.
  Kinematic throughout: no solver, as ruled.
- [x] **The report is the sense**: each contact is a point on the body, a world normal, a depth
  and a slip velocity (on the wire since protocol v6);
  it extends the `TICK_STATE` creature-host debt (specific force plus contacts) and the
  `max_contact_count` truncation (discard the faintest) stays deterministic.
- **Response stays kinematic**: minimal-translation separation and velocity projection, as the
  port does today. A rigid-body constraint solver is a named non-goal with a trigger in
  `TOPOLOGY.md`'s deferred table.
- **Held by goldens**: a contact-golden life (slide across a welded diagonal without a hop;
  corner, edge and face landings; two hulls meeting) joins `tests/data/`, with breakage rounds
  that unweld the diagonal and that reorder the hull.

**Paid since, by the flagship and by Etape 8.** The ears this etape owed its scratches play
them: the spectator's since the flagship's #106 (2026-08-22), the creatures' since its #119
(2026-08-27; see Etape 7). The rigid-body solver the response kept deferred met its trigger in
Etape 8, for an articulated body: a chain is solved with XPBD - see there.

## Etape 6 — the chain

**Done (2026-08-26).** The owner's ruling: a worm is a chain of icosahedra joined spike to
spike, and it undulates. The world's part (`src/chain.rs`): the head stays the one rigid body
physics steps; every trailing segment is kinematic trail, placed one spacing further back along
the path the head actually walked - a ring of 128 past head poses per creature, sampled by
distance (a head standing still records nothing), fixed at rez and never grown, seeded straight
behind the spawn pose so the trail is defined from the first tick. Placement walks back from
the head's own tail tip, pivot to pivot: each segment is a rigid rod a spacing long from nose
tip to tail tip, its rear tip the first point of the path a whole spacing from its front tip,
so consecutive segments share a tip - a pivot - and a segment stands at the midpoint of its
two, facing along its rod. Segments touch nothing: the contacts are the
head's, the pair loop never sees them, and TOPOLOGY.md's deferred rigid-body solver stays
deferred - nothing here is articulated. The `REZ` names the chain (`segment_count` 1..=8,
`segment_spacing` 0 for one, (0, 4] m otherwise - refused by name, `refusals_change_nothing`
holds the refusals), the row carries the poses, the state hash covers the ring in logical
order and the poses, the input log's `rez` line carries the count and spacing after the mesh
(an older line is a chain of one), and Clu's Disk diff names a segment that disagrees. Proven:
`chain::tests` (straight seed, a quarter circle followed and faced along, the same walk twice),
the random walk rezzing chains of two to eight (chords never over the spacing, dead slots
zero), and a real chain of four told over the wire trailing its head through a turn. The
lateral wave is Etape 7.

**Done (2026-08-27), the chain golden life.** `tests/data/chain_life.log`: rc-worm's chain of
eight driven from its panel on the owner's desk under the world of Etape 7 - straight while the
wave swells, a call, a weave, a stop while the scrapes fall silent, 320 hosted ticks, Master
Control asked to stop the proper way so the log ends with its end line. `tests/golden_lives.rs`
has Clu re-simulate it on every push: every hash on the beat must agree on whatever machine
runs the test. A golden a physics change moves on purpose is regenerated (the recording recipe is
the owner's desk: Master Control `--log`, the Grid hosting rc-worm, keys posted to the panel,
Ctrl+Break to Master Control's own process group for the end line), never hand-edited;
`.gitattributes` refuses to merge one.

**Found by the golden, ruled the same day (2026-08-27): the world owns its transcendentals.**
The golden's first run on Linux diverged at tick 128, the first hash after the rez: the arc's
and the wave's sines were the platform's libm, and glibc rounds some arguments a last ulp
differently from MSVC's UCRT - inside the doctrine as it stood (bit-identical replay per build,
per machine), and the owner ruled the doctrine up rather than the test down. `src/trig.rs`:
`sin`, `cos`, `sin_cos`, `atan2` for f32, fdlibm's kernels evaluated in f64 from IEEE basic
arithmetic alone (add, multiply, divide, remainder, `floor`, `round`, `abs` - every machine
rounds them identically, and Rust never fuses or reorders), rounded once to f32; the sine
exactly odd and the cosine exactly even, the sign of zero kept, the axes' IEEE conventions
kept, within two ulps of the platform's across a sweep of four hundred thousand arguments.
Used wherever a transcendental reaches state - `physics` (the facing, the frames, the exact
arc, the specific force), `chain` (the wave, the facings, the right hand, the path's yaw),
`script` (the set dressing's circle) - and the platform's are banned by `clippy.toml` beside
the hidden-state rules (tests that hold ours against the platform's within a tolerance say so
with an allow). The promise is now per build, ANY machine: the golden's verdict is required
everywhere. The golden did not need re-recording - the world's own arithmetic lands on the same
bits as the desk's UCRT for every argument that life produced, which is what a last-ulp
difference looks like from the other side - and the Linux runner agreeing with the Windows desk
is the proof on every push. Not attempted, deliberately:
cross-build agreement (another compiler, another `target-cpu`) - the log carries its build
stamp and Clu names it. The step goldens' tolerance comparison stays: they are held against
the C++ side's libm.

## Etape 8 — the undulation propels

**The owner's third ruling (2026-08-28)**: the worm still seems pushed by an invisible force
rather than propelled by its undulation; model it physically - "realism is everything, not
just the bio side". And the picture to build to: the worm is a robot, and the pivots where
the spikes touch are servo motors. This is the rigid-body dynamics TOPOLOGY.md kept deferred,
at its trigger - a creature whose body is articulated - and it retires the sentence there
that said a trail was not the trigger.

**Movement 1, done (2026-08-28): the articulated chain.** `src/chain.rs` is rewritten. Every
segment, the head included, is a rigid body of its own - position, yaw, planar velocity, yaw
rate - and the chain lies in the head's plane, a segment over a terrace edge hanging level
until movement 5 lets it fall or stops it at the riser. Consecutive segments
share a joint tip held by a position constraint - the pivot - and a servo at every joint
holds the angle between neighbours to a commanded target through a spring of a muscle's
stiffness (five newton-metres per radian); each segment's spikes rub on the floor with
Coulomb friction, along the segment's axis and across it, and against spinning. The solver is
XPBD: four substeps of sixteen Gauss-Seidel sweeps, the motors first and the pivots last in
every sweep so the joints have the last word, velocities from the positions moved, friction on
those velocities; a fixed count, a fixed order, IEEE arithmetic and `trig.rs` only, so replay
per build any machine holds - the deep tier walks it. The head still meets risers and the air
with `physics.rs`'s hull code, and what it meets there is written back: a head the world moved
pulls its chain after it within the tick, each trailing segment carried by its nose to the
pivot before it. Proprioception reports the head's displacement over the tick, not what was
asked. The scrape is sounded from what every segment actually slid. A single body - one
segment, nothing to undulate with - keeps the actuators' traction on the floor as it always
had, and the physics goldens hold.

*The gait bridge.* The gait is the creature's, not the world's, and movement 3 puts it on the
wire. Until then `Chain::gait` turns the speed and turn the wire still carries into a
travelling wave of servo targets: frequency the speed command over the wave's length (four
segments), so the wave's phase speed is at most the declared top speed and the body can never
outrun its own wave; amplitude and turn bias eased a share of the way each tick, so a launch
swells the wave and a turn bends the body rather than snapping either - a resting undulator
relaxes. A bridge, documented as one.

*Friction was isotropic in movement 1*, the same coefficient along and across, which is why
the wave went nowhere much: with nothing it could push against sideways that it could not
also slide along, an undulator only wriggles in place - the chain test still holds a body on
a point under 0.3 m in ten seconds at full command.

**Movement 2, done (2026-08-29): the keels.** The owner's mandate: use your imagination to
make it behave as realistically as possible. So, honestly: a sharp spike on a hard floor rubs
the same in every direction and could propel nothing. What a spiky body actually rests on is
its tubes - a worm lies on its tubes, as rc-worm's BODY.md says - and a tube lying along the
floor is a runner: it glides along its length and ploughs across it, and that anisotropy is
where an undulator's push comes from. `Hull::keels()` (`src/hull.rs`) reads the runners from
the hull at rez - the long, low-rising edges leaving the region the body rests on - and the
real worm, parsed from the chain golden's own `rez` line, rests on two of them, thirty degrees
either side of its axis: the two bottom-face tubes of the pitched icosahedron, a V-keel, the
way a sled has two. A box on a face has runners along both its edges (and slides the same
every way); a body on a point has none and keeps the floor's own coefficient. Friction in the
chain is now Coulomb's per runner, component by component: the slide's glide along a runner
is capped by `FRICTION_GLIDE` (0.1, a smooth tube on polished glass) and its plough across by
`FRICTION_PLOUGH` (2.0, the tube bites), each runner bearing its share of the load. The force
this makes is not opposite the slide - it leans towards the ploughed direction, and that lean
is the thrust. Measured: the same wave that wriggled in place on a point carries the worm
1.3 m in ten seconds on its runners, straight to a few millimetres, and as far backwards when
the wave runs the other way; the bridge's amplitude is 0.9 rad now, about fifty degrees, what
an undulator's joints swing (1.2 saturates and drifts). A lesson kept in the code: friction
whose magnitude varies with direction but whose force stays opposite the velocity gives no
propulsion at all - two centimetres in ten seconds - because a force antiparallel to the slide
can only slow it; the ellipse is the physics. The head's own scratch is heard again in the
roster's scrape test. The random walk's speed line is a sanity bound now (ten metres a second):
the steady speed is the wave's, but a tick's yank of a one-metre-rod head by seven kilograms of
moving body is dynamics, and the deep tier found four metres a second of it with every joint
held. The chain lies in the head's plane (a fix the first deep tier found and movement 1's
merge missed, carried here). Golden re-recorded.

**Movement 3, done (2026-08-29): the gait is the creature's.** Link v9 carries it: `REZ`
declares a body's servos by bound - `max_joint_angle`, `max_joint_torque` - and `ACTIONS`
carries `joint_targets[7]`, the angle each servo is asked to hold, with the tick-1 resend the
message always had. Nothing is retired: *a bound of zero is no such actuator*, the Program
ABI's own rule, so a chain declares servos and no velocity actuator (`world_bounds` refuses a
chain with one, by name) and a point proxy declares the reverse; a body that declares nothing
sits where it is put. The world's part: `Intent` carries the targets, the validator clamps
each to the body's swing, the chain is driven by them - `Chain::gait`, the bridge that turned
a speed into a wave while the wire could not carry one, is gone with its phase, amplitude and
bias - and every servo holds with no more than its declared torque: XPBD's lambda is
accumulated per servo per substep and clamped to `max_joint_torque * h^2`, the published
form (Macklin et al. 2016), so past its torque a servo stalls and a body squeezed against a
wall will give at its joints rather than drive through it. A servo is stiff position control
that saturates: `MOTOR_COMPLIANCE` is a hundred newton-metres per radian (the muscle-soft
first draft lagged its target under the runners' load and barely moved). Measured: the
worm's own wave - fifty degrees, four segments to the wavelength, a metre a second of phase
speed - carries it 1.0 m in ten seconds on its runners, straight, symmetric in reverse. The
log's `applied` line carries the seven targets, its `rez` line the two bounds, and Clu reads
both (a log from before servos drove none). The random walk thrashes the servos, hostile
values included, on chains that declare them. Bounds: a servo's swing at most a right angle,
its torque at most a hundred newton-metres. Golden re-recorded with the Grid and rc-worm
bringing the gait themselves.

**Movement 4, done (2026-08-29): the joints back as proprioception.** Link v10's letter
carries `joint_angles[7]`, and the world fills it from the chain: `Chain::joint_angle` is
now the encoder's reading, the neighbours' yaw difference brought within a turn (the yaws
are unbounded), `Chain::joint_angles` the row - the joints the chain has, zero beyond, seven
zeros for a body of one segment. What the joint did, not what it was asked; the Grid copies
it into `TglSenses` (Program ABI 9) and rc-worm shows it. Reported by the letter rather than
subtracted on the Grid because the letter is the body's one channel of self-report and
movement 5's servo load cannot be derived from poses. Golden re-recorded at protocol 10.

**Movement 5, done (2026-08-29): every segment meets the world for itself.** `src/chain.rs`
is rewritten in three dimensions. A segment has a position in space, a yaw and a pitch, their
rates, and gravity; the pivot is a point in space - the tail spike of one segment and the nose
spike of the next are one point - which is a ball joint, as two spike tips touching are: the
servo drives the yaw between neighbours and nothing drives the pitch (no actuator declared,
and a bound of zero is no such actuator), so a segment carried over a terrace edge droops
from its pivot until its own vertices meet the lower floor, a chain descending a step pitches
by the step over the spacing, and a chain that walks off a cliff falls. Roll is locked, a
simplification written down. Every segment's shape is the body's own hull at its pose - what
the Grid draws - and every vertex of it is held above its own floor and stopped at a riser too
tall to climb - solid up to its top, a vertex inside leaving by the nearer face - measured against the floor under the segment's origin (a vertex nudged over a
line after a wall pushed it out must not be taken for standing on the higher floor: the
probe that found that saw a segment lifted a wall's height in one sweep). The head is segment
zero of the same solver; `physics.rs` reads it out and keeps its single-body clauses for a
single body. XPBD's velocity pass on every vertex the world touched, resting at the end or
lifted clear - a position moved out of the floor is a velocity, and left alone a lifted
corner launches the segment. The squeeze the owner asked for is inherent: driven into a wall
the joints give 3.1 rad in all and relax to 0.35 - a servo's five newton-metres over a
quarter-metre lever against a plough of twice a segment's weight leaves a few degrees, as a
weak-servoed robot would; reported, not tuned. The runners' wave still carries the worm
1.008 m in ten seconds. The letter (link v11) carries `joint_torques[7]` - the servo's
multiplier over the substep squared at the tick's end - and every segment's contacts in the
head's frame, the floor's support shared among a segment's resting vertices and a wall's
push at the vertex that met it. The deep tier holds every pitch finite and within sanity (a
segment hanging off an edge swings past the vertical on its ball joint, as a dangling rod does -
seed 102's tail at 98 degrees), no vertex a centimetre under its floor or 5 mm into a riser, every
torque within its bound.

**After the etape.** The creature's side: close the gait on what it feels, and estimate
rather than trust (the owner's note on Kalman filters belongs to the creature). Segment
against segment and against other bodies' hulls is not yet a contact. Goldens re-recorded
per movement.

**After the riser fix (the 2026-10-29 review of #69), done 2027-01-01:**

- [x] The servo now averages the two segments' vertical projections. Zero and a full turn give full torque,
  while two pitches past upright give none, even if they have opposite signs. The chain golden is re-recorded.
- [x] Every chain settles at REZ and after separation, including a chain with no servos. Its motors have
  zero torque but its pivots still join the segments and its tail still meets the floor. A single body starts level.
- [x] A body stood apart from several neighbours is settled once, in id order, on its final pose.

**Owed: every joint a servo** (ruled 2027-01-02, to be designed in the flagship's
[TODO.md § Etape 13](https://github.com/ai-quokka-wannabe/tron-grid-lite/blob/main/TODO.md), question 8). A body moves
only by its joints and by physics. The sideways bend is driven today, with one pair of bounds for the whole chain.
Waiting for the design and for the version of Link that carries it:

- [ ] a bounded servo on the up-and-down bend, which nothing drives today; a servo with no torque leaves it free to
  swing between its declared stops, and `REZ` accepts stops without torque
- [ ] each declared joint checked at `REZ`, the two segments it connects and the bounds of each axis, and the solver's
  pivots and servos built from it instead of from the order of the chain
- [ ] every target, the resent ones too, held to the bounds of its own axis before it is used
- [ ] in the letter, for each axis: the angle the joint reached, its rate and the torque its servo bears, all three from
  the solver
- [ ] the direct forward speed and turn rate retired, for a body of one segment too
- [ ] the declared joints, their bounds and the applied targets in the input log, so that Clu replays them
- [ ] a test that changing one target changes that servo's command alone and that its joint, free to move, follows; the
  neighbours may be dragged along, as the segments are shared
- [ ] a test that no command but a servo's torque moves a body that has settled, alone, on level ground: a chain with no
  torque stays put whatever its targets ask, and a body of one segment stays put whatever its client sends

## Etape 7 — the scrape

**The owner's ruling (2026-08-26)**: as it undulates, the sharp spikes of the icosahedra scrape
against the Grid floor, and the worm hears itself.

**Done (2026-08-26), the world's part.** Two things, both authored motion and said so, neither
a solver. *The undulation* (`src/chain.rs`): a lateral wave laid over the recorded path, fixed to
the path by arc length the way a real undulator's track is fixed to the ground - every recorded
sample carries the arc length the head had walked when it stood there, and is pushed to its
right by the amplitude times a sine of that coordinate over the wavelength (four spacings), less
the wave under the head so the head itself, physics' truth, is never moved. The amplitude is a
function of the head's speed - nothing at rest, 0.35 spacings at the body's top speed - and
state: it moves a share of the way towards the speed's amplitude each tick, so a launch swells
the wave rather than snapping the tail sideways in one frame (on the ground the command is the
velocity). The trail is walked along the wavy path pivot to pivot - each segment a rigid rod a spacing
long whose tips lie on the path, consecutive rods sharing a tip (the owner's report,
2026-08-28: walked by arc length and faced along the tangent, two tips met only on a straight
run) - so the joints are joined at one point wherever the path bends. Hashed: the amplitude and every
sample's arc length beside its pose. *The scrape* (`src/roster.rs`): every trailing segment is
dragged across the floor as the trail moves - kinematic, so its slide is the whole of its
motion - and each one scrapes with the rule the head's scratch already uses, its drag speed
against the load the head stands with (the impulse over the head's contacts; a trail through
the air scrapes nothing), capped at one, under the same threshold, an `EVENT` of kind scratch
from the floor under the segment. A worm of eight walking is eight scratches a tick, each at
its own place - which is what its own ears need to hear its own body. Proven: `chain::tests`
(the wave swells to the speed's amplitude, never past twice it, no chord over the spacing,
every segment dragged, and at rest the wave subsides and the trail lies straight again), the
hash test (the amplitude is state), the roster (a dragged chain of four sounds four scratches
from the floor under its segments; standing, none), the random walk (every scratch within the
rule). Live: the real chained worm driven straight for 700 ticks under this world, the Disk
parsed frame by frame - 851 scratches from the one creature, ninety ticks of exactly eight
(the head and seven segments), every one on the floor, x wandering either side of the head's
line; Clu agreed over 865 ticks.

**The flagship's part, next**: a creature's ears hear only calls today (`senses.cpp` builds its
sources from the roster's vocalisations); the spectator's ears hear scratches, the creature's
do not. The scratch events - the head's and every segment's, own and guests' - become sources
for the creature's ears too, from the event's position with the scraping body's instance
range as the caller's, so the worm hears its own spikes on the Grid. Then rc-worm's panel
shows them in its ear view as it shows a call.

**Done since, by the flagship (2026-08-27, its #119).** The creature host delivers every scratch
to every hosted ear, the scraping body's own included, as energy in the ear's bins with no
arrival to range; rc-worm's panel shows a dragging worm's own spikes lighting both ears'
earliest bins.

## The body's own senses

The ruling is the flagship's
[docs/PERCEPTION.md § Imperfection at the body's own senses](https://github.com/ai-quokka-wannabe/tron-grid-lite/blob/main/docs/PERCEPTION.md)
(2026-11-04): every body sense is composed by the world, in the letter, and carries noise.

**Done (2026-11-04), the rotation sense in the letter.** Link v14: the letter's `angular_velocity`, radians per
second in the body frame the specific force is told in (x right, y up, z backwards), right-handed. The world
composes it at the head from the yaw and pitch it actually turned through over the tick, carried into that frame;
roll is held at zero by the model, so nothing turns about the forward axis of its own. Exact, as every body sense
still is. The Grid copies it instead of deriving it from the rows' yaw rate.

**Still owed:** the noise, per tick, per body and per channel from the RNG of record, with each organ's precision
declared with the organ and read out of a source - never invented.

## Food and smell

**The owner's ask (2026-10-29)**, designed in the flagship's
[docs/CHEMORECEPTION.md](https://github.com/ai-quokka-wannabe/tron-grid-lite/blob/main/docs/CHEMORECEPTION.md):
food as bright white orbs the world owns, the body's intake as a sense, and smell computed where
the world is, so Clu replays it.

**Done (2026-10-29), the world's half, no wire.** `trig::exp` and `trig::erfc` (fdlibm);
`src/food.rs` (placement on open floor from the food substream of the master seed, the mouth,
the pump every ninth tick, a bite of a 256th, `FoodGone`); `src/odour.rs` (the closed-form field
with its floor image and the gone orb's negative source, proven against a quadrature of the
instantaneous source; patterns over eight receptor types; two amphids, bound fractions,
Berg-Purcell counting noise); `--food-density`, `--config <file>`, the log's `food` header line
read back by Clu. Nothing in the roster's tick calls them, and no golden moved.

**Done (2026-10-30), on the wire.** Link v12 (link#49), then the world's food in the tick: the heartbeat
places the orbs at start from the launch settings, the roster feeds every body in roster order each tick
(the pump, the bite, the pew as `EVENT_FOOD_GONE` at the orb's centre naming the eater), fills each owner's
letter with its `intake` and its two amphids' `odour`, and hands the present orbs to every TICK_STATE.
Clu places the same orbs again from the log's `food` line. A test holds the mouth, the pumps, the smell and
the pew, each red when its wiring was switched off. The bodies' hash does not cover food yet (intake moves
nothing), so the golden holds; the Grid draws the orbs and hands the senses on next (Program ABI 11).

**Done (2026-11-04), the air.** The flagship's ruling of the day (tron-grid-lite#186): Master Control owns the air.
`src/air.rs` is a numerical diffusion field on a grid of 2 m columns over the floor cut at its terraces, risers
as walls, open at its sides and top, stepped by Douglas-Gunn ADI (`theta = 1`) every tick in the roster's step,
so the heartbeat and Clu step it alike; `odour.rs` emits each orb into it and reads the amphids from it. The
closed form stays as the open-floor reference (within 8%). Outside the state hash; 1.47 ms a tick. Owed next: the
organ declaration on the wire, then the smoke in the spectator window (the ruling's order).

**Done (2027-01-01), the field sampler.** One walk over the orbs feeds the air and the floor before a mouth
bites. The mouth and the amphids share the head's settled frame. Smell is the first row in the sampler
(`odour::SMELL` in [src/odour.rs](src/odour.rs)). It gives the organ positions, the medium's way of measuring
what reaches each one, the receptor response and the first slot in the creature's noise stream. The
[sampler](src/field.rs) visits every channel of every organ at this tick. Link v14 fixes two amphids for
every body. A body's own declaration on the wire is still owed.

**Done (2026-11-04), the floor's solutes.** The world's half of taste (CHEMORECEPTION.md "Taste (ruled
2026-11-04)"): every orb carries a taste profile over sugar, salt, acid and bitter, drawn from its own stream of
the food's seed (`food::taste_seed`), so no earlier draw moved and the chain golden replays unchanged.
`src/solutes.rs` is a 2D field on the floor's 2 m cells, Douglas-Rachford ADI, risers as walls, the floor's
edge sealed, stepped after the air in the roster's step; outside the state hash; 0.15 ms a tick. Free-water
diffusivities read (sucrose, acetic acid; salt by Nernst-Hartley from read conductances), bitter assumed
(tryptophan's), all scaled by the air's `LENGTH_SCALE` squared. Owed:

- **Taste organs**, declared with the body in the organs bump: an organ reads `Floor::at` under it, or the orb
  it is inside. The leach rate and fade are in the input log's header already (the `solutes` line, with the
  master seed), so Clu lays the floor that ran.
- **Caffeine's own diffusivity** (Price, Trickett and Harris 1989), to replace the bitter assumption; and Rard
  and Miller 1979 for salt, read at the primary.

**Done (2026-11-04), heat: the temperature field** - step 2 of the flagship's
[docs/THERMORECEPTION.md](https://github.com/ai-quokka-wannabe/tron-grid-lite/blob/main/docs/THERMORECEPTION.md)
§ The build, in order. `src/heat.rs` is the excess over the ambient in an air of its own over the same grid
(`Air<1>`, the solver shared through `air::Medium` and held cells): air's thermal diffusivity at 300 K (22.5e-6
m^2/s, Incropera Table A.4) scaled as the odour's, 451.6 m^2/s; the floor a reservoir holding its thermal map
(`--ambient`, 20 °C by default after Brenner 1974; `--floor-gradient` in °C per cm and
`--floor-gradient-direction`, off by default, 0.5 the assay's); the six energy pillars held `--pillar-heat` warm
(10 K by default, a chosen setting); the top and sides open to the ambient. Stepped in every roster step the
heartbeat runs, outside the state hash; the chain golden replays unchanged. 0.80 ms a tick more, 2.26 ms in all.

**Owed for heat**, in the design's order:

- **Bodies as heat sources** (step 3): each body's temperature by heat balance from its declared metabolism, and
  each body a source in the field.
- **The thermoreceptors** (step 4): the readings in the letter, with the noses' declaration bump. The thermal map
  and the pillar heat are in the input log's header already (the `heat` line, with the master seed), and Clu
  builds the field from them.
- **The pillars are mirrored by hand** from the flagship's `pillarPlacements` (`heat::PILLARS`); a world
  definition on the wire would end the copy.
- **The cost**: odour and heat together take 2.26 ms a tick in release, past the 1-2 ms the air was budgeted.
  A shared line walk for both fields (factors per field, one pass over the lines) is the first thing to try when
  the budget bites.

**Still owed:**

- [x] **The food in the state hash** (2027-01-01). The orbs in placement order follow the bodies.
  Every remaining quantity and the whole tick of each last bite are included. Clu compares the visible
  orbs against the Disk when the hashes disagree. The chain golden is re-recorded with the new hash.
- [x] **A master seed worth the name** (done 2026-11-04): `--seed <u64>` and the `seed` config key
  (`DEFAULT_MASTER_SEED`, 0, in `lib.rs`, so a world launched without one is unchanged) feed every
  seeded draw - the food's placement and taste, the smell's counting noise. The input log's header
  carries every launch setting, one line each (`seed`, `food`, `reflection`, `heat`, `solutes`,
  floats as their bits); Clu builds the world from them through the heartbeat's own
  `record::Launch::roster`, the temperature field and the floor's solutes included, and refuses a
  log short of any (0.0.0, no backwards compatibility). The chain golden was re-recorded.
- **Three constants still unverified in place** (checked 2026-11-04), as `src/odour.rs` marks all
  three: the odorant's diffusivity in air (`DIFFUSIVITY`, 1e-5 m^2/s before scaling - now the air
  grid's diffusion too, mc#88, not only the closed form's; the heat's thermal diffusivity is a
  different constant and is read, Incropera), the amphid's opening (`AMPHID_RADIUS`, a micrometre)
  and the half-saturating concentration (`HALF_SATURATION`, a nanomolar). Each is to be read out of
  a source before it is fixed; the last two set only the readings' scale and noise, the first the
  field's reach in time.
- [x] **Odour blocked by the terraces** (done 2026-11-04 by the air grid, mc#88): `src/air.rs`
  diffuses the odour over the floor cut at its terraces with the risers as walls, so it fills a
  hollow and is shadowed behind a terrace; the closed form's flat half-space stays only as the
  open-floor reference ("Done (2026-11-04), the air" above).
