# i3-wm-scripts

Rust command-line utilities for i3 window management. Build/install all binaries with:

```sh
cargo install --path .
```

Requires i3 and dmenu. `nextmatch REGEX` cycles matching windows; `nextfind` selects an open window through dmenu. `mark`, `unmark`, and `goto` manage and focus i3 marks. `nextmatch-query-ask` and `nextmatch-query-saved` provide query selection. Additional utilities: `i3-exec`, `vimb-bookmark`, and `paste-primary-if-oneline` (uses X11 directly through x11rb).

The binaries are available in `target/release/` after `cargo build --release`; place that directory on your PATH or install with cargo.
