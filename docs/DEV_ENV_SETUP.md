# Development Environment Setup

How to build, test and run Master Control - the world server of the Grid - from nothing, on
Windows or Linux, exactly as CI does. To run it *with* the Grid's window and a creature, see the
flagship's [RUNNING_THE_GRID.md](https://github.com/ai-quokka-wannabe/tron-grid-lite/blob/main/docs/RUNNING_THE_GRID.md)
once this builds.

---

**The short version**, for someone who has done this before:

```text
git clone --recurse-submodules https://github.com/ai-quokka-wannabe/master-control.git
cd master-control
cargo test --locked
cargo run --release -- 47000 --disk life.disk --log life.log
```

That needs rustup and a C toolchain for the wire, nothing else. Everything below is the long
version.

---

## Prerequisites

| Tool | Version | Where to get it |
|------|---------|-----------------|
| rustup | any recent; **Rust 1.99.1** is pinned by `rust-toolchain.toml` and installed by rustup on first use | <https://rustup.rs/> |
| A linker for the wire | Windows: the Visual Studio "Desktop development with C++" workload or its Build Tools (rustup's default `msvc` target links with them); Linux: `build-essential` | <https://visualstudio.microsoft.com/downloads/> · `sudo apt install build-essential` |
| Git | any recent | <https://git-scm.com/downloads> |
| Node.js | 20 or newer, only for the markdown linter (`npm ci`) | <https://nodejs.org/> |
| Python | 3.10 or newer, only if you regenerate a golden with a recording driver | <https://www.python.org/downloads/> |

**There are no crates.** Master Control is `std` only, and so is the wire it builds. There is
no `cargo install` step, no formatter to fetch (`rustfmt` and `clippy` come with the pinned
toolchain), and no toolchain to choose: `rust-toolchain.toml` names `1.99.1` with `rustfmt` and
`clippy`, rustup installs exactly that the first time cargo runs here, and CI refuses any
workflow that installs a toolchain of its own. If `cargo --version` in this directory does not
say `1.99.1`, something on your `PATH` is in front of rustup - fix that rather than the pin.

The wire is a submodule: `external/link` is built by `build.rs` with the same cargo, as a
`cdylib`, and copied beside the executable - the only place this server ever looks for it.
Initialise it before the first build (`git submodule update --init`, or clone with
`--recurse-submodules`); the build refuses, by name, without it.

---

## Windows

Open any shell after installing rustup and the Visual Studio C++ workload (or Build Tools).
`cmd`, PowerShell and Git Bash all work; nothing here needs a Developer Command Prompt, because
rustup finds the MSVC linker on its own.

```text
git clone --recurse-submodules https://github.com/ai-quokka-wannabe/master-control.git
cd master-control
cargo build --locked
cargo test --locked
cargo build --release --locked
target\release\master-control.exe --version
```

The first `cargo` run installs Rust 1.99.1 (a minute), then builds the wire and the server.
`--version` prints the server's version, its build stamp (a hash of its own sources - a log
records it, and Clu names a log made by another build) and the Link protocol it speaks.

## Linux (Ubuntu / Debian)

```text
sudo apt update && sudo apt install -y build-essential git
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh     # then open a new shell
git clone --recurse-submodules https://github.com/ai-quokka-wannabe/master-control.git
cd master-control
cargo build --locked
cargo test --locked
cargo build --release --locked
./target/release/master-control --version
```

Any distribution works the same way; only the package names differ.

---

## Testing, exactly as CI does

CI runs, on both platforms, on every pull request and on `main`:

| Step | Command | What it holds |
|------|---------|---------------|
| Format | `cargo fmt --check` | rustfmt, the pinned toolchain's own |
| Lint | `cargo clippy --locked --all-targets -- --deny warnings` | `clippy::all` as errors, plus the rules in `clippy.toml` (below) |
| Docs | `cargo doc --locked --no-deps --document-private-items`, with `RUSTDOCFLAGS=-D warnings` | Every doc comment, warnings as errors |
| Tests, debug | `cargo test --locked` | The unit suite and the integration suite that stands whole worlds up on loopback |
| Tests, release-check | `cargo test --locked --profile release-check` | The same suite with release codegen and overflow checks and debug assertions on - a wrap that only happens at the speed of an optimised build is exactly the shape of a replay divergence |
| Markdown | `npm ci && npm run lint:md` | The pinned markdownlint-cli2 |
| Toolchain pin | `.github/scripts/check-toolchain-pin.sh` | One pin, in `rust-toolchain.toml`, and no workflow installing its own |
| Links | lychee, weekly | Every link in the tree |
| CodeQL | Rust, C/C++ (the wire), workflows | Read an alert; close it by code |

Run the first five before opening a pull request; the rest are cheap to run too.

### The deep tier

`tests/random_walk.rs` walks the world at random from a seeded generator of its own, asserts
every invariant after every step, and replays each seed bit for bit. The cheap tier runs with
`cargo test`; the deep tier - twenty-four seeds, two thousand steps each - runs only when asked:

```text
cargo test --locked --test random_walk -- --include-ignored
```

It takes the better part of an hour in debug. Run it after any change to the physics, the
chain, the roster or the arithmetic, and quote the result in the pull request.

### The goldens

`tests/data/` holds recorded truth: the physics goldens generated from the flagship's C++
(`tools/generate_physics_goldens.cpp`, compared with a tolerance because they cross libms),
and `chain_life.log`, a real life of the chained worm recorded on the owner's desk and
re-simulated by Clu on every push - it must agree to the last hash on every machine, which is
the proof that replay is per build, any machine. **A golden is regenerated, never hand-edited**
(`.gitattributes` refuses to merge one): a change that moves the physics on purpose re-records
the life with the Grid and this server both rebuilt, and says so in the pull request. The
recipe is a desk one - Master Control with `--log`, the Grid hosting rc-worm, keys posted to the
panel, and Master Control asked to stop the proper way - and a 0.0.0 wire means every protocol
bump re-records it too, because Clu refuses a log from another protocol by design.

### The rules the linter keeps

`clippy.toml` is where the world's hidden-state rules are enforced mechanically rather than by
review, and a contributor meets them as errors:

- **No `HashMap`/`HashSet`** - iteration order is not a promise; `BTreeMap`/`BTreeSet` replay.
- **No `Instant::now`/`SystemTime::now`** outside the heartbeat, which owns the one wall clock.
- **No platform transcendentals** - `f32::sin` and its kin are the platform's libm, and libms
  round differently on different machines; the world owns its own in `src/trig.rs`, built from
  IEEE basic arithmetic, so a life recorded on one machine replays on any other.

A module that must break a rule says so with an `allow` and a comment - the visible, greppable
exception the rule wants. `unsafe` is denied crate-wide and allowed in exactly two modules:
`src/link_dll.rs` (the boundary to the loaded wire) and `src/stop.rs` (the operating system's
stop signal).

---

## Running it

```text
master-control [port] [--verbose] [--version] [--disk <path>] [--disk-roll <MiB>] [--log <path>]
               [--food-density <orbs per 100 m^2>] [--seed <u64>] [--reflection-attenuation <0..1>]
               [--ambient <°C>]
               [--floor-gradient <°C per cm>] [--floor-gradient-direction <degrees>] [--pillar-heat <K>]
               [--config <file>]
               [--leach-rate <per s>] [--solute-fade <per s>]
master-control clu [--max-empty-ticks <n>] <log> [<disk>]
```

- The one positional argument is the port (default `30702`). It greets - `Greetings, Programs!
  Master Control listening on port N.` - and ticks at 32 Hz from then on, connected or not.
- `--disk` records the world in the wire's own bytes, rolling over to `<stem>.0002.disk` and
  on at `--disk-roll <MiB>` (48 by default, `0` never); `--log` records every intent judged and
  applied, every rez, and a state hash on the beat.
- `--food-density` is how much food the world holds, orbs per 100 m^2 of open floor (0.1 by
  default, fifteen orbs on the Grid's floor; `0` none; past about 0.43 the count would exceed
  the 64 orbs a tick carries, and is refused). The density and the
  food's seed go into the log's header, so Clu re-places the same food. The orbs travel in
  every `TICK_STATE` since link v12.
- `--seed` is the run's master seed, a whole number from 0 to 2^64 - 1 (0 by default, so a world
  launched without one is the world every earlier life met). Every seeded draw comes from it - the
  food's placement and taste, the smell's counting noise - so another seed is other food, and the
  same seed the same food, bit for bit.
- `--reflection-attenuation` is the fraction of radiance and of acoustic energy a surface - the
  Grid's or a body's - returns at each bounce, from 0 to 1 (0.9 by default). The world's physics
  never reads it: Master Control owns it and tells every client in `WELCOME` (link v13), the
  Disk's header carries it so a replay perceives the same world, and the log's header records it.
  Lower it and walls come back dimmer and quieter; it is a hyperparameter a training run may set.
- `--ambient`, `--floor-gradient`, `--floor-gradient-direction` and `--pillar-heat` shape the world's
  temperature field (`src/heat.rs`): the ambient in °C (20 by default, the worm's cultivation temperature;
  refused at or below absolute zero); a linear floor gradient in °C per centimetre of the worm's world - 44.8 m
  of the Grid's - (0, a level floor, by default; `0.5` is the classical thermotaxis assay's), warming towards
  the direction's degrees from +x towards +z (0 by default); and the kelvin the energy pillars are held above
  the ambient (10 by default, a chosen setting: a pillar is fictional). The log's header carries them, and Clu
  builds the field from them.
- `--leach-rate` and `--solute-fade` are the floor's solutes' chosen rates, per second (`src/solutes.rs`): what
  an orb leaches a second per unit of its taste profile (1 by default) and the first-order fade of what is
  dissolved (0.0005 by default). The log's header carries them, and Clu lays the floor from them.
- `--config <file>` reads `key = value` lines - the long flags without their dashes, `#` for a
  comment - and a flag on the command line wins over the file:

  ```text
  # world.conf
  food-density = 0.2
  seed = 7
  reflection-attenuation = 0.8
  floor-gradient = 0.5
  log = world.log
  verbose = true
  ```

- **Ctrl+C stops the world on request**: the tick in hand finishes, the log gets its `end`
  line, the Disk closes with its farewell, every client is hung up on, the exit is 0. A second
  Ctrl+C ends the process at once, the old way.
- **Clu** reports the first checkpoint where the replay and the log disagree.
  With the Disk beside it, Clu compares the bodies and visible orbs in that tick's rows,
  bits side by side. The rows omit each orb's last bite, taste and odour pattern.
  With no residents, the fields still change between records. Clu steps at most 1,024 such
  ticks for one gap. The usual hash every 32 ticks keeps even a long life within the limit.
  Check the date on the reported line before allowing a longer gap, for example with
  `master-control clu --max-empty-ticks 2048 life.log`. Clu counts an empty tail at `end`
  without stepping the fields.
- **The input log's header** states the wire, the world and the build (`protocol`, `world`, `build`,
  `start`, `hash_every`), a legend of `#` lines, and then every launch setting, one line each, floats
  as their bit patterns in hex:

  ```text
  seed <master_seed_hex>
  food <density_bits> <food_seed_hex>
  reflection <attenuation_bits>
  heat <ambient_celsius_bits64> <gradient_bits64> <gradient_direction_degrees_bits64> <pillar_excess_bits64>
  solutes <leach_rate_bits64> <fade_rate_bits64>
  ```

  Clu builds its world from these alone - the food, the air's temperature, the floor's solutes - and
  refuses a log missing any of them, says one twice, or whose food seed is not its master seed's: the
  format is 0.0.0 and keeps no backwards compatibility, so a header change re-records the goldens.

The world alone is a lonely thing to watch; the flagship's
[RUNNING_THE_GRID.md](https://github.com/ai-quokka-wannabe/tron-grid-lite/blob/main/docs/RUNNING_THE_GRID.md)
has the window and the worm.

---

## Editing

VS Code with the rust-analyzer extension works with no configuration: it reads the pinned
toolchain from `rust-toolchain.toml` and formats with rustfmt. `.vscode/` carries the
organisation's shared editor settings (format on save, markdownlint, the rulers); set
rust-analyzer's `rust-analyzer.check.command` to `clippy` to see clippy's rules inline.

Markdown is linted by the pinned markdownlint-cli2 (`npm ci`, then `npm run lint:md`) against
`.markdownlint.json`; British English throughout.

---

## Troubleshooting

### `external/link is empty` at build time

`external/link` was not initialised. `git submodule update --init`, then build again.

### `cargo` says a version other than 1.99.1

Another Rust is in front of rustup on your `PATH` (a distribution package, a Homebrew one, a
stray `CARGO_HOME`). Put rustup's `~/.cargo/bin` first, or remove the other; never edit the pin
to match a machine.

### `link: ... cannot find` or `linker 'cc' not found`

The wire is a C-ABI library and needs a linker: the Visual Studio C++ workload or Build Tools on
Windows, `build-essential` on Linux.

### The wire reports a different ABI, protocol or fingerprint

Keep the executable and the Link library from the same build. Cargo can leave a stale copy
beside the executable when only that copy changed. From the repository root, force the build
script to copy the library again.

```text
git submodule update --init
cargo clean -p master-control
cargo build --locked
cargo run --locked -- --version
```

For a release build, use `cargo clean -p master-control --release`, then
`cargo build --locked --release` and `cargo run --locked --release -- --version`.

### The integration tests time out or a port is refused

They stand whole worlds up on loopback, on ports the system chooses; a firewall that blocks
loopback, or a machine so loaded that a 30-second budget passes, is the usual cause. Run
`cargo test --locked -- --test-threads=1` on a laptop under load.

### `can't keep up - tick N ran long` in the log

The machine is overloaded or the build is debug. Simulation time never stretches; the unpaid
wall-clock time is dropped and said so. Run the release build for a life worth keeping.

### Clu refuses the log

Check the world fingerprint and Link protocol first. Re-simulate with the build that made the
log. A missing or repeated intent, a roster change out of order or a body larger than the wire
allows means the log cannot describe that life.

A log ending after a complete tick without an `end` line can still replay. Clu warns that the
world stopped without a farewell. End the next life with Ctrl+C.

---

*See `CONTRIBUTING.md` for the pull-request workflow and `README.md` for what lives here.*
