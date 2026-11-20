//! Text in many scripts, to check that the program draws them:
//!   cargo run --release --example i18n -- i18n.parquet 2000
//! The same lines are repeated, so every script can also be found with a search.
//!
//! Chinese, Japanese and Korean are drawn with the fonts Windows already has,
//! loaded at start-up: the program carries no font for them and stays small.
//! Arabic, Hebrew and Thai have a font but no shaping or right-to-left order,
//! and emoji have no colour font, so those show as boxes or unjoined letters.
use arrow::{array::*, datatypes::*, record_batch::RecordBatch};
use parquet::{arrow::ArrowWriter, basic::Compression, file::properties::WriterProperties};
use std::{fs::File, sync::Arc};

const LINES: &[(&str, &str)] = &[
    ("Chinese", "你好，世界"),
    ("Chinese", "这是一段比较长的中文文本，用来看看表格里放不下的时候会怎么显示。"),
    ("Chinese", "订单 #1024 已发货"),
    ("Japanese", "こんにちは世界"),
    ("Japanese", "カタカナとひらがなと漢字"),
    ("Korean", "안녕하세요 세계"),
    ("Cyrillic", "Привет, мир"),
    ("Greek", "Καλημέρα κόσμε"),
    ("Vietnamese", "Tiếng Việt có dấu"),
    ("Arabic", "مرحبا بالعالم"),
    ("Hebrew", "שלום עולם"),
    ("Thai", "สวัสดีชาวโลก"),
    ("Mixed", "東京 → 서울 → Berlin"),
    ("Emoji", "😀 🎉 ✅"),
    ("Latin", "Plain ASCII, for comparison"),
];

fn main() {
    let mut a = std::env::args().skip(1);
    let path = a.next().unwrap_or("i18n.parquet".into());
    let n: i64 = a.next().and_then(|x| x.parse().ok()).unwrap_or(2_000);

    let schema = Arc::new(Schema::new(vec![
        Field::new("id", DataType::Int64, false),
        Field::new("script", DataType::Utf8, false),
        Field::new("text", DataType::Utf8, false),
    ]));
    let props = WriterProperties::builder().set_compression(Compression::SNAPPY).build();
    let mut w = ArrowWriter::try_new(File::create(&path).unwrap(), schema.clone(), Some(props)).unwrap();

    let rows = 0..n;
    let line = |i: i64| LINES[(i % LINES.len() as i64) as usize];
    let cols: Vec<ArrayRef> = vec![
        Arc::new(Int64Array::from_iter_values(rows.clone())),
        Arc::new(StringArray::from_iter_values(rows.clone().map(|i| line(i).0))),
        Arc::new(StringArray::from_iter_values(rows.clone().map(|i| line(i).1))),
    ];
    w.write(&RecordBatch::try_new(schema.clone(), cols).unwrap()).unwrap();
    w.close().unwrap();
    println!("wrote {n} rows to {path}");
}
