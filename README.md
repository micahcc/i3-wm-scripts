# i3-wm-scripts

Rust command-line utilities for i3 window management.

## Requirements

- i3
- dmenu for the window and mark selectors
- An X11 session for `paste-primary-if-oneline`
- Vimb for `vimb-bookmark`

## Build with Nix

The flake development shell supplies Rust, Cargo, nightly rustfmt, and Clippy:

```sh
nix develop
cargo build --release
```

Run formatting and lint checks inside the shell with:

```sh
cargo fmt --all
cargo clippy --all-targets -- -D warnings
```

## Build with rustup

Install stable Rust for building, plus nightly rustfmt and Clippy for the
project's formatting configuration and lint checks:

```sh
rustup toolchain install stable
rustup toolchain install nightly --component rustfmt --component clippy
cargo +stable build --release
```

Format and lint with nightly:

```sh
cargo +nightly fmt --all
cargo +nightly clippy --all-targets -- -D warnings
```

## Install

Install all utility binaries into Cargo's binary directory (normally
`~/.cargo/bin`):

```sh
cargo install --path . --locked
```

Ensure `~/.cargo/bin` is on your `PATH`. To install under a custom prefix
instead:

```sh
cargo install --path . --locked --root "$HOME/.local"
```

The custom prefix places executables in `~/.local/bin`; add that directory to
your `PATH`.

Alternatively, after building with either method, copy or symlink the
executables from `target/release/` into a directory on your `PATH`.

## Utilities

- `nextmatch REGEX` cycles through matching windows.
- `nextfind` selects an open window through dmenu.
- `mark`, `unmark`, and `goto` set, remove, and focus i3 marks.
- `nextmatch-query-ask` and `nextmatch-query-saved` prompt for and repeat a saved search.
- `i3-exec` asks i3 to launch a command.
- `vimb-bookmark` selects and opens a Vimb bookmark.
- `paste-primary-if-oneline` types a one-line X11 PRIMARY selection using X11 directly.
