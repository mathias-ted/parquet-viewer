# Todo

Work that is planned but not done. Ordered by what is worth doing first.
Each entry says what it touches and why it matters.

## Next release (0.1.4)

- [ ] **CSV export: UTF-8 BOM, so Excel reads non-ASCII correctly.** Export writes UTF-8 without a
      byte-order mark, so Excel on a machine with a legacy codepage shows Chinese and other non-ASCII
      text as mojibake even though the file is correct. Add a "UTF-8 for Excel" choice to the Export
      window, or write the BOM for CSV only. Touches `src/engine/export.rs` (writer) and the Export panel
      in `src/ui/app.rs`.
- [ ] **Let non-ASCII searches use the trigram index.** `src/engine/search.rs` gates the index on
      `q.is_ascii() && q.len() >= 3`. The index stores ASCII-lowercased bytes, so a query lowercased the
      same way is still a sound filter and multibyte characters pass through untouched. Lowercase the
      query instead of gating on it, then extend the test in `src/tests.rs`.
- [ ] **Program metadata in the exe.** `build.rs` embeds the icon only, so Task Manager, the Open with
      list and the Default apps picker show `parquet-viewer`. Set ProductName "Parquet Viewer",
      FileDescription, copyright and the version, with `winres`.
- [ ] **Keyboard shortcuts.** Arrow keys, PageUp/PageDown and Home/End already work. Add Ctrl+O (open),
      Ctrl+Shift+O (open folder), Ctrl+F (focus the search box), Ctrl+E (export), Escape (close the open
      panel). Touch `src/ui/app.rs`.
- [ ] **Copy from the table.** No clipboard support. A selected cell should copy with Ctrl+C, with the
      column name available too. `src/ui/app.rs`, table widget in `src/ui/widgets.rs`.
- [x] **Vietnamese and other Latin Extended letters.** In the i18n test `ế`, `ệ` and `ấ` showed as boxes:
      DM Sans does not carry them and neither does the CJK font used as the fallback. `segoeui.ttf`
      (960 KB) is now the first system fallback, read from disk like the others. Written for 0.1.4;
      verify it in the 0.1.4 build. Arabic, Hebrew and Thai stay boxes: they need their own fonts and the
      text engine does no shaping or right-to-left order, so a font alone would not make them correct.

## 0.2.0

- [ ] **macOS build.** The UI is egui and portable; what blocks it is Windows-only code: `src/ui/assoc.rs`
      (registry), `build.rs` (winres), the `C:\Windows\Fonts` paths in `src/ui/theme.rs`, and the
      `hide-console` feature. Gate those on `cfg(windows)`, add a macOS job to the CI matrix, and check
      the font fallback paths for macOS and Linux.
- [ ] **Nested columns.** Struct, list and map columns render as text and are excluded from statistics
      and index skipping. Flatten them as `address.city` and `tags[0]` so they can be read, searched,
      sorted and filtered on. Biggest functional gap against other Parquet viewers.
- [ ] **Full-file sort.** A whole-file sort shows the first 1,000 rows in order. An external merge sort
      would make sorting a large file honest instead of partial.

## Hygiene

- [ ] `cargo fmt --check` and `cargo clippy -- -D warnings` in CI. There is no lint gate today.
- [ ] Dependabot for `Cargo.lock`.
- [ ] Silence the build warning each in `examples/gen.rs` and `examples/sample.rs`.

## In flight

- [ ] **CJK system font fallback.** Written in `src/ui/theme.rs` (`system_fallbacks`), with
      `examples/i18n.rs` as the test data. Compiles; waiting for a visual check before it is committed.
- [ ] `actions/checkout@v5` in both workflows. Done, ships with the next tag.

## Known trade-offs

- `panic = "abort"` (from the size work) means a panic in a worker thread ends the program instead of
  failing that one task. The crash log is still written. The scanning and SQL paths return `Result`,
  so this is a risk to keep in mind rather than something to undo.
- The release build runs in CI on a tag, not on the development machine. A tag whose build fails
  publishes nothing, so a failed run is safe to retry.
