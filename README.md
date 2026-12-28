# tenka 点火

tenka is a terminal app for exploring and revving 25 legendary JDM engines. Each one is animated in slow motion, with moving pistons or rotors that speed up as the revs climb. It works fully offline, and every figure comes with its source.

![tenka revving a 2JZ-GTE, a 13B-REW and an EJ207, then comparing two engines and opening the garage](docs/demo.gif)

## Features

- **Animated engines:** inline, V, boxer and rotary, with coloured strokes and a red flash on combustion.
- **Compare:** run two engines side by side at the same rpm.
- **Garage:** take an engine to redline to collect it. Progress is saved.
- **Search:** find an engine by code, maker, car or layout.

## Setup

You need [Git](https://git-scm.com), [Rust](https://rustup.rs) 1.88 or newer, and a terminal of at least 80×24.

1. Clone this repository.
2. Open a terminal in the cloned folder.
3. Install tenka:

```sh
cargo install --path . --locked
```

Then start it from any folder:

```sh
tenka
```

If the command isn't found, open a new terminal. If that doesn't help, add Cargo's `bin` folder to your PATH: `~/.cargo/bin`, or `%USERPROFILE%\.cargo\bin` on Windows.

Installing downloads the Rust libraries, so it needs a connection. After that, tenka runs offline. To update, pull the latest code and run the install command again. To remove it, run `cargo uninstall tenka`.

## Controls

- `Space`: gas. Hold it to rev, let go to slow down
- `↑` `↓`: set a steady rpm to settle at
- `←` `→`: change engine
- `c`: compare two engines
- `g`: open the garage
- `/`: search
- `p`: pause
- `q`: quit

tenka opens with a short gauge sweep. Press any key to skip it.

The last line of the screen always shows the keys that work in the current view.

Some terminals don't tell programs when a key is let go. There, the revs start to fall a moment after you release `Space`, and a quick tap gives a short rev.

## Configuration

None needed: there are no keys, accounts or settings files.

**Colours:** on macOS and Linux, tenka uses full colour when `COLORTERM` is `truecolor` or `24bit`, which most modern terminals set themselves. Otherwise it uses the closest of 256 colours.

**Saved progress:** the garage is a small text file, and the only thing tenka writes. Delete it to start over.

- **macOS:** `~/Library/Application Support/tenka/garage.txt`
- **Linux:** `~/.local/share/tenka/garage.txt`, or `$XDG_DATA_HOME/tenka/garage.txt` if that variable is set
- **Windows:** `%APPDATA%\tenka\garage.txt`

## Engine data

Figures are for Japanese-market cars where possible. Each one is confirmed by the manufacturer or by two independent sources that agree. [docs/ENGINES.md](docs/ENGINES.md) lists them all with links, model years and conflicts.

Two things surprise people, and the same page explains both: why so many engines are listed at exactly 280 PS, and why a rotary's power per litre looks so high.

When a figure can't be confirmed, tenka says so instead of guessing:

- **No confirmed redline** (3S-GTE, E07A, S20, SR20DET): the engine revs to its power peak instead.
- **No confirmed firing order** (1LR-GUE, 3M, E07A, S20): the animation uses a typical order.

The drawings are simplified. V engines may be drawn narrower than they are, and engines without a sourced idle speed idle at 800 rpm.

## Development

```sh
cargo run --release
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

- `src/sim.rs` works out engine timing and `src/ui` draws the screen.
- `data/engines` has one file per engine. New files also go in the list in `src/data.rs`.
- `docs/ENGINES.md` is generated. After changing engine data, run `TENKA_WRITE_DOCS=1 cargo test --test engine_docs` in a Unix-style shell.

To release, push a tag that matches the version in `Cargo.toml`, such as `v0.1.0`. GitHub Actions builds tenka for Windows, macOS and Linux and puts the files in a draft release. They aren't signed, so macOS and Windows may warn on first launch.

## License

[MIT](LICENSE). This is a fan project with no link to any car maker.
