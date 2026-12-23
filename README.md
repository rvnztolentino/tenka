# tenka 点火

Explore and rev 25 legendary JDM engines in your terminal. Inline, V, boxer and rotary engines all run, firing cylinder by cylinder.

![tenka revving a 2JZ-GTE, a 13B-REW and an EJ207, then comparing two engines and opening the garage](docs/demo.gif)

- **Animated engines.** Pistons, crankshafts and rotors move in 1:60 slow motion that speeds up with the revs. Every stroke has its own colour, and combustion flashes red.
- **Real figures.** Mostly Japanese-market, each with its source, market and model year.
- **Compare.** Run two engines side by side at the same rpm.
- **Garage.** Take an engine to redline to collect it. Progress is saved.
- **Fully offline.** No accounts, no network, no tracking.

## Install

Download the file for your system from the Releases page, unpack it and run `tenka` in a terminal of at least 80×24.

The downloads are not signed. If macOS refuses to open it, run `xattr -d com.apple.quarantine tenka` once. If Windows SmartScreen steps in, choose "More info", then "Run anyway".

Or build it yourself with [Rust](https://rustup.rs) 1.88 or newer, from a copy of this repository:

```sh
cargo install --path . --locked
```

It looks best in a terminal with true colour, such as Windows Terminal, iTerm2, Ghostty, Kitty or WezTerm. Other terminals get the closest of 256 colours.

## Controls

| Key | Action |
|---|---|
| ↑ ↓ | Rev and ease off |
| Space | Blip to redline |
| ← → | Change engine |
| c | Compare two engines at the same rpm |
| g | Garage |
| / | Search by code, maker, car or layout |
| p | Pause |
| q | Quit |

## Engines

| Layout | Engines |
|---|---|
| Inline-3 | Honda E07A |
| Inline-4 | Honda B16B, B18C, F20C, K20A · Mitsubishi 4B11T, 4G63T · Nissan SR20DET · Toyota 3S-GTE, 4A-GE |
| Inline-6 | Nissan RB25DET, RB26DETT, S20 · Toyota 1JZ-GTE, 2JZ-GTE, 3M |
| V6 | Honda C30A · Mitsubishi 6G72 · Nissan VG30DETT, VR38DETT |
| V10 | Lexus 1LR-GUE |
| Boxer | Subaru EJ207 (flat-4), EG33 (flat-6) |
| Rotary | Mazda 13B-REW (two rotors), 20B-REW (three rotors) |

## Sources

[docs/ENGINES.md](docs/ENGINES.md) lists every figure with its market, model year, links to its sources, and any conflict between them.

Manufacturer documents come first. Without one, a figure needs two independent sources that agree. If it has neither, tenka says "not confirmed" instead of guessing:

- **Redline:** 3S-GTE, E07A, S20 and SR20DET. These rev to their power peak instead.
- **Firing order:** 1LR-GUE, 3M, E07A and S20. The animation uses a typical order, and the screen says so.

Two things are simplified. V engines are drawn with a narrower angle when space is tight, and engines without a sourced idle speed idle at 800 rpm.

## Your garage file

The only thing tenka writes is a small text file with the engines you have collected:

| System | Location |
|---|---|
| Linux | `~/.local/share/tenka/garage.txt`, or under `$XDG_DATA_HOME` |
| macOS | `~/Library/Application Support/tenka/garage.txt` |
| Windows | `%APPDATA%\tenka\garage.txt` |

Delete it to start over.

## Development

```sh
cargo test
cargo clippy --all-targets -- -D warnings
```

Each engine is one file in `data/engines`, checked when the tests run. After changing one, update the sources page:

```sh
TENKA_WRITE_DOCS=1 cargo test --test engine_docs
```

To release, set the version in `Cargo.toml`, then push a matching tag such as `v0.1.0`. GitHub Actions tests and builds tenka for Windows, macOS and Linux, and leaves the files in a draft release to check and publish.

## License

[MIT](LICENSE). Engine and car names belong to their makers. This is a fan project with no link to any of them.
