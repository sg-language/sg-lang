//! A program's C compiled in units beside each other, each kept until its text changes (choice 4561).
//!
//! `sg` writes a program as one text of C, which one run of the C compiler takes on one core, all
//! of it again after every edit. Here the text goes through the preprocessor, is parted into what
//! stands at its top level (`scan`), and each function and each variable gets one unit it is
//! compiled in: the functions of a file of the program in units of that file, those of a module of
//! `std` in units of that module, what is made for a type of the program (its drops, its lists) in
//! units of their own. A unit holds besides what its functions need to be compiled: the types, the
//! declarations, and the bodies of small functions of other units, which the C compiler may write
//! into their callers and makes no code of otherwise (`inline` in C11), so that a program is as quick
//! in units as in one text and hardly larger. An object is kept under the sum of its unit's text,
//! so an edit compiles the units it changed and no other.
//!
//! What a unit shows the others is hidden from the rest of the world, and its name for the linker
//! starts with `sg.`, which no name of C has: a library of C with an `f_open` of its own and a
//! function `open` of the program stay apart, as they do where all of it is `static`.
//!
//! Where a text cannot be parted, or a unit does not compile, the program is compiled in one text
//! as before (`main.rs`), which also words the errors of a program's own files of C.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

/// What an item of the top level is.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    /// A line of the preprocessor that is left: it stands in every unit.
    Pragma,
    /// A type, or the declaration of something that stands outside the program.
    Shown,
    /// The declaration of a function of the program (`static int f(int);`).
    Declared,
    Function,
    Variable,
    /// `_Static_assert`, or `asm`: what nothing names.
    Alone,
    /// A file of C of the program's own, as it is.
    File,
}

/// One item of the top level of the C.
struct Item {
    /// Where its text starts and ends.
    from: u32,
    to: u32,
    kind: Kind,
    /// The names it gives, in `Text::given`.
    given: (u32, u32),
    /// The names it uses, in `Text::used`: those of its head first, up to the second number.
    used: (u32, u32, u32),
    /// Of a function, where its body starts.
    head: u32,
    /// Its words `static` and `inline`, left out where other units see it.
    left_out: Vec<(u32, u32)>,
    /// Of a variable, where each of its declarators starts and ends, without its value.
    ends: Vec<(u32, u32)>,
    is_static: bool,
    inline: bool,
    /// It is always written into its caller, so each unit has it.
    always: bool,
    /// Its body is of no use in another unit, or may not stand there: it is never written into its
    /// caller, or it has a variable of its own that lasts.
    stays: bool,
    /// Its writer says it is hardly ever called (`cold`).
    cold: bool,
    constant: bool,
    array: bool,
    has_value: bool,
    root: bool,
    /// A line that puts something away stands in front of it, and the one that takes it back comes next.
    wrapped: bool,
    /// The names it calls in a loop that waits for nothing, in `Text::looped`, and all it calls, in `Text::called`, but for
    /// what stands where it hardly ever comes (`rarely`).
    looped: (u32, u32),
    called: (u32, u32),
    /// It goes round such a loop.
    loops: bool,
    /// Of a function, how many names its body has that stand for something done: a measure of the code it becomes, which
    /// the length of the text is not, since the C of a function of SG is full of casts.
    weight: u32,
    /// The names of places in it (`sg_loc_12`), in `Text::numbered`.
    numbered: (u32, u32),
    /// The line and the file it starts at.
    line: (u32, u32),
}

/// The text of the C after the preprocessor, and what stands in it.
struct Text {
    bytes: Vec<u8>,
    items: Vec<Item>,
    given: Vec<u32>,
    used: Vec<u32>,
    looped: Vec<u32>,
    called: Vec<u32>,
    /// Where a name of a place stands, and which it is.
    numbered: Vec<(u32, u32)>,
    /// Where each name first stands, and how long it is.
    names: Vec<(u32, u32)>,
    /// What is known of each name from how it is used.
    marks: Vec<u8>,
    /// The files the marks of lines name.
    files: Vec<String>,
    /// The items made for the program, from the first to the one after the last: what stands before them is in the same
    /// order in every program, and they are in the order they were asked for, which any edit may change.
    made: (usize, usize),
}

/// A name whose address is taken with `&`.
const ADDRESSED: u8 = 1;
/// A name of a place, a call or a sum, numbered in the order they were written.
const NUMBERED: u8 = 2;
/// A name with the place in the source of what it names, which is a const or a `static` of a block.
const MOVING: u8 = 16;
/// A name used as a whole, with neither `[`, `.` nor `(` after it: of an array or a function, its address.
const WHOLE: u8 = 4;
/// A name whose size is asked for: of an array that leaves it to its value, that is known only where the value is.
const SIZED: u8 = 8;

/// The words the parting asks for; the number of a word is its place here.
const KNOWN: &[&str] = &[
    "static", "inline", "__inline", "__inline__", "__forceinline", "extern", "typedef", "struct", "union", "enum", "const", "__const", "volatile", "__volatile__", "_Thread_local", "__thread", "_Noreturn", "register", "restrict", "__restrict",
    "__restrict__", "__extension__", "__attribute__", "__attribute", "__declspec", "_Alignas", "__asm__", "asm", "__asm", "__typeof__", "typeof", "__typeof", "_Atomic", "_BitInt", "_Static_assert", "static_assert", "__cdecl", "__stdcall",
    "__fastcall", "__vectorcall", "always_inline", "__always_inline__", "noinline", "__noinline__", "cold", "__cold__", "constructor", "destructor", "used", "main", "for", "while", "sg_go", "if",
];
const STATIC: u32 = 0;
/// `inline` in its spellings.
const INLINE: std::ops::RangeInclusive<u32> = 1..=4;
const FORCED: u32 = 4;
const EXTERN: u32 = 5;
const TYPEDEF: u32 = 6;
/// `struct`, `union` and `enum`.
const TAGS: std::ops::RangeInclusive<u32> = 7..=9;
const ENUM: u32 = 9;
const CONST: std::ops::RangeInclusive<u32> = 10..=11;
/// The words of a declaration that say nothing of what is declared: how it is kept and reached.
const KEPT: std::ops::RangeInclusive<u32> = 10..=21;
const EXTENSION: u32 = 21;
/// The words that, with the parentheses after them, are said aside.
const ASIDE: std::ops::RangeInclusive<u32> = 22..=28;
const ASM: std::ops::RangeInclusive<u32> = 26..=28;
/// The words that make a type with what stands in parentheses after them.
const OF_TYPE: std::ops::RangeInclusive<u32> = 29..=33;
const ASSERTS: std::ops::RangeInclusive<u32> = 34..=35;
/// How a function is called on Windows, which may stand before the star of a pointer to one.
const CALLED: std::ops::RangeInclusive<u32> = 36..=39;
const ALWAYS: std::ops::RangeInclusive<u32> = 40..=41;
const STAYING: std::ops::RangeInclusive<u32> = 42..=45;
const COLD: std::ops::RangeInclusive<u32> = 44..=45;
/// What the system starts or keeps by itself.
const ROOTS: std::ops::RangeInclusive<u32> = 46..=48;
const MAIN: u32 = 49;
/// What starts a loop.
const LOOPS: std::ops::RangeInclusive<u32> = 50..=51;
/// Where a function that awaits goes on: a loop that asks it has an `await` in it.
const GOES_ON: u32 = 52;
const IF: u32 = 53;

/// A quick sum of a name, for the table of the names of one text.
#[derive(Default, Clone, Copy)]
struct Quick(u64);

impl Quick {
    fn add(&mut self, word: u64) {
        self.0 = (self.0.rotate_left(5) ^ word).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
}

impl std::hash::Hasher for Quick {
    fn write(&mut self, bytes: &[u8]) {
        let mut parts = bytes.chunks_exact(8);
        for part in &mut parts {
            self.add(u64::from_le_bytes(part.try_into().expect("eight bytes")));
        }
        let mut last = [0u8; 8];
        last[..parts.remainder().len()].copy_from_slice(parts.remainder());
        self.add(u64::from_le_bytes(last));
    }
    fn write_u32(&mut self, n: u32) {
        self.add(u64::from(n));
    }
    fn write_usize(&mut self, n: usize) {
        self.add(n as u64);
    }
    fn write_u8(&mut self, n: u8) {
        self.add(u64::from(n));
    }
    fn finish(&self) -> u64 {
        self.0 ^ (self.0 >> 29)
    }
}

type Table<K, V> = HashMap<K, V, std::hash::BuildHasherDefault<Quick>>;

/// A word or a sign of the head of an item: a sign has no name (`NONE`).
#[derive(Clone, Copy)]
struct Word {
    from: u32,
    to: u32,
    name: u32,
    sign: u8,
}

const NONE: u32 = u32::MAX;

/// Whether a byte goes on a name.
fn in_name(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'$' || byte >= 0x80
}

/// Whether a name is one of a place, a call, a sum or a template, which each program numbers in the
/// order it writes them.
fn is_numbered(name: &[u8]) -> bool {
    const STARTS: [&[u8]; 6] = [b"sg_loc_", b"sg_site_", b"sg_sum_", b"sg_template_call_", b"sg_template_", b"sg_place_"];
    name.starts_with(b"sg_") && STARTS.iter().any(|start| name.strip_prefix(*start).is_some_and(|rest| !rest.is_empty() && rest.iter().all(|b| b.is_ascii_digit() || *b == b'_')))
}

/// Whether a name ends with the place in the source of what it names (`sg_k_lowest_at856783`), which
/// a letter more before that place changes: how long it is without that.
fn is_moving(name: &[u8]) -> Option<usize> {
    let digits = name.iter().rev().take_while(|b| b.is_ascii_digit()).count();
    let rest = &name[..name.len() - digits];
    (digits > 0 && rest.ends_with(b"_at")).then_some(rest.len())
}

/// Whether the number that ends `before` is written in hexadecimal, where `e` is a digit.
fn hexadecimal(before: &[u8]) -> bool {
    let from = before.iter().rposition(|b| !in_name(*b) && *b != b'.').map_or(0, |n| n + 1);
    let number = &before[from..];
    number.len() > 1 && number[0] == b'0' && matches!(number[1], b'x' | b'X') && !number.iter().any(|b| matches!(b, b'p' | b'P'))
}

/// The marks `before` writes around a file of C of the program, and where what is made for the program
/// begins, as they come out of the preprocessor.
const OWN_BEGINS: &str = "#pragma sg own begins";
const OWN_ENDS: &str = "#pragma sg own ends";
const MADE: &str = "#pragma sg made";

/// The line and the file of a mark of lines (`# 12 "x.c" 2`), where a line is one.
fn line_mark(line: &[u8]) -> Option<(u32, Option<&[u8]>)> {
    let rest = line.strip_prefix(b"#line ").or_else(|| line.strip_prefix(b"# "))?;
    let digits = rest.iter().take_while(|b| b.is_ascii_digit()).count();
    let number = std::str::from_utf8(&rest[..digits]).ok()?.parse().ok()?;
    let file = rest[digits..].strip_prefix(b" \"").and_then(|file| file.iter().rposition(|b| *b == b'"').map(|to| &file[..to]));
    Some((number, file))
}

impl Item {
    fn new(kind: Kind, from: u32, to: u32) -> Self {
        Item {
            from,
            to,
            kind,
            given: (0, 0),
            used: (0, 0, 0),
            head: to,
            left_out: Vec::new(),
            ends: Vec::new(),
            is_static: false,
            inline: false,
            always: false,
            stays: false,
            cold: false,
            constant: false,
            array: false,
            has_value: false,
            root: false,
            wrapped: false,
            looped: (0, 0),
            called: (0, 0),
            loops: false,
            weight: 0,
            numbered: (0, 0),
            line: (0, 0),
        }
    }
}

impl Text {
    fn name(&self, id: u32) -> &[u8] {
        let (from, len) = self.names[id as usize];
        &self.bytes[from as usize..(from + len) as usize]
    }
    fn given(&self, item: &Item) -> &[u32] {
        &self.given[item.given.0 as usize..item.given.1 as usize]
    }
    fn head_uses(&self, item: &Item) -> &[u32] {
        &self.used[item.used.0 as usize..item.used.1 as usize]
    }
    fn uses(&self, item: &Item) -> &[u32] {
        &self.used[item.used.0 as usize..item.used.2 as usize]
    }
    fn calls_in_loops(&self, item: &Item) -> &[u32] {
        &self.looped[item.looped.0 as usize..item.looped.1 as usize]
    }
    fn calls(&self, item: &Item) -> &[u32] {
        &self.called[item.called.0 as usize..item.called.1 as usize]
    }
}

/// A loop of the function that is read.
struct Loop {
    /// How deep in brackets it stands.
    depth: usize,
    /// How far it is read.
    at: LoopAt,
    /// It has an `await` in it: a round of it takes as long as what it waits for.
    waits: bool,
    /// What is called in it, and in no loop inside it.
    calls: Vec<u32>,
}

#[derive(PartialEq, Eq)]
enum LoopAt {
    /// What is asked in each round, in the parentheses.
    Asked,
    /// After those.
    Next,
    /// What each round does: a block, or one statement.
    Block,
    Statement,
}

/// What `scan` has read of the item it is in.
struct Reading {
    started: bool,
    from: usize,
    wrapped: bool,
    line: (u32, u32),
    /// How deep in brackets.
    depth: usize,
    /// The words of its head: all of them but those of a body and of a value.
    words: Vec<Word>,
    /// Where the body of a function starts, and how many names were used before it.
    body: Option<(usize, usize)>,
    /// The same of the first value of a variable.
    value: Option<(usize, usize)>,
    in_value: bool,
    used: usize,
    numbered: usize,
    /// The body has a `static` of its own.
    lasting: bool,
    called: usize,
    /// What its loops that wait for nothing call, and whether it has one.
    looped: Vec<u32>,
    round: bool,
    /// See `Item::weight`.
    weight: u32,
    /// The loops it is in, and whether the parentheses of one come next.
    loops: Vec<Loop>,
    loop_begins: bool,
    /// The statement it is in, or comes to at that place, that is hardly ever done: how deep in brackets it stands, and how
    /// far it is read.
    rare: Option<(usize, usize, LoopAt)>,
}

impl Reading {
    fn new() -> Self {
        Reading { started: false, from: 0, wrapped: false, line: (0, 0), depth: 0, words: Vec::new(), body: None, value: None, in_value: false, used: 0, numbered: 0, lasting: false, called: 0, looped: Vec::new(), round: false, weight: 0, loops: Vec::new(), loop_begins: false, rare: None }
    }
    /// A sign of a body is read, before which it was `depth` deep.
    fn loops_at(&mut self, sign: u8, depth: usize) {
        if let Some(last) = self.loops.last_mut().filter(|last| last.at == LoopAt::Next) {
            last.at = if sign == b'{' { LoopAt::Block } else { LoopAt::Statement };
        }
        if std::mem::take(&mut self.loop_begins) && sign == b'(' {
            self.loops.push(Loop { depth, at: LoopAt::Asked, waits: false, calls: Vec::new() });
            return;
        }
        while let Some(last) = self.loops.last_mut() {
            match (sign, &last.at) {
                (b')', LoopAt::Asked) if depth == last.depth + 1 => last.at = LoopAt::Next,
                (b'}', LoopAt::Block | LoopAt::Statement) if depth == last.depth + 1 => {
                    self.loop_ends();
                    continue;
                }
                // The end of the block a loop of one statement is in ends the loop, as `;` does.
                (b';', LoopAt::Statement) | (b'}', _) if depth <= last.depth => {
                    self.loop_ends();
                    continue;
                }
                _ => {}
            }
            return;
        }
    }
    /// The word or the sign at `at` is read, before which it was `depth` deep: whether it belongs to what is hardly ever done.
    fn rare_at(&mut self, at: usize, sign: u8, depth: usize) -> bool {
        let Some((from, stands, read)) = &mut self.rare else { return false };
        if at < *from {
            return false;
        }
        if *read == LoopAt::Next {
            *read = if sign == b'{' { LoopAt::Block } else { LoopAt::Statement };
        }
        if (sign == b'}' && depth <= *stands + 1) || (sign == b';' && *read == LoopAt::Statement && depth <= *stands) {
            self.rare = None;
        }
        true
    }
    /// The loop it is in ends: by now it is known whether that waits.
    fn loop_ends(&mut self) {
        if let Some(ended) = self.loops.pop().filter(|ended| !ended.waits) {
            self.looped.extend(ended.calls);
            self.round = true;
        }
    }
    /// Ready for the item after this one.
    fn next(&mut self, text: &Text) {
        self.words.clear();
        (self.started, self.body, self.value, self.in_value, self.lasting) = (false, None, None, false, false);
        (self.used, self.numbered, self.called) = (text.used.len(), text.numbered.len(), text.called.len());
        self.looped.clear();
        self.round = false;
        self.weight = 0;
        self.loops.clear();
        self.loop_begins = false;
        self.rare = None;
    }
}

/// Where the statement after an `if` starts whose question the C says is hardly ever answered with yes, as the runtime does
/// before a panic and a list grows before an item goes in: `after` starts with what follows the `if`.
fn rarely(after: &[u8]) -> Option<usize> {
    let asked = after.iter().position(|b| !b.is_ascii_whitespace())?;
    if !after[asked..].starts_with(b"(__builtin_expect(") {
        return None;
    }
    let mut depth = 0usize;
    for (at, byte) in after.iter().enumerate().skip(asked) {
        match byte {
            b'(' => depth += 1,
            b')' if depth == 1 => return after[..at].trim_ascii_end().ends_with(b", 0)").then_some(at + 1),
            b')' => depth -= 1,
            // A sign or a text may have a bracket in it: left alone, since none of the runtime's does.
            b'"' | b'\'' | b'{' | b';' => return None,
            _ => {}
        }
    }
    None
}

/// Parts the text of a C file that went through the preprocessor into what stands at its top level.
fn scan(source: &[u8]) -> Result<Text, String> {
    // The words asked for stand in front of the text, so that every name lies in one place.
    let mut bytes: Vec<u8> = Vec::with_capacity(source.len() + 1024);
    let mut names = Vec::with_capacity(1 << 15);
    for word in KNOWN {
        names.push((bytes.len() as u32, word.len() as u32));
        bytes.extend_from_slice(word.as_bytes());
        bytes.push(b'\n');
    }
    let start = bytes.len();
    bytes.extend_from_slice(source);
    let end = bytes.len();
    if end >= NONE as usize {
        return Err("the C is too long".to_string());
    }
    let mut text = Text { bytes: Vec::new(), items: Vec::new(), given: Vec::new(), used: Vec::with_capacity(1 << 18), looped: Vec::new(), called: Vec::new(), numbered: Vec::new(), names: Vec::new(), marks: Vec::new(), files: Vec::new(), made: (usize::MAX, usize::MAX) };
    let mut table: Table<&[u8], u32> = Table::with_capacity_and_hasher(1 << 15, Default::default());
    for (number, &(from, len)) in names.iter().enumerate() {
        table.insert(&bytes[from as usize..(from + len) as usize], number as u32);
    }
    let mut marks = vec![0u8; names.len()];
    // The item each name was last seen in.
    let mut last_in = vec![NONE; names.len()];
    let mut called_in = vec![NONE; names.len()];
    let mut files: Table<&[u8], u32> = Table::default();
    let mut reading = Reading::new();
    let mut line = (1u32, 0u32);
    let mut line_starts = true;
    // Where the file of C of the program that is read begins.
    let mut own: Option<usize> = None;
    // Where a pragma that puts something away stands, which the item after it is written with: a type
    // of the program may be packed, and moves with the lines that say so.
    let mut wrapped: Option<usize> = None;
    let mut at = start;
    while at < end {
        let byte = bytes[at];
        match byte {
            b'\n' => {
                line_starts = true;
                line.0 += 1;
                at += 1;
                continue;
            }
            b' ' | b'\t' | b'\r' | 0x0b | 0x0c => {
                at += 1;
                continue;
            }
            b'#' if line_starts => {
                let stop = bytes[at..].iter().position(|b| *b == b'\n').map_or(end, |n| at + n);
                let said = &bytes[at..stop];
                if let Some((number, file)) = line_mark(said) {
                    line.0 = number;
                    if let Some(file) = file {
                        let next = files.len() as u32;
                        line.1 = *files.entry(file).or_insert_with(|| {
                            text.files.push(String::from_utf8_lossy(file).into_owned());
                            next
                        });
                    }
                    // The mark numbers the line after it.
                    at = (stop + 1).min(end);
                } else if said.starts_with(OWN_BEGINS.as_bytes()) {
                    if reading.started || own.is_some() {
                        return Err("a file of C of the program stands inside an item".to_string());
                    }
                    (own, reading.line) = (Some(stop), line);
                    at = stop;
                } else if said.starts_with(OWN_ENDS.as_bytes()) {
                    let Some(begun) = own.take() else { return Err("the end of a file of C stands alone".to_string()) };
                    let used = (reading.used as u32, reading.used as u32, text.used.len() as u32);
                    text.items.push(Item { used, root: true, line: reading.line, ..Item::new(Kind::File, begun as u32, at as u32) });
                    reading.next(&text);
                    at = stop;
                } else if said.starts_with(MADE.as_bytes()) {
                    text.made.0 = text.items.len();
                    at = stop;
                } else {
                    let has = |word: &[u8]| said.windows(word.len()).any(|part| part == word);
                    let is_made = text.items.len() >= text.made.0;
                    if own.is_some() || reading.started {
                    } else if is_made && has(b"push") {
                        wrapped = wrapped.or(Some(at));
                    } else if let Some(last) = text.items.last_mut().filter(|last| last.wrapped && has(b"pop")) {
                        (last.to, last.wrapped) = (stop as u32, false);
                    } else {
                        text.items.push(Item { root: true, ..Item::new(Kind::Pragma, at as u32, stop as u32) });
                    }
                    at = stop;
                }
                continue;
            }
            _ => line_starts = false,
        }
        if !reading.started && own.is_none() {
            (reading.wrapped, reading.started, reading.line) = (wrapped.is_some(), true, line);
            reading.from = wrapped.take().unwrap_or(at);
        }
        // The words of a head are looked at when it ends; of a body, a value or a whole file only the names count.
        let in_head = reading.body.is_none() && own.is_none() && !reading.in_value;
        if in_name(byte) && !byte.is_ascii_digit() {
            let mut to = at + 1;
            while to < end && in_name(bytes[to]) {
                to += 1;
            }
            // The start of a string or of a letter (`L"x"`, `u8"x"`) is no name.
            if to < end && matches!(bytes[to], b'"' | b'\'') && to - at <= 2 {
                at = to;
                continue;
            }
            let next = names.len() as u32;
            let id = *table.entry(&bytes[at..to]).or_insert_with(|| {
                names.push((at as u32, (to - at) as u32));
                marks.push(match &bytes[at..to] {
                    name if is_numbered(name) => NUMBERED,
                    name if is_moving(name).is_some() => MOVING,
                    _ => 0,
                });
                last_in.push(NONE);
                called_in.push(NONE);
                next
            });
            let current = text.items.len() as u32;
            let after = bytes[to..].iter().find(|b| !b.is_ascii_whitespace());
            if last_in[id as usize] != current && id >= KNOWN.len() as u32 {
                last_in[id as usize] = current;
                text.used.push(id);
            }
            if reading.body.is_some() {
                let rare = reading.rare_at(at, 0, reading.depth);
                if id == IF && !rare {
                    reading.rare = rarely(&bytes[to..]).map(|from| (to + from, reading.depth, LoopAt::Next));
                }
                if LOOPS.contains(&id) && !rare {
                    reading.loops_at(0, reading.depth);
                    reading.loop_begins = true;
                } else if id == GOES_ON {
                    reading.loops.iter_mut().for_each(|one| one.waits = true);
                } else if let Some(last) = reading.loops.last_mut().filter(|last| last.at == LoopAt::Next) {
                    last.at = LoopAt::Statement;
                }
                let called = after == Some(&b'(');
                // The type of a cast stands alone between its parentheses.
                reading.weight += u32::from(!rare && id >= KNOWN.len() as u32 && !(bytes[at - 1] == b'(' && matches!(after, Some(b')' | b'*'))));
                // Given to another function, which may go round a loop and call it there; one that `cleanup` names is not.
                let given = !called && matches!(after, Some(b',' | b')')) && {
                    let before = bytes[start..at].trim_ascii_end();
                    before.ends_with(b",") || before.strip_suffix(b"(").is_some_and(|before| !before.ends_with(b"cleanup") && !before.ends_with(b"cleanup__"))
                };
                if (called || given) && !rare && id >= KNOWN.len() as u32 {
                    match reading.loops.last_mut() {
                        Some(last) if called => last.calls.push(id),
                        _ if given => reading.looped.push(id),
                        _ => {}
                    }
                    if std::mem::replace(&mut called_in[id as usize], current) != current {
                        text.called.push(id);
                    }
                }
            }
            let known = &mut marks[id as usize];
            if *known & (NUMBERED | MOVING) != 0 {
                text.numbered.push((at as u32, id));
            }
            if *known & (NUMBERED | ADDRESSED) == 0 {
                let before = bytes[start..at].iter().rposition(|b| !b.is_ascii_whitespace() && *b != b'(').map_or(&bytes[..0], |last| &bytes[..=start + last]);
                *known |= match before.last() {
                    // Not its own: `&count_of(p)->strong` is that of what it gives.
                    _ if after == Some(&b'(') => 0,
                    Some(b'&') if !before.ends_with(b"&&") => ADDRESSED,
                    Some(b'f') if before.ends_with(b"sizeof") => SIZED,
                    _ if matches!(after, Some(b'[' | b'.')) => 0,
                    _ => WHOLE,
                };
            }
            if in_head {
                reading.words.push(Word { from: at as u32, to: to as u32, name: id, sign: 0 });
            } else {
                reading.lasting |= id == STATIC;
            }
            at = to;
            continue;
        }
        if byte.is_ascii_digit() || (byte == b'.' && bytes.get(at + 1).is_some_and(u8::is_ascii_digit)) {
            at += 1;
            while at < end && (in_name(bytes[at]) || bytes[at] == b'.' || (matches!(bytes[at], b'+' | b'-') && matches!(bytes[at - 1], b'e' | b'E' | b'p' | b'P') && !hexadecimal(&bytes[start..at]))) {
                at += 1;
            }
            continue;
        }
        if matches!(byte, b'"' | b'\'') {
            at += 1;
            while at < end && bytes[at] != byte {
                if bytes[at] == b'\n' {
                    return Err("a string of the C does not end on its line".to_string());
                }
                at += 1 + usize::from(bytes[at] == b'\\');
            }
            at += 1;
            continue;
        }
        let sign = Word { from: at as u32, to: at as u32 + 1, name: NONE, sign: byte };
        at += 1;
        if reading.body.is_some() {
            reading.loops_at(byte, reading.depth);
            reading.rare_at(at - 1, byte, reading.depth);
        }
        match byte {
            b'(' | b'[' | b'{' => {
                if byte == b'{' && reading.depth == 0 && in_head && opens_body(&reading.words) {
                    reading.body = Some((at - 1, text.used.len()));
                } else if in_head {
                    reading.words.push(sign);
                }
                reading.depth += 1;
            }
            b')' | b']' | b'}' => {
                reading.depth = reading.depth.checked_sub(1).ok_or("a bracket of the C closes nothing")?;
                if in_head {
                    reading.words.push(sign);
                }
                if reading.depth == 0 && byte == b'}' && reading.body.is_some() {
                    let item = function(&reading, &mut text, at)?;
                    text.items.push(item);
                    reading.next(&text);
                }
            }
            b';' if reading.depth == 0 && own.is_none() => {
                if !reading.words.is_empty() {
                    let item = declaration(&reading, &mut text, at)?;
                    text.items.push(item);
                }
                reading.next(&text);
            }
            b'=' if reading.depth == 0 && in_head => {
                reading.value = reading.value.or(Some((at - 1, text.used.len())));
                reading.in_value = true;
                reading.words.push(sign);
            }
            b',' if reading.depth == 0 && reading.body.is_none() && own.is_none() => {
                reading.in_value = false;
                reading.words.push(sign);
            }
            _ if in_head => reading.words.push(sign),
            _ => {}
        }
    }
    if reading.started || own.is_some() || reading.depth != 0 {
        return Err("the C ends inside an item".to_string());
    }
    drop((table, files));
    // The files of C of the program end what is made for it, with the lines around them that quiet no more warnings.
    let last = match text.items.iter().any(|item| item.kind == Kind::File) {
        true => text.items.iter().enumerate().position(|(number, item)| number >= text.made.0 && matches!(item.kind, Kind::Pragma | Kind::File)),
        false => None,
    };
    text.made = (text.made.0.min(text.items.len()), last.unwrap_or(text.items.len()));
    (text.bytes, text.names, text.marks) = (bytes, names, marks);
    Ok(text)
}

/// A part of a head at its top level: a word, a sign, or what stands in a pair of brackets, by the places in the words.
#[derive(Clone, Copy)]
enum Part {
    Name(usize),
    Sign(usize),
    /// The bracket that opens and the place after the one that closes.
    Group(usize, usize),
}

/// The place after the bracket that closes the one at `open`.
fn closed(words: &[Word], open: usize) -> usize {
    let mut depth = 0usize;
    for (at, word) in words.iter().enumerate().skip(open) {
        match word.sign {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => {
                depth -= 1;
                if depth == 0 {
                    return at + 1;
                }
            }
            _ => {}
        }
    }
    words.len()
}

/// The parts of a head from `from` on, without what is said aside (attributes, names for the
/// assembler) and how a thing is kept.
fn parts(words: &[Word], from: usize) -> Vec<Part> {
    let mut found = Vec::with_capacity(words.len());
    let mut at = from;
    while at < words.len() {
        let word = words[at];
        let opens = words.get(at + 1).is_some_and(|next| next.sign == b'(');
        if word.name != NONE && opens && (ASIDE.contains(&word.name) || OF_TYPE.contains(&word.name)) {
            at = closed(words, at + 1);
            continue;
        }
        if matches!(word.sign, b'(' | b'[' | b'{') {
            let to = closed(words, at);
            found.push(Part::Group(at, to));
            at = to;
            continue;
        }
        if word.name == NONE {
            found.push(Part::Sign(at));
        } else if !KEPT.contains(&word.name) && !INLINE.contains(&word.name) && !matches!(word.name, STATIC | EXTERN | TYPEDEF) {
            found.push(Part::Name(at));
        }
        at += 1;
    }
    found
}

/// Whether the brace after these words opens the body of a function: they end with the parameters
/// of one after its name, and give nothing a value.
fn opens_body(words: &[Word]) -> bool {
    if words.iter().any(|word| word.name == TYPEDEF) {
        return false;
    }
    let is_group = |part: &Part| matches!(part, Part::Group(open, _) if words[*open].sign == b'(');
    match &parts(words, 0)[..] {
        [.., Part::Name(_), last] => is_group(last),
        [.., before, last] => is_group(before) && is_group(last),
        _ => false,
    }
}

/// What a declarator gives.
struct Declared {
    name: u32,
    function: bool,
    array: bool,
    /// Where it ends in the text, before what is said aside of it.
    end: u32,
}

/// What the parts of one declarator give, the first with the words of its type in front.
fn declared(words: &[Word], parts: &[Part]) -> Option<Declared> {
    let end = match parts.last()? {
        Part::Name(at) | Part::Sign(at) => words[*at].to,
        Part::Group(_, to) => words[*to - 1].to,
    };
    let sign = |part: &Part| match part {
        Part::Group(open, _) => words[*open].sign,
        _ => 0,
    };
    let first = parts.iter().position(|part| matches!(sign(part), b'(' | b'['));
    if let Some((at, Part::Group(open, close))) = first.map(|at| (at, parts[at])) {
        if words[open].sign == b'(' {
            // `(*name)(...)`, `(*name[2])(...)` and `(name)(...)`: the name stands in the parentheses.
            let inside = &words[open + 1..close - 1];
            let pointer = inside.iter().find(|word| word.name == NONE || !CALLED.contains(&word.name)).is_some_and(|word| matches!(word.sign, b'*' | b'^'));
            let called = parts.get(at + 1).is_some_and(|part| sign(part) == b'(');
            if pointer || called {
                let inner: Vec<Part> = self::parts(inside, 0).into_iter().filter(|part| !matches!(part, Part::Sign(_)) && !matches!(part, Part::Name(at) if CALLED.contains(&inside[*at].name))).collect();
                let found = declared(inside, &inner)?;
                return Some(Declared { function: found.function || !pointer, end, ..found });
            }
        }
    }
    let name = parts[..first.unwrap_or(parts.len())].iter().rev().find_map(|part| match part {
        Part::Name(at) => Some(words[*at].name),
        _ => None,
    })?;
    let after = first.map_or(0, |at| sign(&parts[at]));
    Some(Declared { name, function: after == b'(', array: after == b'[', end })
}

/// What the words of a head say of a function or a variable of the program.
fn said_of(words: &[Word], item: &mut Item) {
    let mut depth = 0usize;
    for word in words {
        match word.sign {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth = depth.saturating_sub(1),
            _ => {}
        }
        if depth == 0 && (word.name == STATIC || INLINE.contains(&word.name)) {
            item.is_static |= word.name == STATIC;
            item.inline |= word.name != STATIC;
            item.left_out.push((word.from, word.to));
        }
        if word.name == NONE {
            continue;
        }
        item.always |= word.name == FORCED || ALWAYS.contains(&word.name);
        item.stays |= STAYING.contains(&word.name);
        item.cold |= COLD.contains(&word.name);
        item.root |= ROOTS.contains(&word.name);
    }
}

/// The function that ends at `to`.
fn function(reading: &Reading, text: &mut Text, to: usize) -> Result<Item, String> {
    let words = &reading.words;
    let (body, used_before) = reading.body.unwrap_or_default();
    let mut item = Item { wrapped: reading.wrapped, ..Item::new(Kind::Function, reading.from as u32, to as u32) };
    let Some(found) = declared(words, &parts(words, 0)) else { return Err("a function of the C has no name".to_string()) };
    item.head = body as u32;
    item.given = (text.given.len() as u32, text.given.len() as u32 + 1);
    text.given.push(found.name);
    item.used = (reading.used as u32, used_before as u32, text.used.len() as u32);
    item.numbered = (reading.numbered as u32, text.numbered.len() as u32);
    item.called = (reading.called as u32, text.called.len() as u32);
    let mut looped = reading.looped.clone();
    looped.sort_unstable();
    looped.dedup();
    item.looped = (text.looped.len() as u32, (text.looped.len() + looped.len()) as u32);
    text.looped.extend(looped);
    item.loops = reading.round;
    item.weight = reading.weight;
    item.line = reading.line;
    said_of(words, &mut item);
    item.stays |= reading.lasting;
    let shown = words.iter().any(|word| word.name == EXTERN);
    if shown {
        // One of the system's headers (`extern inline`), which each unit has as it is.
        item.always = true;
    }
    item.root |= found.name == MAIN || (!item.is_static && !shown && !item.inline);
    Ok(item)
}

/// The names the types in a head give: their tags, and those of an `enum`.
fn tags(words: &[Word], given: &mut Vec<u32>) {
    for (at, word) in words.iter().enumerate() {
        if word.name == NONE || !TAGS.contains(&word.name) {
            continue;
        }
        let mut next = at + 1;
        while words.get(next).is_some_and(|word| word.name != NONE && ASIDE.contains(&word.name)) {
            next = closed(words, next + 1);
        }
        let tag = words.get(next).filter(|word| word.name != NONE).map(|word| word.name);
        next += usize::from(tag.is_some());
        if words.get(next).is_none_or(|word| word.sign != b'{') {
            continue;
        }
        given.extend(tag);
        if word.name != ENUM {
            continue;
        }
        let (mut depth, mut fresh) = (0usize, true);
        for word in &words[next + 1..closed(words, next) - 1] {
            match word.sign {
                b'(' | b'[' | b'{' => depth += 1,
                b')' | b']' | b'}' => depth = depth.saturating_sub(1),
                b',' if depth == 0 => fresh = true,
                0 if fresh => {
                    given.push(word.name);
                    fresh = false;
                }
                _ => {}
            }
        }
    }
}

/// The declaration, with or without a value, that ends at `to`.
fn declaration(reading: &Reading, text: &mut Text, to: usize) -> Result<Item, String> {
    let words = &reading.words;
    let mut item = Item { wrapped: reading.wrapped, ..Item::new(Kind::Shown, reading.from as u32, to as u32) };
    item.used = (reading.used as u32, reading.value.map_or(text.used.len(), |(_, used)| used) as u32, text.used.len() as u32);
    item.numbered = (reading.numbered as u32, text.numbered.len() as u32);
    item.line = reading.line;
    item.has_value = reading.value.is_some();
    let first = words.iter().find(|word| word.name != EXTENSION).map_or(NONE, |word| word.name);
    if first != NONE && (ASSERTS.contains(&first) || ASM.contains(&first)) {
        (item.kind, item.root) = (Kind::Alone, true);
        return Ok(item);
    }
    let given = text.given.len();
    tags(words, &mut text.given);
    // A type may be written out in front: what is declared comes after its braces.
    let all = parts(words, 0);
    let value = all.iter().position(|part| matches!(part, Part::Sign(at) if words[*at].sign == b'=')).unwrap_or(all.len());
    let braces = all[..value].iter().position(|part| matches!(part, Part::Group(open, _) if words[*open].sign == b'{'));
    let is_tag = matches!(all.first(), Some(Part::Name(at)) if TAGS.contains(&words[*at].name));
    let rest = match braces {
        Some(at) => &all[at + 1..],
        None if is_tag && all.len() <= 2 => &all[all.len()..],
        None => &all[..],
    };
    if rest.is_empty() {
        if let Some(Part::Name(at)) = all.get(1) {
            text.given.push(words[*at].name);
        }
    }
    // The declarators, each without its value.
    let mut functions = 0;
    let mut declarators: Vec<Vec<Part>> = Vec::new();
    let mut in_value = false;
    for (number, part) in rest.iter().enumerate() {
        let sign = match part {
            Part::Sign(at) => words[*at].sign,
            _ => 0,
        };
        if number == 0 || sign == b',' {
            declarators.push(Vec::new());
            in_value = false;
        }
        in_value |= sign == b'=';
        if !in_value && sign != b',' {
            declarators.last_mut().expect("the first part makes one").push(*part);
        }
    }
    for (number, declarator) in declarators.iter().enumerate() {
        let Some(found) = declared(words, declarator) else { return Err("a declaration of the C names nothing".to_string()) };
        text.given.push(found.name);
        functions += usize::from(found.function);
        item.array |= found.array;
        let start = match declarator.first() {
            Some(Part::Name(at) | Part::Sign(at) | Part::Group(at, _)) if number > 0 => words[*at].from,
            _ => item.from,
        };
        item.ends.push((start, found.end));
    }
    item.given = (given as u32, text.given.len() as u32);
    if declarators.is_empty() || words.iter().any(|word| matches!(word.name, TYPEDEF | EXTERN)) {
        return Ok(item);
    }
    said_of(words, &mut item);
    if functions == declarators.len() {
        item.kind = Kind::Declared;
        return Ok(item);
    }
    item.kind = Kind::Variable;
    // `const` counts where it is of the variable: of a pointer, the one after the star.
    let mut depth = 0usize;
    for word in words.iter().take_while(|word| word.sign != b'=') {
        match word.sign {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth = depth.saturating_sub(1),
            b'*' if depth == 0 => item.constant = false,
            0 if depth == 0 && CONST.contains(&word.name) => item.constant = true,
            _ => {}
        }
    }
    Ok(item)
}

/// How large units are and what of other units they hold (measured, see `trials/build.md`).
struct Sizes {
    /// Up to how many bytes of C a function of another unit is given with its body, where a loop calls it.
    copied: usize,
    /// The same for a unit of the program itself.
    copied_own: usize,
    /// The same where no loop does.
    tiny: usize,
    /// The same as `copied` of one whose address is used.
    inlined: usize,
    /// Up to how many a function that one other calls stands in the unit of that one.
    near: usize,
    /// The same of a function made for the program that one of its own calls: an edit changes the caller and not it.
    beside: usize,
    /// How much C of its own a unit of the program takes at least, and at most.
    own: (usize, usize),
    /// The same for the units of `std` and of the runtime, which no edit touches.
    std: (usize, usize),
}

impl Sizes {
    /// As measured; without bodies of others where the build does not optimise (`lent`), which has no use for them.
    fn measured(lent: bool) -> Self {
        let number = |name: &str, otherwise: usize| std::env::var(name).ok().and_then(|n| n.parse().ok()).unwrap_or(otherwise);
        let of = |name: &str, otherwise: usize| if lent { number(name, otherwise) } else { 0 };
        Sizes {
            copied: of("SG_UNITS_COPIED", 35),
            copied_own: of("SG_UNITS_COPIED_OWN", 400),
            tiny: of("SG_UNITS_TINY", 6),
            inlined: of("SG_UNITS_INLINED", 10),
            near: number("SG_UNITS_NEAR", 20_000),
            beside: number("SG_UNITS_BESIDE", 500),
            own: (number("SG_UNITS_OWN", 8_000), number("SG_UNITS_OWN_MOST", 60_000)),
            std: (number("SG_UNITS_STD", 200_000), number("SG_UNITS_STD_MOST", 400_000)),
        }
    }
}

/// The C as it goes to the preprocessor, and which file of SG each function comes from.
struct Before {
    text: String,
    files: Vec<String>,
    of: HashMap<String, u32>,
    /// The program has files of C of its own.
    own: bool,
}

/// The C `code` made ready for the preprocessor: without the C files of `std`, which are compiled
/// apart, and without the marks of lines unless `lines`, since a line that moves would make every
/// unit after it another; the program's own files of C stand between two marks.
fn before(code: &str, lines: bool) -> Before {
    use crate::emit_c::{MADE_BEGIN, STD_C_BEGIN, STD_C_END};
    let mut made = Before { text: String::with_capacity(code.len() / 2), files: Vec::new(), of: HashMap::new(), own: false };
    let (front, back) = match code.split_once(STD_C_BEGIN).and_then(|(front, rest)| Some((front, rest.split_once(STD_C_END)?.1))) {
        Some((front, back)) => (front, back),
        None => (code, ""),
    };
    let mut known: HashMap<&str, u32> = HashMap::new();
    let mut file: Option<u32> = None;
    for line in front.split_inclusive('\n').chain(back.split_inclusive('\n')) {
        if let Some(mark) = line.strip_prefix("#line ") {
            if let Some((_, path)) = mark.trim_end().split_once(' ') {
                let path = path.trim_matches('"');
                file = path.ends_with(".sg").then(|| {
                    *known.entry(path).or_insert_with(|| {
                        made.files.push(path.to_string());
                        made.files.len() as u32 - 1
                    })
                });
            }
            if lines {
                made.text.push_str(line);
            }
            continue;
        }
        if line == MADE_BEGIN {
            made.text.push_str(MADE);
            made.text.push('\n');
            continue;
        }
        if line.starts_with("#include \"") {
            made.own = true;
            for text in [OWN_BEGINS, "\n", line, OWN_ENDS, "\n"] {
                made.text.push_str(text);
            }
            continue;
        }
        made.text.push_str(line);
        // The head of a function starts its line and ends it with the brace of the body.
        if let Some(file) = file {
            if line.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_') && line.trim_end().ends_with('{') {
                if let Some(name) = head_name(line) {
                    made.of.insert(name.to_string(), file);
                }
            }
        }
    }
    made
}

/// The name of the function whose head a line is: the one before its parameters.
fn head_name(line: &str) -> Option<&str> {
    let mut rest = line;
    loop {
        let open = rest.find('(')?;
        let before = rest[..open].trim_end();
        let from = before.rfind(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).map_or(0, |at| at + 1);
        let name = &before[from..];
        if name != "__attribute__" {
            return (!name.is_empty()).then_some(name);
        }
        let mut depth = 0usize;
        let close = rest[open..].bytes().position(|byte| {
            depth = match byte {
                b'(' => depth + 1,
                b')' => depth - 1,
                _ => depth,
            };
            depth == 0
        })?;
        rest = &rest[open + close + 1..];
    }
}

/// What a unit has of an item.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Role {
    /// The declaration of a function or a variable that stands once.
    Seen,
    /// The body of a function of another unit, for the C compiler to write into its callers.
    Lent,
    /// All of it, as it is: here alone where it stands once, else in every unit that needs it.
    Whole,
}

/// Something a unit has.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Need {
    /// The item whose place in the text of the program it takes: of a declaration, the first that was written.
    at: u32,
    role: Role,
    item: u32,
}

/// The group of the program's own files of C, whose units start with it as no other does.
const C_FILES: &str = "c-files";

/// Which item stands in which unit.
struct Plan<'t> {
    text: &'t Text,
    /// The items that give a name: those from `gives.0[name]` to `gives.0[name + 1]` of `gives.1`.
    gives: (Vec<u32>, Vec<u32>),
    /// The unit an item stands in alone, or `NONE` for one that each unit has that needs it.
    unit: Vec<u32>,
    /// Where the declaration of an item that stands once goes: the first that was written.
    seen_at: Vec<u32>,
    /// What each unit is called, and what stands in it alone.
    units: Vec<(String, Vec<u32>)>,
    /// The names the numbered places have in the units, by the function they are in.
    renamed: Table<u32, String>,
    copied: usize,
    copied_own: usize,
    /// See `lengths_together`.
    together: Vec<u32>,
    own_units: Vec<bool>,
    tiny: usize,
    inlined: usize,
    /// The first file of C of the program: what comes after it may need it.
    first_file: usize,
    /// Each function a loop that waits for nothing calls.
    hot: Vec<bool>,
    /// How much a loop of the program's own goes through until it comes to the end of each function, by the shortest way
    /// and by the weight of all on it, or `NONE` where that is more than `copied_own`.
    ways: Vec<u32>,
    /// Each function that is reached from one of those.
    warm: Vec<bool>,
    /// Each function that is worth all the optimisation there is: one with such a loop in it, or one such a loop calls.
    quick: Vec<bool>,
    /// Which units hold those.
    quick_units: Vec<bool>,
}

/// Which names were made for a type or a function of the program, not of `std` or the runtime alone.
struct OfProgram<'t> {
    /// The types of the program, as a copy of something generic names them: `Web`, `shapes.Point`.
    types: std::collections::HashSet<String>,
    text: &'t Text,
}

impl<'t> OfProgram<'t> {
    fn new(text: &'t Text) -> Self {
        let types = (0..text.names.len() as u32).filter_map(|id| {
            let name = text.name(id);
            let mut rest = name.strip_prefix(b"S_").or_else(|| name.strip_prefix(b"E_"))?;
            rest = rest.strip_prefix(b"0").unwrap_or(rest);
            // `6shapes_Point`, of the module `shapes`, and `Stack_3cint_3e`, a copy of `Stack`.
            let mut plain = String::new();
            loop {
                let digits = rest.iter().take_while(|b| b.is_ascii_digit()).count();
                let Some(len) = std::str::from_utf8(&rest[..digits]).ok()?.parse::<usize>().ok() else { break };
                plain.push_str(std::str::from_utf8(rest.get(digits..digits + len)?).ok()?);
                plain.push('.');
                rest = rest.get(digits + len + 1..)?;
            }
            let end = rest.windows(3).position(|part| part == b"_3c").unwrap_or(rest.len());
            plain.push_str(std::str::from_utf8(&rest[..end]).ok()?);
            (!plain.starts_with("std.")).then_some(plain)
        });
        OfProgram { types: types.collect(), text }
    }

    fn has(&self, id: u32) -> bool {
        const STARTS: [&[u8]; 6] = [b"S_", b"E_", b"F_", b"J_", b"f_", b"a_"];
        let name = self.text.name(id);
        if !name.windows(4).any(|part| part == b"3std") {
            return STARTS.iter().any(|start| name.starts_with(start));
        }
        // A copy of something generic of `std`: the types it is made for stand between `_3c` and `_3e`, each sign
        // of theirs as its code in hexadecimal (`emit_c::cname`).
        let Some(mut at) = name.windows(3).position(|part| part == b"_3c") else { return false };
        let mut plain = String::new();
        while at < name.len() {
            let code = name.get(at + 1..at + 3).and_then(|code| u8::from_str_radix(std::str::from_utf8(code).ok()?, 16).ok());
            let (sign, len) = code.filter(|_| name[at] == b'_').map_or((name[at], 1), |sign| (sign, 3));
            plain.push(sign as char);
            at += len;
        }
        plain.split(|c: char| !(c.is_ascii_alphanumeric() || c == '.' || c == '_')).any(|word| self.types.contains(word))
    }
}

/// The module of `std` a name was made for: `3std_4http_Request` is of `http`.
fn module_in(name: &[u8]) -> Option<&str> {
    let at = name.windows(5).position(|part| part == b"3std_")? + 5;
    let digits = name[at..].iter().take_while(|b| b.is_ascii_digit()).count();
    let len: usize = std::str::from_utf8(&name[at..at + digits]).ok()?.parse().ok()?;
    std::str::from_utf8(name.get(at + digits..at + digits + len)?).ok()
}

impl<'t> Plan<'t> {
    fn new(text: &'t Text, before: &Before, sizes: &Sizes) -> Self {
        let count = text.items.len();
        let gives = {
            let mut starts = vec![0u32; text.names.len() + 1];
            for item in &text.items {
                for name in text.given(item) {
                    starts[*name as usize + 1] += 1;
                }
            }
            for at in 1..starts.len() {
                starts[at] += starts[at - 1];
            }
            let mut next = starts.clone();
            let mut items = vec![0u32; *starts.last().expect("one at least") as usize];
            for (number, item) in text.items.iter().enumerate() {
                for name in text.given(item) {
                    items[next[*name as usize] as usize] = number as u32;
                    next[*name as usize] += 1;
                }
            }
            (starts, items)
        };
        let mut plan = Plan { text, gives, unit: vec![NONE; count], seen_at: (0..count as u32).collect(), units: Vec::new(), renamed: Table::default(), copied: sizes.copied, copied_own: sizes.copied_own, together: Vec::new(), own_units: Vec::new(), tiny: sizes.tiny, inlined: sizes.inlined, first_file: text.items.iter().position(|item| item.kind == Kind::File).unwrap_or(usize::MAX), hot: Vec::new(), ways: Vec::new(), warm: Vec::new(), quick: Vec::new(), quick_units: Vec::new() };
        let reached = plan.reached();
        let near = std::env::var("SG_UNITS_HOT").ok().and_then(|n| n.parse().ok()).unwrap_or(150);
        plan.hot = plan.ways(|number| reached[number], near).into_iter().map(|way| way != NONE).collect();
        let of_file: Vec<bool> = text.items.iter().map(|item| item.kind == Kind::Function && text.given(item).first().is_some_and(|name| before.of.get(&*String::from_utf8_lossy(text.name(*name))).is_some_and(|file| !before.files[*file as usize].starts_with("<built-in>")))).collect();
        plan.ways = plan.ways(|number| reached[number] && of_file[number], sizes.copied_own as u32);
        plan.warm = plan.warm();
        plan.quick = if sizes.copied_own > 0 { plan.quick() } else { vec![false; count] };
        // What stands once. A constant whose address nothing takes is known in each unit.
        let once: Vec<bool> = text
            .items
            .iter()
            .enumerate()
            .map(|(number, item)| {
                reached[number]
                    && match item.kind {
                        Kind::Function => !item.always || item.root,
                        Kind::File | Kind::Alone => true,
                        Kind::Variable if plan.is_early(number as u32) => false,
                        Kind::Variable => {
                            let marks = text.given(item).iter().fold(0, |marks, name| marks | text.marks[*name as usize]);
                            let whole = marks & (ADDRESSED | NUMBERED) != 0 || (item.array && marks & WHOLE != 0);
                            !item.constant || (marks & SIZED == 0 && (whole || (item.to - item.from) as usize > 2000))
                        }
                        _ => false,
                    }
            })
            .collect();
        for (number, item) in text.items.iter().enumerate() {
            if once[number] && matches!(item.kind, Kind::Function | Kind::Variable) {
                let name = text.given(item)[0];
                plan.seen_at[number] = plan.givers(name).iter().copied().find(|other| matches!(text.items[*other as usize].kind, Kind::Declared) || plan.is_early(*other)).map_or(number as u32, |first| first.min(number as u32));
            }
        }
        plan.rename(&once);
        plan.part(&once, before, sizes);
        plan
    }

    fn givers(&self, name: u32) -> &[u32] {
        &self.gives.1[self.gives.0[name as usize] as usize..self.gives.0[name as usize + 1] as usize]
    }

    /// Whether an item is a variable without its value, which another item gives.
    fn is_early(&self, number: u32) -> bool {
        let item = &self.text.items[number as usize];
        item.kind == Kind::Variable && !item.has_value && item.is_static && self.givers(self.text.given(item)[0]).iter().any(|other| *other != number && self.text.items[*other as usize].has_value)
    }

    /// What the program reaches from where it starts.
    fn reached(&self) -> Vec<bool> {
        let mut reached = vec![false; self.text.items.len()];
        let mut left: Vec<u32> = (0..self.text.items.len() as u32).filter(|number| self.text.items[*number as usize].root).collect();
        for number in &left {
            reached[*number as usize] = true;
        }
        while let Some(number) = left.pop() {
            let item = &self.text.items[number as usize];
            for name in self.text.uses(item).iter().chain(self.text.given(item)) {
                for other in self.givers(*name) {
                    if !std::mem::replace(&mut reached[*other as usize], true) {
                        left.push(*other);
                    }
                }
            }
        }
        reached
    }

    /// How much a round of a loop that waits for nothing goes through until it comes to the end of each function: the weight of
    /// all on the shortest way there, itself with it. `NONE` for one that is further than `most` and is not called by the loop itself.
    fn ways(&self, reached: impl Fn(usize) -> bool, most: u32) -> Vec<u32> {
        use std::cmp::Reverse;
        let text = self.text;
        let weight = |number: u32| text.items[number as usize].weight;
        let called = |names: &[u32]| names.iter().flat_map(|name| self.givers(*name)).copied().filter(|other| text.items[*other as usize].kind == Kind::Function && !text.items[*other as usize].cold).collect::<Vec<u32>>();
        let mut ways = vec![NONE; text.items.len()];
        let mut left = std::collections::BinaryHeap::new();
        for (_, item) in text.items.iter().enumerate().filter(|(number, _)| reached(*number)) {
            left.extend(called(text.calls_in_loops(item)).into_iter().map(|other| Reverse((weight(other), other))));
        }
        // The nearest first, so that each is looked at once.
        while let Some(Reverse((way, number))) = left.pop() {
            if ways[number as usize] == NONE {
                ways[number as usize] = way;
                left.extend(called(text.calls(&text.items[number as usize])).into_iter().map(|other| Reverse((way.saturating_add(weight(other)), other))).filter(|Reverse((way, _))| *way <= most));
            }
        }
        ways
    }

    /// The functions reached from those.
    fn warm(&self) -> Vec<bool> {
        let text = self.text;
        let mut warm = self.hot.clone();
        let mut left: Vec<usize> = (0..warm.len()).filter(|number| warm[*number]).collect();
        while let Some(number) = left.pop() {
            for other in text.uses(&text.items[number]).iter().flat_map(|name| self.givers(*name)) {
                let other = *other as usize;
                if text.items[other].kind == Kind::Function && !text.items[other].cold && !std::mem::replace(&mut warm[other], true) {
                    left.push(other);
                }
            }
        }
        warm
    }

    /// Whether a function stands by itself: it goes round a loop of its own and no loop leads to it, so that writing it
    /// into its caller wins nothing, and what it keeps in registers is kept in memory where the caller is a large one.
    fn is_apart(&self, number: usize) -> bool {
        let item = &self.text.items[number];
        item.kind == Kind::Function && item.loops && !self.warm[number]
    }

    /// The functions worth all the optimisation there is: one that goes round a loop of its own, that a loop calls, or that
    /// calls itself.
    fn quick(&self) -> Vec<bool> {
        let text = self.text;
        let quick = |number: usize, item: &Item| self.hot[number] || item.loops || text.given(item).iter().any(|name| text.calls(item).contains(name));
        text.items.iter().enumerate().map(|(number, item)| item.kind == Kind::Function && quick(number, item)).collect()
    }

    /// Names each place by the function it is in and its turn there, so that one more place in a
    /// function leaves the text of the others as it was.
    fn rename(&mut self, once: &[bool]) {
        let text = self.text;
        for (number, item) in text.items.iter().enumerate() {
            let owns = matches!(item.kind, Kind::Function | Kind::Variable) && (once[number] || item.kind == Kind::Function) && item.numbered.0 != item.numbered.1;
            let Some(&owner) = text.given(item).first().filter(|name| owns && text.marks[**name as usize] & (NUMBERED | MOVING) == 0) else { continue };
            let mut turn = 0;
            let mut left = vec![number as u32];
            while let Some(number) = left.pop() {
                let (from, to) = text.items[number as usize].numbered;
                for (_, id) in &text.numbered[from as usize..to as usize] {
                    if self.renamed.contains_key(id) {
                        continue;
                    }
                    let name = text.name(*id);
                    let what = is_moving(name).map_or("sgp".into(), |len| String::from_utf8_lossy(&name[..len]));
                    self.renamed.insert(*id, format!("{what}_{turn}_{}", String::from_utf8_lossy(text.name(owner))));
                    turn += 1;
                    left.extend(self.givers(*id));
                }
            }
        }
    }

    /// Gives each item that stands once its unit.
    fn part(&mut self, once: &[bool], before: &Before, sizes: &Sizes) {
        let text = self.text;
        let number_of = |at: usize| at as u32;
        let of_program = OfProgram::new(text);
        let program: Vec<bool> = (0..text.names.len() as u32).map(|id| of_program.has(id)).collect();
        // What an edit of the program may change does not stand among what none does.
        let mine: Vec<bool> = text.items.iter().map(|item| text.given(item).iter().chain(text.uses(item)).any(|name| program[*name as usize])).collect();
        let first_file = self.first_file;
        // Who names each function that stands once: one other alone, or more.
        let mut caller = vec![NONE; text.items.len()];
        const MANY: u32 = NONE - 1;
        for (number, item) in text.items.iter().enumerate() {
            if !(once[number] || (item.kind == Kind::Function && item.always)) {
                continue;
            }
            for name in text.uses(item) {
                for other in self.givers(*name) {
                    let (other, by) = (*other as usize, number_of(number));
                    if once[other] && other != number {
                        caller[other] = if caller[other] == NONE || caller[other] == by { by } else { MANY };
                    }
                }
            }
        }
        // The functions the program itself has, which an edit changes, beside what is made for them.
        let of_file: Vec<bool> = text.items.iter().map(|item| item.kind == Kind::Function && text.given(item).first().is_some_and(|name| before.of.get(&*String::from_utf8_lossy(text.name(*name))).is_some_and(|file| !before.files[*file as usize].starts_with("<built-in>")))).collect();
        // The group of each: the file it comes from, the module, or what it is made for.
        let mut groups: std::collections::BTreeMap<(bool, String, bool), Vec<u32>> = std::collections::BTreeMap::new();
        let mut follows: Vec<Vec<u32>> = vec![Vec::new(); text.items.len()];
        for (number, item) in text.items.iter().enumerate().filter(|(number, _)| once[*number]) {
            let size = (item.to - item.from) as usize;
            let by = caller[number];
            // A function one other calls stands beside it, where the C compiler writes it into its caller.
            if item.kind == Kind::Function && !item.root && size <= sizes.near && by < MANY && once[by as usize] && text.items[by as usize].kind == Kind::Function && number < first_file && (by as usize) < first_file && (mine[by as usize] || !mine[number]) && !self.is_apart(number) && (self.quick[by as usize] || !self.quick[number]) && (of_file[number] == of_file[by as usize] || (!of_file[number] && (self.hot[number] || size <= sizes.beside))) {
                follows[by as usize].push(number_of(number));
                continue;
            }
            let (own, name) = self.group(number, before, mine[number], first_file);
            // The program's own C is one text, compiled as its writer expects of a release build.
            let quick = self.quick[number] || name == C_FILES;
            groups.entry((own, name, quick)).or_default().push(number_of(number));
        }
        // Two that only call each other lead from no group: they stand with what is made for the program.
        let mut placed = vec![false; text.items.len()];
        // What stands beside `head`, and those that would but for how long it is all together by then.
        let long = |number: u32| (text.items[number as usize].to - text.items[number as usize].from) as usize;
        let mut cluster = |head: u32, most: usize, follows: &mut Vec<Vec<u32>>, apart: &mut Vec<u32>| -> Vec<u32> {
            let mut all = Vec::new();
            let mut left = std::collections::VecDeque::from([head]);
            let mut size = 0;
            while let Some(number) = left.pop_front() {
                if placed[number as usize] {
                    continue;
                }
                if size > 0 && size + long(number) > most {
                    apart.push(number);
                    continue;
                }
                placed[number as usize] = true;
                size += long(number);
                all.push(number);
                left.extend(std::mem::take(&mut follows[number as usize]));
            }
            all
        };
        let mut units: Vec<(String, Vec<u32>, bool)> = Vec::new();
        // What is made for the program stands in the order it was asked for, which an edit changes: by name instead.
        let renamed = &self.renamed;
        let name_of = |number: u32| -> &[u8] { text.given(&text.items[number as usize]).first().map_or(b"", |name| renamed.get(name).map_or(text.name(*name), |renamed| renamed.as_bytes())) };
        let turn = |number: &u32| match (text.made.0..text.made.1).contains(&(*number as usize)) {
            true => (text.made.0 as u32, name_of(*number)),
            false => (*number, &b""[..]),
        };
        follows.iter_mut().for_each(|beside| beside.sort_by_key(&turn));
        for ((own, name, quick), mut members) in groups {
            members.sort_by_key(&turn);
            let (least, most) = match own {
                // What the program's own C gives is declared there alone.
                true if name == C_FILES => (usize::MAX, usize::MAX),
                true => sizes.own,
                false => sizes.std,
            };
            let mut unit: Vec<u32> = Vec::new();
            let (mut size, mut count) = (0, 0);
            let mut members: std::collections::VecDeque<u32> = members.into();
            while let Some(head) = members.pop_front() {
                let mut apart = Vec::new();
                let cluster = cluster(head, least, &mut follows, &mut apart);
                apart.into_iter().rev().for_each(|number| members.push_front(number));
                if cluster.is_empty() {
                    continue;
                }
                let adds: usize = cluster.iter().map(|number| (text.items[*number as usize].to - text.items[*number as usize].from) as usize).sum();
                // Where a unit ends is told by the name after it, so that a function more moves no other end.
                let mut sum = Quick::default();
                std::hash::Hasher::write(&mut sum, name_of(head));
                if !unit.is_empty() && (size + adds > most || (size >= least && std::hash::Hasher::finish(&sum) % 4 == 0)) {
                    units.push((format!("{name}{}.{count}", if quick { "-quick" } else { "" }), std::mem::take(&mut unit), quick));
                    (size, count) = (0, count + 1);
                }
                size += adds;
                unit.extend(cluster);
            }
            units.push((format!("{name}{}.{count}", if quick { "-quick" } else { "" }), unit, quick));
        }
        let left: Vec<u32> = (0..text.items.len()).filter(|number| once[*number] && !placed[*number]).map(number_of).collect();
        if !left.is_empty() {
            units.push(("rest".to_string(), left, true));
        }
        units.retain(|(_, members, _)| !members.is_empty());
        self.quick_units = units.iter().map(|(_, _, quick)| *quick).collect();
        self.own_units = units.iter().map(|(name, _, _)| name.starts_with("own-")).collect();
        let mut units: Vec<(String, Vec<u32>)> = units.into_iter().map(|(name, members, _)| (name, members)).collect();
        for (number, (_, members)) in units.iter_mut().enumerate() {
            members.sort_unstable();
            for member in members {
                self.unit[*member as usize] = number as u32;
            }
        }
        self.units = units;
        self.together = self.lengths_together();
    }

    /// The group of an item that stands once, and whether an edit of the program may change it.
    fn group(&self, number: usize, before: &Before, mine: bool, first_file: usize) -> (bool, String) {
        let text = self.text;
        let item = &text.items[number];
        if number >= first_file && first_file != usize::MAX {
            return (true, C_FILES.to_string());
        }
        let Some(&name) = text.given(item).first() else { return (true, "alone".to_string()) };
        if text.marks[name as usize] & NUMBERED != 0 {
            return (true, "places".to_string());
        }
        let shown = String::from_utf8_lossy(text.name(name));
        let file = before.of.get(&*shown).map(|file| before.files[*file as usize].as_str());
        match file {
            Some(file) if !file.starts_with("<built-in>") => (true, format!("own-{}", file.rsplit(['/', '\\']).next().unwrap_or(file))),
            _ if mine => (true, format!("made-{}", if file.is_some() { module_in(text.name(name)).unwrap_or("std") } else { "glue" })),
            Some(file) => (false, format!("std-{}", file.trim_start_matches("<built-in>").trim_start_matches(['/', '\\']).trim_start_matches("std").trim_start_matches(['/', '\\']).split(['/', '\\', '.']).next().unwrap_or("std"))),
            None => match module_in(text.name(name)) {
                Some(module) => (false, format!("std-{module}")),
                None if shown.contains("3std") => (false, "std-glue".to_string()),
                // What the types of the language need (`List<int>`), which the next edit may ask for one more of.
                None if number >= text.made.0 => (true, "made-glue".to_string()),
                None => (false, "runtime".to_string()),
            },
        }
    }

    /// Whether other units have the body of a function that stands once.
    fn lent(&self, number: u32, most: usize) -> bool {
        let item = &self.text.items[number as usize];
        (number as usize) < self.first_file && item.kind == Kind::Function && item.is_static && !item.stays && !item.root && item.weight as usize <= most
    }

    /// Whether the address of a function is used: it is the same in every unit, so none has a function of its own of it.
    fn has_address(&self, number: u32) -> bool {
        self.text.given(&self.text.items[number as usize]).iter().any(|name| self.text.marks[*name as usize] & (ADDRESSED | WHOLE) != 0)
    }

    /// The functions of other units a unit has a `static` copy of.
    fn copies_in(&self, needs: &[Need]) -> std::collections::HashSet<u32> {
        needs.iter().filter(|need| need.role == Role::Lent && !self.has_address(need.item)).map(|need| need.item).collect()
    }

    /// How long the body of each function is with those its writer means to be written into it (`inline`), and into these:
    /// lent without them it would call them, which is slower than one call of it where it stands.
    fn lengths_together(&self) -> Vec<u32> {
        const ASKED: u32 = u32::MAX;
        fn of(plan: &Plan, number: usize, known: &mut [u32]) -> u32 {
            let item = &plan.text.items[number];
            if item.kind != Kind::Function || known[number] == ASKED {
                return 0;
            }
            if known[number] == 0 {
                known[number] = ASKED;
                let mut length = item.weight.max(1);
                for name in plan.text.calls(item) {
                    for other in plan.givers(*name) {
                        if plan.unit[*other as usize] != NONE && plan.text.items[*other as usize].inline {
                            length = length.saturating_add(of(plan, *other as usize, known)).min(ASKED - 1);
                        }
                    }
                }
                known[number] = length;
            }
            known[number]
        }
        let mut known = vec![0; self.text.items.len()];
        for number in 0..known.len() {
            of(self, number, &mut known);
        }
        known
    }

    /// The functions of other units whose bodies `unit` has: those its loops call, and those these call, as long as all that
    /// is on the way from the loop is not more than a limit, since only then may all of it be written into the loop. A loop
    /// of the program's own has a wide one; from any other the way is counted from the unit on.
    fn wanted(&self, unit: u32) -> std::collections::HashSet<u32> {
        let text = self.text;
        // How much more may be on the way from each: the most by any way that leads to it.
        let mut found: HashMap<u32, usize> = HashMap::new();
        let mut left: std::collections::VecDeque<(u32, bool, usize)> = std::collections::VecDeque::new();
        for number in &self.units[unit as usize].1 {
            let (at, own) = (*number as usize, self.own_units[unit as usize]);
            if !text.calls_in_loops(&text.items[at]).is_empty() {
                left.push_back((*number, false, if own { self.copied_own } else { self.copied }));
            }
            if self.ways[at] != NONE {
                left.push_back((*number, true, self.copied_own.saturating_sub(self.ways[at] as usize)));
            }
            if self.hot[at] {
                left.push_back((*number, true, self.copied));
            }
        }
        while let Some((number, hot, most)) = left.pop_front() {
            let item = &text.items[number as usize];
            for name in if hot { text.calls(item) } else { text.calls_in_loops(item) } {
                for other in self.givers(*name) {
                    let next = &text.items[*other as usize];
                    // What stands in the unit itself was begun with.
                    if next.kind != Kind::Function || self.unit[*other as usize] == unit {
                        continue;
                    }
                    let everywhere = self.unit[*other as usize] == NONE;
                    // The small functions one that is lent goes on with were counted with it.
                    let counted = everywhere || (next.inline && self.unit[number as usize] != unit && self.unit[number as usize] != NONE);
                    let weight = if counted { 0 } else { self.together[*other as usize] as usize };
                    if weight > most || (!everywhere && !self.lent(*other, if self.has_address(*other) { self.inlined } else { usize::MAX })) {
                        continue;
                    }
                    let after = most - weight;
                    match found.entry(*other) {
                        std::collections::hash_map::Entry::Occupied(known) if *known.get() >= after => continue,
                        std::collections::hash_map::Entry::Occupied(mut known) => _ = known.insert(after),
                        std::collections::hash_map::Entry::Vacant(new) => _ = new.insert(after),
                    }
                    left.push_back((*other, true, after));
                }
            }
        }
        found.into_keys().filter(|number| self.unit[*number as usize] != NONE).collect()
    }

    /// What a unit holds, in the order it is written in. `seen`: which items were looked at, by the
    /// number of the unit after next.
    fn needs(&self, unit: u32, seen: &mut Vec<u32>) -> Vec<Need> {
        let text = self.text;
        seen.resize(text.items.len(), NONE);
        let mut needs: Vec<Need> = Vec::new();
        let mut left: Vec<(u32, Role)> = Vec::new();
        let wanted = self.wanted(unit);
        for number in &self.units[unit as usize].1 {
            seen[*number as usize] = unit;
            left.push((*number, Role::Whole));
        }
        while let Some((number, role)) = left.pop() {
            let item = &text.items[number as usize];
            let once = self.unit[number as usize] != NONE;
            if once && matches!(item.kind, Kind::Function | Kind::Variable) {
                // The declaration goes where the first was, the body where it stands.
                if item.kind == Kind::Function || role == Role::Seen || self.seen_at[number as usize] != number {
                    needs.push(Need { at: self.seen_at[number as usize], role: Role::Seen, item: number });
                }
            }
            if role != Role::Seen {
                needs.push(Need { at: number, role, item: number });
            }
            let own = if role == Role::Seen { text.head_uses(item) } else { text.uses(item) };
            let first = &text.items[self.seen_at[number as usize] as usize];
            for name in own.iter().chain(text.uses(first)) {
                for other in self.givers(*name) {
                    if seen[*other as usize] == unit {
                        continue;
                    }
                    let next = &text.items[*other as usize];
                    // The first declarations of what stands once are written anew.
                    if matches!(next.kind, Kind::Declared) || self.is_early(*other) {
                        let stands = self.givers(*name).iter().any(|other| self.unit[*other as usize] != NONE);
                        if stands {
                            continue;
                        }
                    }
                    seen[*other as usize] = unit;
                    left.push((*other, match self.unit[*other as usize] {
                        NONE => Role::Whole,
                        _ if wanted.contains(other) || (self.lent(*other, self.tiny) && !self.has_address(*other)) => Role::Lent,
                        _ => Role::Seen,
                    }));
                }
            }
        }
        let (from, to) = text.made;
        for (number, _) in text.items.iter().enumerate().filter(|(number, item)| item.kind == Kind::Pragma && !(from..to).contains(number)) {
            needs.push(Need { at: number as u32, role: Role::Whole, item: number as u32 });
        }
        needs.sort_unstable();
        let made = needs.partition_point(|need| (need.at as usize) < from)..needs.partition_point(|need| (need.at as usize) < to);
        let ordered = self.ordered(&needs[made.clone()]);
        needs.splice(made, ordered);
        needs
    }

    /// What a unit has of what is made for the program, in an order that comes from these items alone: the types, and then the
    /// functions and the variables, by their names, each after what it needs. In the text of the program they stand in the order they
    /// were asked for, and one line of it could move those of every file.
    fn ordered(&self, needs: &[Need]) -> Vec<Need> {
        let text = self.text;
        let is_body = |need: &Need| need.role != Role::Seen && text.items[need.item as usize].kind == Kind::Function;
        let mut gives: Table<u32, Vec<u32>> = Table::default();
        for (number, need) in needs.iter().enumerate() {
            for name in text.given(&text.items[need.item as usize]) {
                gives.entry(*name).or_default().push(number as u32);
            }
        }
        // What stands before `needs[number]` in the text and gives what it uses.
        let before = |number: u32, found: &mut Vec<u32>| {
            let need = &needs[number as usize];
            let at = &text.items[need.at as usize];
            let uses = if need.role == Role::Seen && at.kind == Kind::Function { text.head_uses(at) } else { text.uses(at) };
            for name in uses {
                let Some(givers) = gives.get(name) else { continue };
                // A body comes in its own turn where its declaration is there.
                let declared = givers.iter().any(|giver| *giver < number && !is_body(&needs[*giver as usize]));
                found.extend(givers.iter().filter(|giver| **giver < number && !(declared && is_body(&needs[**giver as usize]))));
            }
        };
        let name_of = |need: &Need| -> &[u8] {
            let Some(name) = text.given(&text.items[need.item as usize]).first() else { return b"" };
            self.renamed.get(name).map_or(text.name(*name), |renamed| renamed.as_bytes())
        };
        let mut turns: Vec<u32> = (0..needs.len() as u32).collect();
        turns.sort_by_key(|number| {
            let need = &needs[*number as usize];
            // The types first: a function may reach into one it names nowhere, behind a pointer another type has.
            let part = match text.items[need.item as usize].kind {
                Kind::Shown => 0,
                Kind::Function | Kind::Variable if need.role != Role::Seen => 1,
                _ => 2,
            };
            (part, name_of(need), need.role, *number)
        });
        let mut ordered = Vec::with_capacity(needs.len());
        let mut met = vec![false; needs.len()];
        let mut found: Vec<u32> = Vec::new();
        // What is being placed, and up to where what it needs has been looked at in `found`.
        let mut open: Vec<(u32, usize)> = Vec::new();
        for turn in turns {
            if std::mem::replace(&mut met[turn as usize], true) {
                continue;
            }
            open.push((turn, found.len()));
            before(turn, &mut found);
            while let Some((number, from)) = open.last().copied() {
                match found.len() > from {
                    true => {
                        let next = found.pop().expect("one is left");
                        if !std::mem::replace(&mut met[next as usize], true) {
                            open.push((next, found.len()));
                            before(next, &mut found);
                        }
                    }
                    false => {
                        ordered.push(needs[number as usize]);
                        open.pop();
                    }
                }
            }
        }
        ordered
    }

    /// The text of a unit. `shared`: which items more than one unit names.
    fn write(&self, needs: &[Need], shared: &[AtomicBool], lines: bool) -> Vec<u8> {
        let text = self.text;
        let mut out: Vec<u8> = Vec::with_capacity(1 << 18);
        // The pragmas that put something away and take it back, with nothing between them, are left out: the headers of
        // the instructions of a processor have dozens.
        let mut away: Vec<(usize, usize)> = Vec::new();
        let mut written = 0usize;
        let copies = self.copies_in(needs);
        for Need { role, item: number, .. } in needs {
            let item = &text.items[*number as usize];
            let once = self.unit[*number as usize] != NONE;
            let shared = once && shared[*number as usize].load(Ordering::Relaxed);
            if item.kind == Kind::Pragma {
                let said = &text.bytes[item.from as usize..item.to as usize];
                let has = |word: &[u8]| said.windows(word.len()).any(|part| part == word);
                if has(b"push") {
                    away.push((out.len(), written));
                }
                out.extend_from_slice(said);
                out.push(b'\n');
                if has(b"pop") {
                    if let Some((_, _)) = away.last().filter(|(_, before)| *before == written) {
                        out.truncate(away.pop().expect("looked at").0);
                    } else {
                        away.pop();
                    }
                }
                continue;
            }
            written += 1;
            if lines && *role != Role::Seen && matches!(item.kind, Kind::Function | Kind::File) {
                if let Some(file) = text.files.get(item.line.1 as usize) {
                    out.extend_from_slice(format!("# {} \"{file}\"\n", item.line.0).as_bytes());
                }
            }
            match (item.kind, role) {
                (Kind::Function | Kind::Variable, Role::Seen) => self.declare(*number, shared && !copies.contains(number), &mut out),
                // To be written into its callers, and no code of its own (what C99 calls `inline` GCC calls this).
                (Kind::Function, Role::Lent) if self.has_address(*number) => {
                    out.extend_from_slice(b"extern __inline__ __attribute__((gnu_inline)) ");
                    self.put(item, item.from, item.to, true, &mut out);
                }
                (Kind::Function, Role::Whole) if shared && item.is_static => {
                    // Its code stands here for all units, whatever `inline` asks for.
                    if item.inline {
                        out.extend_from_slice(b"extern __inline__ ");
                    }
                    self.put(item, item.from, item.to, true, &mut out);
                }
                (Kind::Variable, Role::Whole) if shared && item.is_static => {
                    out.extend_from_slice(HIDDEN);
                    let mut from = item.from;
                    for (number, (_, end)) in item.ends.iter().enumerate() {
                        self.put(item, from, *end, true, &mut out);
                        self.label(text.given[item.given.1 as usize - item.ends.len() + number], &mut out);
                        from = *end;
                    }
                    self.put(item, from, item.to, true, &mut out);
                }
                _ => self.put(item, item.from, item.to, false, &mut out),
            }
            out.push(b'\n');
        }
        out
    }

    /// The declaration of a function or a variable that stands once, as it was first written, since
    /// what comes later may not be known there: hidden and under a name for the linker that no C
    /// has for the units that share it, `static` where one unit has it alone.
    fn declare(&self, number: u32, shared: bool, out: &mut Vec<u8>) {
        let text = self.text;
        let item = &text.items[number as usize];
        let first = &text.items[self.seen_at[number as usize] as usize];
        let hidden = shared && item.is_static;
        if hidden {
            out.extend_from_slice(HIDDEN);
        }
        if first.kind == Kind::Function {
            self.put(first, first.from, first.head, hidden, out);
            if hidden {
                self.label(text.given(first)[0], out);
            }
            out.push(b';');
            return;
        }
        if shared && first.kind == Kind::Variable {
            out.extend_from_slice(b"extern ");
        }
        for (number, (from, to)) in first.ends.iter().enumerate() {
            if number > 0 {
                out.push(b',');
            }
            self.put(first, *from, *to, shared, out);
            if hidden {
                self.label(text.given[first.given.1 as usize - first.ends.len() + number], out);
            }
        }
        // What is said aside of a function after its parameters (`noreturn`).
        if let (Kind::Declared, [(_, end)]) = (first.kind, &first.ends[..]) {
            self.put(first, *end, first.to - 1, shared, out);
        }
        out.push(b';');
    }

    /// The name of something shared for the linker.
    fn label(&self, name: u32, out: &mut Vec<u8>) {
        out.extend_from_slice(b" __asm__(\"sg.");
        match self.renamed.get(&name) {
            Some(renamed) => out.extend_from_slice(renamed.as_bytes()),
            None => out.extend_from_slice(self.text.name(name)),
        }
        out.extend_from_slice(b"\") ");
    }

    /// The text of an item from `from` to `to`, its places under their names in the units; `bare`: without
    /// `static` and `inline`.
    fn put(&self, item: &Item, from: u32, to: u32, bare: bool, out: &mut Vec<u8>) {
        let bytes = &self.text.bytes;
        let mut at = from as usize;
        let mut names = self.text.numbered[item.numbered.0 as usize..item.numbered.1 as usize].iter().filter(|(place, _)| *place >= from && *place < to).peekable();
        let mut words = item.left_out.iter().filter(|(place, _)| bare && *place >= from && *place < to).peekable();
        loop {
            let name = names.peek().map_or(NONE, |(place, _)| *place);
            let word = words.peek().map_or(NONE, |(place, _)| *place);
            if name == NONE && word == NONE {
                break;
            }
            if word < name {
                let (start, end) = words.next().expect("looked at");
                out.extend_from_slice(&bytes[at..*start as usize]);
                at = *end as usize;
            } else {
                let (start, id) = names.next().expect("looked at");
                out.extend_from_slice(&bytes[at..*start as usize]);
                match self.renamed.get(id) {
                    Some(renamed) => out.extend_from_slice(renamed.as_bytes()),
                    None => out.extend_from_slice(self.text.name(*id)),
                }
                at = (*start + self.text.names[*id as usize].1) as usize;
            }
        }
        out.extend_from_slice(&bytes[at..to as usize]);
    }
}

const HIDDEN: &[u8] = b"__attribute__((visibility(\"hidden\"))) ";

/// A unit as it goes to the C compiler.
struct Unit {
    name: String,
    text: Vec<u8>,
    /// Worth all the optimisation there is (`Plan::quick`).
    quick: bool,
}

/// The units of a C file that went through the preprocessor.
fn units(source: &[u8], before: &Before, sizes: &Sizes, lines: bool, threads: usize) -> Result<Vec<Unit>, String> {
    let text = scan(source)?;
    let plan = Plan::new(&text, before, sizes);
    let count = plan.units.len();
    // What stands by itself is seen by another unit wherever it is called, and called so by its own: the text of its unit
    // does not change with who calls it.
    let shared: Vec<AtomicBool> = (0..text.items.len()).map(|number| AtomicBool::new(plan.unit[number] != NONE && plan.is_apart(number) && text.items[number].is_static && !text.items[number].root)).collect();
    let needs: Vec<Vec<Need>> = beside(threads, count, Vec::new, |seen: &mut Vec<u32>, unit| {
        let needs = plan.needs(unit as u32, seen);
        let copies = plan.copies_in(&needs);
        for need in needs.iter().filter(|need| need.role == Role::Seen && plan.unit[need.item as usize] != unit as u32 && !copies.contains(&need.item)) {
            shared[need.item as usize].store(true, Ordering::Relaxed);
        }
        needs
    });
    let texts = beside(threads, count, || (), |(), unit| plan.write(&needs[unit], &shared, lines));
    Ok(plan.units.iter().zip(texts).zip(&plan.quick_units).map(|(((name, _), text), quick)| Unit { name: name.clone(), text, quick: *quick }).collect())
}

/// What a build in units came to: what is linked in place of the C file, and what the C compiler
/// said of the program's own files of C.
pub struct Built {
    objects: Vec<PathBuf>,
    pub said: Vec<u8>,
    /// Some units have bodies of functions of others, which may then stand there for nothing.
    lent: bool,
}

impl Built {
    /// `cc`, which builds the program of `c_file`, with the objects in place of that file.
    pub fn linked(&self, cc: &Command, c_file: &Path) -> Command {
        let mut link = Command::new(cc.get_program());
        for arg in cc.get_args() {
            match Path::new(arg) == c_file {
                true => link.args(&self.objects),
                false => link.arg(arg),
            };
        }
        if self.lent && !cfg!(windows) && cc.get_args().all(|arg| arg != crate::cc::LEAVES_OUT) {
            link.arg(crate::cc::LEAVES_OUT);
        }
        link
    }

    /// The one object of a static library, at `object`, where `cc`, which compiles `c_file` to it, would write it: the
    /// linker joins the objects there, and what they show each other is hidden in it, as all but the functions of the library
    /// is in one text, so that a program may link two libraries of SG. What the last step came to.
    pub fn joined(&self, cc: &Command, c_file: &Path, object: &Path) -> Result<std::process::Output, String> {
        let run = |command: &mut Command| match command.stdin(std::process::Stdio::null()).output() {
            Ok(output) if output.status.success() => Ok(output),
            Ok(output) => Err(format!("{}: {}", command.get_program().to_string_lossy(), crate::cc::first_lines(&output.stderr))),
            Err(error) => Err(format!("{} could not be run: {error}", command.get_program().to_string_lossy())),
        };
        let mut join = Command::new(cc.get_program());
        for arg in cc.get_args().filter(|arg| *arg != "-c") {
            match Path::new(arg) == c_file {
                true => join.args(&self.objects),
                false => join.arg(arg),
            };
        }
        let joined = run(join.args(["-r", "-nostdlib"]))?;
        // The linker of macOS hides them as it joins.
        if cfg!(target_os = "macos") {
            return Ok(joined);
        }
        let named = run(Command::new(cc.get_program()).arg("-print-prog-name=objcopy"))?;
        run(Command::new(String::from_utf8_lossy(&named.stdout).trim()).arg("--localize-hidden").arg(object))
    }
}

/// Why a program was not built in units.
#[derive(Debug)]
pub enum Not {
    /// Something of it cannot be built so, or a file of C of its own has a mistake: it is built in one text, which tells it.
    Asked,
    /// A unit that should have compiled did not.
    Failed(String),
}

impl From<String> for Not {
    fn from(why: String) -> Self {
        Not::Failed(why)
    }
}

/// The flags after `--` that a build in units would not keep the meaning of: they ask for the whole
/// program in one text, or for files of the compiler's own beside the C it is given.
fn needs_one_text(flag: &str) -> bool {
    const STARTS: [&str; 12] = ["-fwhole-program", "-fprofile", "-fauto-profile", "-fbranch-prob", "-ftest-coverage", "--coverage", "-save-temps", "--save-temps", "-M", "-dump", "-fdump", "-fplugin"];
    STARTS.iter().any(|start| flag.starts_with(start)) || matches!(flag, "-v" | "-###" | "-time" | "-ftime-report" | "-combine" | "-Q" | "-H")
}

/// Compiles the C `code` of a program in units beside each other, or takes the objects the cache
/// has of them. `cc`: the whole command that builds the program, in the folder `work`.
/// `lent`: bodies of small functions stand in the units that call them, which only a build that
/// optimises has any use for.
pub fn build(cc: &Command, code: &str, work: &Path, lent: bool) -> Result<Built, Not> {
    let words: Vec<String> = cc.get_args().map(|arg| arg.to_string_lossy().into_owned()).collect();
    if words.iter().any(|word| needs_one_text(word)) || std::env::var("SG_UNITS").is_ok_and(|said| said == "off") {
        return Err(Not::Asked);
    }
    let begun = std::time::Instant::now();
    let mut laps: Vec<(&str, f64)> = Vec::new();
    let lap = |name: &'static str, laps: &mut Vec<(&str, f64)>| laps.push((name, begun.elapsed().as_secs_f64()));
    // A debugger and a sanitizer read the lines of SG; nothing else does.
    let lines = words.iter().any(|word| (word.starts_with("-g") && word != "-g0" && !word.starts_with("-gno")) || word.starts_with("-fsanitize"));
    let compiler = cc.get_program().to_owned();
    let flags = crate::cc::compile_only(cc.get_args());
    let before = before(code, lines);
    lap("before", &mut laps);
    let given = work.join("units.c");
    let out = work.join("units.i");
    std::fs::write(&given, &before.text).map_err(|error| format!("cannot write {}: {error}", given.display()))?;
    let mut preprocess = Command::new(&compiler);
    preprocess.args(&flags).arg("-E");
    if !lines && !before.own {
        preprocess.arg("-P");
    }
    // The program's own files of C are named by their whole path; what they take in lies beside them.
    let ran = preprocess.arg("-o").arg(&out).arg(&given).stdin(std::process::Stdio::null()).output().map_err(|error| format!("the C compiler could not be run: {error}"))?;
    if !ran.status.success() {
        return Err(if before.own { Not::Asked } else { Not::Failed(crate::cc::first_lines(&ran.stderr)) });
    }
    let source = std::fs::read(&out).map_err(|error| format!("cannot read {}: {error}", out.display()))?;
    lap("preprocess", &mut laps);
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    let units = units(&source, &before, &Sizes::measured(lent), lines, threads)?;
    drop(source);
    lap("units", &mut laps);
    // What every object is made with besides its text.
    let tried = std::env::var("SG_UNITS_FLAGS").unwrap_or_default();
    let extra: Vec<&str> = ["-ffunction-sections", "-fdata-sections", "-fno-common"].into_iter().chain(tried.split_whitespace()).collect();
    let calm = std::env::var("SG_UNITS_COLD").unwrap_or_default();
    let identity = crate::cc::identity(&compiler)?;
    // The flags of each kind of unit, and the sum of all an object is made with besides its text.
    let kinds = [false, true].map(|quick| {
        let own: Vec<std::ffi::OsString> = crate::cc::unit_flags(&compiler, &flags, !quick).into_iter().chain(extra.iter().map(std::ffi::OsString::from)).chain(calm.split_whitespace().filter(|_| !quick).map(std::ffi::OsString::from)).chain(std::env::var("SG_UNITS_QUICK").unwrap_or_default().split_whitespace().filter(|_| quick).map(std::ffi::OsString::from)).collect();
        let mut with = crate::sha256::Sha256::default();
        for part in std::iter::once(compiler.as_os_str()).chain(own.iter().map(|flag| flag.as_os_str())) {
            with.update(part.as_encoded_bytes());
            with.update(&[0]);
        }
        with.update(identity.as_bytes());
        with.update(&[0]);
        (own, with)
    });
    let folder = crate::cc::kept_folder("units").ok();
    if let Some(folder) = std::env::var_os("SG_UNITS_TEXTS") {
        for (number, unit) in units.iter().enumerate() {
            let _ = std::fs::write(Path::new(&folder).join(format!("{number}-{}.i", unit.name)), &unit.text);
        }
    }
    // The largest first, so that none of them is left alone at the end.
    let mut order: Vec<usize> = (0..units.len()).collect();
    order.sort_by_key(|unit| std::cmp::Reverse(units[*unit].text.len()));
    let made: Vec<Result<(PathBuf, Vec<u8>, f64), Not>> = beside(threads, units.len(), || (), |(), turn| {
        let Unit { name, text, quick } = &units[order[turn]];
        let (flags, with) = &kinds[usize::from(*quick)];
        let mut sum = with.clone();
        sum.update(text);
        let key = crate::sha256::hex(&sum.finish()[..16]);
        let own_c = name.starts_with(C_FILES);
        let place = folder.as_deref().unwrap_or(work);
        let object = place.join(format!("{key}.o"));
        let told = place.join(format!("{key}.txt"));
        if kept(&object) {
            return Ok((object, if own_c { std::fs::read(&told).unwrap_or_default() } else { Vec::new() }, 0.0));
        }
        let begun = std::time::Instant::now();
        let c_file = work.join(format!("{}-{name}.i", order[turn]));
        std::fs::write(&c_file, text).map_err(|error| format!("cannot write {}: {error}", c_file.display()))?;
        // The tests build many programs at once, two of which may have the same unit.
        static COUNT: AtomicUsize = AtomicUsize::new(0);
        let fresh = place.join(format!(".{key}.{}-{}.o", std::process::id(), COUNT.fetch_add(1, Ordering::Relaxed)));
        let mut compile = Command::new(&compiler);
        compile.args(flags);
        if !own_c {
            compile.arg("-w");
        }
        let ran = compile.arg("-c").arg("-o").arg(&fresh).arg(&c_file).stdin(std::process::Stdio::null()).output().map_err(|error| format!("the C compiler could not be run: {error}"))?;
        if !ran.status.success() {
            let _ = std::fs::remove_file(&fresh);
            if own_c {
                return Err(Not::Asked);
            }
            if std::env::var_os("SG_UNITS_KEEP").is_some() {
                let _ = std::fs::copy(&c_file, std::env::temp_dir().join("sg-unit-failed.i"));
            }
            return Err(Not::Failed(format!("the unit {name}: {}", crate::cc::first_lines(&ran.stderr))));
        }
        if own_c && !ran.stderr.is_empty() {
            let _ = crate::cc::write_new(&told, &ran.stderr);
        }
        crate::cc::place(&fresh, &object)?;
        Ok((object, if own_c { ran.stderr } else { Vec::new() }, begun.elapsed().as_secs_f64()))
    });
    lap("compile", &mut laps);
    let mut objects = vec![PathBuf::new(); units.len()];
    let mut said = Vec::new();
    let mut times = vec![0.0; units.len()];
    for (turn, made) in made.into_iter().enumerate() {
        let (object, told, time) = made?;
        objects[order[turn]] = object;
        times[order[turn]] = time;
        said.extend(told);
    }
    if let Some(folder) = folder.filter(|_| times.iter().any(|time| *time > 0.0)) {
        crate::cc::sweep_units(&folder);
    }
    if let Some(path) = std::env::var_os("SG_UNITS_SAY") {
        use std::io::Write;
        let mut line = String::new();
        let mut last = 0.0;
        for (name, at) in &laps {
            line.push_str(&format!("{name} {:.0} ms, ", (at - last) * 1000.0));
            last = *at;
        }
        line.push_str(&format!("units {}, compiled {}, C {} KB\n", units.len(), times.iter().filter(|time| **time > 0.0).count(), units.iter().map(|unit| unit.text.len()).sum::<usize>() / 1000));
        for (unit, time) in units.iter().zip(&times) {
            line.push_str(&format!("  {}: {time:.2} s, {} KB of C\n", unit.name, unit.text.len() / 1000));
        }
        if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
            let _ = file.write_all(line.as_bytes());
        }
    }
    Ok(Built { objects, said, lent })
}

/// Whether the cache has an object, whose time says when it was last used: to half a day, since the
/// linker of macOS writes the time of an object into the program for a debugger. So what a build is
/// about to link is never as old as what `sweep_units` takes away.
fn kept(object: &Path) -> bool {
    let Ok(modified) = std::fs::metadata(object).and_then(|meta| meta.modified()) else { return false };
    let now = std::time::SystemTime::now();
    if now.duration_since(modified).is_ok_and(|age| age.as_secs() > 12 * 60 * 60) {
        let _ = std::fs::File::options().write(true).open(object).and_then(|file| file.set_modified(now));
    }
    true
}

/// `work` of each number up to `count` on so many threads beside each other, each with something
/// `own` made for it; the answers in the order of the numbers.
fn beside<S, T: Send>(threads: usize, count: usize, own: impl Fn() -> S + Sync, work: impl Fn(&mut S, usize) -> T + Sync) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let run = || {
        let mut state = own();
        let mut done = Vec::new();
        loop {
            let number = next.fetch_add(1, Ordering::Relaxed);
            if number >= count {
                return done;
            }
            done.push((number, work(&mut state, number)));
        }
    };
    let mut done: Vec<(usize, T)> = std::thread::scope(|scope| {
        let others: Vec<_> = (1..threads.min(count)).map(|_| scope.spawn(run)).collect();
        let mut done = run();
        for other in others {
            done.extend(other.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic)));
        }
        done
    });
    done.sort_by_key(|(number, _)| *number);
    done.into_iter().map(|(_, answer)| answer).collect()
}
