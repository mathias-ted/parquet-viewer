# Contributing

Issues and pull requests are welcome. This file says how to get set up and what a pull request
should look like. `README.md` has the full feature guide and module map.

## Reporting a bug

Open an issue with:

- What you did, what happened, and what you expected instead.
- Your Windows version and the Parquet Viewer version (the release name, or right-click the exe,
  Properties, Details).
- The file or folder you opened: size, number of columns, compression, and whether it is one file
  or a folder, when it could matter.
- A small file that shows the problem, if you can share one. `examples/sample.rs` and
  `examples/gen.rs` generate test data.
- For a crash: the log at `%TEMP%\parquet-viewer-crash.log`.

## Getting set up

Requires a recent stable [Rust](https://rustup.rs). Windows is the tested platform.

```
cargo test
cargo run --release -- path/to/file_or_folder
```

No Parquet file handy? Generate one:

```
cargo run --release --example sample -- sample.parquet 1000000
```

Use `--release`; a debug build is 10 to 50 times slower. For everyday work use
`cargo run --profile dev-fast -- path/to/file` instead: the same optimisation, but it compiles much
faster. The full build notes and the project layout are in the README under
[Building from source](README.md#building-from-source).

Two environment variables help when debugging search: `PQV_NODICT=1` turns off the dictionary read
hint, and `PQV_NOEXACT=1` ignores the exact-value index.

## Pull requests

- Fork the repository and branch from `main`.
- One change per pull request. Keep the diff to what the description says.
- `cargo test` must pass. CI runs it on every push and also builds the release program on Windows.
- Add or extend a test in `src/tests.rs` when you change behaviour, not only when fixing a bug.
- Write in the style of the surrounding code. Comment the reason, not the line.
- Commit `Cargo.lock` if a dependency moves, since this is a program and not a library.
- Leave the version in `Cargo.toml` and `RELEASE_NOTES.md` alone; those are set when a release is
  tagged.

Commit subjects are short and imperative ("Fix ...", "Add ..."). In the pull request
description, say what changed, why, and how you tested it.

For anything large, open an issue first so the approach can be agreed before you write much code.
`TODO.md` lists the planned work, including the known gaps (macOS build, nested columns, full-file
sort).

## License

MIT. By opening a pull request you agree to your contribution being released under it.
