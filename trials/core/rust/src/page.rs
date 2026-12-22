// CSV written as a table of HTML: `id,name,city,cents,note`, read with the crate `csv`, the text escaped
// as HTML asks and the cents as an amount.

use crate::text::{BUFFER, output};
use csv::{ReaderBuilder, StringRecord};
use std::fs::File;
use std::io::{self, Write};

fn write_escaped(out: &mut impl Write, text: &str) -> io::Result<()> {
    let bytes = text.as_bytes();
    let mut from = 0;
    for (at, byte) in bytes.iter().enumerate() {
        let escape: &[u8] = match byte {
            b'&' => b"&amp;",
            b'<' => b"&lt;",
            b'>' => b"&gt;",
            b'"' => b"&#34;",
            b'\'' => b"&#39;",
            _ => continue,
        };
        out.write_all(&bytes[from..at])?;
        out.write_all(escape)?;
        from = at + 1;
    }
    out.write_all(&bytes[from..])
}

pub fn page(file: &str) -> io::Result<()> {
    let mut reader =
        ReaderBuilder::new().has_headers(false).flexible(true).buffer_capacity(BUFFER).from_reader(File::open(file)?);
    let mut record = StringRecord::new();
    let (mut rows, mut wrong, mut total) = (0i64, 0i64, 0i64);
    let mut out = output();
    writeln!(out, "<table>")?;
    while reader.read_record(&mut record)? {
        let cents = if record.len() == 5 { record[3].parse::<i64>().ok() } else { None };
        let Some(cents) = cents else {
            wrong += 1;
            continue;
        };
        rows += 1;
        total += cents;
        write!(out, "<tr id=\"{}\"><td>", &record[0])?;
        write_escaped(&mut out, &record[1])?;
        write!(out, "</td><td>")?;
        write_escaped(&mut out, &record[2])?;
        write!(out, "</td><td>{}.{:02}</td><td>", cents / 100, cents % 100)?;
        write_escaped(&mut out, &record[4])?;
        writeln!(out, "</td></tr>")?;
    }
    writeln!(out, "</table>\n<p>{rows} rows, {wrong} wrong, {}.{:02} in all</p>", total / 100, total % 100)?;
    out.flush()
}
