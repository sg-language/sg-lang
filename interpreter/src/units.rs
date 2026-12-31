//! A program's C compiled in units beside each other, each kept until its text changes (choice 4561).
//!
//! `sg` writes a program as one text of C, which one run of the C compiler takes on one core, all
//! of it again after every edit. Here the macros are taken out of the text (`front.rs`, `macros.rs`),
//! it is parted into what stands at its top level (`scan`), and each function and each variable gets
//! one unit it is compiled in (`Plan`): the functions of a file of the program in units of that file, those of a
//! module of `std` in units of that module, what is made for a type of the program (its drops, its
//! lists) in units of their own. A unit holds besides what its functions need to be compiled: the
//! types and the declarations. An object is kept under the sum of its unit's text, so an edit
//! compiles the units it changed and no other; what stands in a unit, how it is ordered and what
//! its places are called comes from that unit alone, so that an edit changes few of them.
//!
//! A program is as quick in units as in one text. The C compiler can write a function into its
//! caller only where it has its body, so a unit also has the bodies of functions of other units
//! that a loop calls (`Plan::wanted`), as copies of its own: how much, the loop decides, since a
//! call costs only where it comes again and again. A function that no loop leads to is called
//! where it stands, and its unit is compiled for size and in half the time.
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
    /// Each thread has one of its own.
    of_thread: bool,
    /// A line that puts something away stands in front of it, and the one that takes it back comes next.
    wrapped: bool,
    /// The names it calls in a loop that waits for nothing, in `Text::looped`, and all it calls, in `Text::called`, but for
    /// what stands where it hardly ever comes (`rarely`).
    looped: (u32, u32),
    called: (u32, u32),
    /// It goes round such a loop.
    loops: bool,
    /// It goes round one that waits.
    waits: bool,
    /// It goes round a loop in a loop.
    nests: bool,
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
    "__fastcall", "__vectorcall", "always_inline", "__always_inline__", "noinline", "__noinline__", "cold", "__cold__", "constructor", "destructor", "used", "main", "for", "while", "sg_go", "if", "do", "__builtin_expect",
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
const OF_THREAD: std::ops::RangeInclusive<u32> = 14..=15;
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
/// What starts a loop, and ends one that `do` starts.
const LOOPS: std::ops::RangeInclusive<u32> = 50..=51;
const WHILE: u32 = 51;
/// Where a function that awaits goes on: a loop that asks it has an `await` in it.
const GOES_ON: u32 = 52;
const IF: u32 = 53;
const DO: u32 = 54;
/// What says how a question is answered nearly always.
const EXPECT: u32 = 55;
/// The functions an `await` of a channel starts with, names as any other: most of what is sent and received goes on at once, so
/// that a round of a loop with one of them takes no longer than its calls. They are numbered after the words above.
const AT_ONCE: &[&str] = &["sg_chan_start", "sg_sel_begin"];

/// A quick sum of a name, for the table of the names of one text.
#[derive(Default, Clone, Copy)]
pub(crate) struct Quick(u64);

impl Quick {
    fn add(&mut self, word: u64) {
        self.0 = (self.0.rotate_left(5) ^ word).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
}

impl std::hash::Hasher for Quick {
    fn write(&mut self, bytes: &[u8]) {
        let (parts, rest) = bytes.as_chunks::<8>();
        for part in parts {
            self.add(u64::from_le_bytes(*part));
        }
        let mut last = [0u8; 8];
        last[..rest.len()].copy_from_slice(rest);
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
pub(crate) const fn in_name(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'$' || byte >= 0x80
}

/// Whether a name is one of a place, a call, a sum or a template, which each program numbers in the
/// order it writes them.
fn is_numbered(name: &[u8]) -> bool {
    const STARTS: [&[u8]; 6] = [b"sg_loc_", b"sg_site_", b"sg_sum_", b"sg_template_call_", b"sg_template_", b"sg_place_"];
    name.starts_with(b"sg_") && STARTS.iter().any(|start| name.strip_prefix(*start).is_some_and(|rest| !rest.is_empty() && rest.iter().all(|b| b.is_ascii_digit() || *b == b'_')))
}

/// Whether a name ends with the place in the source of what it names (`sg_k_lowest_at856783`), which
/// a letter more before that place changes: how long it is without that. A name of the program's own C (`value_at2`) is none of `sg`'s.
fn is_moving(name: &[u8]) -> Option<usize> {
    let digits = name.iter().rev().take_while(|b| b.is_ascii_digit()).count();
    let rest = &name[..name.len() - digits];
    (digits > 0 && rest.ends_with(b"_at") && OF_SG.iter().any(|start| name.starts_with(start))).then_some(rest.len())
}

/// How the names `sg` writes of its own begin, which no C of a program may have (`emit_c::c_name_taken`).
const OF_SG: [&[u8]; 6] = [b"sg_", b"SG_", b"f_", b"S_", b"E_", b"v_"];

/// What a pragma puts away or takes back: what it says before `push`, `pop` or a parenthesis (`#pragma GCC diagnostic`).
fn put_away(pragma: &[u8]) -> &[u8] {
    let ends = |at: &usize| pragma[*at] == b'(' || [&b"push"[..], b"pop"].iter().any(|word| pragma[*at..].starts_with(word));
    pragma[..(0..pragma.len()).find(ends).unwrap_or(pragma.len())].trim_ascii_end()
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

/// The text of a unit with a file named only where another one begins. GCC takes the file of every mark that names one for
/// another file, whatever its name, so a debugger would find a line at two places when its C has two such marks.
fn files_named_once(text: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len());
    let mut last = None;
    for line in text.split_inclusive(|b| *b == b'\n') {
        if let Some((number, Some(file))) = line_mark(line) {
            // A mark that says more (`2`: back from another file) is left as it is.
            let plain = line.ends_with(b"\"\n");
            if plain && last == Some(file) {
                out.extend_from_slice(format!("# {number}\n").as_bytes());
                continue;
            }
            last = plain.then_some(file);
        }
        out.extend_from_slice(line);
    }
    out
}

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
            of_thread: false,
            wrapped: false,
            looped: (0, 0),
            called: (0, 0),
            loops: false,
            waits: false,
            nests: false,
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
    /// It starts with `do`: what it asks comes last, from that place on.
    does: bool,
    asked: usize,
    /// It has an `await` in it: a round of it takes as long as what it waits for.
    waits: bool,
    /// One of them is of a channel (`AT_ONCE`).
    at_once: bool,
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
    /// Before the `while` of a `do`.
    Until,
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
    waits: bool,
    nests: bool,
    /// See `Item::weight`.
    weight: u32,
    /// The loops it is in, and whether the parentheses of one come next.
    loops: Vec<Loop>,
    loop_begins: bool,
    /// What it is in, or comes to, that is hardly ever done: from where to where, the one that comes first at the end.
    rare: Vec<(usize, usize)>,
}

impl Reading {
    fn new() -> Self {
        Reading { started: false, from: 0, wrapped: false, line: (0, 0), depth: 0, words: Vec::new(), body: None, value: None, in_value: false, used: 0, numbered: 0, lasting: false, called: 0, looped: Vec::new(), round: false, waits: false, nests: false, weight: 0, loops: Vec::new(), loop_begins: false, rare: Vec::new() }
    }
    /// The word `for`, `while` or `do` of a body is read, at `depth`, and ends at `to`.
    fn loop_at(&mut self, word: u32, depth: usize, to: usize) {
        // A loop alone is what each round of the one around it does.
        if let Some(last) = self.loops.last_mut().filter(|last| last.at == LoopAt::Next) {
            last.at = LoopAt::Statement;
        }
        match self.loops.last_mut() {
            Some(last) if word == WHILE && last.at == LoopAt::Until => (last.at, last.asked) = (LoopAt::Asked, to),
            _ if word == DO => self.loops.push(Loop { depth, at: LoopAt::Next, does: true, asked: 0, waits: false, at_once: false, calls: Vec::new() }),
            _ => self.loop_begins = true,
        }
    }
    /// A sign of a body is read, before which it was `depth` deep: the one before `at` in `bytes`.
    fn loops_at(&mut self, sign: u8, depth: usize, bytes: &[u8], at: usize) {
        if let Some(last) = self.loops.last_mut().filter(|last| last.at == LoopAt::Next) {
            last.at = if sign == b'{' { LoopAt::Block } else { LoopAt::Statement };
        }
        if std::mem::take(&mut self.loop_begins) && sign == b'(' {
            self.loops.push(Loop { depth, at: LoopAt::Asked, does: false, asked: 0, waits: false, at_once: false, calls: Vec::new() });
            return;
        }
        // `if (a) { ... } else b();` is one statement.
        let goes_on = |last: &Loop| last.at == LoopAt::Statement && bytes[at..].trim_ascii_start().strip_prefix(b"else").is_some_and(|rest| !rest.first().is_some_and(|byte| in_name(*byte)));
        while let Some(last) = self.loops.last_mut() {
            match (sign, &last.at) {
                (b')', LoopAt::Asked) if depth == last.depth + 1 => {
                    if !last.does {
                        last.at = LoopAt::Next;
                    } else if bytes[last.asked..at - 1].trim_ascii() == b"(0" {
                        // `do { ... } while (0)`, as macros have it, goes round once.
                        let once = self.loops.pop().expect("looked at");
                        if let Some(around) = self.loops.last_mut() {
                            around.calls.extend(once.calls);
                        }
                    } else {
                        self.loop_ends();
                    }
                }
                (b'}', LoopAt::Block | LoopAt::Statement) if depth == last.depth + 1 => {
                    if goes_on(last) {
                        return;
                    }
                    if !last.does {
                        self.loop_ends();
                        continue;
                    }
                    last.at = LoopAt::Until;
                }
                // The end of the block a loop of one statement is in ends the loop, as `;` does.
                (b';', LoopAt::Statement) | (b'}', _) if depth <= last.depth => {
                    if sign == b';' && goes_on(last) {
                        return;
                    }
                    if !(last.does && sign == b';') {
                        self.loop_ends();
                        continue;
                    }
                    last.at = LoopAt::Until;
                }
                _ => {}
            }
            return;
        }
    }
    /// Whether the word at `at` belongs to what is hardly ever done.
    fn rare_at(&mut self, at: usize) -> bool {
        while self.rare.last().is_some_and(|(_, to)| *to <= at) {
            self.rare.pop();
        }
        self.rare.iter().any(|(from, _)| *from <= at)
    }
    /// The loop it is in ends: by now it is known whether that waits.
    fn loop_ends(&mut self) {
        let Some(ended) = self.loops.pop() else { return };
        self.waits |= ended.waits;
        self.nests |= !self.loops.is_empty();
        if !ended.waits || ended.at_once {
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
        (self.round, self.waits, self.nests) = (false, false, false);
        self.weight = 0;
        self.loops.clear();
        self.loop_begins = false;
        self.rare.clear();
    }
}

/// Goes on in the C from `at` on, past its texts: the place behind the first sign of which `last` says so, given it, how deep in
/// brackets it leaves the reader, and where that is.
fn go_on(bytes: &[u8], mut at: usize, mut last: impl FnMut(u8, i32, usize) -> bool) -> Option<usize> {
    let mut depth = 0i32;
    while let Some(&byte) = bytes.get(at) {
        at += 1;
        match byte {
            b'"' | b'\'' => {
                while *bytes.get(at)? != byte {
                    at += 1 + usize::from(bytes[at] == b'\\');
                }
                at += 1;
                continue;
            }
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            _ => {}
        }
        if last(byte, depth, at) {
            return Some(at);
        }
    }
    None
}

/// Where the statement of C that starts at `from` ends, and whether the last thing it does is to leave the block it is in.
fn statement(bytes: &[u8], from: usize) -> Option<(usize, bool)> {
    let level = i32::from(bytes[from..].trim_ascii_start().starts_with(b"{"));
    let (mut begun, mut last) = (from, from);
    let end = go_on(bytes, from, |sign, depth, at| {
        if depth == level && matches!(sign, b'{' | b';' | b'}') {
            if !bytes[begun..at - 1].trim_ascii().is_empty() {
                last = begun;
            }
            begun = at;
        }
        depth == 0 && matches!(sign, b';' | b'}')
    })?;
    let leaves = [&b"return"[..], b"goto", b"continue", b"break"].iter().any(|word| bytes[last..end].trim_ascii_start().starts_with(word));
    // The `;` behind a value in braces, `x = (pair){ 1, 2 };`, belongs to it.
    let behind = bytes[end..].iter().position(|byte| !byte.is_ascii_whitespace()).map_or(end, |at| end + at);
    Some((if bytes[behind..].starts_with(b";") { behind + 1 } else { end }, leaves))
}

/// What the C says hardly ever comes, from where to where: an `if` ends at `to`, or a `__builtin_expect` that a `?` may follow. The
/// runtime says so before a panic, before a list grows, and before the long way that few of the values it is given take.
fn rarely(bytes: &[u8], to: usize, is_if: bool) -> Option<(usize, usize)> {
    let next = |at: usize| Some(at + bytes[at..].iter().position(|byte| !byte.is_ascii_whitespace())?);
    const ASKS: &[u8] = b"(__builtin_expect";
    let from = match is_if {
        true => next(to).filter(|at| bytes[*at..].starts_with(ASKS))? + ASKS.len(),
        false => to,
    };
    let asked = go_on(bytes, from, |sign, depth, _| sign == b')' && depth == 0)?;
    let usual = bytes[from..asked].ends_with(b", 1)");
    if !usual && !bytes[from..asked].ends_with(b", 0)") {
        return None;
    }
    let behind = next(asked).filter(|at| bytes[*at] == if is_if { b')' } else { b'?' })? + 1;
    if is_if {
        let (end, leaves) = statement(bytes, behind)?;
        if !usual {
            return Some((behind, end));
        }
        let mut to = end;
        while bytes[next(to)?..].strip_prefix(b"else").is_some_and(|rest| !in_name(rest[0])) {
            to = statement(bytes, next(to)? + 4)?.0;
        }
        // Where it leaves the block, all that comes after it there comes only where it did not.
        let rest = || go_on(bytes, end, |_, depth, _| depth < 0);
        return if to > end { Some((end, to)) } else { leaves.then(rest)?.map(|to| (end, to)) };
    }
    // `asked ? one : other`, in which each may be such a choice again.
    let ends = |from: usize| {
        let mut choices = 0;
        go_on(bytes, from, |sign, depth, _| {
            choices += i32::from(depth == 0 && sign == b'?') - i32::from(depth == 0 && sign == b':');
            choices < 0 || depth < 0 || (depth == 0 && matches!(sign, b',' | b';'))
        })
    };
    let other = ends(behind)?;
    if usual { Some((other, ends(other)?)) } else { Some((behind, other)) }
}

/// Parts the text of a C file that went through the preprocessor into what stands at its top level.
fn scan(source: &[u8]) -> Result<Text, String> {
    // The words asked for stand in front of the text, so that every name lies in one place.
    let mut bytes: Vec<u8> = Vec::with_capacity(source.len() + 1024);
    let mut names = Vec::with_capacity(1 << 15);
    for word in KNOWN.iter().chain(AT_ONCE) {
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
                    } else if is_made && !has(b"diagnostic") {
                        // What is made for the program is written in another order, and only in the units that name it: a
                        // struct would lose the packing a line above it gives.
                        return Err(format!("`{}` stands among what is made for the program", String::from_utf8_lossy(said)));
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
                let rare = reading.rare_at(at);
                if (id == IF || id == EXPECT) && !rare {
                    reading.rare.extend(rarely(&bytes, to, id == IF));
                }
                if (LOOPS.contains(&id) || id == DO) && !rare {
                    reading.loop_at(id, reading.depth, to);
                } else if id == GOES_ON {
                    reading.loops.iter_mut().for_each(|one| one.waits = true);
                } else if (id as usize).checked_sub(KNOWN.len()).is_some_and(|after| after < AT_ONCE.len()) {
                    reading.loops.iter_mut().for_each(|one| one.at_once = true);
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
            reading.loops_at(byte, reading.depth, &bytes, at);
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
        item.of_thread |= OF_THREAD.contains(&word.name);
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
    // What `main` gives to another function is the program, which runs once.
    if found.name != MAIN || reading.round {
        let mut looped = reading.looped.clone();
        looped.sort_unstable();
        looped.dedup();
        item.looped = (text.looped.len() as u32, (text.looped.len() + looped.len()) as u32);
        text.looped.extend(looped);
    }
    (item.loops, item.waits, item.nests) = (reading.round, reading.waits, reading.nests);
    item.weight = reading.weight;
    item.line = reading.line;
    said_of(words, &mut item);
    item.stays |= reading.lasting;
    let shown = words.iter().any(|word| word.name == EXTERN);
    if shown || (item.inline && !item.is_static) {
        // One of the system's headers (`extern inline`, or `inline` alone on Windows), which each unit has as it is.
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
    // `struct node;`: with braces after it, its tag was given above.
    if rest.is_empty() && braces.is_none() {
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
    // What is given a name for the assembler, and neither a value nor `static`, is a function of C that a header calls by another
    // name, as Alpine's do the ones they guard: `__typeof__(write) __orig_write __asm__("write");`, where nothing says `extern`.
    if !item.is_static && !item.has_value && words.iter().any(|word| ASM.contains(&word.name)) {
        return Ok(item);
    }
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

/// How long the units of a group are, in bytes of C.
#[derive(Clone, Copy)]
struct Long {
    /// From how much on a unit may end.
    least: usize,
    /// One function in how many ends it then.
    one_in: u64,
    /// What it does not go past, unless one function does.
    most: usize,
}

/// How large units are, in bytes of C, and what of other units they hold, by `Item::weight` (measured, choice 4561).
struct Sizes {
    /// How much a loop may go through on its way, all functions on it counted, that is written into it: a loop of the program's own.
    own_way: u32,
    /// The same of any other loop, counted from the unit on.
    way: u32,
    /// Up to how much a function called in no loop is given to another unit with its body.
    tiny: u32,
    /// How far from a loop a function still counts as one the loop calls, and how much one on the way there counts for at most: a
    /// long one is gone through in each round as well, and so is what it calls.
    hot: (u32, u32),
    /// Up to how long a function that one other calls stands in the unit of that one.
    near: usize,
    /// The same of a function made for the program that one of its own calls: an edit changes the caller and not it.
    beside: usize,
    /// The units of the program: an edit waits for the one it is in. Where the build does not optimise, that takes the C compiler
    /// little, and more units only make the first build longer.
    own: Long,
    /// The same in a program that has more C of its own than so much: there an edit waits for `sg` and for the linker.
    large: (usize, Long),
    /// The units of `std` and of the runtime, which no edit touches.
    std: Long,
}

impl Sizes {
    /// As measured; without bodies of others where the build does not optimise (`lent`), which has no use for them.
    fn measured(lent: bool) -> Self {
        let weight = |most: u32| if lent { most } else { 0 };
        let few = Long { least: 8_000, one_in: 4, most: 60_000 };
        Sizes {
            own_way: weight(400),
            way: weight(100),
            tiny: weight(6),
            hot: (150, 80),
            near: 20_000,
            beside: 500,
            own: if lent { Long { least: 4_000, one_in: 2, ..few } } else { few },
            large: (2_000_000, few),
            std: Long { least: 200_000, one_in: 4, most: 400_000 },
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

impl Before {
    /// The file of SG a function comes from.
    fn file_of(&self, name: &[u8]) -> Option<&str> {
        self.of.get(std::str::from_utf8(name).ok()?).map(|file| self.files[*file as usize].as_str())
    }
}

/// What the C that `sg` writes itself is numbered as.
const C_LINES: &str = "#line 1 \"sg.c\"\n";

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
    if lines {
        made.text.push_str(C_LINES);
    }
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
            // The C has lines of its own again, which no file has once it is built, and which any edit moves.
            if lines {
                made.text.push_str(if file.is_some() { line } else { C_LINES });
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
            // Where it comes back to has the same name and the same line in every build, too.
            for text in [OWN_BEGINS, "\n", C_LINES, line, OWN_ENDS, "\n"] {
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
/// How the groups of the program's files of SG start.
const OWN: &str = "own-";
/// The group of the runtime.
const RUNTIME: &str = "runtime";
/// How the path of a file of `std` starts.
const BUILT_IN: &str = "<built-in>";

/// What stands in one unit alone.
struct Held {
    name: String,
    items: Vec<u32>,
    /// It holds functions worth all the optimisation there is.
    quick: bool,
    /// It holds functions a file of the program has.
    own: bool,
}

/// Which item stands in which unit.
struct Plan<'t> {
    text: &'t Text,
    sizes: &'t Sizes,
    /// The items that give a name: those from `gives.0[name]` to `gives.0[name + 1]` of `gives.1`.
    gives: (Vec<u32>, Vec<u32>),
    /// The unit an item stands in alone, or `NONE` for one that each unit has that needs it.
    unit: Vec<u32>,
    /// Where the declaration of an item that stands once goes: the first that was written.
    seen_at: Vec<u32>,
    units: Vec<Held>,
    /// The names the numbered places have in the units, by the function they are in.
    renamed: Table<u32, String>,
    /// The first file of C of the program: what comes after it may need it.
    first_file: usize,
    /// See `weights_together`.
    together: Vec<u32>,
    /// The functions the files of the program have.
    of_file: Vec<bool>,
    /// The functions that go round a loop that waits for nothing (`Plan::loops`).
    loops: Vec<bool>,
    /// The functions a loop that waits for nothing calls, itself or by way of others near it.
    hot: Vec<bool>,
    /// The functions reached from those.
    warm: Vec<bool>,
    /// How much a loop of the program's own goes through until it comes to the end of each function, by the shortest way
    /// and by the weight of all on it, or `NONE` where that is more than `Sizes::own_way`.
    ways: Vec<u32>,
    /// The functions worth all the optimisation there is (`Plan::quick`).
    quick: Vec<bool>,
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
    fn new(text: &'t Text, before: &Before, sizes: &'t Sizes) -> Self {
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
        let mut plan = Plan {
            text,
            sizes,
            gives,
            unit: vec![NONE; count],
            seen_at: (0..count as u32).collect(),
            units: Vec::new(),
            renamed: Table::default(),
            first_file: text.items.iter().position(|item| item.kind == Kind::File).unwrap_or(usize::MAX),
            together: Vec::new(),
            of_file: text.items.iter().map(|item| item.kind == Kind::Function && text.given(item).first().is_some_and(|name| before.file_of(text.name(*name)).is_some_and(|file| !file.starts_with(BUILT_IN)))).collect(),
            loops: Vec::new(),
            hot: Vec::new(),
            warm: Vec::new(),
            ways: Vec::new(),
            quick: Vec::new(),
        };
        let reached = plan.reached();
        plan.loops = plan.loops();
        plan.hot = plan.ways(|number| reached[number], sizes.hot.0, sizes.hot.1).into_iter().map(|way| way != NONE).collect();
        plan.ways = plan.ways(|number| reached[number] && plan.of_file[number], sizes.own_way, u32::MAX);
        plan.warm = plan.warm();
        plan.quick = plan.quick();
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
                        Kind::Variable if item.root => true,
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
        plan.part(&once, before);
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

    /// What the program reaches from where it starts, and what stands behind its own files of C and leads to what is `static` in
    /// them: without it the C compiler, asked for more warnings, would call that unused.
    fn reached(&self) -> Vec<bool> {
        let mut reached = vec![false; self.text.items.len()];
        let mut left: Vec<u32> = (0..self.text.items.len() as u32).filter(|number| self.text.items[*number as usize].root || *number as usize >= self.first_file).collect();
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

    /// How much a round of a loop that waits for nothing goes through until it comes to the end of each function, for the loops of
    /// the functions `reached` has: the weight of all on the shortest way there, itself with it, each counted up to `each`. `NONE`
    /// for one that is further than `most` and is not called by the loop itself.
    fn ways(&self, reached: impl Fn(usize) -> bool, most: u32, each: u32) -> Vec<u32> {
        use std::cmp::Reverse;
        let text = self.text;
        let weight = |number: u32| text.items[number as usize].weight.min(each);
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

    /// The functions that go round a loop that waits for nothing, themselves or in what is always written into them.
    fn loops(&self) -> Vec<bool> {
        let text = self.text;
        let mut loops: Vec<bool> = text.items.iter().map(|item| item.loops).collect();
        // By its name, whether what is always written into its caller goes round one.
        let mut lent = vec![false; text.names.len()];
        let always: Vec<usize> = (0..text.items.len()).filter(|number| text.items[*number].always).collect();
        let mut more = true;
        while std::mem::take(&mut more) {
            for &number in &always {
                let item = &text.items[number];
                loops[number] |= text.calls(item).iter().any(|name| lent[*name as usize]);
                if loops[number] {
                    text.given(item).iter().for_each(|name| more |= !std::mem::replace(&mut lent[*name as usize], true));
                }
            }
        }
        for (number, item) in text.items.iter().enumerate() {
            loops[number] |= text.calls(item).iter().any(|name| lent[*name as usize]);
        }
        loops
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
        item.kind == Kind::Function && self.loops[number] && !self.warm[number]
    }

    /// The functions worth all the optimisation there is: one that goes round a loop of its own, that a loop calls, or that
    /// calls itself. A loop that waits is one too: much of what is awaited has its answer there already, and then it goes round as
    /// any other does.
    fn quick(&self) -> Vec<bool> {
        let text = self.text;
        let quick = |number: usize, item: &Item| self.hot[number] || self.loops[number] || item.waits || text.given(item).iter().any(|name| text.calls(item).contains(name));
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
    fn part(&mut self, once: &[bool], before: &Before) {
        let (text, sizes) = (self.text, self.sizes);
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
        // The group of each: the file it comes from, the module, or what it is made for.
        let mut groups: std::collections::BTreeMap<(bool, String, bool), Vec<u32>> = std::collections::BTreeMap::new();
        let mut follows: Vec<Vec<u32>> = vec![Vec::new(); text.items.len()];
        for (number, item) in text.items.iter().enumerate().filter(|(number, _)| once[*number]) {
            let size = (item.to - item.from) as usize;
            let by = caller[number];
            // A function one other calls stands beside it, where the C compiler writes it into its caller.
            if item.kind == Kind::Function && !item.root && size <= sizes.near && by < MANY && once[by as usize] && text.items[by as usize].kind == Kind::Function && number < first_file && (by as usize) < first_file && (mine[by as usize] || !mine[number]) && !self.is_apart(number) && (self.quick[by as usize] || !self.quick[number]) && (self.of_file[number] == self.of_file[by as usize] || (!self.of_file[number] && (self.hot[number] || size <= sizes.beside))) {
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
        let mut units: Vec<Held> = Vec::new();
        // What is made for the program stands in the order it was asked for, which an edit changes: by name instead.
        let renamed = &self.renamed;
        let name_of = |number: u32| -> &[u8] { text.given(&text.items[number as usize]).first().map_or(b"", |name| renamed.get(name).map_or(text.name(*name), |renamed| renamed.as_bytes())) };
        let turn = |number: &u32| match (text.made.0..text.made.1).contains(&(*number as usize)) {
            true => (text.made.0 as u32, name_of(*number)),
            false => (*number, &b""[..]),
        };
        follows.iter_mut().for_each(|beside| beside.sort_by_key(&turn));
        // How much there is that an edit may change, the program's own C aside.
        let of_own: usize = text.items.iter().enumerate().filter(|(number, _)| once[*number] && *number < first_file && (mine[*number] || self.of_file[*number])).map(|(_, item)| (item.to - item.from) as usize).sum();
        for ((own, name, quick), mut members) in groups {
            members.sort_by_key(&turn);
            let Long { least, one_in, most } = match own {
                // What the program's own C gives is declared there alone.
                true if name == C_FILES => Long { least: usize::MAX, one_in: 1, most: usize::MAX },
                true if of_own > sizes.large.0 => sizes.large.1,
                true => sizes.own,
                false => sizes.std,
            };
            let held = |count: usize, items: Vec<u32>| Held { name: format!("{name}{}.{count}", if quick { "-quick" } else { "" }), items, quick, own: name.starts_with(OWN) };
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
                if !unit.is_empty() && (size + adds > most || (size >= least && std::hash::Hasher::finish(&sum) % one_in == 0)) {
                    units.push(held(count, std::mem::take(&mut unit)));
                    (size, count) = (0, count + 1);
                }
                size += adds;
                unit.extend(cluster);
            }
            units.push(held(count, unit));
        }
        let left: Vec<u32> = (0..text.items.len()).filter(|number| once[*number] && !placed[*number]).map(number_of).collect();
        if !left.is_empty() {
            units.push(Held { name: "rest".to_string(), items: left, quick: true, own: false });
        }
        units.retain(|unit| !unit.items.is_empty());
        for (number, unit) in units.iter_mut().enumerate() {
            unit.items.sort_unstable();
            for item in &unit.items {
                self.unit[*item as usize] = number as u32;
            }
        }
        self.units = units;
        self.together = self.weights_together();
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
        let file = before.file_of(text.name(name));
        match file {
            Some(file) if !file.starts_with(BUILT_IN) => (true, format!("{OWN}{}", file.rsplit(['/', '\\']).next().unwrap_or(file))),
            _ if mine => (true, format!("made-{}", if file.is_some() { module_in(text.name(name)).unwrap_or("std") } else { "glue" })),
            Some(file) => (false, format!("std-{}", file.trim_start_matches(BUILT_IN).trim_start_matches(['/', '\\']).trim_start_matches("std").trim_start_matches(['/', '\\']).split(['/', '\\', '.']).next().unwrap_or("std"))),
            None => match module_in(text.name(name)) {
                Some(module) => (false, format!("std-{module}")),
                None if text.name(name).windows(4).any(|part| part == b"3std") => (false, "std-glue".to_string()),
                // What the types of the language need (`List<int>`), which the next edit may ask for one more of.
                None if number >= text.made.0 => (true, "made-glue".to_string()),
                None => (false, RUNTIME.to_string()),
            },
        }
    }

    /// Whether other units have the body of a function that stands once.
    fn lent(&self, number: u32, most: u32) -> bool {
        let item = &self.text.items[number as usize];
        (number as usize) < self.first_file && item.kind == Kind::Function && item.is_static && !item.stays && !item.root && item.weight <= most
    }

    /// Whether the address of a function is used: it is the same in every unit, so none has a function of its own of it.
    fn has_address(&self, number: u32) -> bool {
        self.text.given(&self.text.items[number as usize]).iter().any(|name| self.text.marks[*name as usize] & (ADDRESSED | WHOLE) != 0)
    }

    /// The functions of other units a unit has a `static` copy of.
    fn copies_in(&self, needs: &[Need]) -> std::collections::HashSet<u32> {
        needs.iter().filter(|need| need.role == Role::Lent && !self.has_address(need.item)).map(|need| need.item).collect()
    }

    /// The weight of each function with those its writer means to be written into it (`inline`), and into these: lent
    /// without them it would call them, which is slower than one call of it where it stands.
    fn weights_together(&self) -> Vec<u32> {
        const ASKED: u32 = u32::MAX;
        fn of(plan: &Plan, number: usize, known: &mut [u32], deep: u32) -> u32 {
            let item = &plan.text.items[number];
            if item.kind != Kind::Function || known[number] == ASKED {
                return 0;
            }
            // Each of them weighs something, and so many weigh more than any way may have on it.
            if deep > plan.sizes.own_way {
                return ASKED - 1;
            }
            if known[number] == 0 {
                known[number] = ASKED;
                let mut weight = item.weight.max(1);
                for name in plan.text.calls(item) {
                    for other in plan.givers(*name) {
                        if plan.unit[*other as usize] != NONE && plan.text.items[*other as usize].inline {
                            weight = weight.saturating_add(of(plan, *other as usize, known, deep + 1)).min(ASKED - 1);
                        }
                    }
                }
                known[number] = weight;
            }
            known[number]
        }
        let mut known = vec![0; self.text.items.len()];
        for number in 0..known.len() {
            of(self, number, &mut known, 0);
        }
        known
    }

    /// The functions of other units whose bodies `unit` has: those its loops call, and those these call, as long as all that
    /// is on the way from the loop is not more than a limit, since only then may all of it be written into the loop. A loop
    /// of the program's own has a wide one; from any other the way is counted from the unit on, and from the function it is in where
    /// that is lent itself: what is lent is to be as quick as where it stands. A function of the runtime that would have to call
    /// what it has beside it there is not lent, unless it is `inline`: one call of it costs less than a copy with several in it.
    fn wanted(&self, unit: u32) -> std::collections::HashSet<u32> {
        let (text, sizes, held) = (self.text, self.sizes, &self.units[unit as usize]);
        // How much more may be on the way from each: the most by any way that leads to it.
        let mut found: HashMap<u32, u32> = HashMap::new();
        let mut left: std::collections::VecDeque<(u32, bool, u32)> = std::collections::VecDeque::new();
        for number in &held.items {
            let at = *number as usize;
            if !text.calls_in_loops(&text.items[at]).is_empty() {
                left.push_back((*number, false, if held.own { sizes.own_way } else { sizes.way }));
            }
            if self.ways[at] != NONE {
                left.push_back((*number, true, sizes.own_way.saturating_sub(self.ways[at])));
            }
            if self.hot[at] {
                left.push_back((*number, true, sizes.way));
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
                    let weight = if counted { 0 } else { self.together[*other as usize] };
                    if weight > most || (!everywhere && !self.lent(*other, u32::MAX)) {
                        continue;
                    }
                    let after = most - weight;
                    match found.entry(*other) {
                        std::collections::hash_map::Entry::Occupied(known) if *known.get() >= after => continue,
                        std::collections::hash_map::Entry::Occupied(mut known) => _ = known.insert(after),
                        std::collections::hash_map::Entry::Vacant(new) => {
                            new.insert(after);
                            if !everywhere && !text.calls_in_loops(next).is_empty() {
                                left.push_back((*other, false, sizes.way));
                            }
                        }
                    }
                    left.push_back((*other, true, after));
                }
            }
        }
        let mut wanted: std::collections::HashSet<u32> = found.into_keys().filter(|number| self.unit[*number as usize] != NONE).collect();
        let whole = |number: u32| !text.items[number as usize].inline && self.units[self.unit[number as usize] as usize].name.starts_with(RUNTIME);
        let beside: Vec<(u32, Vec<u32>)> = wanted.iter().filter(|number| whole(**number)).map(|number| (*number, self.called_beside(*number))).collect();
        loop {
            let before = wanted.len();
            for (number, called) in &beside {
                if called.iter().any(|other| self.unit[*other as usize] != unit && !wanted.contains(other)) {
                    wanted.remove(number);
                }
            }
            if wanted.len() == before {
                return wanted;
            }
        }
    }

    /// What a function calls in its own unit, where the C compiler may write it into it or knows at least what it does with
    /// what it is given.
    fn called_beside(&self, number: u32) -> Vec<u32> {
        let mut met = std::collections::HashSet::from([number]);
        let mut left = vec![number];
        let mut called = Vec::new();
        while let Some(at) = left.pop() {
            for other in self.text.calls(&self.text.items[at as usize]).iter().flat_map(|name| self.givers(*name)).copied() {
                let next = &self.text.items[other as usize];
                // The smallest are in every unit that calls them.
                if next.kind != Kind::Function || next.cold || next.stays || next.weight <= self.sizes.tiny || !met.insert(other) {
                    continue;
                }
                match self.unit[other as usize] {
                    // Written into it in every unit, with what it calls.
                    NONE => left.push(other),
                    home if home == self.unit[number as usize] && !self.is_apart(other as usize) => called.push(other),
                    _ => {}
                }
            }
        }
        called
    }

    /// What a unit holds, in the order it is written in. `seen`: which items were looked at, by the
    /// number of the unit after next.
    fn needs(&self, unit: u32, seen: &mut Vec<u32>) -> Vec<Need> {
        let text = self.text;
        seen.resize(text.items.len(), NONE);
        let mut needs: Vec<Need> = Vec::new();
        let mut left: Vec<(u32, Role)> = Vec::new();
        let wanted = self.wanted(unit);
        for number in &self.units[unit as usize].items {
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
            // Of what is only seen the body is not there, nor what it uses.
            let own = if role == Role::Seen { text.head_uses(item) } else { text.uses(item) };
            let first = &text.items[self.seen_at[number as usize] as usize];
            for name in own.iter().chain(if first.kind == Kind::Function { text.head_uses(first) } else { text.uses(first) }) {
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
                        _ if wanted.contains(other) || (self.lent(*other, self.sizes.tiny) && !self.has_address(*other)) => Role::Lent,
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
    fn write(&self, needs: &[Need], shared: &[AtomicBool], form: Form) -> Vec<u8> {
        let text = self.text;
        let mut out: Vec<u8> = Vec::with_capacity(1 << 18);
        // The C compiler writes the name of what it compiles into the object: the same in every build.
        out.extend_from_slice(b"# 1 \"sg.c\"\n");
        if form.nowhere {
            out.extend_from_slice(b"# 1 \".//\"\n# 1 \"sg.c\"\n");
        }
        // Beside a file of C of the program, whose warnings are told, all else is marked as a header of the system is, which has
        // none: what headers say of themselves was left out with the marks they came with.
        let quieted = needs.iter().any(|need| text.items[need.item as usize].kind == Kind::File);
        let mut quiet = false;
        // The pragmas that put something away and take it back, with nothing between them, are left out: the headers of
        // the instructions of a processor have dozens.
        let mut away: Vec<(usize, usize, &[u8])> = Vec::new();
        let mut written = 0usize;
        let copies = self.copies_in(needs);
        // What stands here and is `static` all the same, seen by the others under another name.
        let aliased: std::collections::HashSet<u32> = needs
            .iter()
            .filter(|need| {
                let item = &text.items[need.item as usize];
                let named = text.given(item).first().is_some_and(|name| text.marks[*name as usize] & (NUMBERED | MOVING) == 0);
                form.aliased && need.role == Role::Whole && self.unit[need.item as usize] != NONE && item.is_static && !item.of_thread && named && shared[need.item as usize].load(Ordering::Relaxed)
            })
            .map(|need| need.item)
            .collect();
        for Need { role, item: number, .. } in needs {
            let item = &text.items[*number as usize];
            let once = self.unit[*number as usize] != NONE;
            let shared = once && shared[*number as usize].load(Ordering::Relaxed);
            let marked = form.lines && *role != Role::Seen && matches!(item.kind, Kind::Function | Kind::File);
            if quieted && !quiet && !marked && item.kind != Kind::File {
                out.extend_from_slice(b"# 1 \"sg.c\" 3\n");
            }
            quiet = !marked && item.kind != Kind::File;
            if item.kind == Kind::Pragma {
                let said = &text.bytes[item.from as usize..item.to as usize];
                let has = |word: &[u8]| said.windows(word.len()).any(|part| part == word);
                let what = put_away(said);
                if has(b"push") {
                    away.push((out.len(), written, what));
                }
                out.extend_from_slice(said);
                out.push(b'\n');
                if has(b"pop") {
                    let at = away.iter().rposition(|(_, _, kind)| *kind == what);
                    match at.map(|at| (at + 1 == away.len(), away.remove(at))) {
                        Some((true, (from, before, _))) if before == written => out.truncate(from),
                        // It stays, and so does what goes around it.
                        _ => written += 1,
                    }
                }
                continue;
            }
            written += 1;
            if marked {
                if let Some(file) = text.files.get(item.line.1 as usize) {
                    out.extend_from_slice(format!("# {} \"{file}\"\n", item.line.0).as_bytes());
                }
            }
            if item.nests && *role == Role::Whole && item.is_static && !item.inline && !item.always && form.nests.is_some_and(|least| item.weight >= least) {
                out.extend_from_slice(b"__attribute__((noinline)) ");
            }
            match (item.kind, role) {
                (Kind::Function | Kind::Variable, Role::Seen) => self.declare(*number, shared && !copies.contains(number) && !aliased.contains(number), &mut out),
                (Kind::Function | Kind::Variable, _) if aliased.contains(number) => {
                    out.extend_from_slice(b"__attribute__((used)) ");
                    self.put(item, item.from, item.to, false, &mut out);
                    for name in &text.given(item)[text.given(item).len() - item.ends.len().max(1)..] {
                        let name = String::from_utf8_lossy(text.name(*name));
                        out.extend_from_slice(format!("\n__asm__(\".set sg.{name}, {name}\\n.globl sg.{name}\\n.hidden sg.{name}\\n\");").as_bytes());
                    }
                }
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
        if form.lines { files_named_once(&out) } else { out }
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

/// How the text of a unit is written.
#[derive(Clone, Copy, Default)]
struct Form {
    /// With the lines of SG, which a debugger and a sanitizer read.
    lines: bool,
    /// What a unit shows the others is still `static` where it stands, under its name in the C, and the others see it by an alias. A
    /// debugger takes the name a thing has for the linker for the name of the thing: gdb would not find `f_main`, only `sg.f_main`.
    aliased: bool,
    /// The folder it is compiled in, which a debugger is told, is left out: another program may take the object, built somewhere
    /// else, and would name a folder it has nothing to do with. GCC takes it from the second mark of a text, Clang from a flag.
    nowhere: bool,
    /// From this `Item::weight` on a function that goes round a loop in a loop is not written into the one that calls it. GCC knows more
    /// of the values that one gives it than in one text, takes the first round of its loops out for them, and then finds
    /// no vectors in the rest: five bodies that draw one another took 1.8 times as long.
    nests: Option<u32>,
}

/// The least of `Form::nests` (measured, choice 4561): a product of two small matrices is lighter, and is worth writing into its caller.
const NESTS: u32 = 100;

/// A unit as it goes to the C compiler.
struct Unit {
    name: String,
    text: Vec<u8>,
    /// Worth all the optimisation there is (`Plan::quick`).
    quick: bool,
}

/// The units of a C file that went through the preprocessor.
fn units(source: &[u8], before: &Before, sizes: &Sizes, form: Form, threads: usize) -> Result<Vec<Unit>, String> {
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
    let texts = beside(threads, count, || (), |(), unit| plan.write(&needs[unit], &shared, form));
    Ok(plan.units.iter().zip(texts).map(|(held, text)| Unit { name: held.name.clone(), text, quick: held.quick }).collect())
}

/// What a build in units came to.
pub struct Built {
    /// What is linked in place of the C file.
    objects: Vec<PathBuf>,
    /// What the C compiler said of the program's own files of C.
    pub said: Vec<u8>,
    /// Some units have bodies of functions of others, which may then stand there for nothing.
    lent: bool,
    /// The program has files of C of its own, which may keep something for others that nothing names.
    own: bool,
    /// The files its C took in: the headers of the system, and the program's own files of C with theirs.
    pub headers: std::collections::BTreeSet<PathBuf>,
}

impl Built {
    /// The objects it is linked of.
    pub fn objects(&self) -> &[PathBuf] {
        &self.objects
    }

    /// Takes the objects out of the cache: no program could be linked of them.
    pub fn forget(&self) {
        crate::cc::forget(&self.objects);
    }

    /// Names the objects to a command that links them, or a file beside `c_file` that does where they are many: a command line
    /// holds 32,767 characters on Windows, and 8,191 where `CC` is a script of its shell. The file has the name of `c_file`, as
    /// others may be built in the same folder at the same time.
    fn give_to(&self, command: &mut Command, c_file: &Path) {
        const MOST: usize = 6_000;
        let long: usize = self.objects.iter().map(|object| object.as_os_str().len() + 1).sum();
        let listed = c_file.with_extension("objects");
        if long > MOST && std::fs::write(&listed, named_in_a_file(&self.objects)).is_ok() {
            let mut named = std::ffi::OsString::from("@");
            named.push(&listed);
            command.arg(named);
            return;
        }
        command.args(&self.objects);
    }

    /// `cc`, which builds the program of `c_file`, with the objects in place of that file.
    pub fn linked(&self, cc: &Command, c_file: &Path) -> Command {
        let mut link = Command::new(cc.get_program());
        for arg in cc.get_args() {
            match Path::new(arg) == c_file {
                true => self.give_to(&mut link, c_file),
                false => _ = link.arg(arg),
            }
        }
        if self.lent && !self.own && !cfg!(windows) && cc.get_args().all(|arg| arg != crate::cc::LEAVES_OUT) {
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
        // What the flags would link stays out: a library that is static names what the program it goes into has to link.
        let mut join = Command::new(cc.get_program());
        join.args(crate::cc::compile_only(cc.get_args()).iter().filter(|flag| *flag != "-c")).args(["-r", "-nostdlib", "-o"]).arg(object);
        self.give_to(&mut join, c_file);
        let joined = run(&mut join)?;
        // The linker of macOS hides them as it joins.
        if cfg!(target_os = "macos") {
            return Ok(joined);
        }
        // What the compiler itself hides (`DW.ref.__gcc_personality_v0`) every object has, and the linker takes that of the first: were it
        // this one's alone, a panic would not unwind through the second library of SG in a program.
        let named = run(Command::new(cc.get_program()).arg("-print-prog-name=objcopy"))?;
        run(Command::new(String::from_utf8_lossy(&named.stdout).trim()).args(["--wildcard", "--localize-symbol=sg.*"]).arg(object))
    }
}

/// What a C compiler reads from a file it is given as `@file`: a name on each line, in quotes, since it may have a space, with a
/// backslash before each quote and each backslash of its own.
fn named_in_a_file(objects: &[PathBuf]) -> Vec<u8> {
    let mut words = Vec::new();
    for object in objects {
        words.push(b'"');
        for byte in object.as_os_str().as_encoded_bytes() {
            if matches!(byte, b'"' | b'\\') {
                words.push(b'\\');
            }
            words.push(*byte);
        }
        words.extend_from_slice(b"\"\n");
    }
    words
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

/// Whether a link that failed, of which the linker `said` that, may have failed for the way the C `code` was parted or for what the
/// cache had, and not for a library the machine has not or a function of C the program names and nothing gives: these are missed in one
/// text as well, after a compilation that takes longer.
pub fn may_be_at_fault(said: &str, code: &str) -> bool {
    const NO_LIBRARY: [&str; 7] = ["cannot find -l", "unable to find library -l", "library not found for -l", "ld: library '", "ld: framework '", "framework not found", "could not open '"];
    let mut theirs = said.lines().filter(|line| NO_LIBRARY.iter().any(|start| line.contains(start))).count();
    for name in said.lines().filter_map(missed) {
        if !code.contains(&format!("SG_C(\"{name}\")")) {
            return true;
        }
        theirs += 1;
    }
    theirs == 0
}

/// The symbol a line of a linker says nothing gives: GNU's (``undefined reference to `x'``), LLVM's and mold's (`undefined symbol: x`) and
/// Apple's (`"_x", referenced from:`).
fn missed(line: &str) -> Option<&str> {
    if let Some((_, name)) = line.split_once("undefined reference to ") {
        return Some(name.trim().trim_matches(['`', '\'', '"', '\u{2018}', '\u{2019}']));
    }
    if let Some((_, name)) = line.split_once("undefined symbol: ") {
        return Some(name.trim());
    }
    let name = line.trim().strip_suffix("\", referenced from:")?.strip_prefix('"')?;
    Some(name.strip_prefix('_').unwrap_or(name))
}

/// The flags after `--` that a build in units would not keep the meaning of: they ask for the whole
/// program in one text, for files of the compiler's own beside the C it is given, or to be told something of the code it writes, or
/// stand in a file (`@flags`), where nobody sees which they are.
fn needs_one_text(flag: &str) -> bool {
    const STARTS: [&str; 23] = [
        "-fwhole-program", "-fprofile", "-fauto-profile", "-fbranch-prob", "-ftest-coverage", "--coverage", "-save-temps", "--save-temps", "-M", "-dump", "-fdump", "-fplugin", "-gsplit-dwarf", "-ftime-trace",
        "-fstack-usage", "-fcallgraph-info", "-fsave-optimization-record", "-foptimization-record", "-fopt-info", "-Rpass", "-fanalyzer", "-Wframe-larger-than", "-Wstack-usage",
    ];
    flag.starts_with('@') || STARTS.iter().any(|start| flag.starts_with(start)) || matches!(flag, "-v" | "-###" | "-time" | "-ftime-report" | "-fmem-report" | "-combine" | "-Q" | "-H")
}

/// What every unit is compiled with besides the flags of the build: a section for each function and each variable, so that the
/// linker leaves out what nothing calls, and none of them in the one GCC and Clang once kept for variables without a value.
const SECTIONS: [&str; 3] = ["-ffunction-sections", "-fdata-sections", "-fno-common"];

/// Compiles the C `code` of a program in units beside each other, or takes the objects the cache
/// has of them. `cc`: the whole command that builds the program, in the folder `work`.
/// `lent`: units have bodies of functions of others, which only a build that optimises has any
/// use for.
pub fn build(cc: &Command, code: &str, work: &Path, lent: bool) -> Result<Built, Not> {
    let words: Vec<String> = cc.get_args().map(|arg| arg.to_string_lossy().into_owned()).collect();
    // A program for two processors goes through the preprocessor for each.
    let processors = words.iter().filter(|word| *word == "-arch").count();
    if words.iter().any(|word| needs_one_text(word)) || processors > 1 || crate::cc::has_unknown_word(cc.get_args()) {
        return Err(Not::Asked);
    }
    // A debugger and a sanitizer read the lines of SG; nothing else does.
    let debugged = crate::cc::is_debugged(words.iter());
    let lines = debugged || words.iter().any(|word| word.starts_with("-fsanitize"));
    let compiler = cc.get_program().to_owned();
    let flags = crate::cc::compile_only(cc.get_args());
    let before = before(code, lines);
    let (source, mut said, headers) = match preprocessed_here(&compiler, &flags, &before, lines, work) {
        Some(made) => made,
        None => preprocessed(&compiler, &flags, &before, lines, work)?,
    };
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    let clang = crate::cc::is_clang(&compiler.to_string_lossy());
    // The aliases are the assembler's, which a build that writes no machine code before it links has no use for.
    let form = Form { lines, aliased: debugged && cfg!(target_os = "linux") && !words.iter().any(|word| word.starts_with("-flto")), nowhere: debugged && !clang, nests: (lent && !clang).then_some(NESTS) };
    let units = units(&source, &before, &Sizes::measured(lent), form, threads)?;
    drop(source);
    // The flags of each kind of unit, and the sum of all an object is made with besides its text.
    let of_kind = |quick: bool| {
        let mut flags = crate::cc::unit_flags(&compiler, &flags, !quick);
        flags.extend(SECTIONS.map(std::ffi::OsString::from));
        // See `Form::aliased`: Clang can leave out what a function is called for the linker.
        if debugged && cfg!(target_os = "macos") && clang {
            flags.extend(["-mllvm", "-dwarf-linkage-names=Abstract"].map(std::ffi::OsString::from));
        }
        if debugged && clang {
            flags.extend(["-Xclang", "-fdebug-compilation-dir", "-Xclang", "."].map(std::ffi::OsString::from));
        }
        // It would say of each folder of headers that a text without its preprocessor has no use for it.
        if clang {
            flags.push("-Qunused-arguments".into());
        }
        crate::cc::made_with(&compiler, &flags).map(|sum| (flags, sum))
    };
    let kinds = [of_kind(false)?, of_kind(true)?];
    let places = Places { cache: crate::cc::kept_folder("units").ok(), writable: std::sync::OnceLock::new(), work };
    // The largest first, so that none of them is left alone at the end.
    let mut order: Vec<usize> = (0..units.len()).collect();
    order.sort_by_key(|unit| std::cmp::Reverse(units[*unit].text.len()));
    let made = beside(threads, units.len(), || (), |(), turn| {
        let unit = &units[order[turn]];
        let (flags, with) = &kinds[usize::from(unit.quick)];
        let mut sum = with.clone();
        sum.update(&unit.text);
        unit.object(&crate::sha256::hex(&sum.finish()[..16]), &compiler, flags, &places)
    });
    crate::cc::units_done();
    let mut objects = vec![PathBuf::new(); units.len()];
    let mut any_new = false;
    for (turn, made) in made.into_iter().enumerate() {
        let Object { path, told, new } = made?;
        objects[order[turn]] = path;
        said.extend(told);
        any_new |= new;
    }
    if let Some(folder) = places.cache.filter(|_| any_new) {
        crate::cc::sweep_units(&folder);
    }
    // The C compiler of macOS writes the `.dSYM` a debugger reads where it links what it compiled itself.
    if debugged && cfg!(target_os = "macos") {
        let nothing = work.join("nothing.c");
        std::fs::write(&nothing, "typedef int sg_nothing;\n").map_err(|error| format!("cannot write {}: {error}", nothing.display()))?;
        objects.push(nothing);
    }
    Ok(Built { objects, said, lent, own: before.own, headers })
}

/// The C as it comes out of the preprocessor, what that said of the program's own files of C (`#warning`), and the files it took in.
type Preprocessed = (Vec<u8>, Vec<u8>, std::collections::BTreeSet<PathBuf>);

/// What `preprocessed` gives, for less: the front of the C comes from the cache (`front.rs`), and what is made for the program is read
/// here (`macros.rs`). None where all of it has to go through the C compiler's own preprocessor: the program has files of C of its own,
/// there is no cache, or something in it is not read here.
fn preprocessed_here(compiler: &std::ffi::OsStr, flags: &[std::ffi::OsString], before: &Before, lines: bool, work: &Path) -> Option<Preprocessed> {
    let (front, made) = before.text.split_once(MADE).filter(|_| !before.own)?;
    // The line the C made for the program begins in, by the last mark before it.
    let begins = lines.then(|| front.rsplit_once("#line ")).flatten().and_then(|(_, rest)| {
        let (mark, rest) = rest.split_once('\n')?;
        let (number, file) = mark.split_once(' ')?;
        Some((number.parse::<usize>().ok()? + rest.matches('\n').count(), file))
    });
    if lines && begins.is_none() {
        return None;
    }
    let front = crate::front::Front::of(compiler, flags, front, lines, work)?;
    let made = crate::macros::taken_out(made.as_bytes(), front.macros(), begins)?;
    let end: &[u8] = if front.text().ends_with(b"\n") { b"" } else { b"\n" };
    Some(([front.text(), end, MADE.as_bytes(), &made].concat(), Vec::new(), front.taken_in))
}

/// Runs the preprocessor. The files of C of the program are taken in under their whole path; what they take in lies beside them.
fn preprocessed(compiler: &std::ffi::OsStr, flags: &[std::ffi::OsString], before: &Before, lines: bool, work: &Path) -> Result<Preprocessed, Not> {
    let (given, out, rule) = (work.join("units.c"), work.join("units.i"), work.join("units.d"));
    std::fs::write(&given, &before.text).map_err(|error| format!("cannot write {}: {error}", given.display()))?;
    let mut preprocess = Command::new(compiler);
    preprocess.args(flags).arg("-E");
    if !lines && !before.own {
        preprocess.arg("-P");
    }
    let ran = preprocess.args(["-MD", "-MF"]).arg(&rule).arg("-o").arg(&out).arg(&given).stdin(std::process::Stdio::null()).output().map_err(|error| format!("the C compiler could not be run: {error}"))?;
    if !ran.status.success() {
        return Err(if before.own { Not::Asked } else { Not::Failed(crate::cc::first_lines(&ran.stderr)) });
    }
    let source = std::fs::read(&out).map_err(|error| format!("cannot read {}: {error}", out.display()))?;
    let headers = crate::front::taken_in(&std::fs::read_to_string(&rule).unwrap_or_default()).into_iter().filter(|file| *file != given).collect();
    Ok(match before.own {
        true => (if lines { source } else { marks_of_own(&source) }, ran.stderr, headers),
        false => (source, Vec::new(), headers),
    })
}

/// What comes out of the preprocessor with no mark of lines but those of the program's own files of C, for which it was asked
/// for them: the others name the folder of this build and the lines of its C, which the next edit moves.
fn marks_of_own(source: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(source.len());
    let mut own = false;
    for line in source.split_inclusive(|b| *b == b'\n') {
        own = (own || line.starts_with(OWN_BEGINS.as_bytes())) && !line.starts_with(OWN_ENDS.as_bytes());
        if own || line_mark(line).is_none() {
            out.extend_from_slice(line);
        }
    }
    out
}

/// Where the objects of units lie: the folder of the cache, if there is one, and that of this build, for what the cache cannot keep.
struct Places<'w> {
    cache: Option<PathBuf>,
    /// Asked for the first object that is not there.
    writable: std::sync::OnceLock<bool>,
    work: &'w Path,
}

/// The object of a unit.
struct Object {
    path: PathBuf,
    /// What the C compiler said of it, where it holds the program's own C.
    told: Vec<u8>,
    /// It was compiled now, not taken from the cache.
    new: bool,
}

impl Unit {
    /// Its object: that of the cache, or one compiled now under `key`.
    fn object(&self, key: &str, compiler: &std::ffi::OsStr, flags: &[std::ffi::OsString], places: &Places) -> Result<Object, Not> {
        let own_c = self.name.starts_with(C_FILES);
        // What a file of C has the assembler take in changes without a word of its text.
        let cache = places.cache.as_deref().filter(|_| !(own_c && [&b".incbin"[..], b".include"].iter().any(|word| self.text.windows(word.len()).any(|part| part == *word))));
        let named = |folder: &Path| (folder.join(format!("{key}.o")), folder.join(format!("{key}.txt")));
        if let Some((path, words)) = cache.map(named).filter(|(path, _)| kept(path)) {
            let told = if own_c && kept(&words) { std::fs::read(&words).unwrap_or_default() } else { Vec::new() };
            return Ok(Object { path, told, new: false });
        }
        let folder = cache.filter(|folder| *places.writable.get_or_init(|| crate::cc::can_be_written(folder))).unwrap_or(places.work);
        let (path, words) = named(folder);
        // The tests build many programs at once, two of which may have the same unit.
        let name = crate::cc::unlike(key);
        let (c_file, fresh) = (places.work.join(format!("{name}.i")), folder.join(format!("{name}.o")));
        std::fs::write(&c_file, &self.text).map_err(|error| format!("cannot write {}: {error}", c_file.display()))?;
        let mut compile = Command::new(compiler);
        compile.args(flags);
        if !own_c {
            compile.arg("-w");
        }
        let ran = crate::cc::compiled(compile.arg("-c").arg("-o").arg(&fresh).arg(&c_file), crate::cc::What::Unit).map_err(|error| format!("the C compiler could not be run: {error}"))?;
        if !ran.status.success() {
            let _ = std::fs::remove_file(&fresh);
            return Err(if own_c { Not::Asked } else { Not::Failed(format!("the unit {}: {}", self.name, crate::cc::first_lines(&ran.stderr))) });
        }
        if own_c && !ran.stderr.is_empty() {
            let _ = crate::cc::write_new(&words, &ran.stderr);
        }
        crate::cc::place(&fresh, &path)?;
        Ok(Object { path, told: if own_c { ran.stderr } else { Vec::new() }, new: true })
    }
}

/// Whether the cache has an object, whose time then says in which half of a day it was last used, so that what a build is
/// about to link is never as old as what `sweep_units` takes away. The linker of macOS writes the time of each object into
/// the program, and a debugger leaves out one whose time is another by then: builds beside each other give it the same.
pub(crate) fn kept(object: &Path) -> bool {
    const HALF_A_DAY: u64 = 12 * 60 * 60;
    let Some(modified) = crate::cc::is_there(object).and_then(|known| known.modified().ok()) else { return false };
    let seconds = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |now| now.as_secs());
    let half = std::time::UNIX_EPOCH + std::time::Duration::from_secs(seconds - seconds % HALF_A_DAY);
    if modified < half {
        let _ = std::fs::File::options().write(true).open(object).and_then(|file| file.set_modified(half));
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A long function that goes round a loop in a loop stands for itself, for GCC in a build that optimises.
    #[test]
    fn a_nest_of_loops_is_not_written_into_its_caller() {
        for (body, much, apart) in [
            ("for (;;) { for (;;) { a += f_two(a)MORE; } }", 100, true),
            ("for (;;) { for (;;) { a += f_two(a)MORE; } }", 10, false),
            ("for (;;) { a += f_two(a)MORE; } for (;;) { a += f_two(a); }", 100, false),
            ("while (a < 9) do { a++; } while (0); a += f_two(a)MORE;", 100, false),
        ] {
            let c = THREE_FILES.replace("for (long i = 0; i < a; i++) { a += f_two(i); }", &body.replace("MORE", &sum(0, much)));
            let before = before(&c, false);
            for nests in [None, Some(NESTS)] {
                let units = units(before.text.as_bytes(), &before, &Sizes::measured(true), Form { nests, ..Form::default() }, 1).unwrap();
                let one = text_of(&units, "own-a.sg");
                assert_eq!(one.contains("__attribute__((noinline))  long f_one(long a) {"), apart && nests.is_some(), "{body}: {one}");
            }
        }
    }

    /// What the items of `c` are, each with the names it gives.
    fn items(c: &str) -> Vec<(Kind, String)> {
        let text = scan(c.as_bytes()).unwrap_or_else(|error| panic!("{error}: {c}"));
        text.items.iter().map(|item| (item.kind, said(&text, text.given(item)))).collect()
    }

    fn said(text: &Text, names: &[u32]) -> String {
        names.iter().map(|name| String::from_utf8_lossy(text.name(*name)).into_owned()).collect::<Vec<_>>().join(" ")
    }

    /// The function `name` of a text, with that text.
    fn function(c: &str, name: &str, mut look: impl FnMut(&Text, &Item)) {
        let text = scan(c.as_bytes()).unwrap_or_else(|error| panic!("{error}: {c}"));
        let item = text.items.iter().find(|item| item.kind == Kind::Function && said(&text, text.given(item)) == name).unwrap_or_else(|| panic!("no function {name} in {c}"));
        look(&text, item);
    }

    /// The units of a program: `c` is what `sg` writes, with the marks that say which file of SG a function comes from.
    fn parted(c: &str) -> Vec<Unit> {
        let before = before(c, false);
        units(before.text.as_bytes(), &before, &Sizes::measured(true), Form::default(), 2).unwrap()
    }

    fn text_of<'u>(units: &'u [Unit], name: &str) -> &'u str {
        let named: Vec<&Unit> = units.iter().filter(|unit| unit.name.starts_with(name)).collect();
        assert_eq!(named.len(), 1, "{name}: {:?}", units.iter().map(|unit| &unit.name).collect::<Vec<_>>());
        std::str::from_utf8(&named[0].text).unwrap()
    }

    /// The C of programs comes out as the C compiler's own preprocessor has it, word for word, and each in its line for a debugger.
    #[cfg(unix)]
    #[test]
    fn the_c_is_read_as_the_c_compiler_reads_it() {
        let Ok(compiler) = crate::cc::compiler() else { return };
        for (program, release) in [("hello.sg", true), ("log_summary.sg", true), ("log_summary.sg", false), ("queue", true), ("sql", true), ("sql", false), ("../tests/cases/ok_math_more.sg", true)] {
            let sources = crate::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("examples").join(program), false).unwrap();
            let code = crate::emit_c_sources(&sources, !release).unwrap_or_else(|_| panic!("{program}"));
            let flags = if release { ["-O3", "-DNDEBUG"] } else { ["-O0", "-g"] }.map(std::ffi::OsString::from);
            let before = before(&code, !release);
            let work = crate::cc::Work::new().unwrap();
            let Ok((whole, _, headers)) = preprocessed(compiler.as_ref(), &flags, &before, !release, work.path()) else { panic!("{program}") };
            let (here, _, taken_in) = preprocessed_here(compiler.as_ref(), &flags, &before, !release, work.path()).expect("nothing in it is left to the C compiler");
            let (whole, here) = (crate::macros::words(&whole, !release), crate::macros::words(&here, !release));
            let other = whole.iter().zip(&here).position(|(one, other)| one != other).or_else(|| (whole.len() != here.len()).then_some(whole.len().min(here.len())));
            if let Some(at) = other {
                panic!("{program}, release {release}: {:?} and not {:?}", &here[at.saturating_sub(5)..(at + 5).min(here.len())], &whole[at.saturating_sub(5)..(at + 5).min(whole.len())]);
            }
            assert!(whole.len() > 10_000 && headers.iter().all(|header| taken_in.contains(header)), "{program}");
        }
    }

    /// The forms a declaration of C takes in the headers of the systems, in the runtime and in what `sg` writes.
    #[test]
    fn the_items_of_a_text_are_told_apart() {
        use Kind::*;
        for (c, kind, given) in [
            ("typedef struct { int a; } S_Point;", Shown, "S_Point"),
            ("typedef struct node { struct node* next; } node_t, *node_p;", Shown, "node node_t node_p"),
            ("typedef int (*call)(int, void*);", Shown, "call"),
            ("typedef int numbers[4];", Shown, "numbers"),
            ("struct node { struct node* next; };", Shown, "node"),
            ("struct node;", Shown, "node"),
            ("union __attribute__((aligned(16))) wide { long a; char b[16]; };", Shown, "wide"),
            ("enum color { RED, GREEN = 1 << 2, BLUE = f(1, 2), };", Shown, "color RED GREEN BLUE"),
            ("enum { ONE, TWO };", Shown, "ONE TWO"),
            ("extern int printf(const char* restrict form, ...) __attribute__((format(printf, 1, 2)));", Shown, "printf"),
            ("extern char** environ;", Shown, "environ"),
            ("__attribute__((access(read_only, 2, 3))) __typeof__(write) __orig_write __asm__(\"\" \"write\");", Shown, "__orig_write"),
            ("__extension__ typedef long long wide;", Shown, "wide"),
            ("static int f(int a);", Declared, "f"),
            ("int f(int a), g(void);", Declared, "f g"),
            ("static int* f(int (*asked)(int), int n);", Declared, "f"),
            ("static __attribute__((noinline)) _Noreturn void f(void) __attribute__((cold));", Declared, "f"),
            ("static void (*handler(int which))(int);", Declared, "handler"),
            ("static int f(int a) { return a; }", Function, "f"),
            ("static __inline__ __attribute__((__always_inline__, __gnu_inline__)) int f(int a) { return a; }", Function, "f"),
            ("static struct point { int x; } f(void) { struct point p = { 1 }; return p; }", Function, "f"),
            ("static void (*handler(int which))(int) { return table[which]; }", Function, "handler"),
            ("static void __stdcall f(void) { }", Function, "f"),
            ("int (main)(void) { return 0; }", Function, "main"),
            ("static int a = 1, b, *c = &a, d[2] = { 1, 2 };", Variable, "a b c d"),
            ("static int (*table[2])(int) = { f, g };", Variable, "table"),
            ("static int (__cdecl *hook)(int);", Variable, "hook"),
            ("static const char text[] = \"a;{\\\"b\", other[] = \"}\";", Variable, "text other"),
            ("static _Thread_local struct { int a; } here;", Variable, "here"),
            ("struct point { int x; } origin;", Variable, "point origin"),
            ("static __typeof__(int*) q;", Variable, "q"),
            ("static _BitInt(128) wide = 1;", Variable, "wide"),
            ("_Alignas(64) static struct { _Alignas(128) int a; } apart_from;", Variable, "apart_from"),
            ("static int (*f)(void) = (int (*)(void))g;", Variable, "f"),
            ("_Static_assert(sizeof(int) == 4, \"int; is { 4\");", Alone, ""),
            ("__asm__(\".globl x\\nx: ret\");", Alone, ""),
            ("#pragma GCC diagnostic ignored \"-Wunused\"", Pragma, ""),
        ] {
            assert_eq!(items(c), [(kind, given.to_string())], "{c}");
        }
        // One after another, with what may stand between them.
        assert_eq!(items("static int a;;\nstatic char b = '\\'', c = ';';\n# 12 \"x.c\" 2\nstatic int f(void) { return 0x1e+1 + sizeof \"}\"; } int g(void);"), [(Variable, "a".to_string()), (Variable, "b c".to_string()), (Function, "f".to_string()), (Declared, "g".to_string())]);
        for broken in ["static int f(void) {", "static int f(void) { } }", "static char* a = \"b\n\";", "static int a"] {
            assert!(scan(broken.as_bytes()).is_err(), "{broken}");
        }
        // Among what is made for the program a type goes with the lines that pack it. Where they hold more than one item,
        // or stand there for whatever comes, a unit would have the types without them.
        let made = |c: &str| scan(format!("{MADE}\n{c}\n").as_bytes());
        let packed = "#pragma pack(push, 1)\nstruct a { char b; int c; };\n#pragma pack(pop)";
        let text = made(&format!("{packed}\nstruct d {{ int e; }};")).unwrap();
        assert_eq!(text.items.iter().map(|item| (item.kind, &text.bytes[item.from as usize..item.to as usize])).collect::<Vec<_>>(), [(Shown, packed.as_bytes()), (Shown, b"struct d { int e; };")]);
        for lost in ["#pragma pack(push, 4)\nstruct a { int b; };\nstruct c { int d; };\n#pragma pack(pop)", "#pragma pack(4)\nstruct a { int b; };\n#pragma pack()", "#pragma clang assume_nonnull begin\nextern int* a;"] {
            assert!(made(lost).is_err(), "{lost}");
        }
    }

    /// The loops of a function that wait for nothing, however they are written: what they call, and what is called at all.
    #[test]
    fn what_a_loop_calls_is_told() {
        for (body, in_loops, called, loops) in [
            ("a(); for (int i = 0; i < b(); i++) { c(); } d();", "b c", "a b c d", true),
            ("while (a()) b(); c();", "a b", "a b c", true),
            ("do { a(); } while (b()); c();", "a b", "a b c", true),
            ("do a(); while (b()); c();", "a b", "a b c", true),
            ("do { while (a()) b(); c(); } while (d());", "a b c d", "a b c d", true),
            ("for (;;) do a(); while (b()); c();", "a b", "a b c", true),
            // What macros write goes round once.
            ("do { a(); } while (0); b();", "", "a b", false),
            ("while (a()) do { b(); } while ( 0 ); c();", "a b", "a b c", true),
            ("for (;;) if (a()) { b(); } else c(); d();", "a b c", "a b c d", true),
            ("for (;;) if (a()) b(); else { c(); } d();", "a b c", "a b c d", true),
            ("if (a()) { while (b()) { c(); } } d();", "b c", "a b c d", true),
            ("for (;;) for (;;) a(); b();", "a", "a b", true),
            ("while (a > 0) { b = c + 1; }", "", "", true),
            ("a(); b();", "", "a b", false),
            // A loop that awaits takes as long as what it waits for; one in it that does not is one all the same.
            ("while (a()) { sg_go: b(); }", "", "a b", false),
            ("while (a()) { sg_go: b(); while (c()) d(); }", "c d", "a b c d", true),
            // A channel lets most of what waits for it go on at once.
            ("while (a()) { sg_chan_start(); sg_go: b(); }", "a b sg_chan_start", "a b sg_chan_start", true),
            ("while (a()) { sg_go: b(); while (c()) { sg_go: sg_sel_begin(); } }", "a b c sg_sel_begin", "a b c sg_sel_begin", true),
            // A function given to another may be called in a loop there.
            ("sort(list, less);", "less list", "list sort less", false),
            ("x = y; __attribute__((cleanup(gone))) int z;", "", "cleanup", false),
        ] {
            function(&format!("static void f(void) {{ {body} }}"), "f", |text, item| {
                let sorted = |names: &[u32]| {
                    let mut names: Vec<String> = said(text, names).split_whitespace().map(str::to_string).collect();
                    names.sort();
                    names
                };
                let words = |names: &str| {
                    let mut names: Vec<String> = names.split_whitespace().map(str::to_string).collect();
                    names.sort();
                    names
                };
                assert_eq!(sorted(text.calls_in_loops(item)), words(in_loops), "in loops of: {body}");
                assert_eq!(sorted(text.calls(item)), words(called), "called by: {body}");
                assert_eq!((item.loops, item.waits), (loops, body.contains("sg_go")), "{body}");
            });
        }
        // `main` of C gives the program to what runs it once, and may have a loop of its own.
        for (body, in_loops) in [("return on_stack(start, 1);", ""), ("while (a()) b(); return on_stack(start, 1);", "a b start")] {
            function(&format!("int main(void) {{ {body} }}"), "main", |text, item| assert_eq!(said(text, text.calls_in_loops(item)), in_loops, "{body}"));
        }
    }

    /// What a function weighs is what it does: neither its casts nor what stands where it hardly ever comes.
    #[test]
    fn a_function_weighs_what_it_does() {
        let weight = |body: &str| {
            let mut found = 0;
            function(&format!("static long f(long a) {{ {body} }}"), "f", |_, item| found = item.weight);
            found
        };
        assert_eq!(weight("return a + b;"), weight("return ((long)((long)a) + (long)b);"));
        let asked = weight("if (__builtin_expect(a == 0, 0)) { } return a;");
        assert_eq!(asked, weight("if (__builtin_expect(a == 0, 0)) { stop(a, b, c); } return a;"));
        assert_eq!(asked, weight("if (__builtin_expect(a == 0, 0)) stop(a, b, c); return a;"));
        assert_eq!(asked, weight("if (__builtin_expect(a == 0, 0)) { while (b) { c(); } d(); } return a;"));
        assert!(weight("if (__builtin_expect(a == 0, 1)) { go_on(a, b, c); } return a;") > asked);
        assert!(weight("if (a == 0) { go_on(a, b, c); } return a;") > asked);
        assert!(weight("if (__builtin_expect(a, 0) || stop(b, 0)) { stop(a, b, c); } return a;") > weight("if (a || stop(b, 0)) { } return a;"));
    }

    /// What is hardly ever done calls nothing that counts, in a loop or not.
    #[test]
    fn what_hardly_ever_comes_is_told_apart() {
        for (body, usual) in [
            ("while (a()) { if (__builtin_expect(b == 0, 0)) stop(); c(); }", "a c"),
            ("if (__builtin_expect(b == ')', 0)) { x(\"a } \\\" b\"); if (c) y(); } else d();", "d"),
            ("if (__builtin_expect(!b, 0)) x = (pair){ y() }; d();", "d"),
            // Where the usual way leaves, the rest of the block is the other one, up to its end.
            ("if (a()) { if (__builtin_expect(b == c, 1)) return c(); x(); { y(); } z(); } d();", "a c d"),
            ("for (;;) { if (__builtin_expect(b == c, 1)) { a(); if (b > 0) e(); continue; } x(); } d();", "a e d"),
            // (A word before a parenthesis is read as a name that is called; there is no function `return`.)
            ("if (__builtin_expect(b == c, 1)) return (pair){ a() }; x();", "return pair a"),
            ("if (__builtin_expect(b == c, 1)) { if (c > 0) return; a(); } d();", "a d"),
            ("if (__builtin_expect(b == c, 1)) a(); else if (c) x(); else { y(); } d();", "a d"),
            ("if (__builtin_expect(b == c, 1)) a(); elsewhere(); d();", "a elsewhere d"),
            ("f(__builtin_expect(b == c, 0) ? x(b ? y() : z()) : a(), c());", "f a c"),
            ("f(__builtin_expect(b == c, 0) ? b ? x() : y() : a(), c());", "f a c"),
            ("f(__builtin_expect(b == c, 1) ? a(\"?\") : b ? x() : y(), c());", "f a c"),
            ("f((__builtin_expect(b == c, 1) ? a() : x()) + c());", "f a c"),
            ("if (__builtin_expect(b == c, c > 0)) a(); d();", "a d"),
            ("while (__builtin_expect(b == c, 1)) a(); d();", "a d"),
        ] {
            function(&format!("static void f(void) {{ {body} }}"), "f", |text, item| assert_eq!(said(text, text.calls(item)), usual, "{body}"));
        }
    }

    /// Three files of a program: `f_one` goes round a loop that calls `f_two` of another, and `f_large` is called here and there, in no loop.
    const THREE_FILES: &str = "static long f_one(long a);\nstatic long f_two(long a);\nstatic long f_large(long a);\nstatic long f_other(long a);\n\
        #line 1 \"/x/a.sg\"\nstatic long f_one(long a) {\n    for (long i = 0; i < a; i++) { a += f_two(i); }\n    return a;\n}\n\
        #line 1 \"/x/b.sg\"\nstatic long f_two(long a) {\n    return a * 2 + 1;\n}\n\
        static long f_large(long a) {\n    return a + b_1 + b_2 + b_3 + b_4 + b_5 + b_6 + b_7 + b_8;\n}\n\
        #line 1 \"/x/main.sg\"\nstatic long f_other(long a) {\n    return f_large(a) - f_one(a);\n}\n\
        int main(void) {\n    return (int)(f_one(3) + f_two(4) + f_large(5) + f_other(6));\n}\n";

    #[test]
    fn a_loop_has_the_body_it_calls_and_nothing_else_has() {
        let units = parted(THREE_FILES);
        let (one, two, large, main) = (text_of(&units, "own-a.sg"), text_of(&units, "own-b.sg-quick"), text_of(&units, "own-b.sg."), text_of(&units, "own-main.sg"));
        // Each stands once, seen by the others under a name no C has, and hidden.
        assert!(one.contains("long f_one(long a) {") && !one.contains("static long f_one"), "{one}");
        assert!(large.contains("__attribute__((visibility(\"hidden\")))  long f_large(long a) __asm__(\"sg.f_large\") ;"), "{large}");
        assert!(main.contains("long f_one(long a) __asm__(\"sg.f_one\") ;"), "{main}");
        assert!(main.contains("int main(void) {"), "{main}");
        // The loop has a copy of its own of what it calls; `main`, which calls it once, has it as it is that small.
        assert!(one.contains("static long f_two(long a) {\n    return a * 2 + 1;\n}"), "{one}");
        assert!(main.contains("static long f_two(long a) {"), "{main}");
        assert!(!main.contains("b_8") && !one.contains("f_large"), "{main}{one}");
        // Then nothing calls it where it stands, and no code is made of it there.
        assert!(two.contains("static long f_two(long a) {"), "{two}");
        // What only one other calls stands beside that one.
        assert!(main.contains("static long f_other(long a) {"), "{main}");
        // A build that does not optimise has no body twice.
        let before = before(THREE_FILES, false);
        for unit in super::units(before.text.as_bytes(), &before, &Sizes::measured(false), Form::default(), 1).unwrap() {
            let text = String::from_utf8(unit.text).unwrap();
            assert_eq!(text.contains("return a * 2 + 1;"), unit.name.starts_with("own-b.sg-quick"), "{}", unit.name);
        }
    }

    /// The names `from` to `to` added up, which weigh as many as they are.
    fn sum(from: u32, to: u32) -> String {
        (from..to).map(|number| format!(" + b_{number}")).collect()
    }

    /// A copy of a function of the runtime that would have to call what it has beside it there is not made: a loop has the bodies of
    /// both or of none. Any other function, and one of the runtime that is `inline`, is lent as far as the way goes.
    #[test]
    fn a_body_of_the_runtime_is_lent_with_what_it_calls_or_not_at_all() {
        let reads = |much: u32| {
            format!(
                "static long NAME_digits(long a) {{\n    return a{};\n}}\nHOW long NAME_reader(long a) {{\n    return NAME_digits(a) * NAME_digits(a + 1){};\n}}\n",
                sum(0, much),
                sum(500, 510)
            )
        };
        let rest = "#line 1 \"/x/a.sg\"\nstatic long f_one(long a) {\n    for (long i = 0; i < a; i++) { a += NAME_reader(i); }\n    return a;\n}\n\
             #line 1 \"/x/main.sg\"\nstatic long f_plain(long a) {\n    return NAME_reader(a) + NAME_digits(a);\n}\n\
             int main(void) {\n    return (int)(f_one(3) + f_plain(4));\n}\n";
        for (much, how, name, file, lent) in [
            (20, "static", "sg", "", (true, true)),
            (390, "static", "sg", "", (false, false)),
            (390, "static inline", "sg", "", (true, false)),
            (390, "static", "f", "#line 1 \"/x/b.sg\"\n", (true, false)),
        ] {
            let units = parted(&format!("{file}{}{rest}", reads(much)).replace("NAME", name).replace("HOW", how));
            let one = text_of(&units, "own-a.sg");
            let has = |what: &str| one.contains(&format!("long {name}_{what}(long a) {{"));
            assert_eq!((has("reader"), has("digits")), lent, "{much} {how} {name}: {one}");
        }
    }

    /// A loop of a function that is lent has the bodies it would have where the function stands, however little is left on the way.
    #[test]
    fn a_loop_that_is_lent_has_the_bodies_it_calls() {
        let units = parted(&format!(
            "static long f_one(long a);\nstatic long f_reader(long a);\nstatic long f_same(long a);\nstatic long f_plain(long a);\n\
             #line 1 \"/x/a.sg\"\nstatic long f_one(long a) {{\n    for (long i = 0; i < a; i++) {{ a += f_reader(i); }}\n    return a;\n}}\n\
             #line 1 \"/x/b.sg\"\nstatic long f_reader(long a) {{\n    while (f_same(a)) {{ a = a{}; }}\n    return a;\n}}\n\
             #line 1 \"/x/c.sg\"\nstatic long f_same(long a) {{\n    return a{};\n}}\n\
             #line 1 \"/x/main.sg\"\nstatic long f_plain(long a) {{\n    return f_reader(a) + f_same(a);\n}}\n\
             int main(void) {{\n    return (int)(f_one(3) + f_plain(4));\n}}\n",
            sum(0, 360),
            sum(400, 460)
        ));
        let one = text_of(&units, "own-a.sg");
        assert!(one.contains("long f_reader(long a) {") && one.contains("long f_same(long a) {"), "{one}");
    }

    /// Of a function it only calls a unit has the declaration and nothing its body names, also where the body is all that declares it:
    /// what the body calls is then known to be called there alone.
    #[test]
    fn a_unit_has_nothing_of_a_body_it_does_not_have() {
        let units = parted(&format!(
            "#line 1 \"/x/b.sg\"\nstatic long f_inner(long a) {{\n    return a{};\n}}\n\
             static long f_large(long a) {{\n    return f_inner(a) + f_inner(a + 1){};\n}}\n\
             #line 1 \"/x/c.sg\"\nstatic long f_other(long a) {{\n    return a ? f_large(a) : f_other(a + 1);\n}}\n\
             #line 1 \"/x/main.sg\"\nint main(void) {{\n    return (int)(f_large(3) + f_other(4));\n}}\n",
            sum(0, 20),
            sum(30, 60)
        ));
        let (large, main) = (text_of(&units, "own-b.sg"), text_of(&units, "own-main.sg"));
        assert!(main.contains("__asm__(\"sg.f_large\")") && !main.contains("f_inner"), "{main}");
        assert!(large.contains("static long f_inner(long a) {") && !large.contains("sg.f_inner"), "{large}");
    }

    /// What a loop calls is gone through in each of its rounds however long it is, and so is what that calls; what is further away
    /// is not counted as called by the loop.
    #[test]
    fn a_long_function_on_the_way_counts_as_a_short_one() {
        let units = parted(&format!(
            "static long f_one(long a);\nstatic long f_long(long a);\nstatic long f_next(long a);\nstatic long f_last(long a);\n\
             #line 1 \"/x/a.sg\"\nstatic long f_one(long a) {{\n    for (long i = 0; i < a; i++) {{ a += f_long(i); }}\n    return a;\n}}\n\
             #line 1 \"/x/b.sg\"\nstatic long f_long(long a) {{\n    return f_next(a){};\n}}\n\
             #line 1 \"/x/c.sg\"\nstatic long f_next(long a) {{\n    return f_last(a){};\n}}\n\
             #line 1 \"/x/d.sg\"\nstatic long f_last(long a) {{\n    return a{};\n}}\n\
             #line 1 \"/x/main.sg\"\nint main(void) {{\n    return (int)(f_one(3) + f_long(4) + f_next(5) + f_last(6));\n}}\n",
            sum(0, 300),
            sum(300, 350),
            sum(400, 440)
        ));
        let quick: Vec<(&str, bool)> = units.iter().map(|unit| (unit.name.as_str(), unit.quick)).collect();
        assert_eq!(quick, [("own-a.sg-quick.0", true), ("own-b.sg-quick.0", true), ("own-c.sg-quick.0", true), ("own-d.sg.0", false), ("own-main.sg.0", false)]);
    }

    /// A function that goes round a loop, or that a loop calls, is worth all the optimisation there is; the others are not.
    #[test]
    fn what_no_loop_leads_to_is_compiled_calmly() {
        let units = parted(THREE_FILES);
        let quick: Vec<(&str, bool)> = units.iter().map(|unit| (unit.name.as_str(), unit.quick)).collect();
        assert_eq!(quick, [("own-a.sg-quick.0", true), ("own-b.sg.0", false), ("own-b.sg-quick.0", true), ("own-main.sg.0", false)]);
        // One that waits in its loop goes round it as any other where the answer is there already. What it calls is no more for that, and
        // no copy of it goes with it.
        let waiting = parted(&THREE_FILES.replace("{ a += f_two(i); }", "{ sg_go: a += f_large(i); }"));
        let quick: Vec<(&str, bool)> = waiting.iter().map(|unit| (unit.name.as_str(), unit.quick)).collect();
        assert_eq!(quick, [("own-a.sg-quick.0", true), ("own-b.sg.0", false), ("own-main.sg.0", false)]);
        assert!(!text_of(&waiting, "own-a.sg").contains("b_8"));
        // A loop in what is always written into a function is one of that function.
        const ROUND: &str = "__attribute__((always_inline)) static inline long f_round(long a) { while (a > 9) { a /= 2; } return a; }\n";
        let round = parted(&format!("{ROUND}{}", THREE_FILES.replace("return a + b_1", "return f_round(a) + b_1")));
        let quick: Vec<(&str, bool)> = round.iter().map(|unit| (unit.name.as_str(), unit.quick)).collect();
        assert_eq!(quick, [("own-a.sg-quick.0", true), ("own-b.sg-quick.0", true), ("own-main.sg.0", false)]);
    }

    /// What is given to a loop that is always written into its caller is called there, as the comparison of a sort is: its body goes
    /// with it, however else its address is used.
    #[test]
    fn what_is_given_to_a_loop_goes_with_it() {
        const SORT: &str = "__attribute__((always_inline)) static inline long f_sort(long a, long (*by)(long)) { while (by(a) > 9) { a /= 2; } return a; }\n";
        let kept = "static long (*const f_kept[])(long) = { f_large };\n#line 1 \"/x/main.sg\"";
        let given = THREE_FILES.replace("#line 1 \"/x/main.sg\"", kept).replace("    for (long i = 0; i < a; i++) { a += f_two(i); }", "    a = f_sort(a, f_large);").replace("f_large(5)", "f_kept[a_1](5)").replace("b_8", "b_8 + b_9 + b_10 + b_11 + b_12");
        let one = parted(&format!("{SORT}{given}"));
        let one = text_of(&one, "own-a.sg-quick");
        assert!(one.contains("extern __inline__ __attribute__((gnu_inline))  long f_large(long a) {"), "{one}");
    }

    /// A function whose address is used is one and the same everywhere: a body another unit has is only to be written into its callers.
    #[test]
    fn a_function_whose_address_is_used_stands_once() {
        let units = parted(&THREE_FILES.replace("(int)(f_one(3)", "(int)(f_one((long)&f_two)"));
        let one = text_of(&units, "own-a.sg");
        assert!(one.contains("extern __inline__ __attribute__((gnu_inline))  long f_two(long a) {"), "{one}");
        let two = text_of(&units, "own-b.sg-quick");
        assert!(two.contains("long f_two(long a) __asm__(\"sg.f_two\") ;") && !two.contains("static long f_two"), "{two}");
    }

    /// The units an edit changes: those of the function that changed, and those that have its body.
    #[test]
    fn an_edit_changes_the_units_it_touches() {
        let changed = |edited: &str| {
            let old = parted(THREE_FILES);
            let mut changed: Vec<String> = parted(edited).into_iter().filter(|unit| !old.iter().any(|before| before.name == unit.name && before.text == unit.text)).map(|unit| unit.name).collect();
            changed.sort();
            changed
        };
        assert_eq!(changed(THREE_FILES), [""; 0]);
        assert_eq!(changed(&THREE_FILES.replace("b_1 + b_2", "b_2 + b_1")), ["own-b.sg.0"]);
        assert_eq!(changed(&THREE_FILES.replace("a * 2 + 1", "a * 2 + 3")), ["own-a.sg-quick.0", "own-b.sg-quick.0", "own-main.sg.0"]);
        assert_eq!(changed(&THREE_FILES.replace("f_two(4)", "f_two(7)")), ["own-main.sg.0"]);
        // One function more is in its own file's unit, and moves the lines of what comes after it.
        let more = THREE_FILES.replace("#line 1 \"/x/b.sg\"\n", "static long f_new(long a) {\n    return a ? f_new(a - 1) : f_one(a);\n}\n#line 4 \"/x/b.sg\"\n").replace("f_one(3)", "f_new(3)");
        assert_eq!(changed(&more), ["own-a.sg-quick.0", "own-main.sg.0"]);
    }

    /// The units of a program are short, for an edit waits for one of them. They are longer where it waits for `sg` and the linker
    /// instead: in a large program, and in a build that does not optimise.
    #[test]
    fn units_are_as_long_as_the_program_asks_for() {
        let length = |count: u32, lent: bool| {
            let functions: String = (0..count).map(|number| format!("static long f_n{number}(long a) {{\n    return a{};\n}}\n", sum(0, 100))).collect();
            let calls: String = (0..count).map(|number| format!(" + f_n{number}(a)")).collect();
            let c = format!("#line 1 \"/x/a.sg\"\n{functions}#line 1 \"/x/main.sg\"\nstatic long f_all(long a) {{\n    return a{calls};\n}}\nint main(void) {{\n    long a = 1;\n    return (int)(f_all(a){calls});\n}}\n");
            let before = before(&c, false);
            let units = units(before.text.as_bytes(), &before, &Sizes::measured(lent), Form::default(), 2).unwrap();
            functions.len() / units.iter().filter(|unit| unit.name.starts_with("own-a.sg")).count()
        };
        let short = length(200, true);
        assert!((4_000..7_000).contains(&short), "{short} bytes of C in a unit");
        for longer in [length(200, false), length(3_200, true)] {
            assert!((8_000..14_000).contains(&longer), "{longer} bytes of C in a unit");
        }
    }

    /// For a debugger what a unit shows the others keeps its name in the C, and its lines are those of the file of SG; what `sg`
    /// writes itself has the same lines in every program.
    #[test]
    fn a_debugger_finds_the_names_of_the_c() {
        let c = THREE_FILES.replace("static long f_other(long a);\n", "static long f_other(long a);\nstatic long s_count = 3, s_most;\nstatic _Thread_local long s_mine;\n").replace("b_1", "s_count++ + s_mine").replace("f_two(4)", "f_two(s_count + s_mine)");
        let before = before(&format!("{c}#line 90 \"main.c\"\nvoid start(void) {{ main(); }}\n"), true);
        let source = before.text.replace("#line ", "# ");
        let units = super::units(source.as_bytes(), &before, &Sizes::measured(false), Form { lines: true, aliased: true, nowhere: true, nests: None }, 1).unwrap();
        let (large, main) = (text_of(&units, "own-b.sg."), text_of(&units, "own-main.sg"));
        assert!(large.contains("# 4 \"/x/b.sg\"\n__attribute__((used)) static long f_large(long a) {"), "{large}");
        assert!(large.contains("}\n__asm__(\".set sg.f_large, f_large\\n.globl sg.f_large\\n.hidden sg.f_large\\n\");"), "{large}");
        assert!(main.contains("long f_large(long a) __asm__(\"sg.f_large\") ;"), "{main}");
        let all: String = units.iter().map(|unit| std::str::from_utf8(&unit.text).unwrap()).collect();
        assert!(units.iter().all(|unit| unit.text.starts_with(b"# 1 \"sg.c\"\n# 1 \".//\"\n# 1 \"sg.c\"\n")), "{all}");
        for part in ["__attribute__((used)) static long s_count = 3, s_most;\n__asm__(\".set sg.s_count, s_count\\n.globl sg.s_count\\n.hidden sg.s_count\\n\");\n__asm__(\".set sg.s_most, s_most", "long s_mine __asm__(\"sg.s_mine\") ;", "# 1\nvoid start(void) {"] {
            assert!(all.contains(part), "{part}: {all}");
        }
        assert!(!all.contains("main.c") && !all.contains(".set sg.s_mine"), "{all}");
        let marked = "# 4 \"/x/b.sg\"\nint a;\n# 4 \"/x/b.sg\"\n}\n# 9 \"/x/c.h\" 3\nint b;\n# 5 \"/x/c.h\"\nint c;\n# 5 \"/x/c.h\"\n";
        assert_eq!(String::from_utf8(files_named_once(marked.as_bytes())).unwrap(), "# 4 \"/x/b.sg\"\nint a;\n# 4\n}\n# 9 \"/x/c.h\" 3\nint b;\n# 5 \"/x/c.h\"\nint c;\n# 5\n");
    }

    /// The names `sg` numbers in the order it writes them are told by the function they are in, so that one more in one function
    /// leaves the others as they were.
    #[test]
    fn a_place_is_named_by_its_function() {
        // The place of `f_one` is the first or, with one more function before it, the third.
        let program = |more: &str, first: u32| {
            let second = first + 1;
            format!(
                "static const char sg_loc_{first}[] = \"a:1\";\nstatic const char sg_loc_{second}[] = \"b:1\";\nextern void sg_fail(const char* at);\nstatic long f_one(long a);\nstatic long f_two(long a);\n\
                 #line 1 \"/x/a.sg\"\nstatic long f_one(long a) {{\n    {more}sg_fail(sg_loc_{first}); return a + b_1 + b_2 + b_3 + b_4 + b_5;\n}}\n\
                 #line 1 \"/x/b.sg\"\nstatic long f_two(long a) {{\n    return f_one(a) + 1;\n}}\nint main(void) {{\n    sg_fail(sg_loc_{second}); return (int)(f_one(1) + f_two(2));\n}}\n"
            )
        };
        let (old, new) = (parted(&program("", 0)), parted(&program("a++; ", 7)));
        assert!(text_of(&new, "own-b.sg").contains("sg_fail(sgp_0_main)"), "{}", text_of(&new, "own-b.sg"));
        assert!(text_of(&new, "own-a.sg").contains("a++; sg_fail(sgp_0_f_one)"), "{}", text_of(&new, "own-a.sg"));
        assert_eq!(text_of(&old, "own-b.sg"), text_of(&new, "own-b.sg"));
        assert_eq!(text_of(&old, "places"), text_of(&new, "places"));
    }

    /// A file of C of the program stands in one unit as it is, with what follows it, which may use what it has.
    #[test]
    fn a_file_of_c_is_never_cut() {
        let c = "static long f_one(long a);\n#line 1 \"/x/a.sg\"\nstatic long f_one(long a) {\n    return a;\n}\n#include \"/x/own.c\"\nstatic long own_glue(long a) { return f_one(a) + twice(a); }\nstatic inline int* own_kept(void) { return &kept; }\nint main(void) { return (int)own_glue(1); }\n";
        let before = before(c, false);
        assert!(before.own);
        let source = before.text.replace("#include \"/x/own.c\"\n", "# 1 \"/x/own.c\" 1\nstatic int twice(int a) { return 2 * a; }\nint seen_outside;\nstatic int kept;\n# 2 \"sg.c\" 2\n");
        let source = String::from_utf8(marks_of_own(source.replace("return f_one(a)", "return\n# 5363 \"/tmp/sg-1/units.c\"\nf_one(a)").as_bytes())).unwrap().replace("return\nf_one(a)", "return f_one(a)");
        let units = super::units(source.as_bytes(), &before, &Sizes::measured(true), Form::default(), 1).unwrap();
        let own = text_of(&units, C_FILES);
        for part in ["static int twice(int a) { return 2 * a; }\nint seen_outside;", "long own_glue(long a) { return f_one(a) + twice(a); }", "int main(void)"] {
            assert!(own.contains(part), "{part}: {own}");
        }
        // What nothing calls as well: the C compiler, asked to tell of it, would find `kept` unused.
        assert!(own.contains("int* own_kept(void) { return &kept; }"), "{own}");
        // The C compiler goes into the file from the one it comes back to.
        assert!(own.contains("#line 1 \"sg.c\"\n# 1 \"/x/own.c\" 1\n"), "{own}");
        // Its warnings are told, and none of what stands around it.
        assert!(own.starts_with("# 1 \"sg.c\"\n# 1 \"sg.c\" 3\n") && own.contains("# 2 \"sg.c\" 2\n\n# 1 \"sg.c\" 3\n"), "{own}");
        assert!(units.iter().all(|unit| unit.name.starts_with(C_FILES) == unit.quick || unit.name.starts_with("own-")));
    }

    /// What an attribute says is used stands in a unit though nothing names it, and an `inline` function of a header stands wherever it
    /// is called: whether it has code of its own is the compiler's affair. What the program's own C calls keeps its name.
    #[test]
    fn what_nothing_names_and_what_a_header_has_stand() {
        let c = "typedef int sg_t1;\n__attribute__((used)) static void* const sg_kept[] = { (void*)f_two };\n\
            __inline float headed(float a) {\n    return a + 1;\n}\nextern long value_at2(long a);\nstatic const long sg_k_most_at12 = 3;\n"
            .to_string()
            + &THREE_FILES.replace("b_1", "(long)headed(b_1) + value_at2(sg_k_most_at12)").replace("f_two(4)", "(long)headed(4) + f_two(4)");
        let units = parted(&c.replacen("static long f_one(long a);\n", "", 1).replacen("typedef int sg_t1;\n", "typedef int sg_t1;\nstatic long f_one(long a);\nstatic long f_two(long a);\n", 1));
        let all: String = units.iter().map(|unit| String::from_utf8_lossy(&unit.text).into_owned()).collect();
        assert_eq!(all.matches("sg_kept[] = {").count(), 1, "{all}");
        for unit in ["own-b.sg.", "own-main.sg."] {
            let text = text_of(&units, unit);
            assert_eq!(text.matches("return a + 1;").count(), 1, "{text}");
            assert!(!text.contains("sg.headed"), "{text}");
        }
        assert!(all.contains("value_at2(") && !all.contains("value_at_") && !all.contains("sg_k_most_at12"), "{all}");
    }

    /// Of the pragmas that put something away and take it back with nothing between them, each kind goes with its own.
    #[test]
    fn a_pragma_is_taken_back_by_its_own_kind() {
        let c = |between: &str| format!("#pragma pack(push, 1)\n#pragma GCC diagnostic push\n{between}#pragma pack(pop)\n#pragma GCC diagnostic pop\nstruct s_after {{ char a; long b; }};\n") + &THREE_FILES.replace("b_1", "(long)sizeof(struct s_after)");
        for between in ["", "struct s_packed { char a; long b; };\n"] {
            for unit in parted(&c(between)) {
                let text = String::from_utf8(unit.text).unwrap();
                assert_eq!(text.matches("pack(push").count(), text.matches("pack(pop").count(), "{text}");
                assert_eq!(text.matches("diagnostic push").count(), text.matches("diagnostic pop").count(), "{text}");
            }
        }
        assert_eq!((put_away(b"#pragma GCC diagnostic push"), put_away(b"#pragma pack(push, 8)"), put_away(b"#pragma GCC visibility pop")), (&b"#pragma GCC diagnostic"[..], &b"#pragma pack"[..], &b"#pragma GCC visibility"[..]));
    }

    /// Where a linker misses what the program names and the machine has not, one text would be of no use.
    #[test]
    fn what_a_linker_misses_is_told_from_a_mistake_of_the_parting() {
        let code = "extern int sg_c_gone(int) SG_C(\"gone\");\n";
        for said in [
            "/usr/bin/ld: cannot find -lnowhere: No such file or directory\ncollect2: error: ld returned 1 exit status\n",
            "/usr/bin/ld: /c/units/1.o: in function `f_main':\nsg.c:(.text.f_main+0x8): undefined reference to `gone'\n",
            "ld.lld: error: undefined symbol: gone\n>>> referenced by sg.c\n",
            "Undefined symbols for architecture arm64:\n  \"_gone\", referenced from:\n      _f_main in 1.o\nld: symbol(s) not found for architecture arm64\n",
            "ld: library 'nowhere' not found\n",
            "lld-link: error: could not open 'nowhere.lib': no such file or directory\n",
        ] {
            assert!(!may_be_at_fault(said, code), "{said}");
        }
        for said in [
            "/usr/bin/ld: /c/units/1.o: file not recognized: file format not recognized\n",
            "sg.c:(.text.f_main+0x8): undefined reference to `sg.f_two'\n",
            "sg.c:(.text.f_main+0x8): undefined reference to `gone'\nsg.c:(.text.f_main+0x9): undefined reference to `sg.f_two'\n",
            "Undefined symbols for architecture arm64:\n  \"sg.f_two\", referenced from:\n",
            "",
        ] {
            assert!(may_be_at_fault(said, code), "{said}");
        }
    }

    /// The flags after `--` that ask for the whole program, or for files beside the C, are given one text.
    #[test]
    fn some_flags_need_one_text() {
        for flag in ["-fwhole-program", "-fprofile-generate", "--coverage", "-save-temps", "-MD", "-MMD", "-fdump-tree-all", "-v", "-H", "-ftime-report", "-gsplit-dwarf", "-fopt-info-vec-missed", "-Rpass=inline", "-Wframe-larger-than=1000", "@flags.txt"] {
            assert!(needs_one_text(flag), "{flag}");
        }
        for flag in ["-O2", "-march=native", "-flto", "-g", "-fsanitize=address", "-DM", "-m64", "-fno-inline", "-Wall", "-lM"] {
            assert!(!needs_one_text(flag), "{flag}");
        }
    }

    /// What a command line has no room for the linker reads from a file: names with a space, a quote and a backslash in them too.
    #[test]
    fn many_objects_are_named_in_a_file() {
        assert_eq!(String::from_utf8(named_in_a_file(&["/a b/1.o".into(), "C:\\c\\2.o".into(), "/q\"/3.o".into()])).unwrap(), "\"/a b/1.o\"\n\"C:\\\\c\\\\2.o\"\n\"/q\\\"/3.o\"\n");
        let work = crate::cc::Work::new().unwrap();
        let words = |name: &str, count: usize| {
            let c_file = work.path().join(name);
            let mut cc = Command::new("cc");
            cc.arg("-o").arg("x").arg(&c_file).arg("-lm");
            let objects = (0..count).map(|number| PathBuf::from(format!("/cache/units/{number:032x}.o"))).collect();
            let link = Built { objects, said: Vec::new(), lent: false, own: false, headers: Default::default() }.linked(&cc, &c_file);
            link.get_args().map(|arg| arg.to_string_lossy().into_owned()).collect::<Vec<_>>()
        };
        assert_eq!(words("sg.c", 2), ["-o", "x", "/cache/units/00000000000000000000000000000000.o", "/cache/units/00000000000000000000000000000001.o", "-lm"]);
        // Two programs may be built in one folder at the same time: the list of each is its own.
        for (name, count) in [("sg.c", 1000), ("other.c", 900)] {
            let listed = work.path().join(name).with_extension("objects");
            assert_eq!(words(name, count), ["-o", "x", &format!("@{}", listed.display()), "-lm"]);
        }
        for (name, count) in [("sg.objects", 1000), ("other.objects", 900)] {
            assert_eq!(std::fs::read_to_string(work.path().join(name)).unwrap().lines().count(), count, "{name}");
        }
    }

    /// An object with nothing in it, which a machine that lost its power may leave, is taken for none.
    #[test]
    fn an_object_left_empty_is_made_again() {
        let work = crate::cc::Work::new().unwrap();
        let object = work.path().join("1.o");
        assert!(!kept(&object));
        std::fs::write(&object, "").unwrap();
        assert!(!kept(&object) && !object.exists());
        std::fs::write(&object, "an object").unwrap();
        assert!(kept(&object) && object.exists());
    }
}
