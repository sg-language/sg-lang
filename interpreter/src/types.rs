//! Types as the checker sees them.

use std::fmt;
use std::sync::Arc;

use crate::shared::Held;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum IntTy {
    Sbyte,
    Byte,
    Short,
    Ushort,
    Int,
    Uint,
    Long,
    Ulong,
    Nint,
    Nuint,
    /// C's `long` and `unsigned long`: 64 bits on Linux and macOS, 32 on Windows. Types of
    /// their own, with no arithmetic, so that a sum never overflows on one system only.
    CLong,
    CULong,
}

impl IntTy {
    /// Every integer type, narrowest first: where a common type is looked for.
    pub const ALL: [IntTy; 12] = [
        IntTy::Sbyte,
        IntTy::Byte,
        IntTy::Short,
        IntTy::Ushort,
        IntTy::Int,
        IntTy::Uint,
        IntTy::Long,
        IntTy::Ulong,
        IntTy::Nint,
        IntTy::Nuint,
        IntTy::CLong,
        IntTy::CULong,
    ];

    pub fn from_name(name: &str) -> Option<IntTy> {
        IntTy::ALL.into_iter().find(|ty| ty.name() == name)
    }

    pub fn name(self) -> &'static str {
        match self {
            IntTy::Sbyte => "sbyte",
            IntTy::Byte => "byte",
            IntTy::Short => "short",
            IntTy::Ushort => "ushort",
            IntTy::Int => "int",
            IntTy::Uint => "uint",
            IntTy::Long => "long",
            IntTy::Ulong => "ulong",
            IntTy::Nint => "nint",
            IntTy::Nuint => "nuint",
            IntTy::CLong => "CLong",
            IntTy::CULong => "CULong",
        }
    }

    /// The name as it is written inside a method name: `Int` in `tryToInt`, `CLong` in
    /// `tryToCLong`.
    pub fn title(self) -> String {
        let name = self.name();
        format!("{}{}", name[..1].to_uppercase(), &name[1..])
    }

    /// The type a method name is written with: `Ulong` in `tryToUlong`.
    pub fn from_title(title: &str) -> Option<IntTy> {
        IntTy::ALL.into_iter().find(|ty| ty.title() == title)
    }

    /// C's `long` and `unsigned long`: no arithmetic, only comparing, printing and crossing
    /// to another type.
    pub fn is_c(self) -> bool {
        matches!(self, IntTy::CLong | IntTy::CULong)
    }

    pub fn signed(self) -> bool {
        matches!(self, IntTy::Sbyte | IntTy::Short | IntTy::Int | IntTy::Long | IntTy::Nint | IntTy::CLong)
    }

    /// The unsigned type of the same width: `uint` for `int`.
    pub fn unsigned(self) -> IntTy {
        match self {
            IntTy::Sbyte => IntTy::Byte,
            IntTy::Short => IntTy::Ushort,
            IntTy::Int => IntTy::Uint,
            IntTy::Long => IntTy::Ulong,
            IntTy::Nint => IntTy::Nuint,
            IntTy::CLong => IntTy::CULong,
            unsigned => unsigned,
        }
    }

    /// How many bits a value takes on this machine: what a shift count has to stay under.
    /// `nint` and `nuint` take 64 bits on every machine the language runs on so far; `CLong`
    /// and `CULong` take 32 on Windows and 64 elsewhere.
    pub fn bits(self) -> u32 {
        match self {
            IntTy::Sbyte | IntTy::Byte => 8,
            IntTy::Short | IntTy::Ushort => 16,
            IntTy::Int | IntTy::Uint => 32,
            IntTy::Long | IntTy::Ulong | IntTy::Nint | IntTy::Nuint => 64,
            IntTy::CLong | IntTy::CULong => C_LONG_BITS,
        }
    }

    /// The fewest bits the type can have on any machine: a pointer is at least 32 bits, so
    /// `nint` is promised no more than `int` is, and C's `long` no more either.
    pub fn least_bits(self) -> u32 {
        match self {
            IntTy::Nint | IntTy::Nuint | IntTy::CLong | IntTy::CULong => 32,
            other => other.bits(),
        }
    }

    /// The most bits the type can have on any machine: what decides whether it becomes another
    /// type on its own everywhere.
    pub fn most_bits(self) -> u32 {
        match self {
            IntTy::CLong | IntTy::CULong => 64,
            other => other.bits(),
        }
    }

    pub fn min(self) -> i128 {
        if self.signed() {
            -(1i128 << (self.bits() - 1))
        } else {
            0
        }
    }

    pub fn max(self) -> i128 {
        if self.signed() {
            (1i128 << (self.bits() - 1)) - 1
        } else {
            (1i128 << self.bits()) - 1
        }
    }

    pub fn fits(self, value: i128) -> bool {
        (self.min()..=self.max()).contains(&value)
    }

    /// Whether the value fits on every system: for C's `long`, in 32 bits. What a number
    /// written in the program has to do.
    pub fn fits_everywhere(self, value: i128) -> bool {
        match self {
            IntTy::CLong => IntTy::Int.fits(value),
            IntTy::CULong => IntTy::Uint.fits(value),
            _ => self.fits(value),
        }
    }

    /// The value the bits that stay give, read in this type: what wrapping arithmetic and a
    /// release build leave.
    pub fn wrap(self, value: i128) -> i128 {
        match self {
            IntTy::Sbyte => value as i8 as i128,
            IntTy::Byte => value as u8 as i128,
            IntTy::Short => value as i16 as i128,
            IntTy::Ushort => value as u16 as i128,
            IntTy::Int => value as i32 as i128,
            IntTy::Uint => value as u32 as i128,
            IntTy::Long | IntTy::Nint => value as i64 as i128,
            IntTy::Ulong | IntTy::Nuint => value as u64 as i128,
            IntTy::CLong => value as std::ffi::c_long as i128,
            IntTy::CULong => value as std::ffi::c_ulong as i128,
        }
    }

    /// Whether a value of this type becomes `to` on its own, without a cast: only when `to`
    /// holds every value of this type, on every machine. A signed type never becomes an
    /// unsigned one; an unsigned one becomes a signed one that has a bit more.
    pub fn widens_to(self, to: IntTy) -> bool {
        if self == to {
            return false;
        }
        match (self.signed(), to.signed()) {
            (true, false) => false,
            (false, true) => self.most_bits() < to.least_bits(),
            _ => self.most_bits() <= to.least_bits(),
        }
    }

    /// Whether a cast of a value of this type to `to` has nothing to check in compiled code:
    /// `to` holds every value of this type. `nint` and `nuint` are 64 bits wide in the C that
    /// is written, on every machine, so a `long` always fits one; C's `long` is as wide as the
    /// machine that compiles the C makes it, so it is counted at its widest as what is cast and
    /// at its narrowest as what is cast to.
    pub fn always_fits(self, to: IntTy) -> bool {
        if self == to {
            return true;
        }
        let room = if to.is_c() { to.least_bits() } else { to.bits() };
        match (self.signed(), to.signed()) {
            (true, false) => false,
            (false, true) => self.most_bits() < room,
            _ => self.most_bits() <= room,
        }
    }

    /// Common type of two integer types: the one the other widens to. `None` when neither
    /// holds every value of the other, as with `int` and `uint`.
    pub fn unify(self, other: IntTy) -> Option<IntTy> {
        match (self, other) {
            (a, b) if a == b => Some(a),
            (a, b) if a.widens_to(b) => Some(b),
            (a, b) if b.widens_to(a) => Some(a),
            _ => None,
        }
    }

    /// The narrowest type that holds every value of both, if there is one: `long` for `int`
    /// and `uint`. Only the types of a fixed size are offered.
    pub fn holding_both(self, other: IntTy) -> Option<IntTy> {
        IntTy::ALL[..8].iter().copied().find(|to| (self == *to || self.widens_to(*to)) && (other == *to || other.widens_to(*to)))
    }
}

/// The bits of C's `long` where the program runs: 32 on Windows, 64 on Linux and macOS.
pub const C_LONG_BITS: u32 = if cfg!(windows) { 32 } else { 64 };

/// The two fractional types: IEEE 754 binary32 and binary64.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum FloatTy {
    Float,
    Double,
}

impl FloatTy {
    pub fn from_name(name: &str) -> Option<FloatTy> {
        match name {
            "float" => Some(FloatTy::Float),
            "double" => Some(FloatTy::Double),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            FloatTy::Float => "float",
            FloatTy::Double => "double",
        }
    }

    /// The bits of the significand, the hidden one counted: every integer up to 2 to this
    /// power is held exactly.
    pub fn digits(self) -> u32 {
        match self {
            FloatTy::Float => 24,
            FloatTy::Double => 53,
        }
    }

    /// Whether every value of the integer type is held exactly, on every machine: `int`
    /// becomes a `double` on its own, `long` and `nint` do not.
    pub fn holds(self, int: IntTy) -> bool {
        int.most_bits() - u32::from(int.signed()) <= self.digits()
    }

    /// Whether the integer is held exactly: what a number written in the program needs to
    /// stand where a fractional number goes.
    pub fn exact(self, value: i128) -> bool {
        match self {
            FloatTy::Float => value as f32 as i128 == value,
            FloatTy::Double => value as f64 as i128 == value,
        }
    }
}

/// What goes over a text, one part after the other: `text.chars()`, `text.split(',')`,
/// `text.splitWhitespace()`, `text.lines()`. It looks at the text where it is.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum TextIter {
    Chars,
    Split,
    SplitWhitespace,
    Lines,
    /// `reader.lines()`: each line of a file or of the input as a text of its own, until the
    /// end or the first error. It writes through the reader it reads from.
    ReadLines,
}

impl TextIter {
    /// The name it has in messages. It cannot be written in a program yet.
    pub fn name(self) -> &'static str {
        match self {
            TextIter::Chars => "Chars",
            TextIter::Split => "Split",
            TextIter::SplitWhitespace => "SplitWhitespace",
            TextIter::Lines => "Lines",
            TextIter::ReadLines => "ReadLines",
        }
    }

    /// What each round gives: a character, or a look at a part of the text.
    pub fn item(self) -> Ty {
        match self {
            TextIter::Chars => Ty::Char,
            TextIter::ReadLines => Ty::Result(Box::new(Ty::Str), Box::new(Ty::Enum("std.IoError".to_string()))),
            _ => Ty::Read(Box::new(Ty::Str)),
        }
    }
}

/// The kind of a socket that holds a connection: of the network (`TcpListener`, `TcpStream`), or
/// of the machine, at a path of its file system (`UnixListener`, `UnixStream`, 1960). Both are
/// received from and sent on the same way.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Net {
    Tcp,
    Unix,
}

/// A number type, whole or fractional, or `decimal`: what a distinct type is under its name.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Num {
    Int(IntTy),
    Float(FloatTy),
    /// `distinct Money = decimal` (choice 3891): a struct of `std` to the back ends.
    Decimal,
}

impl Num {
    pub fn ty(self) -> Ty {
        match self {
            Num::Int(ty) => Ty::Int(ty),
            Num::Float(ty) => Ty::Float(ty),
            Num::Decimal => Ty::Struct(crate::check::DECIMAL.to_string()),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Num::Int(ty) => ty.name(),
            Num::Float(ty) => ty.name(),
            Num::Decimal => "decimal",
        }
    }
}

/// The names of the items of a tuple, or none (choice 2755): behind one pointer, so that a `Ty`
/// takes no more room than a `Func` does. Read as a slice.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
// One thin pointer: a `Vec` or a boxed slice in its place would make every `Ty` larger.
#[allow(clippy::box_collection)]
pub struct Labels(Option<Box<Vec<String>>>);

impl From<Vec<String>> for Labels {
    fn from(names: Vec<String>) -> Self {
        Labels((!names.is_empty()).then(|| Box::new(names)))
    }
}

impl std::ops::Deref for Labels {
    type Target = [String];

    fn deref(&self) -> &[String] {
        self.0.as_deref().map_or(&[], Vec::as_slice)
    }
}

/// What the `where` of a type parameter asks of the type that takes its place (choice 2816):
/// the interfaces of the language, each a bit, and the interfaces of the program's own, by their
/// full names (choice 2909). `IHashable` holds `IEquatable`, as every key is compared.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Bounds(u16, Labels);

impl Bounds {
    /// The interfaces of the language a `where` names, in the order they are told.
    pub const NAMES: [&'static str; 9] = ["ICopyable", "IClonable", "IEquatable", "IHashable", "IComparable", "IFormattable", "IEncodable", "IDecodable", "ISendable"];

    /// With the interface of the language of this name; `None` when a `where` does not take the
    /// name.
    pub fn with(&self, name: &str) -> Option<Bounds> {
        let place = Bounds::NAMES.iter().position(|known| *known == name)?;
        let equatable = if name == "IHashable" { 1 << 2 } else { 0 };
        Some(Bounds(self.0 | 1 << place | equatable, self.1.clone()))
    }

    /// With the interface of the program's own of this full name.
    pub fn with_own(&self, full: &str) -> Bounds {
        let mut own = self.1.to_vec();
        if !own.iter().any(|known| known == full) {
            own.push(full.to_string());
        }
        Bounds(self.0, own.into())
    }

    /// Whether the interface of the language of this name is asked for.
    pub fn has(&self, name: &str) -> bool {
        Bounds::NAMES.iter().position(|known| *known == name).is_some_and(|place| self.0 & 1 << place != 0)
    }

    /// The interfaces of the language asked for, by name.
    pub fn names(&self) -> impl Iterator<Item = &'static str> {
        let bits = self.0;
        Bounds::NAMES.into_iter().enumerate().filter(move |(place, _)| bits & 1 << place != 0).map(|(_, name)| name)
    }

    /// The interfaces of the program's own asked for, by full name, as they are written.
    pub fn own(&self) -> &[String] {
        &self.1
    }

    /// What either asks for.
    pub fn and(&self, other: &Bounds) -> Bounds {
        other.1.iter().fold(Bounds(self.0 | other.0, self.1.clone()), |all, own| all.with_own(own))
    }

    /// What is asked for here and not by `other`.
    pub fn without(&self, other: &Bounds) -> Bounds {
        let own: Vec<String> = self.1.iter().filter(|own| !other.1.contains(own)).cloned().collect();
        Bounds(self.0 & !other.0, own.into())
    }

    pub fn is_empty(&self) -> bool {
        self.0 == 0 && self.1.is_empty()
    }
}

/// A generic struct written with types in the place of its type parameters, `Stack<int>`
/// (choices 2812-2827). The type is `Ty::Struct` with that name, as any struct is, and here is
/// kept what the name stands for: which struct it was made from and with which types. In a
/// generic function or a generic struct as it is written the types may be type parameters,
/// `Stack<T>`: such a name stands for what the type parameters are where it is read.
#[derive(Clone)]
pub struct Instance {
    /// The full name of the generic struct.
    pub template: String,
    /// The types in the place of its type parameters, in their order.
    pub args: Vec<Ty>,
    /// 0 when no type parameter is among the types; or the number of the place the type
    /// parameters among them were seen at (`SCOPE`).
    pub scope: u32,
}

/// What is written in front of a type parameter in the name of a generic struct written with
/// one, `Stack<T>`: the name is then no name a struct written with a type named `T` has, and
/// tells by itself that a type parameter is in it. Nothing shown has the mark: the type as it
/// is shown (`Display`) and every text of a mistake leave it out.
pub const OPEN: char = '\u{2}';

thread_local! {
    /// The name of a generic struct written with types is being made: a type parameter is
    /// written with its mark.
    static NAMING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// The type parameters seen where a type is being read, each with the type it is there and
    /// where its name is declared: those of the generic function or struct whose signature or
    /// body is read as it is written.
    static TYPE_PARAMS: std::cell::RefCell<Vec<(String, Ty, usize)>> = const { std::cell::RefCell::new(Vec::new()) };
    /// A number for the type parameters seen now, another one each time they change; 0 when
    /// none is seen.
    static SCOPE: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    /// What every thread that checks the program knows of its types.
    static KNOWN: std::cell::RefCell<Arc<Known>> = std::cell::RefCell::new(Arc::default());
    /// The generic structs written with types that this thread has met, by the name each has with
    /// them.
    static INSTANCES: std::cell::RefCell<crate::quick::HashMap<String, Arc<Instance>>> = std::cell::RefCell::new(crate::quick::HashMap::default());
    /// Those with type parameters among the types, each with what they are where it was last
    /// written.
    static OPENED: std::cell::RefCell<crate::quick::HashMap<String, Arc<Instance>>> = std::cell::RefCell::new(crate::quick::HashMap::default());
    /// The signatures of the methods of a generic struct written with types are being made:
    /// the generic structs they name are only named (`Real`).
    static NAMED_ONLY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static REAL: std::cell::RefCell<Real> = std::cell::RefCell::new(Real::default());
}

/// What the threads that check one program know of its types.
#[derive(Default)]
pub struct Known {
    /// Every generic struct written with types so far, by the name it has with them.
    instances: Held<crate::quick::HashMap<String, Arc<Instance>>>,
    /// How many times other type parameters have been seen.
    scopes: std::sync::atomic::AtomicU32,
}

/// The generic structs written with types a value of which may be there when the program runs: it
/// is written, a field holds one, or a function or method that is called takes or gives one. One
/// that is only named in the signature of a method nothing calls is not among them, and no struct
/// of the program is made of it.
#[derive(Default)]
pub struct Real {
    names: crate::quick::HashSet<String>,
    /// The names in the order they were first written, each with how many of those after it were
    /// found by looking into its own types (`realize`).
    order: Vec<(String, usize)>,
}

impl Real {
    fn add(&mut self, name: &str) -> bool {
        if self.names.contains(name) {
            return false;
        }
        self.names.insert(name.to_string());
        self.order.push((name.to_string(), 0));
        true
    }
}

/// What the threads that check one program know of its types, to be given to one of them with
/// `share`.
pub fn known() -> Arc<Known> {
    KNOWN.with(|known| known.borrow().clone())
}

/// This thread checks a part of the program `known` is of.
pub fn share(known: Arc<Known>) {
    KNOWN.with(|now| *now.borrow_mut() = known);
    INSTANCES.with(|all| all.borrow_mut().clear());
    forget_opened();
}

/// Puts the generic structs written here so far in the place of `real`, and those in that place
/// here: a body read ahead of its turn starts with none, and what it wrote is taken away with it.
pub fn exchange(real: &mut Real) {
    REAL.with(|now| std::mem::swap(&mut *now.borrow_mut(), real));
}

/// Forgets the generic structs met with type parameters among their types, which are what they
/// were in the body read last: one read ahead of its turn does not know which that was.
pub fn forget_opened() {
    OPENED.with(|all| all.borrow_mut().clear());
}

/// Adds the generic structs a body wrote, read ahead of its turn, as if it was read now: what
/// is known here already was not looked into then.
pub fn add_real(found: &Real) {
    REAL.with(|real| {
        let mut real = real.borrow_mut();
        let mut at = 0;
        while let Some((name, inside)) = found.order.get(at) {
            at += if real.add(name) { 1 } else { 1 + inside };
        }
    });
}

/// The generic struct of this name, as this thread met it last, or else another.
fn met(name: &str) -> Option<Arc<Instance>> {
    let here = if name.contains(OPEN) { &OPENED } else { &INSTANCES };
    if let Some(known) = here.with(|all| all.borrow().get(name).cloned()) {
        return Some(known);
    }
    let known = KNOWN.with(|known| known.borrow().instances.borrow().get(name).cloned())?;
    here.with(|all| all.borrow_mut().insert(name.to_string(), known.clone()));
    Some(known)
}

/// Forgets every generic struct written with types: a new program is read.
pub fn clear_instances() {
    TYPE_PARAMS.with(|params| params.borrow_mut().clear());
    SCOPE.with(|scope| scope.set(0));
    share(Arc::default());
    exchange(&mut Real::default());
}

/// A number no type parameters seen before have.
fn next_scope() -> u32 {
    KNOWN.with(|known| known.borrow().scopes.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1)
}

/// Reads with the type parameters given seen as types, each as the type beside its name, with
/// where its name is declared.
pub fn with_type_params<T>(seen: Vec<(String, Ty, usize)>, read: impl FnOnce() -> T) -> T {
    let scope = match seen.is_empty() {
        true => 0,
        false => next_scope(),
    };
    let outer = (TYPE_PARAMS.with(|params| params.replace(seen)), SCOPE.with(|now| now.replace(scope)));
    let found = read();
    TYPE_PARAMS.with(|params| *params.borrow_mut() = outer.0);
    SCOPE.with(|now| now.set(outer.1));
    found
}

/// The type parameters given are seen as types until this is let go of: what `with_type_params`
/// does, for a part of a function that leaves by many ways.
pub struct Seen(Vec<(String, Ty, usize)>, u32);

impl Seen {
    pub fn now(seen: Vec<(String, Ty, usize)>) -> Seen {
        let scope = match seen.is_empty() {
            true => 0,
            false => next_scope(),
        };
        Seen(TYPE_PARAMS.with(|params| params.replace(seen)), SCOPE.with(|now| now.replace(scope)))
    }
}

impl Drop for Seen {
    fn drop(&mut self) {
        TYPE_PARAMS.with(|params| *params.borrow_mut() = std::mem::take(&mut self.0));
        SCOPE.with(|now| now.set(self.1));
    }
}

/// The type parameter of this name seen where a type is being read, as the type it is there.
pub fn type_param_seen(name: &str) -> Option<Ty> {
    TYPE_PARAMS.with(|params| params.borrow().iter().find(|(param, ..)| param == name).map(|(_, ty, _)| ty.clone()))
}

/// Where the type parameter of this name, seen where a type is being read, is declared.
pub fn type_param_at(name: &str) -> Option<usize> {
    TYPE_PARAMS.with(|params| params.borrow().iter().find(|(param, ..)| param == name).map(|(.., at)| *at))
}

/// The type parameters seen where a type is being read, in their order.
pub fn type_params_seen() -> Vec<(String, Ty, usize)> {
    TYPE_PARAMS.with(|params| params.borrow().clone())
}

/// The name a generic struct has with these types: `shop.Stack<int>`, `Pair<int, geo.Point>`.
pub fn instance_name(template: &str, args: &[Ty]) -> String {
    let outer = NAMING.with(|naming| naming.replace(true));
    let name = format!("{template}<{}>", args.iter().map(Ty::to_string).collect::<Vec<_>>().join(", "));
    NAMING.with(|naming| naming.set(outer));
    name
}

/// The generic struct `template` written with `args`: its name, kept with what it stands for.
/// The names of the items of a tuple are not part of it, as they are not of a copy of a
/// generic function.
pub fn instance(template: &str, args: &[Ty]) -> String {
    let args: Vec<Ty> = args.iter().map(Ty::unlabeled).collect();
    let name = instance_name(template, &args);
    let scope = match args.iter().any(Ty::has_param) {
        true => match SCOPE.with(std::cell::Cell::get) {
            0 => u32::MAX,
            now => now,
        },
        false => 0,
    };
    // The type parameters among its types are those seen here, which may ask for other interfaces
    // than those of the same names seen where it was last written.
    if met(&name).is_none_or(|known| known.scope != scope) {
        let made = Arc::new(Instance { template: template.to_string(), args, scope });
        let here = if scope == 0 { &INSTANCES } else { &OPENED };
        here.with(|all| all.borrow_mut().insert(name.clone(), made.clone()));
        KNOWN.with(|known| {
            let known = known.borrow();
            if !known.instances.borrow().contains_key(&name) {
                known.instances.borrow_mut().entry(name.clone()).or_insert(made);
            }
        });
    }
    if !NAMED_ONLY.with(std::cell::Cell::get) {
        REAL.with(|real| _ = real.borrow_mut().add(&name));
    }
    name
}

/// Makes with the generic structs it names only named: the signatures of the methods of a
/// generic struct written with types, of which only those called are compiled.
pub fn named_only<T>(make: impl FnOnce() -> T) -> T {
    let outer = NAMED_ONLY.with(|only| only.replace(true));
    let made = make();
    NAMED_ONLY.with(|only| only.set(outer));
    made
}

/// The generic structs written with types that `ty` names are those of values now: a method
/// that takes or gives the type is called.
pub fn realize(ty: &Ty) {
    match ty {
        Ty::Struct(name) | Ty::Enum(name) => {
            if !name.ends_with('>') || name.contains(OPEN) {
                return;
            }
            let Some(known) = met(name) else { return };
            let Some(at) = REAL.with(|real| {
                let mut real = real.borrow_mut();
                real.add(name).then(|| real.order.len())
            }) else {
                return;
            };
            known.args.iter().for_each(realize);
            REAL.with(|real| {
                let mut real = real.borrow_mut();
                real.order[at - 1].1 = real.order.len() - at;
            });
        }
        Ty::Tuple(items, _) => items.iter().for_each(realize),
        Ty::Ptr(inner) | Ty::Nullable(inner) | Ty::List(inner) | Ty::Set(inner) | Ty::Array(inner, _) | Ty::Vector(inner, _) | Ty::Slice(inner) | Ty::Shared(inner, _) | Ty::Weak(inner, _) | Ty::Locked(inner) | Ty::Task(inner) | Ty::Channel(inner) | Ty::Sender(inner) | Ty::Atomic(inner) | Ty::Raw(inner) | Ty::Read(inner) | Ty::Ref(inner) => realize(inner),
        Ty::Result(a, b) | Ty::Map(a, b) | Ty::Entry(a, b) => {
            realize(a);
            realize(b);
        }
        Ty::Func(params, ret, _) | Ty::CFunc(params, ret) => {
            params.iter().for_each(realize);
            realize(ret);
        }
        _ => {}
    }
}

/// What the name of a generic struct written with types stands for; `None` for any other name.
/// Type parameters among its types are those seen where this is asked.
pub fn instance_of(name: &str) -> Option<Arc<Instance>> {
    if !name.ends_with('>') {
        return None;
    }
    let known = met(name)?;
    let now = SCOPE.with(std::cell::Cell::get);
    if known.scope == 0 || known.scope == now || now == 0 {
        return Some(known);
    }
    // Written where other type parameters were seen: the names are those of the ones seen now.
    let args: Vec<Ty> = known.args.iter().map(|arg| arg.with_params(&type_param_seen)).collect();
    let fresh = Arc::new(Instance { template: known.template.clone(), args, scope: now });
    OPENED.with(|all| all.borrow_mut().insert(name.to_string(), fresh.clone()));
    Some(fresh)
}

/// The names of the generic structs written with types so far, from the one at `from` in the
/// order they were first written.
pub fn instances_from(from: usize) -> Vec<String> {
    REAL.with(|real| real.borrow().order.get(from..).into_iter().flatten().map(|(name, _)| name.clone()).collect())
}

/// The name of the generic struct a name with types was made from, `shop.Stack` of
/// `shop.Stack<int>`; any other name as it is.
pub fn base_name(name: &str) -> &str {
    match name.ends_with('>') {
        true => name.split('<').next().unwrap_or(name),
        false => name,
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum Ty {
    Int(IntTy),
    Float(FloatTy),
    /// `T` inside `T larger<T>(T a, T b) where T : IComparable`: a type each call chooses, by
    /// its name, with what its `where` asks of it (choices 2812-2821). Only the checker sees
    /// it, as it reads the function the one time it is written: what runs a program is given
    /// the copies of the function, where each `T` is the type it stands for.
    Param(String, Bounds),
    /// `distinct UserId = long` (choices 2705-2712): a number type of its own, by its full name,
    /// with the number type it is. Only the checker sees it: what it writes on the tree for the
    /// interpreter and the C back end is the base (`erased`), as an alias would give it.
    Distinct(String, Num),
    Bool,
    /// `char`: one Unicode character, 32 bits. Not a number: it is converted with a cast.
    Char,
    Str,
    /// Result of `$"..."`; not a `string`, becomes one with `.toString()`.
    Fmt,
    Void,
    /// Type of `panic(...)`: fits anywhere because the program does not continue.
    Never,
    /// Type of the `null` literal before it meets a `T?`.
    Null,
    Struct(String),
    Enum(String),
    /// A value of any type that has an interface of the program's own, by the full name of the
    /// interface (choices 2915-2929). Only ever behind `read`, `ref` or `*`: `read IShape` and
    /// `ref IShape` lend the value, `IShape*` owns it on the heap. Each of the three is two
    /// words, where the value lies and the table of its type for the interface.
    Interface(String),
    /// `T*`: owning pointer.
    Ptr(Box<Ty>),
    /// `T?`
    Nullable(Box<Ty>),
    /// `Result<T, E>`: built in, with the variants `Ok(T value)` and `Error(E cause)`.
    Result(Box<Ty>, Box<Ty>),
    /// `List<T>`: built in, owns its items on the heap.
    List(Box<Ty>),
    /// `HashMap<K, V>`: built in.
    Map(Box<Ty>, Box<Ty>),
    /// `Items`: built in, values of any types under the keys a program gives (choices 3718 to
    /// 3724). Only the checker sees it: what it writes on the tree for the interpreter and the
    /// C back end is the table it is, a `HashMap<string, Item>` (`erased`).
    Items,
    /// What an `Items` keeps under a key: a value on the heap, with what tells its type. No
    /// program writes it, and the checker meets it nowhere: it is the value of the table an
    /// `Items` is for what runs a program.
    Item,
    /// `Func<A, B, R>`: the address of a named function that takes `A` and `B` and returns `R`,
    /// or a lambda lent to a call. `true` for `Func<A, B, async R>`, one that may wait, called with
    /// `await` (choices 3039-3042, 3604, 3616).
    Func(Box<[Ty]>, Box<Ty>, bool),
    /// `CFunc<A, B, R>`: a pointer to a function as C calls it, which may be `null`: an
    /// `export` function of SG, a function of C, or an address C gave. Plain data.
    CFunc(Box<[Ty]>, Box<Ty>),
    /// `HashSet<T>`: built in.
    Set(Box<Ty>),
    /// What a `for` over a `HashMap<K, V>` gives: a `key` and a `value`.
    Entry(Box<Ty>, Box<Ty>),
    /// `(int, string)`: two values or more, kept side by side (choices 2741-2761). With the
    /// names of its items when they are written, `(int quotient, int remainder)`, none
    /// otherwise; only the checker sees them: what it writes on the tree has none (`erased`).
    Tuple(Vec<Ty>, Labels),
    /// What a `format` method writes into: `ref Formatter f`.
    Formatter,
    /// The record of a template the compiler writes (choice 3398): one word, copied, owning
    /// nothing, as the address of a function is.
    TemplateText,
    /// The record of one place of a template (choice 3398), the same.
    Place,
    /// `Template<R>`: a template lent to a function, made into the `R` when the function asks
    /// for it (choice 3973). Only a parameter: two words, where its values are and the record
    /// of its calls, as a lambda lent to a call is, owning nothing.
    Template(Box<Ty>),
    /// `T[N]`: a fixed number of items, kept where the value is.
    Array(Box<Ty>, usize),
    /// `vector T[N]`: the items of a `T[N]` of numbers as one vector of C, 8, 16, 32 or 64
    /// bytes, aligned to its size (choices 2408, 2413-2419). It has no operations: it is made
    /// from a `T[N]` and turned back into one by a cast, and goes to C by value.
    Vector(Box<Ty>, usize),
    /// `T[]`: the items a slice looks at. Only ever behind `read` or `ref`.
    Slice(Box<Ty>),
    /// What `text.chars()`, `text.split(...)` and the others give: it borrows the text.
    TextIter(TextIter),
    /// `StreamReader`: a file or the input, read piece by piece. Closed when it ends. With
    /// `true` it reads a connection it borrows (`conn.reader()`), and so carries a borrow; it is
    /// lent where a `StreamReader` is lent.
    Reader(bool),
    /// `StreamWriter`: a file or an output, written piece by piece through a buffer. A local
    /// one must be closed (`IClosable`): `close` gives the error that writing the buffer met.
    Writer,
    /// `shared T`: one of several owners of a value on the heap. With `checked` (the `bool`),
    /// `shared checked T`: what it points to can be changed, and each access is checked at run
    /// time against the borrows of it in progress. Without it what it points to is only read.
    Shared(Box<Ty>, bool),
    /// `weak T` (`weak checked T` with the `bool`): looks at a `shared` value without owning
    /// it; `share w` gives `null` once the owners are gone.
    Weak(Box<Ty>, bool),
    /// `locked T`, only ever inside `shared` or `weak`: `shared locked T`. What it holds is
    /// reached only inside a `lock` block, where no other task reaches it.
    Locked(Box<Ty>),
    /// `Task<R>`: a function started with `Task.run`, to be waited for; `R` is what it returns.
    Task(Box<Ty>),
    /// `TaskGroup`: tasks that give nothing, each let go of as soon as it ends, with a limit
    /// that `whenRoom` waits for; waited for as a task is, with `whenAll`.
    Group,
    /// `Channel<T>`: the end of a channel that receives, made with room for a number of items
    /// (`Channel<int>(16)`). Several ends receive from one channel (`.clone()`), each item
    /// going to one of them. It ends, for those that receive, once every `Sender<T>` has ended
    /// and nothing is left in it.
    Channel(Box<Ty>),
    /// `Sender<T>`: an end of a channel that sends, made by `channel.sender()`; `.clone()`
    /// gives one more. The last one to end closes the channel.
    Sender(Box<Ty>),
    /// `atomic T`: an integer, a `bool`, a `float`, a `double` or a `raw T` that every task
    /// reads and changes as one step, through its methods (`load`, `store`, `fetchAdd`); also
    /// through a `read` borrow and inside `shared`. As large as `T`, aligned to its size.
    Atomic(Box<Ty>),
    /// `CancellationSource`: what cancels the tasks that were given its tokens. One owner;
    /// `cancel` works through a `read` borrow, since cancelling twice is cancelling once.
    Source,
    /// `CancellationToken`: what a task looks at to know whether it is to stop. Several tokens
    /// look at one source; `clone` gives one more.
    Token,
    /// `TcpListener`: a socket that takes the connections that come to its address. Closed
    /// when it ends. `UnixListener` takes them at a path, and its file is gone when it ends.
    Listener(Net),
    /// `TcpStream`: a connection over the network, read and written as bytes, without a buffer.
    /// Closed when it ends. `UnixStream` is one to a path of the machine.
    Socket(Net),
    /// `CString`: a text with a zero byte after it, for C. Owns its bytes, which are freed when
    /// it ends; it is lent to C as `read CString`.
    CString,
    /// `raw T`: an address, owning nothing, that may be `null`; what lies there is read and
    /// written only inside `unsafe`. `T` holds only plain data, or is `void`.
    Raw(Box<Ty>),
    /// `read T`: read-only borrow.
    Read(Box<Ty>),
    /// `ref T`: writable borrow.
    Ref(Box<Ty>),
}

impl Ty {
    /// An integer or a fractional number: what `+`, `<` and a cast work on.
    pub fn is_number(&self) -> bool {
        matches!(self, Ty::Int(_) | Ty::Float(_))
    }

    /// The number type a distinct type is, and any other type as it is: what it is made of,
    /// where its name does not matter.
    pub fn based(&self) -> Ty {
        match self {
            Ty::Distinct(_, num) => num.ty(),
            other => other.clone(),
        }
    }

    /// Whether a distinct type, or a tuple with names, is anywhere in the type: what only the
    /// checker sees.
    pub fn has_distinct(&self) -> bool {
        match self {
            Ty::Distinct(..) | Ty::Items => true,
            Ty::Tuple(items, labels) => !labels.is_empty() || items.iter().any(Ty::has_distinct),
            Ty::Ptr(inner) | Ty::Nullable(inner) | Ty::List(inner) | Ty::Set(inner) | Ty::Array(inner, _) | Ty::Vector(inner, _) | Ty::Slice(inner) | Ty::Shared(inner, _) | Ty::Weak(inner, _) | Ty::Locked(inner) | Ty::Task(inner) | Ty::Channel(inner) | Ty::Sender(inner) | Ty::Atomic(inner) | Ty::Raw(inner) | Ty::Read(inner) | Ty::Ref(inner) | Ty::Template(inner) => {
                inner.has_distinct()
            }
            Ty::Result(a, b) | Ty::Map(a, b) | Ty::Entry(a, b) => a.has_distinct() || b.has_distinct(),
            Ty::Func(params, ret, _) | Ty::CFunc(params, ret) => params.iter().any(Ty::has_distinct) || ret.has_distinct(),
            Ty::Int(_) | Ty::Float(_) | Ty::Param(..) | Ty::Bool | Ty::Char | Ty::Str | Ty::Fmt | Ty::Void | Ty::Never | Ty::Null | Ty::Struct(_) | Ty::Enum(_) | Ty::Interface(_) | Ty::Formatter | Ty::TemplateText | Ty::Place | Ty::TextIter(_) | Ty::Reader(_) | Ty::Writer | Ty::Group | Ty::Source | Ty::Token | Ty::Listener(_) | Ty::Socket(_) | Ty::CString | Ty::Item => false,
        }
    }

    /// Whether a type parameter is anywhere in the type: it is a type of a generic function as
    /// it is written, and no value of a program that runs has it.
    pub fn has_param(&self) -> bool {
        match self {
            Ty::Param(..) => true,
            // A generic struct written with a type parameter: `Stack<T>`.
            Ty::Struct(name) | Ty::Enum(name) => name.contains(OPEN),
            Ty::Tuple(items, _) => items.iter().any(Ty::has_param),
            Ty::Ptr(inner) | Ty::Nullable(inner) | Ty::List(inner) | Ty::Set(inner) | Ty::Array(inner, _) | Ty::Vector(inner, _) | Ty::Slice(inner) | Ty::Shared(inner, _) | Ty::Weak(inner, _) | Ty::Locked(inner) | Ty::Task(inner) | Ty::Channel(inner) | Ty::Sender(inner) | Ty::Atomic(inner) | Ty::Raw(inner) | Ty::Read(inner) | Ty::Ref(inner) => {
                inner.has_param()
            }
            Ty::Result(a, b) | Ty::Map(a, b) | Ty::Entry(a, b) => a.has_param() || b.has_param(),
            Ty::Func(params, ret, _) | Ty::CFunc(params, ret) => params.iter().any(Ty::has_param) || ret.has_param(),
            _ => false,
        }
    }

    /// The type with each type parameter `given` knows as the type it gives: what a generic
    /// function takes and returns in one call of it. All of them change at once, so a type
    /// given may name a parameter of the caller's.
    pub fn with_params(&self, given: &dyn Fn(&str) -> Option<Ty>) -> Ty {
        if !self.has_param() {
            return self.clone();
        }
        let on = |inner: &Ty| Box::new(inner.with_params(given));
        let all = |items: &[Ty]| items.iter().map(|item| item.with_params(given)).collect::<Vec<Ty>>();
        match self {
            Ty::Param(name, _) => given(name).unwrap_or_else(|| self.clone()),
            Ty::Struct(name) | Ty::Enum(name) => {
                if !name.ends_with('>') {
                    return self.clone();
                }
                let Some(known) = met(name) else { return self.clone() };
                let made = instance(&known.template, &all(&known.args));
                match self {
                    Ty::Enum(_) => Ty::Enum(made),
                    _ => Ty::Struct(made),
                }
            }
            Ty::Ptr(inner) => Ty::Ptr(on(inner)),
            Ty::Nullable(inner) => Ty::Nullable(on(inner)),
            Ty::List(inner) => Ty::List(on(inner)),
            Ty::Set(inner) => Ty::Set(on(inner)),
            Ty::Array(inner, length) => Ty::Array(on(inner), *length),
            Ty::Vector(inner, length) => Ty::Vector(on(inner), *length),
            Ty::Slice(inner) => Ty::Slice(on(inner)),
            Ty::Shared(inner, checked) => Ty::Shared(on(inner), *checked),
            Ty::Weak(inner, checked) => Ty::Weak(on(inner), *checked),
            Ty::Locked(inner) => Ty::Locked(on(inner)),
            Ty::Task(inner) => Ty::Task(on(inner)),
            Ty::Channel(inner) => Ty::Channel(on(inner)),
            Ty::Sender(inner) => Ty::Sender(on(inner)),
            Ty::Atomic(inner) => Ty::Atomic(on(inner)),
            Ty::Raw(inner) => Ty::Raw(on(inner)),
            Ty::Read(inner) => Ty::Read(on(inner)),
            Ty::Ref(inner) => Ty::Ref(on(inner)),
            Ty::Result(a, b) => Ty::Result(on(a), on(b)),
            Ty::Map(a, b) => Ty::Map(on(a), on(b)),
            Ty::Entry(a, b) => Ty::Entry(on(a), on(b)),
            Ty::Func(params, ret, waits) => Ty::Func(all(params).into(), on(ret), *waits),
            Ty::CFunc(params, ret) => Ty::CFunc(all(params).into(), on(ret)),
            Ty::Tuple(items, labels) => Ty::Tuple(all(items), labels.clone()),
            other => other.clone(),
        }
    }

    /// The type with every distinct type in it as its base, and every `Items` as the table it
    /// is: what the interpreter and the C back end are given, which run a distinct type as the
    /// number it is and an `Items` as a `HashMap<string, Item>`.
    pub fn erased(&self) -> Ty {
        if !self.has_distinct() {
            return self.clone();
        }
        let on = |inner: &Ty| Box::new(inner.erased());
        match self {
            Ty::Distinct(_, num) => num.ty(),
            Ty::Items => Ty::Map(Box::new(Ty::Str), Box::new(Ty::Item)),
            Ty::Ptr(inner) => Ty::Ptr(on(inner)),
            Ty::Nullable(inner) => Ty::Nullable(on(inner)),
            Ty::List(inner) => Ty::List(on(inner)),
            Ty::Set(inner) => Ty::Set(on(inner)),
            Ty::Array(inner, length) => Ty::Array(on(inner), *length),
            Ty::Vector(inner, length) => Ty::Vector(on(inner), *length),
            Ty::Slice(inner) => Ty::Slice(on(inner)),
            Ty::Shared(inner, checked) => Ty::Shared(on(inner), *checked),
            Ty::Weak(inner, checked) => Ty::Weak(on(inner), *checked),
            Ty::Locked(inner) => Ty::Locked(on(inner)),
            Ty::Task(inner) => Ty::Task(on(inner)),
            Ty::Channel(inner) => Ty::Channel(on(inner)),
            Ty::Sender(inner) => Ty::Sender(on(inner)),
            Ty::Atomic(inner) => Ty::Atomic(on(inner)),
            Ty::Raw(inner) => Ty::Raw(on(inner)),
            Ty::Read(inner) => Ty::Read(on(inner)),
            Ty::Ref(inner) => Ty::Ref(on(inner)),
            Ty::Result(a, b) => Ty::Result(on(a), on(b)),
            Ty::Map(a, b) => Ty::Map(on(a), on(b)),
            Ty::Entry(a, b) => Ty::Entry(on(a), on(b)),
            Ty::Func(params, ret, waits) => Ty::Func(params.iter().map(Ty::erased).collect(), on(ret), *waits),
            Ty::CFunc(params, ret) => Ty::CFunc(params.iter().map(Ty::erased).collect(), on(ret)),
            Ty::Tuple(items, _) => Ty::Tuple(items.iter().map(Ty::erased).collect(), Labels::default()),
            other => other.clone(),
        }
    }

    /// The type with no names on its tuples: two types that are the same once they are gone
    /// hold the same values.
    pub fn unlabeled(&self) -> Ty {
        let on = |inner: &Ty| Box::new(inner.unlabeled());
        match self {
            Ty::Tuple(items, _) => Ty::Tuple(items.iter().map(Ty::unlabeled).collect(), Labels::default()),
            Ty::Ptr(inner) => Ty::Ptr(on(inner)),
            Ty::Nullable(inner) => Ty::Nullable(on(inner)),
            Ty::List(inner) => Ty::List(on(inner)),
            Ty::Set(inner) => Ty::Set(on(inner)),
            Ty::Array(inner, length) => Ty::Array(on(inner), *length),
            Ty::Shared(inner, checked) => Ty::Shared(on(inner), *checked),
            Ty::Weak(inner, checked) => Ty::Weak(on(inner), *checked),
            Ty::Locked(inner) => Ty::Locked(on(inner)),
            Ty::Task(inner) => Ty::Task(on(inner)),
            Ty::Channel(inner) => Ty::Channel(on(inner)),
            Ty::Sender(inner) => Ty::Sender(on(inner)),
            Ty::Read(inner) => Ty::Read(on(inner)),
            Ty::Ref(inner) => Ty::Ref(on(inner)),
            Ty::Result(a, b) => Ty::Result(on(a), on(b)),
            Ty::Map(a, b) => Ty::Map(on(a), on(b)),
            Ty::Entry(a, b) => Ty::Entry(on(a), on(b)),
            Ty::Func(params, ret, waits) => Ty::Func(params.iter().map(Ty::unlabeled).collect(), on(ret), *waits),
            other => other.clone(),
        }
    }

    /// Whether a value of `self` goes where a `to` goes, names of items aside: the two types
    /// are the same but for names of items, and where both name the items of a tuple they
    /// name them alike (choice 2758). `(int, int)` and `(int quotient, int remainder)` go into
    /// each other; `(int width, int height)` and `(int height, int width)` do not.
    pub fn labels_fit(&self, to: &Ty) -> bool {
        if self == to {
            return true;
        }
        if self.unlabeled() != to.unlabeled() {
            return false;
        }
        fn agree(a: &Ty, b: &Ty) -> bool {
            match (a, b) {
                (Ty::Tuple(xs, la), Ty::Tuple(ys, lb)) => (la.is_empty() || lb.is_empty() || la == lb) && xs.iter().zip(ys).all(|(x, y)| agree(x, y)),
                (Ty::Ptr(x), Ty::Ptr(y))
                | (Ty::Nullable(x), Ty::Nullable(y))
                | (Ty::List(x), Ty::List(y))
                | (Ty::Set(x), Ty::Set(y))
                | (Ty::Array(x, _), Ty::Array(y, _))
                | (Ty::Shared(x, _), Ty::Shared(y, _))
                | (Ty::Weak(x, _), Ty::Weak(y, _))
                | (Ty::Locked(x), Ty::Locked(y))
                | (Ty::Task(x), Ty::Task(y))
                | (Ty::Channel(x), Ty::Channel(y))
                | (Ty::Sender(x), Ty::Sender(y))
                | (Ty::Read(x), Ty::Read(y))
                | (Ty::Ref(x), Ty::Ref(y)) => agree(x, y),
                (Ty::Result(a, b), Ty::Result(c, d)) | (Ty::Map(a, b), Ty::Map(c, d)) | (Ty::Entry(a, b), Ty::Entry(c, d)) => agree(a, c) && agree(b, d),
                (Ty::Func(ps, r, a), Ty::Func(qs, s, b)) => a == b && ps.iter().zip(qs).all(|(p, q)| agree(p, q)) && agree(r, s),
                _ => true,
            }
        }
        agree(self, to)
    }

    pub fn from_name(name: &str) -> Option<Ty> {
        match name {
            "bool" => Some(Ty::Bool),
            "char" => Some(Ty::Char),
            "string" => Some(Ty::Str),
            "void" => Some(Ty::Void),
            "Formatter" => Some(Ty::Formatter),
            "TemplateText" => Some(Ty::TemplateText),
            "Place" => Some(Ty::Place),
            "StreamReader" => Some(Ty::Reader(false)),
            "StreamWriter" => Some(Ty::Writer),
            "CancellationSource" => Some(Ty::Source),
            "CancellationToken" => Some(Ty::Token),
            "TaskGroup" => Some(Ty::Group),
            "Items" => Some(Ty::Items),
            "TcpListener" => Some(Ty::Listener(Net::Tcp)),
            "TcpStream" => Some(Ty::Socket(Net::Tcp)),
            "UnixListener" => Some(Ty::Listener(Net::Unix)),
            "UnixStream" => Some(Ty::Socket(Net::Unix)),
            "CString" => Some(Ty::CString),
            _ => IntTy::from_name(name).map(Ty::Int).or_else(|| FloatTy::from_name(name).map(Ty::Float)),
        }
    }

    /// Whether using a value of this type leaves the original usable. Everything else moves.
    /// `declared` holds the structs and enums written with `: ICopyable`. `ref` counts as
    /// copyable until there is a borrow checker.
    pub(crate) fn is_copyable(&self, declared: &crate::check::Said) -> bool {
        match self {
            Ty::Int(_) | Ty::Float(_) | Ty::Distinct(..) | Ty::Bool | Ty::Char | Ty::Fmt | Ty::Void | Ty::Never | Ty::Null | Ty::Read(_) | Ty::Ref(_) | Ty::Func(..) | Ty::CFunc(..) | Ty::Raw(_) | Ty::TemplateText | Ty::Place | Ty::Template(_) => true,
            Ty::Nullable(inner) | Ty::Array(inner, _) => inner.is_copyable(declared),
            Ty::Vector(..) => true,
            Ty::Result(ok, error) => ok.is_copyable(declared) && error.is_copyable(declared),
            Ty::Tuple(items, _) => items.iter().all(|item| item.is_copyable(declared)),
            Ty::Struct(name) | Ty::Enum(name) => declared.contains(name),
            // A type parameter is copied only where its `where` says so (choice 2821).
            Ty::Param(_, bounds) => bounds.has("ICopyable"),
            Ty::Str | Ty::Interface(_) | Ty::Ptr(_) | Ty::Shared(..) | Ty::Weak(..) | Ty::Formatter | Ty::List(_) | Ty::Map(..) | Ty::Set(_) | Ty::Items | Ty::Item | Ty::Entry(..) | Ty::Slice(_) | Ty::TextIter(_) | Ty::Reader(_) | Ty::Writer | Ty::Locked(_) | Ty::Atomic(_) | Ty::Task(_) | Ty::Group | Ty::Channel(_) | Ty::Sender(_) | Ty::Source | Ty::Token | Ty::Listener(_) | Ty::Socket(_) | Ty::CString => false,
        }
    }

    pub fn is_borrow(&self) -> bool {
        matches!(self, Ty::Read(_) | Ty::Ref(_))
    }

    /// A type whose values can be `null` already: a `T?`, a raw pointer and a `CFunc`. One
    /// is not written with `?`, and what gives an item or `null` gives it as it is, `null`
    /// either way (choices 3175, 3179).
    pub fn is_null_already(&self) -> bool {
        matches!(self, Ty::Nullable(_) | Ty::Null | Ty::Raw(_) | Ty::CFunc(..))
    }

    /// For a type of the language that has contracts of the language's own module (choice 2944):
    /// the struct of that module whose functions do the methods for it, by its full name, each
    /// with the value as its first parameter (`std.StreamReaderAs.readBytes(ref StreamReader
    /// reader, ...)`), and the interfaces it has, by their full names. A table of such a type
    /// for an interface holds those functions, and the interpreter calls them by their names.
    pub fn contracts(&self) -> Option<(&'static str, &'static [&'static str])> {
        match self {
            // A reader moves (choice 2996), but the reader of a connection, which has no place.
            Ty::Reader(false) => Some(("std.StreamReaderAs", &["std.IReader", "std.IAsyncReader", "std.ISeekableReader"])),
            Ty::Reader(true) => Some(("std.StreamReaderAs", &["std.IReader", "std.IAsyncReader"])),
            Ty::Writer => Some(("std.StreamWriterAs", &["std.IWriter", "std.IAsyncWriter"])),
            // A connection is read and written (choice 2949), both ways as one `IStream` (choice 2997),
            // and is split into its two halves (choice 4337).
            Ty::Socket(Net::Tcp) => Some(("std.TcpStreamAs", &["std.IReader", "std.IWriter", "std.IAsyncReader", "std.IAsyncWriter", "std.IStream", "std.ISplitStream"])),
            Ty::Socket(Net::Unix) => Some(("std.UnixStreamAs", &["std.IReader", "std.IWriter", "std.IAsyncReader", "std.IAsyncWriter", "std.IStream", "std.ISplitStream"])),
            _ => None,
        }
    }

    /// The types of the language that have contracts.
    pub fn with_contracts() -> [Ty; 4] {
        [Ty::Reader(false), Ty::Writer, Ty::Socket(Net::Tcp), Ty::Socket(Net::Unix)]
    }

    /// The type of the language whose contracts the struct `owner` does the methods of.
    pub fn of_contracts(owner: &str) -> Option<Ty> {
        Ty::with_contracts().into_iter().find(|ty| ty.contracts().is_some_and(|(named, _)| named == owner))
    }

    /// What has the methods of a type behind an interface, by its full name: a struct, a union
    /// or an enum itself, and for a type of the language the struct that does them for it.
    pub fn method_owner(&self) -> Option<&str> {
        match self {
            Ty::Struct(name) | Ty::Enum(name) => Some(name),
            other => other.contracts().map(|(owner, _)| owner),
        }
    }

    /// The interface of the program's own a value of this type is reached through, by its full
    /// name: of `read IShape`, `ref IShape` and `IShape*`, and of an `IShape*?`.
    pub fn interface(&self) -> Option<&str> {
        match self {
            Ty::Read(inner) | Ty::Ref(inner) | Ty::Ptr(inner) => match &**inner {
                Ty::Interface(name) => Some(name),
                _ => None,
            },
            Ty::Nullable(inner) if matches!(**inner, Ty::Ptr(_)) => inner.interface(),
            _ => None,
        }
    }

    /// The type behind `read` / `ref`.
    pub fn strip_borrow(&self) -> &Ty {
        match self {
            Ty::Read(inner) | Ty::Ref(inner) => inner.strip_borrow(),
            other => other,
        }
    }
}

impl fmt::Display for Ty {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Ty::Int(ty) => f.write_str(ty.name()),
            Ty::Float(ty) => f.write_str(ty.name()),
            Ty::Bool => f.write_str("bool"),
            Ty::Char => f.write_str("char"),
            Ty::Str => f.write_str("string"),
            Ty::Fmt => f.write_str("formatted text"),
            Ty::Void => f.write_str("void"),
            Ty::Never => f.write_str("never"),
            Ty::Null => f.write_str("null"),
            // The types of the language's own module are named without it, as they are written.
            Ty::Struct(name) | Ty::Enum(name) | Ty::Distinct(name, _) => {
                let name = crate::source::without_std(name).unwrap_or(name);
                match name.contains(OPEN) && !NAMING.with(std::cell::Cell::get) {
                    true => f.write_str(&name.replace(OPEN, "")),
                    false => f.write_str(name),
                }
            }
            Ty::Interface(name) => f.write_str(name),
            Ty::Param(name, _) if NAMING.with(std::cell::Cell::get) => write!(f, "{OPEN}{name}"),
            Ty::Param(name, _) => f.write_str(name),
            Ty::Formatter => f.write_str("Formatter"),
            Ty::TemplateText => f.write_str("TemplateText"),
            Ty::Place => f.write_str("Place"),
            Ty::Template(made) => write!(f, "Template<{made}>"),
            Ty::Ptr(inner) => write!(f, "{inner}*"),
            Ty::Shared(inner, checked) => write!(f, "shared {}{inner}", if *checked { "checked " } else { "" }),
            Ty::Weak(inner, checked) => write!(f, "weak {}{inner}", if *checked { "checked " } else { "" }),
            Ty::Nullable(inner) => write!(f, "{inner}?"),
            Ty::Result(ok, error) => write!(f, "Result<{ok}, {error}>"),
            Ty::List(item) => write!(f, "List<{item}>"),
            Ty::Map(key, value) => write!(f, "HashMap<{key}, {value}>"),
            Ty::Set(item) => write!(f, "HashSet<{item}>"),
            Ty::Func(params, ret, _) | Ty::CFunc(params, ret) => {
                f.write_str(if matches!(self, Ty::CFunc(..)) { "CFunc<" } else { "Func<" })?;
                for param in params {
                    write!(f, "{param}, ")?;
                }
                // `Func<int, async int>`: the word in front of what it gives, as an async function
                // is written (choice 3616).
                let word = if matches!(self, Ty::Func(_, _, true)) { "async " } else { "" };
                write!(f, "{word}{ret}>")
            }
            Ty::Entry(key, value) => write!(f, "entry of HashMap<{key}, {value}>"),
            Ty::Tuple(items, labels) => {
                f.write_str("(")?;
                for (at, item) in items.iter().enumerate() {
                    if at > 0 {
                        f.write_str(", ")?;
                    }
                    match labels.get(at) {
                        Some(label) => write!(f, "{item} {label}")?,
                        None => write!(f, "{item}")?,
                    }
                }
                f.write_str(")")
            }
            Ty::Vector(item, length) => write!(f, "vector {item}[{length}]"),
            // `int[3][4]`: the counts outermost first, as written (2391).
            Ty::Array(..) | Ty::Slice(_) => {
                let (mut base, mut counts) = (self, String::new());
                loop {
                    match base {
                        Ty::Array(item, length) => {
                            counts.push_str(&format!("[{length}]"));
                            base = item;
                        }
                        Ty::Slice(item) => {
                            counts.push_str("[]");
                            base = item;
                        }
                        _ => break,
                    }
                }
                // The type of the items is in parentheses where the word in front of it would
                // take the counts in, and what is written between them follows the `)`:
                // `(vector byte[16])?[4]`, `(raw int)[4]`, `(shared Node)[2]`, `(atomic raw
                // Node)[4]` (choices 3172, 3173). `shared Node?[2]` and `atomic int[4]` read so
                // without them: a `?` takes the holder in, and `atomic` goes on the type alone.
                let (mut item, mut marks) = (base, String::new());
                while let Ty::Nullable(inner) | Ty::Ptr(inner) = item {
                    marks.insert(0, if matches!(item, Ty::Nullable(_)) { '?' } else { '*' });
                    item = inner;
                }
                let parens = match item {
                    Ty::Vector(..) | Ty::Raw(_) => true,
                    Ty::Shared(..) | Ty::Weak(..) => !marks.starts_with('?'),
                    Ty::Atomic(inner) => matches!(**inner, Ty::Raw(_)),
                    _ => false,
                };
                match parens {
                    true => write!(f, "({item}){marks}{counts}"),
                    false => write!(f, "{base}{counts}"),
                }
            }
            Ty::TextIter(kind) => f.write_str(kind.name()),
            Ty::Reader(_) => f.write_str("StreamReader"),
            Ty::Writer => f.write_str("StreamWriter"),
            Ty::Locked(inner) => write!(f, "locked {inner}"),
            Ty::Atomic(inner) => write!(f, "atomic {inner}"),
            Ty::Task(result) => write!(f, "Task<{result}>"),
            Ty::Group => f.write_str("TaskGroup"),
            Ty::Items => f.write_str("Items"),
            Ty::Item => f.write_str("what an `Items` keeps"),
            Ty::Channel(item) => write!(f, "Channel<{item}>"),
            Ty::Sender(item) => write!(f, "Sender<{item}>"),
            Ty::Source => f.write_str("CancellationSource"),
            Ty::Token => f.write_str("CancellationToken"),
            Ty::Listener(Net::Tcp) => f.write_str("TcpListener"),
            Ty::Socket(Net::Tcp) => f.write_str("TcpStream"),
            Ty::Listener(Net::Unix) => f.write_str("UnixListener"),
            Ty::Socket(Net::Unix) => f.write_str("UnixStream"),
            Ty::CString => f.write_str("CString"),
            Ty::Raw(inner) => write!(f, "raw {inner}"),
            Ty::Read(inner) => write!(f, "read {inner}"),
            Ty::Ref(inner) => write!(f, "ref {inner}"),
        }
    }
}
