//! A line of `Log` as the interpreter makes and writes it (choices 3974, 3978, 3995, 4005): what
//! `runtime/log.c` does for compiled code, with the same room in a line and the same text. A line
//! is made by the calls `std.log` gives it (`System.logBegin` to `System.logEnd`), and the
//! interpreter writes it at its end, where compiled code puts it into a ring that a thread of the
//! runtime writes out.

use crate::plain::hides;

/// A ring of compiled code: what a line may take of it, so that one always fits in an empty one.
const RING: i64 = 1 << 16;
const MOST: i64 = RING - (4 << 10);
/// Where a value's text is cut.
const CUT: i64 = 16 << 10;
/// Room kept in a line for what follows a text cut to fit it.
const AFTER: i64 = 1 << 10;
/// Lines made inside the making of a line.
pub const DEPTH: usize = 8;
/// What the head of a line takes in a ring.
const HEAD: i64 = 40;

/// The value of a field: of the template, as it is written by, or of the logger.
#[derive(Clone, Debug)]
pub enum Field {
    Whole(i64),
    Unsigned(u64),
    Fraction(f64),
    Truth(bool),
    Text(String),
}

#[derive(Debug)]
enum Item {
    Piece(String),
    /// A value of the template: its name, the text its place writes, and its field.
    Value { name: String, shown: String, field: Field },
    /// A field of the logger.
    Field { name: String, value: Field },
}

/// A line being made.
#[derive(Debug)]
pub struct Made {
    level: u8,
    category: Option<String>,
    json: bool,
    colour: bool,
    template: String,
    items: Vec<Item>,
    /// The bytes it takes in a ring of compiled code, and whether it found no more room there.
    used: i64,
    over: bool,
    /// Made inside more lines than `DEPTH`: dropped at its end.
    deep: bool,
    /// The number of its template among the program's; none for a line of the runtime's own.
    of: Option<usize>,
    /// It goes to the console whatever its level (choice 4013).
    always: bool,
}

/// The byte at which a text of `len` bytes is cut to hold no more than `most`, at the start of a
/// character.
fn cut_at(text: &str, most: i64) -> usize {
    if text.len() as i64 <= most {
        return text.len();
    }
    if most <= 0 {
        return 0;
    }
    let mut at = most as usize;
    while !text.is_char_boundary(at) {
        at -= 1;
    }
    at
}

impl Made {
    pub fn new(level: u8, category: Option<String>, json: bool, colour: bool, template: String, deep: bool) -> Self {
        Made { level, category, json, colour, template, items: Vec::new(), used: HEAD, over: false, deep, of: None, always: false }
    }

    /// The line is made from the program's template `of`.
    pub fn of(mut self, of: usize) -> Self {
        self.of = Some(of);
        self
    }

    pub fn level(&self) -> u8 {
        self.level
    }

    /// The line goes to the console whatever its level.
    pub fn set_always(&mut self) {
        self.always = true;
    }

    pub fn always(&self) -> bool {
        self.always
    }

    /// The bytes it takes in a ring of compiled code.
    pub fn size(&self) -> i64 {
        (self.used + 7) & !7
    }

    /// The line as an output reads it, at the end of `texts` and `numbers`, laid out as
    /// `sg_log_read_line` lays it out; `own` is the template of a line of the runtime's own.
    pub fn read(&self, ns: i128, own: usize, texts: &mut String, numbers: &mut Vec<i64>) {
        fn text(text: &str, texts: &mut String, numbers: &mut Vec<i64>) {
            numbers.extend([texts.len() as i64, text.len() as i64]);
            texts.push_str(text);
        }
        numbers.extend([i64::try_from(ns).unwrap_or(0), i64::from(self.level)]);
        match &self.category {
            Some(category) => text(category, texts, numbers),
            None => numbers.extend([texts.len() as i64, -1]),
        }
        text(&self.message(), texts, numbers);
        numbers.push(self.of.unwrap_or(own) as i64);
        let fields = self.fields();
        numbers.push(fields.len() as i64);
        for (name, value) in fields {
            text(name, texts, numbers);
            match value {
                Field::Whole(value) => numbers.extend([1, *value, 0]),
                Field::Unsigned(value) => match i64::try_from(*value) {
                    Ok(value) => numbers.extend([1, value, 0]),
                    Err(_) => {
                        numbers.push(0);
                        text(&value.to_string(), texts, numbers);
                    }
                },
                Field::Fraction(value) => numbers.extend([2, value.to_bits() as i64, 0]),
                Field::Truth(value) => numbers.extend([3, i64::from(*value), 0]),
                Field::Text(value) => {
                    numbers.push(0);
                    text(value, texts, numbers);
                }
            }
        }
    }

    fn message(&self) -> String {
        let mut message = String::new();
        for item in &self.items {
            match item {
                Item::Piece(piece) => message.push_str(piece),
                Item::Value { shown, .. } => message.push_str(shown),
                Item::Field { .. } => {}
            }
        }
        message
    }

    /// The values of the template, a name written twice kept once, then the fields of the logger
    /// the template does not name.
    fn fields(&self) -> Vec<(&str, &Field)> {
        let mut fields: Vec<(&str, &Field)> = Vec::new();
        for item in &self.items {
            if let Item::Value { name, field, .. } = item {
                if !fields.iter().any(|(seen, _)| seen == name) {
                    fields.push((name, field));
                }
            }
        }
        let named = fields.len();
        for item in &self.items {
            if let Item::Field { name, value } = item {
                if !fields[..named].iter().any(|(seen, _)| seen == name) {
                    fields.push((name, value));
                }
            }
        }
        fields
    }

    fn fits(&mut self, n: i64) -> bool {
        if self.over || self.deep {
            return false;
        }
        if self.used + n > MOST {
            self.over = true;
            return false;
        }
        true
    }

    /// A text as the line keeps it: cut at 16 KiB, or at the room left, and how long it was
    /// said at its end (choice 4005).
    fn text(&mut self, text: &str) -> String {
        let room = MOST - self.used - AFTER;
        let len = cut_at(text, room.min(CUT));
        self.used += 12 + len as i64;
        let mut kept = text[..len].to_string();
        if len < text.len() {
            kept.push_str(&format!("\u{2026}({} bytes, cut)", text.len()));
        }
        kept
    }

    /// An item with `after` bytes after its head; with `name`, a field of the logger and its name.
    /// `None` where it has no room.
    fn item(&mut self, name: Option<&str>, after: i64) -> Option<String> {
        let named = name.map_or(0, |name| 12 + name.len().min(256) as i64);
        if !self.fits(1 + 8 + named + after) {
            return None;
        }
        self.used += 1;
        Some(match name {
            Some(name) => {
                let len = cut_at(name, 256);
                self.used += 12 + len as i64;
                name[..len].to_string()
            }
            None => {
                self.used += 8;
                String::new()
            }
        })
    }

    pub fn piece(&mut self, piece: &str) {
        if self.fits(5 + piece.len() as i64) {
            self.used += 5 + piece.len() as i64;
            self.items.push(Item::Piece(piece.to_string()));
        }
    }

    /// A value of the template that is a number or a `bool`, as its place wrote it.
    pub fn number(&mut self, name: &str, shown: String, field: Field) {
        let after = if matches!(field, Field::Truth(_)) { 1 } else { 9 };
        if self.item(None, after).is_some() {
            self.used += after;
            self.items.push(Item::Value { name: name.to_string(), shown, field });
        }
    }

    /// A text of the template, filled to the width of its place.
    pub fn text_value(&mut self, name: &str, text: &str, width: i32) {
        if self.item(None, 12).is_none() {
            return;
        }
        let kept = self.text(text);
        let chars = kept.chars().count();
        let fill = (width.unsigned_abs() as usize).saturating_sub(chars);
        let shown = match width > 0 {
            true => format!("{}{kept}", " ".repeat(fill)),
            false => format!("{kept}{}", " ".repeat(fill)),
        };
        self.items.push(Item::Value { name: name.to_string(), shown, field: Field::Text(kept) });
    }

    /// A value of another type: as its place writes it, and as it writes itself.
    pub fn shown(&mut self, name: &str, shown: &str, plain: &str) {
        if self.item(None, 25).is_none() {
            return;
        }
        let kept = self.text(shown);
        self.used += 1;
        let field = match shown == plain {
            true => kept.clone(),
            false => self.text(plain),
        };
        self.items.push(Item::Value { name: name.to_string(), shown: kept, field: Field::Text(field) });
    }

    /// A field of the logger.
    pub fn field(&mut self, name: &str, value: Field) {
        let after = match value {
            Field::Truth(_) => 1,
            Field::Text(_) => 12,
            _ => 9,
        };
        let Some(name) = self.item(Some(name), after) else { return };
        let value = match value {
            Field::Text(text) => Field::Text(self.text(&text)),
            value => {
                self.used += after;
                value
            }
        };
        self.items.push(Item::Field { name, value });
    }

    /// The line is one of JSON.
    pub fn json(&self) -> bool {
        self.json
    }

    /// Whether the line is dropped at its end, and counted.
    pub fn dropped(&self) -> bool {
        self.over || self.deep
    }

    /// The line, as text or as one line of JSON, at the end of `out`, at the time `ns` since 1970;
    /// with `colour`, its level coloured where the line goes to the standard error.
    pub fn write(&self, ns: i128, colour: bool, out: &mut String) {
        self.write_as(ns, self.json, colour, out);
    }

    /// The same, as JSON or as text whatever the line was made as.
    pub fn write_as(&self, ns: i128, json: bool, colour: bool, out: &mut String) {
        let message = self.message();
        if json {
            out.push_str("{\"time\":\"");
            time(out, ns);
            out.push_str("\",\"level\":\"");
            out.push_str(["trace", "debug", "info", "warn", "error", "off"][usize::from(self.level.min(5))]);
            out.push('"');
            if let Some(category) = &self.category {
                out.push_str(",\"category\":");
                json_text(out, category);
            }
            out.push_str(",\"message\":");
            json_text(out, &message);
            out.push_str(",\"template\":");
            json_text(out, &self.template);
            let mut any = false;
            for (name, value) in self.fields() {
                out.push_str(if any { "," } else { ",\"fields\":{" });
                any = true;
                json_text(out, name);
                out.push(':');
                field_value(out, value, true);
            }
            if any {
                out.push('}');
            }
            out.push_str("}\n");
            return;
        }
        time(out, ns);
        out.push(' ');
        let level = usize::from(self.level.min(4));
        let name = ["TRACE", "DEBUG", "INFO ", "WARN ", "ERROR"][level];
        match colour && self.colour {
            true => {
                out.push_str(["\u{1b}[90m", "\u{1b}[34m", "\u{1b}[32m", "\u{1b}[33m", "\u{1b}[1;31m"][level]);
                out.push_str(name.trim_end());
                out.push_str("\u{1b}[0m");
                out.push_str(&name[name.trim_end().len()..]);
            }
            false => out.push_str(name),
        }
        out.push(' ');
        if let Some(category) = &self.category {
            escaped(out, category, false);
            out.push_str(": ");
        }
        escaped(out, &message, false);
        for item in &self.items {
            if let Item::Field { name, value } = item {
                out.push(' ');
                pair_text(out, name);
                out.push('=');
                field_value(out, value, false);
            }
        }
        out.push('\n');
    }
}

/// The line written in place of `line`, which had no room or was made inside more lines than
/// `DEPTH` (choice 4006), in its shape; `log.c` puts the same line into the ring.
pub fn left_out(line: &Made) -> Made {
    let template = "{left} line was left out";
    let mut made = Made::new(3, Some("std.log".to_string()), line.json, line.colour, template.to_string(), false);
    made.number("left", "1".to_string(), Field::Whole(1));
    made.piece(" line was left out");
    made
}

/// The line that says `count` lines were left out of an output (choice 4006).
pub fn left_many(count: i64) -> Made {
    let (template, rest) = match count {
        1 => ("{left} line was left out", " line was left out"),
        _ => ("{left} lines were left out", " lines were left out"),
    };
    let mut made = Made::new(3, Some("std.log".to_string()), false, false, template.to_string(), false);
    made.number("left", count.to_string(), Field::Whole(count));
    made.piece(rest);
    made
}

/// The line that tells a file of the log that does not take a line (choice 3010): `error` is the
/// `IoError` as it is written.
pub fn told(error: &str, json: bool) -> Made {
    let template = "the log cannot write to its file ({error}); its lines go to the standard error until it can";
    let mut made = Made::new(3, None, json, false, template.to_string(), false);
    made.piece("the log cannot write to its file (");
    made.text_value("error", error, 0);
    made.piece("); its lines go to the standard error until it can");
    made
}

fn field_value(out: &mut String, value: &Field, json: bool) {
    match value {
        Field::Whole(value) => out.push_str(&value.to_string()),
        Field::Unsigned(value) if json && *value > i64::MAX as u64 => {
            out.push('"');
            out.push_str(&value.to_string());
            out.push('"');
        }
        Field::Unsigned(value) => out.push_str(&value.to_string()),
        Field::Fraction(value) if json && !value.is_finite() => {
            out.push('"');
            out.push_str(&crate::interp::show_float(*value, crate::types::FloatTy::Double));
            out.push('"');
        }
        Field::Fraction(value) => out.push_str(&crate::interp::show_float(*value, crate::types::FloatTy::Double)),
        Field::Truth(value) => out.push_str(if *value { "true" } else { "false" }),
        Field::Text(text) if json => json_text(out, text),
        Field::Text(text) => pair_text(out, text),
    }
}

/// The time in UTC to the millisecond: `2026-11-19T20:15:03.123Z`.
fn time(out: &mut String, ns: i128) {
    let seconds = ns.div_euclid(1_000_000_000);
    let millis = ns.rem_euclid(1_000_000_000) / 1_000_000;
    let days = seconds.div_euclid(86400);
    let time = seconds.rem_euclid(86400);
    let days = days + 719468;
    let era = days.div_euclid(146097);
    let doe = days - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i128::from(month <= 2);
    out.push_str(&format!("{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{millis:03}Z", time / 3600, time / 60 % 60, time % 60));
}

/// `c` as `std`'s `UnicodeCategory.escape` writes it: `\n`, `\r` and `\t` by their letter, others
/// as `\u001b`, or `\u{e0041}` past U+FFFF.
fn escape(out: &mut String, c: char) {
    match c {
        '\n' => out.push_str("\\n"),
        '\r' => out.push_str("\\r"),
        '\t' => out.push_str("\\t"),
        c if c as u32 > 0xFFFF => out.push_str(&format!("\\u{{{:x}}}", c as u32)),
        c => out.push_str(&format!("\\u{:04x}", c as u32)),
    }
}

/// The text with a backslash and every character that is not seen or drives a terminal escaped;
/// with `quote`, a `"` too.
fn escaped(out: &mut String, text: &str, quote: bool) {
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' if quote => out.push_str("\\\""),
            c if hides(c) => escape(out, c),
            c => out.push(c),
        }
    }
}

/// A text of JSON in quotes: every character `escaped` escapes as `\u` and four digits, a pair
/// past U+FFFF.
fn json_text(out: &mut String, text: &str) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if hides(c) && c as u32 > 0xFFFF => {
                let over = c as u32 - 0x10000;
                out.push_str(&format!("\\u{:04x}\\u{:04x}", 0xD800 + (over >> 10), 0xDC00 + (over & 0x3FF)));
            }
            c if hides(c) => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

/// A name or a text value of a field in a line of text: as it is, or in quotes where it is empty or
/// holds a space, a quote, an `=` or a character `escaped` escapes (choice 3995).
fn pair_text(out: &mut String, text: &str) {
    if !text.is_empty() && !text.chars().any(|c| matches!(c, ' ' | '"' | '=' | '\\') || hides(c)) {
        out.push_str(text);
        return;
    }
    out.push('"');
    escaped(out, text, true);
    out.push('"');
}
