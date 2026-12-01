//! Export results as CSV, colon-separated TXT or JSON, for chosen columns.
//! Search results of any size are streamed row group by row group (bounded memory).
//! Rows are formatted into one reused buffer instead of a fresh String per cell:
//! the escaping is the same, the allocations are gone.
use crate::prelude::*;
use std::fmt::Write as _;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum ExportFmt { #[default] Csv, Txt, Json }
impl ExportFmt {
    pub(crate) fn ext(self) -> &'static str { match self { ExportFmt::Csv => "csv", ExportFmt::Txt => "txt", ExportFmt::Json => "json" } }
}

// --- one escaped cell, appended to the line buffer ---

fn push_csv(out: &mut String, s: &str) {
    if s.contains([',', '"', '\n', '\r']) {
        out.push('"');
        for c in s.chars() {
            if c == '"' { out.push('"'); }
            out.push(c);
        }
        out.push('"');
    } else {
        out.push_str(s);
    }
}

/// TXT cell: a value containing ':' is quoted ("" for inner quotes) when columns are colon-separated.
fn push_txt(out: &mut String, s: &str, quote_colons: bool) {
    let quoted = quote_colons && s.contains(':');
    if quoted { out.push('"'); }
    if quoted || s.contains(['\n', '\r']) {
        for c in s.chars() {
            let c = if c == '\n' || c == '\r' { ' ' } else { c };
            if quoted && c == '"' { out.push('"'); }
            out.push(c);
        }
    } else {
        out.push_str(s);
    }
    if quoted { out.push('"'); }
}

fn push_json(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => { let _ = write!(out, "\\u{:04x}", c as u32); }
            c => out.push(c),
        }
    }
    out.push('"');
}

/// Appends one serialized row (no trailing newline / comma) to `out`.
pub(crate) fn format_row_into(fmt: ExportFmt, names: &[String], cells: &[String], out: &mut String) {
    match fmt {
        ExportFmt::Csv => {
            for (i, c) in cells.iter().enumerate() {
                if i > 0 { out.push(','); }
                push_csv(out, c);
            }
        }
        ExportFmt::Txt => {
            let multi = cells.len() > 1;
            for (i, c) in cells.iter().enumerate() {
                if i > 0 { out.push(':'); }
                push_txt(out, c, multi);
            }
        }
        ExportFmt::Json => {
            out.push('{');
            for (i, (n, c)) in names.iter().zip(cells).enumerate() {
                if i > 0 { out.push(','); }
                push_json(out, n);
                out.push(':');
                push_json(out, c);
            }
            out.push('}');
        }
    }
}

/// One serialized row (no trailing newline / comma).
pub(crate) fn format_row(fmt: ExportFmt, names: &[String], cells: &[String]) -> String {
    let mut out = String::with_capacity(64);
    format_row_into(fmt, names, cells, &mut out);
    out
}

/// JSON needs the column name in every row. Escape it once per export instead of
/// once per row, colon included.
fn json_keys(names: &[String]) -> Vec<String> {
    names.iter().map(|n| {
        let mut k = String::with_capacity(n.len() + 4);
        push_json(&mut k, n);
        k.push(':');
        k
    }).collect()
}

/// Row `i` of one batch, written straight into `line` (cleared first). `keys` is
/// `json_keys(names)` for JSON and empty otherwise. No allocation per row.
fn push_array_row(fmt: ExportFmt, keys: &[String], f: &[ArrayFormatter], i: usize, line: &mut String, cell: &mut String) {
    line.clear();
    match fmt {
        ExportFmt::Csv => {
            for (j, x) in f.iter().enumerate() {
                if j > 0 { line.push(','); }
                cell.clear();
                let _ = write!(cell, "{}", x.value(i));
                push_csv(line, cell);
            }
        }
        ExportFmt::Txt => {
            let multi = f.len() > 1;
            for (j, x) in f.iter().enumerate() {
                if j > 0 { line.push(':'); }
                cell.clear();
                let _ = write!(cell, "{}", x.value(i));
                push_txt(line, cell, multi);
            }
        }
        ExportFmt::Json => {
            line.push('{');
            for (j, x) in f.iter().enumerate() {
                if j > 0 { line.push(','); }
                line.push_str(&keys[j]);
                cell.clear();
                let _ = write!(cell, "{}", x.value(i));
                push_json(line, cell);
            }
            line.push('}');
        }
    }
}

pub(crate) struct Sink<W: Write> { w: W, fmt: ExportFmt, first: bool }
impl<W: Write> Sink<W> {
    /// `bom` adds the UTF-8 byte-order mark Excel needs to read non-ASCII text correctly.
    pub(crate) fn new(mut w: W, fmt: ExportFmt, names: &[String], bom: bool) -> std::io::Result<Self> {
        if bom && fmt == ExportFmt::Csv { w.write_all(b"\xEF\xBB\xBF")?; }
        match fmt {
            ExportFmt::Json => w.write_all(b"[")?,
            _ => {
                let header = format_row(fmt, names, names);
                w.write_all(header.as_bytes())?;
                w.write_all(b"\n")?;
            }
        }
        Ok(Self { w, fmt, first: true })
    }
    pub(crate) fn line(&mut self, l: &str) -> std::io::Result<()> {
        if self.fmt == ExportFmt::Json {
            if !self.first { self.w.write_all(b",")?; }
            self.first = false;
            self.w.write_all(b"\n")?;
            self.w.write_all(l.as_bytes())
        } else {
            self.w.write_all(l.as_bytes())?;
            self.w.write_all(b"\n")
        }
    }
    pub(crate) fn finish(mut self) -> std::io::Result<()> {
        if self.fmt == ExportFmt::Json { self.w.write_all(b"\n]\n")?; }
        self.w.flush()
    }
}

fn reader_for(t: &Table, g: usize, cols: &[usize]) -> Res<parquet::arrow::arrow_reader::ParquetRecordBatchReader> {
    let b = t.builder(g, None)?;
    let mask = ProjectionMask::roots(b.parquet_schema(), cols.iter().copied()); // read only the chosen columns
    Ok(b.with_projection(mask).with_batch_size(8192).build()?)
}

fn formatters<'a>(batch: &'a arrow::array::RecordBatch, opts: &'a FormatOptions<'a>) -> Res<Vec<ArrayFormatter<'a>>> {
    Ok(batch.columns().iter().map(|c| ArrayFormatter::try_new(c.as_ref(), opts)).collect::<Result<_, _>>()?)
}

/// Ascending `ids` within one row group -> serialized lines.
fn rg_lines(t: &Table, g: usize, ids: &[u64], fmt: ExportFmt, cols: &[usize], keys: &[String]) -> Res<Vec<String>> {
    let opts = FormatOptions::default().with_null("");
    let (mut off, mut p, mut out) = (t.starts[g], 0usize, Vec::with_capacity(ids.len()));
    let (mut line, mut cell) = (String::with_capacity(256), String::with_capacity(64));
    for batch in reader_for(t, g, cols)? {
        let batch = batch?;
        let end = off + batch.num_rows() as u64;
        if p < ids.len() && ids[p] < end {
            let f = formatters(&batch, &opts)?;
            while p < ids.len() && ids[p] < end {
                let i = (ids[p] - off) as usize;
                push_array_row(fmt, keys, &f, i, &mut line, &mut cell);
                out.push(line.clone());
                p += 1;
            }
        }
        off = end;
        if p >= ids.len() { break; }
    }
    Ok(out)
}

/// Any `ids` of one row group -> (id, serialized line), for views that are not in file order (sorted results).
fn fetch_rows(t: &Table, g: usize, want: &HashSet<u64>, fmt: ExportFmt, cols: &[usize], keys: &[String]) -> Res<Vec<(u64, String)>> {
    let opts = FormatOptions::default().with_null("");
    let (mut off, mut out) = (t.starts[g], vec![]);
    let (mut line, mut cell) = (String::with_capacity(256), String::with_capacity(64));
    for batch in reader_for(t, g, cols)? {
        let batch = batch?;
        let n = batch.num_rows();
        let hit: Vec<usize> = (0..n).filter(|&i| want.contains(&(off + i as u64))).collect();
        if !hit.is_empty() {
            let f = formatters(&batch, &opts)?;
            for i in hit {
                push_array_row(fmt, keys, &f, i, &mut line, &mut cell);
                out.push((off + i as u64, line.clone()));
            }
        }
        off += n as u64;
    }
    Ok(out)
}

/// Exports every row id in `ids` (no row limit). `cols` must be ascending column indices.
/// Progress counts row groups as each one finishes; Cancel is honoured inside every phase.
/// On any failure or cancel, the partly written file is deleted.
pub(crate) fn export_ids(t: &Table, ids: &[u64], path: &std::path::Path, fmt: ExportFmt, cols: &[usize], job: &Job, bom: bool) -> Res<usize> {
    let r = export_ids_inner(t, ids, path, fmt, cols, job, bom);
    if r.is_err() { let _ = std::fs::remove_file(path); } // the writer is dropped by now, so the file can be removed
    r
}

fn export_ids_inner(t: &Table, ids: &[u64], path: &std::path::Path, fmt: ExportFmt, cols: &[usize], job: &Job, bom: bool) -> Res<usize> {
    let names: Vec<String> = cols.iter().map(|&i| t.names[i].clone()).collect();
    let keys = if fmt == ExportFmt::Json { json_keys(&names) } else { vec![] };
    let mut s = Sink::new(BufWriter::with_capacity(1 << 20, File::create(path)?), fmt, &names, bom)?;
    let mut n = 0usize;
    if ids.windows(2).all(|w| w[0] <= w[1]) {
        // file order (search results): stream a few row groups at a time, memory stays bounded
        let mut groups: Vec<(usize, usize, usize)> = vec![];
        let mut i = 0;
        while i < ids.len() {
            let g = t.locate(ids[i]).0;
            let end = t.starts[g + 1];
            let j = i + ids[i..].partition_point(|&x| x < end);
            groups.push((g, i, j));
            i = j;
        }
        job.total.store(groups.len().max(1), Relaxed);
        for chunk in groups.chunks(rayon::current_num_threads().clamp(1, 6)) {
            let parts = chunk.par_iter().map(|&(g, a, b)| {
                if job.cancelled() { return Err("cancelled".to_string()); }
                let r = rg_lines(t, g, &ids[a..b], fmt, cols, &keys).map_err(|e| e.to_string());
                job.tick(); // one row group finished
                r
            }).collect::<Result<Vec<_>, String>>()?;
            for lines in parts { for l in lines { s.line(&l)?; n += 1; } }
        }
    } else {
        // sorted view: keep the view's order (these views are small, top-k)
        let mut groups: HashMap<usize, HashSet<u64>> = HashMap::new();
        for &id in ids { groups.entry(t.locate(id).0).or_default().insert(id); }
        job.total.store(groups.len().max(1), Relaxed);
        let parts = groups.into_par_iter().map(|(g, want)| {
            if job.cancelled() { return Err("cancelled".to_string()); }
            let r = fetch_rows(t, g, &want, fmt, cols, &keys).map_err(|e| e.to_string());
            job.tick();
            r
        }).collect::<Result<Vec<_>, String>>()?;
        let rows: HashMap<u64, String> = parts.into_iter().flatten().collect();
        for id in ids { if let Some(l) = rows.get(id) { s.line(l)?; n += 1; } }
    }
    if job.cancelled() { return Err("cancelled".into()); }
    s.finish()?;
    Ok(n)
}

/// Exports every row of the open file or folder (no search needed). Rows are streamed batch by batch,
/// so memory stays bounded however large the data is. Progress counts row groups; Cancel is honoured
/// between batches. On any failure or cancel, the partly written file is deleted.
pub(crate) fn export_all(t: &Table, path: &std::path::Path, fmt: ExportFmt, cols: &[usize], job: &Job, bom: bool) -> Res<usize> {
    let r = export_all_inner(t, path, fmt, cols, job, bom);
    if r.is_err() { let _ = std::fs::remove_file(path); }
    r
}

fn export_all_inner(t: &Table, path: &std::path::Path, fmt: ExportFmt, cols: &[usize], job: &Job, bom: bool) -> Res<usize> {
    let names: Vec<String> = cols.iter().map(|&i| t.names[i].clone()).collect();
    let keys = if fmt == ExportFmt::Json { json_keys(&names) } else { vec![] };
    let mut s = Sink::new(BufWriter::with_capacity(1 << 20, File::create(path)?), fmt, &names, bom)?;
    let opts = FormatOptions::default().with_null("");
    let (mut line, mut cell) = (String::with_capacity(256), String::with_capacity(64));
    let mut n = 0usize;
    job.total.store(t.num_rgs().max(1), Relaxed);
    for g in 0..t.num_rgs() {
        for batch in reader_for(t, g, cols)? {
            if job.cancelled() { return Err("cancelled".into()); }
            let batch = batch?;
            let f = formatters(&batch, &opts)?;
            for i in 0..batch.num_rows() {
                push_array_row(fmt, &keys, &f, i, &mut line, &mut cell);
                s.line(&line)?;
                n += 1;
            }
        }
        job.tick(); // one row group finished
    }
    s.finish()?;
    Ok(n)
}

/// SQL results: the rows shown (at most SQL_MAX_ROWS are kept in memory).
pub(crate) fn export_sql(r: &SqlResult, path: &std::path::Path, fmt: ExportFmt, cols: &[usize], bom: bool) -> Res<usize> {
    let names: Vec<String> = cols.iter().map(|&i| r.cols[i].clone()).collect();
    let mut s = Sink::new(BufWriter::with_capacity(1 << 20, File::create(path)?), fmt, &names, bom)?;
    let mut line = String::with_capacity(256);
    for row in &r.rows {
        let cells: Vec<String> = cols.iter().map(|&i| row.get(i).cloned().unwrap_or_default()).collect();
        line.clear();
        format_row_into(fmt, &names, &cells, &mut line);
        s.line(&line)?;
    }
    s.finish()?;
    Ok(r.rows.len())
}
