# Startup and runtime comparison

These measurements compare the original scripts at Git revision `0095978` with
this Rust implementation. They are end-to-end process wall times, including
process startup and the operation's IPC work—not just language-runtime startup.

## Results

| Utility         | Original median | Rust median | Original p95 | Rust p95 | Median improvement |
| --------------- | --------------: | ----------: | -----------: | -------: | -----------------: |
| `nextmatch '^'` |       22.818 ms |    2.175 ms |    25.791 ms | 8.511 ms |       10.5× faster |
| `nextfind`      |       23.879 ms |    4.508 ms |    24.832 ms | 4.869 ms |        5.3× faster |
| `i3-exec true`  |        6.137 ms |    0.782 ms |     6.448 ms | 0.936 ms |        7.8× faster |

## Method

- 40 sequential invocations per version; report median and nearest-rank p95.
- Original scripts were loaded from revision `0095978`; the Rust version was
  built with `cargo build --release` and run from `target/release/`.
- Ran on Linux x86_64 with i3 4.25.1. `nextmatch` and `nextfind` used the
  running i3 IPC server. A temporary `dmenu` stub selected the first offered
  row automatically, making `nextfind` repeatable and non-interactive.
- `i3-exec true` sent the command to the running i3; as with normal i3 `exec`,
  the timing measures request/dispatch, not completion of the launched
  process.
- Output was discarded. Measurements are specific to this machine/session;
  they are useful for comparing these implementations, not as universal
  performance guarantees.

Other utilities were not included: their full paths depend on interactive
selection, external applications such as Vimb, or -- for the original
`paste-primary-if-oneline` -- `xsel` and `xvkbd`, which were not installed in the
benchmark environment. No equivalent end-to-end comparison is claimed for
them.
