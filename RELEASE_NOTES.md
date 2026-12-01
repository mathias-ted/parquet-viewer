# Parquet Viewer 0.1.4

A fast desktop viewer and search tool for very large Parquet files, or whole folders of them.

## What's new since 0.1.3

- **Non-ASCII text looks right.** Chinese, Japanese and Korean now draw with the fonts Windows already has, and Vietnamese and other Latin Extended letters use Segoe UI as a fallback, so `ế` and `ấ` are no longer boxes. Arabic, Hebrew and Thai still need a shaping engine.
- **CSV that Excel reads correctly.** CSV exports start with a UTF-8 byte-order mark by default, so Excel opens Chinese and other non-ASCII text without mojibake. The Export window has a checkbox to turn it off for tools that do not expect a BOM.
- **Searches in other scripts can use the text index.** Chinese and other caseless text is filtered through the trigram index instead of always scanning every row group. Case-folded scripts such as Vietnamese stay on the safe path, so no match is skipped.
- **Keyboard shortcuts and cell copy.** Ctrl+O opens a file, Ctrl+Shift+O opens a folder, Ctrl+F focuses the search box, Ctrl+E opens Export, and Escape closes the open panel. Click a cell and press Ctrl+C to copy its value, or Ctrl+Shift+C to copy it with its column name. Right-click offers both.
- **Windows shows the right program name.** Task Manager, the Open with list and the Default apps picker now read "Parquet Viewer", with a file description, copyright and version instead of `parquet-viewer`.

## Download

`parquet-viewer.exe` (Windows 10 or 11, 64-bit). A single file: no installer and no runtime needed.

## What's in this release

- **Open files and folders.** Only the file footers are read, so opening is quick even for hundreds of millions of rows. A folder (with its subfolders) opens as one table.
- **Search.** Contains, exact match and numeric ranges (`>5`, `5..10`). Results appear as they are found, and any search can be cancelled.
- **Less reading.** Column projection, row-group min/max statistics, bloom filters and a dictionary fast path skip data the search does not need.
- **Indexes (optional).** A text index and an exact-value index, built once and reused. Exact lookups on an indexed column take milliseconds.
- **Sorting.** Click a column heading. After a search, the search results are sorted. Whole-file sorts stop early using file statistics when the data allows it.
- **Schema window.** Columns with their types, compression, encodings and value ranges, plus file and row-group sizes.
- **SQL.** Query the open file or folder as a table named `data`. Memory use is capped, so a heavy query ends with a message instead of crashing the program, and a query that takes too long can be cancelled.
- **Open with / default app (Windows).** The **Default app...** button adds the program to the Open with list for `.parquet` and `.pq` files and opens the Windows settings, where it can be chosen as the default.
- **Export and convert.** CSV, TXT (colon-separated) or JSON, with the selected columns. With no search active the whole file is written, so it also converts Parquet to other formats. Search, sort and SQL results export in full, with no row limit.
- **Long tasks.** Progress bar and Cancel for searches, index builds, sorting, exports and SQL queries. Index builds check free memory first.
- **Crash log.** If the program stops unexpectedly it writes `parquet-viewer-crash.log` to the temporary folder.

## Good to know

- Speed depends on the disk and on how the file was written. Skipping data (statistics, bloom filters, indexes) only helps when the file allows it. A search that has to read everything is limited by how fast the disk can deliver it.
- In a folder, every file must have the same column names and types. Otherwise the folder is not opened and the message names the file.
- The exact index needs about 16 bytes of free memory per row while it is in use.

## Limitations

- Read-only. Parquet files only. Local files and folders only.
- Nested columns (struct, list, map) are shown as text and are not used for skipping.
- A whole-file sort shows the first 1,000 rows in order, not the entire file.
- A SQL result is shown up to 100,000 rows. Export writes all of them.
- Exporting a whole file reads it in order on one thread, so a very large file takes a while. Memory use stays small.
- Only tested on Windows.

## Reporting a problem

Open an issue describing the steps that led to it, and attach `parquet-viewer-crash.log` if one was written (Windows: `%TEMP%`).
