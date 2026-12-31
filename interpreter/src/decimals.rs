//! `decimal`, a number type of the language held as a struct of `std` (choices 3186, 3891 to
//! 3903).
//!
//! The program writes it as a number: its numbers are written where one is expected
//! (`decimal price = 12.50`), the whole numbers widen into it, and it has `+`, `-`, `*`, `/`,
//! `%`, the unary `-` and casts to and from the other number types. What runs a program, the
//! interpreter and the C back end, is given the struct `decimal` of `std/decimal.sg` and calls
//! of its functions: the checker reads each of those as a number would be read, and then makes
//! the call of it here (choice 3901), so the two back ends run the same arithmetic, written once
//! in SG. `==` and the order are those of any `IEquatable` and `IComparable` struct, its own
//! `equals` and `compare`, once both sides are decimals.

use super::*;

/// Whether the type is `decimal`, a value of it or one lent.
pub(crate) fn is_decimal(ty: &Ty) -> bool {
    matches!(ty.strip_borrow(), Ty::Struct(name) if name == DECIMAL)
}

pub(crate) fn decimal_type() -> Ty {
    Ty::Struct(DECIMAL.to_string())
}

/// The type a number written here is, when it is a `decimal` or a distinct type of one, as a
/// value or in a `T?`.
fn expects_decimal(expected: Option<&Ty>) -> Option<Ty> {
    let ty = match expected.map(Ty::strip_borrow)? {
        Ty::Nullable(inner) => inner.strip_borrow(),
        ty => ty,
    };
    is_decimal_based(ty).then(|| ty.clone())
}

/// The digits of a number written in the program as one whole number, and how many of them come
/// after the point, as a `decimal` holds it exactly; why it cannot, otherwise. Zeros at its end
/// past the 28th digit after the point change no value, and are left out (choice 3897).
pub(crate) fn parts_of(written: &str) -> Result<(u128, u32), &'static str> {
    let text: String = written.chars().filter(|c| *c != '_').collect();
    let (mantissa, exponent) = match text.find(['e', 'E']) {
        Some(at) => (&text[..at], text[at + 1..].parse::<i64>().unwrap_or(0).clamp(-100_000, 100_000)),
        None => (text.as_str(), 0),
    };
    let (whole, part) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let mut digits: Vec<u8> = whole.bytes().chain(part.bytes()).map(|digit| digit - b'0').collect();
    let mut places = part.len() as i64 - exponent;
    while places > 28 && digits.last() == Some(&0) {
        digits.pop();
        places -= 1;
    }
    let first = digits.iter().position(|digit| *digit != 0).unwrap_or(digits.len());
    let digits = &digits[first..];
    if digits.is_empty() {
        return Ok((0, places.clamp(0, 28) as u32));
    }
    if places > 28 {
        return Err("has more digits after the point than a `decimal` holds, 28");
    }
    let zeros = (-places).max(0);
    if digits.len() as i64 + zeros > 29 {
        return Err("is past the largest `decimal`, 79228162514264337593543950335");
    }
    let mut value: u128 = 0;
    for digit in digits {
        value = value * 10 + u128::from(*digit);
    }
    for _ in 0..zeros {
        value *= 10;
    }
    if value >= 1 << 96 {
        return Err("is past the largest `decimal`, 79228162514264337593543950335");
    }
    Ok((value, places.max(0) as u32))
}

/// An expression already typed, at `span`.
fn typed(kind: ExprKind, ty: Ty, span: Span) -> Expr {
    Expr { kind, span, ty, moved: false }
}

/// A call of the function `name` of the struct `decimal`, which gives `gives`. An argument lent,
/// a const among them, is given as its value, as the checker gives one to a parameter that is
/// not lent.
fn call(name: &str, args: Vec<Expr>, gives: Ty, span: Span) -> Expr {
    let callee = Callee::Static { owner: DECIMAL.to_string(), name: name.to_string() };
    let args = args.into_iter().map(loaded).collect();
    typed(ExprKind::Call { name: name.to_string(), name_span: span, args, callee }, gives, span)
}

/// The decimal of the parts of a number, its fields in the order `std/decimal.sg` declares
/// them: `decimal { low = 1250, high = 0, places = 2, negative = false }` for `12.50`. A value
/// built of numbers, which a const holds as well (choice 3892).
fn made_of(value: u128, places: u32, negative: bool, span: Span) -> Expr {
    let field = |name: &str, index: usize, value: Expr| FieldInit { name: name.to_string(), span, value, index };
    let fields = vec![
        field("low", 0, typed(ExprKind::Int((value & 0xffff_ffff_ffff_ffff) as i128, IntTy::Ulong), Ty::Int(IntTy::Ulong), span)),
        field("high", 1, typed(ExprKind::Int((value >> 64) as i128, IntTy::Uint), Ty::Int(IntTy::Uint), span)),
        field("places", 2, typed(ExprKind::Int(i128::from(places), IntTy::Byte), Ty::Int(IntTy::Byte), span)),
        field("negative", 3, typed(ExprKind::Bool(negative && value != 0), Ty::Bool, span)),
    ];
    typed(ExprKind::StructLit { name: DECIMAL.to_string(), name_span: span, types: Vec::new(), fields }, decimal_type(), span)
}

/// The text of a number written in the program, and whether a `-` is in front of it: `12.50`,
/// `-3`; `None` for anything else.
fn written_number(expr: &Expr) -> Option<(String, bool)> {
    match &expr.kind {
        ExprKind::Int(value, _) => Some((value.unsigned_abs().to_string(), *value < 0)),
        ExprKind::Float(text, _) => Some((text.clone(), false)),
        ExprKind::Unary(UnOp::Neg, inner) => written_number(inner).map(|(text, negative)| (text, !negative)),
        _ => None,
    }
}

/// The function of `decimal` that an arithmetic operator is.
fn operator_function(op: BinOp) -> Option<&'static str> {
    Some(match op {
        BinOp::Add => "add",
        BinOp::Sub => "subtract",
        BinOp::Mul => "multiply",
        BinOp::Div => "divide",
        BinOp::Rem => "remainder",
        _ => return None,
    })
}

/// The function of `decimal` that casts to a number type.
fn cast_function(to: &Ty) -> Option<&'static str> {
    Some(match to {
        Ty::Int(IntTy::Long) => "toLong",
        Ty::Int(IntTy::Ulong) => "toUlong",
        Ty::Int(IntTy::Int) => "toInt",
        Ty::Int(IntTy::Uint) => "toUint",
        Ty::Int(IntTy::Short) => "toShort",
        Ty::Int(IntTy::Ushort) => "toUshort",
        Ty::Int(IntTy::Sbyte) => "toSbyte",
        Ty::Int(IntTy::Byte) => "toByte",
        Ty::Int(IntTy::Nint) => "toNint",
        Ty::Int(IntTy::Nuint) => "toNuint",
        Ty::Float(FloatTy::Double) => "toDouble",
        Ty::Float(FloatTy::Float) => "toFloat",
        _ => return None,
    })
}

/// A whole number made a decimal, as it widens into one (choice 3893): `decimal.fromLong(n)`,
/// or `fromUlong` for an unsigned type.
fn widened(expr: Expr, int: IntTy) -> Expr {
    let span = expr.span;
    let (name, through) = match int.signed() {
        true => ("fromLong", IntTy::Long),
        false => ("fromUlong", IntTy::Ulong),
    };
    let arg = match int == through {
        true => expr,
        false => typed(ExprKind::Widen(Ty::Int(through), Box::new(expr)), Ty::Int(through), span),
    };
    call(name, vec![arg], decimal_type(), span)
}

impl Checker<'_> {
    /// A number written where a `decimal` is expected, made the decimal it writes exactly
    /// (choice 3892): `decimal price = 12.50`, `-0.5`. One with more digits than a `decimal`
    /// holds is an error where it is written, never rounded. `None` where none is written.
    pub(super) fn decimal_written(&mut self, expr: &mut Expr, expected: Option<&Ty>) -> Res<Option<Ty>> {
        let Some(ty) = expects_decimal(expected) else { return Ok(None) };
        let Some((text, negative)) = written_number(expr) else { return Ok(None) };
        let (value, places) = parts_of(&text).map_err(|why| Diag::error(expr.span, format!("`{}` {why}", &self.src[expr.span.start..expr.span.end])).note("a number written for a `decimal` is held exactly, and never rounded"))?;
        *expr = made_of(value, places, negative, expr.span);
        expr.ty = ty.clone();
        Ok(Some(ty))
    }

    /// A side of an operator beside a `decimal` made one: a number written there exactly, a
    /// whole number widened (choice 3893). A `double` or a `float` is cast by the program,
    /// as it does not hold the digits of a decimal.
    fn decimal_side(&mut self, side: &mut Expr, ty: &Ty, op: BinOp, other: &Ty, span: Span) -> Res<()> {
        if is_decimal(ty) {
            return Ok(());
        }
        if let Some((text, negative)) = written_number(side) {
            let (value, places) = parts_of(&text).map_err(|why| Diag::error(side.span, format!("`{}` {why}", &self.src[side.span.start..side.span.end])).note("a number written for a `decimal` is held exactly, and never rounded"))?;
            *side = made_of(value, places, negative, side.span);
            return Ok(());
        }
        let text = &self.src[side.span.start..side.span.end];
        match ty.strip_borrow() {
            Ty::Int(int) if !int.is_c() => {
                let int = *int;
                self.coerce(side, ty.clone(), &Ty::Int(int))?;
                let taken = std::mem::replace(side, typed(ExprKind::Null, Ty::Void, side.span));
                *side = widened(taken, int);
                Ok(())
            }
            Ty::Float(_) => Err(Diag::error(span, format!("operator `{}` is not defined for `{other}` and `{ty}`", op.symbol()))
                .note("a `decimal` holds the digits written, and a fractional number only the nearest binary fraction")
                .hint(format!("make it a `decimal` first: `(decimal){}`", cast_operand(side, text)))),
            _ => Err(Diag::error(span, format!("operator `{}` is not defined for `{other}` and `{ty}`", op.symbol()))),
        }
    }

    /// `a + b`, `a == b` and the other operators where a side is a `decimal`: the other side
    /// made one, and the type the operator gives. An arithmetic one is made a call of `decimal`
    /// once the expression is read (`decimal_made`); `==` and the order are those of the struct.
    pub(super) fn decimal_binary(&mut self, op: BinOp, left: &mut Expr, right: &mut Expr, left_ty: &Ty, right_ty: &Ty, span: Span) -> Res<Ty> {
        let shown = |ty: &Ty| if is_decimal(ty) { decimal_type() } else { ty.strip_borrow().clone() };
        let (left_shown, right_shown) = (shown(left_ty), shown(right_ty));
        let arithmetic = operator_function(op).is_some();
        if !arithmetic && !op.is_comparison() {
            return Err(Diag::error(span, format!("operator `{}` is not defined for `{left_shown}` and `{right_shown}`", op.symbol()))
                .note("a `decimal` has the operators of arithmetic, `==` and the order, and no bits"));
        }
        self.decimal_side(left, left_ty, op, &right_shown, span)?;
        self.decimal_side(right, right_ty, op, &left_shown, span)?;
        // A side lent, a const of a `decimal` among them, stands in for its value, as an argument
        // does; a side of a distinct type is its `decimal`.
        for side in [&mut *left, &mut *right] {
            let taken = std::mem::replace(side, typed(ExprKind::Null, Ty::Void, side.span));
            *side = loaded(taken);
            if !is_decimal(&side.ty) {
                side.ty = decimal_type();
            }
        }
        Ok(if arithmetic { decimal_type() } else { Ty::Bool })
    }

    /// `(decimal)x`: a number of the program made a decimal, a written one exactly (choice
    /// 3893). `None` when the cast is to another type.
    pub(super) fn decimal_cast(&mut self, target: &mut Ty, operand: &mut Expr, span: Span) -> Res<Option<Ty>> {
        let made = match &*target {
            // A cast the compiler makes to a distinct type of a `decimal`, the value read from a
            // format (choice 3899), names the type it found.
            ty @ Ty::Distinct(_, Num::Decimal) => ty.clone(),
            Ty::Struct(written) => {
                let written = written.clone();
                let close = self.src[span.start..operand.span.start].rfind(')').map_or(operand.span.start, |at| span.start + at + 1);
                let cast_span = Span::new(span.start, close);
                match self.names.full(&written, cast_span)? {
                    Some(full) if full == DECIMAL => decimal_type(),
                    // `(Money)12.5`, `(Money)price` of a `distinct Money = decimal` (choice 2708).
                    Some(full) => match self.alias_target(&full, cast_span)? {
                        Some(ty @ Ty::Distinct(_, Num::Decimal)) => ty,
                        _ => return Ok(None),
                    },
                    None => return Ok(None),
                }
            }
            _ => return Ok(None),
        };
        *target = made.clone();
        let found = self.operand(operand, Some(&made))?;
        let from = found.strip_borrow().clone();
        match &from {
            _ if is_decimal_based(&from) => {}
            Ty::Int(int) if !int.is_c() => {}
            Ty::Float(_) => {}
            _ => return Err(Diag::error(span, format!("a `{from}` value cannot be converted to `{made}`")).note("a `decimal` is made of a number")),
        }
        self.coerce(operand, found, &from)?;
        Ok(Some(made))
    }

    /// `decimal.MaxValue`, and `decimal.MinValue`, its negative: 2^96 - 1 at no places. `None`
    /// for anything else.
    pub(super) fn decimal_end(&mut self, expr: &mut Expr) -> Res<Option<Ty>> {
        let ExprKind::Field { recv, name, name_span, .. } = &expr.kind else { return Ok(None) };
        if !self.names_decimal(recv) {
            return Ok(None);
        }
        let negative = match name.as_str() {
            "MaxValue" => false,
            "MinValue" => true,
            _ => return Err(Diag::error(*name_span, format!("`decimal` has no constant `{name}`")).note("its constants are `MaxValue` and `MinValue`")),
        };
        self.names.note(*name_span, || Meant::Member { owner: "decimal".to_string(), name: name.clone() });
        *expr = made_of((1 << 96) - 1, 0, negative, expr.span);
        Ok(Some(decimal_type()))
    }

    /// Whether `decimal` is written here as the type, and not a variable of that name: as it
    /// is written, or by its full name once a call on it has been read (`decimal.MaxValue.scale()`).
    pub(super) fn names_decimal(&mut self, expr: &Expr) -> bool {
        matches!(&expr.kind, ExprKind::Var(word) if (word == "decimal" && self.find(word).is_none()) || word == DECIMAL)
    }

    /// A whole number where a `decimal` is expected, made one (choice 3893).
    pub(super) fn decimal_widened(&mut self, expr: &mut Expr, from: IntTy) {
        let taken = std::mem::replace(expr, typed(ExprKind::Null, Ty::Void, expr.span));
        *expr = widened(taken, from);
    }

    /// `{d:F2}` on a `decimal`: the number with that many digits after the point (choice 3897),
    /// written by a value of `std` that `F` is no longer asked of.
    pub(super) fn decimal_letter(part: &mut InterpPart) {
        let InterpPart::Expr(inner, Some(spec)) = part else { return };
        let Some((Letter::Fixed, digits)) = spec.letter else { return };
        if !is_decimal(&inner.ty) {
            return;
        }
        let span = inner.span;
        let digits = digits.unwrap_or(Letter::Fixed.default_digits());
        let value = std::mem::replace(inner, typed(ExprKind::Null, Ty::Void, span));
        let count = typed(ExprKind::Int(i128::from(digits), IntTy::Int), Ty::Int(IntTy::Int), span);
        *inner = call("fixed", vec![value, count], Ty::Struct(DECIMAL_FIXED.to_string()), span);
        spec.letter = None;
    }
}

/// A value lent, a const among them, as the value it lends: what the checker makes of an argument
/// lent to a parameter that is not.
fn loaded(mut value: Expr) -> Expr {
    if let Ty::Read(inner) | Ty::Ref(inner) = &value.ty {
        let inner = (**inner).clone();
        wrap(&mut value, ExprKind::Load);
        value.ty = inner;
    }
    value
}

/// The zero of a `decimal`, 0 (choice 3891).
pub(crate) fn decimal_zero(span: Span) -> Expr {
    made_of(0, 0, false, span)
}

/// Why a `decimal` does not go to C, and how a value of it does.
pub(crate) fn no_decimal_in_c(diag: Diag) -> Diag {
    diag.note("C has no decimal type").hint("give C its text, `price.toString()`, or a number of C: `(double)price`, or `(long)(price * 100)` in cents")
}

/// What `{d:F2}` is made into: a struct of `std` that writes the digits.
pub(crate) const DECIMAL_FIXED: &str = "std.DecimalFixed";

/// The operand of a cast written in a hint: `(decimal)rate`, `(decimal)(a * b)`.
fn cast_operand(side: &Expr, text: &str) -> String {
    match is_simple(side) {
        true => text.to_string(),
        false => format!("({text})"),
    }
}

thread_local! {
    /// The way out a panic of a call made here names, by where the call is written: what
    /// `Program::hints` gives the place (choice 3894).
    static HINTS: std::cell::RefCell<Vec<((usize, usize), String)>> = const { std::cell::RefCell::new(Vec::new()) };
}

pub(crate) fn clear_hints() {
    HINTS.with(|hints| hints.borrow_mut().clear());
}

/// Puts the hints of this thread in the place of `other`, and those there here: a body read ahead
/// of its turn has its own.
pub(crate) fn exchange_hints(other: &mut Vec<((usize, usize), String)>) {
    HINTS.with(|hints| std::mem::swap(&mut *hints.borrow_mut(), other));
}

/// Adds the hints of a body read ahead of its turn.
pub(crate) fn add_hints(found: Vec<((usize, usize), String)>) {
    HINTS.with(|hints| hints.borrow_mut().extend(found));
}

/// The hints of the calls made since the check began, for `Program::hints`.
pub(crate) fn hints() -> Vec<((usize, usize), String)> {
    HINTS.with(|hints| std::mem::take(&mut *hints.borrow_mut()))
}

impl Checker<'_> {
    /// An expression whose type is `decimal`, read as a number is, made the call of `decimal`
    /// it is (choice 3901): `a + b` is `decimal.add(a, b)`, `-a` `decimal.negate(a)`,
    /// `(decimal)n` `decimal.fromLong(n)`, `(double)d` `decimal.toDouble(d)`. A call that
    /// panics names the method that gives `null` in its stead, as the operators of the
    /// integers do.
    pub(super) fn decimal_made(&mut self, expr: &mut Expr) {
        let span = expr.span;
        let gives = expr.ty.clone();
        let taken = std::mem::replace(&mut expr.kind, ExprKind::Null);
        let mut hint = None;
        expr.kind = match taken {
            ExprKind::Binary(op, left, right) if is_decimal_based(&gives) && operator_function(op).is_some() => {
                hint = self.operator_hint(op, &left, &right);
                call(operator_function(op).expect("an arithmetic operator"), vec![*left, *right], gives, span).kind
            }
            ExprKind::Unary(UnOp::Neg, operand) if is_decimal_based(&gives) => call("negate", vec![*operand], gives, span).kind,
            ExprKind::Cast { ty, expr: operand } if is_decimal_based(&ty) => {
                let operand = *operand;
                match operand.ty.strip_borrow().clone() {
                    ty if is_decimal_based(&ty) => operand.kind,
                    Ty::Int(int) => widened(operand, int).kind,
                    Ty::Float(float) => {
                        let text = self.receiver(&operand);
                        hint = Some(format!("`{text}.tryToDecimal()` gives `null` for NaN, an infinity or a number past a `decimal`"));
                        let name = if float == FloatTy::Float { "fromFloat" } else { "fromDouble" };
                        call(name, vec![operand], gives, span).kind
                    }
                    _ => unreachable!("the checker casts a number to a decimal"),
                }
            }
            ExprKind::Cast { ty, expr: operand } if is_decimal_based(&operand.ty) => match (cast_function(&ty.based()), ty.based()) {
                (Some(name), based) => {
                    if let Ty::Int(int) = based {
                        hint = Some(format!("`{}.tryTo{}()` gives `null` when the value does not fit", self.receiver(&operand), int.title()));
                    }
                    call(name, vec![*operand], gives, span).kind
                }
                (None, _) => ExprKind::Cast { ty, expr: operand },
            },
            // `x.tryToDecimal()` on a `double` or a `float`.
            ExprKind::Method { recv, name, .. } if name == "tryToDecimal" && matches!(recv.ty.strip_borrow(), Ty::Float(_)) => {
                let from = match recv.ty.strip_borrow() {
                    Ty::Float(FloatTy::Float) => "tryFromFloat",
                    _ => "tryFromDouble",
                };
                call(from, vec![*recv], gives, span).kind
            }
            other => other,
        };
        if let Some(hint) = hint {
            HINTS.with(|hints| hints.borrow_mut().push(((span.start, span.end), hint)));
        }
    }

    /// `a.tryAdd(b)` for `a + b`, as the program would write it. A side that is a number of
    /// another type, or one written, is cast; of `+` and `*` it goes after the other.
    fn operator_hint(&self, op: BinOp, left: &Expr, right: &Expr) -> Option<String> {
        let method = match op {
            BinOp::Add => "tryAdd",
            BinOp::Sub => "trySubtract",
            BinOp::Mul => "tryMultiply",
            BinOp::Div => "tryDivide",
            _ => return None,
        };
        let swapped = matches!(op, BinOp::Add | BinOp::Mul) && !self.was_decimal(left) && self.was_decimal(right);
        let (left, right) = if swapped { (right, left) } else { (left, right) };
        // An argument is in parentheses of its own already.
        let argument = &self.src[right.span.start..right.span.end];
        let argument = if enclosed(argument) { &argument[1..argument.len() - 1] } else { argument };
        Some(format!("`{}.{method}({argument})` gives `null` instead", self.receiver(left)))
    }

    /// Whether the side of an operator was a `decimal` as the program wrote it, not a number
    /// the checker made one.
    fn was_decimal(&self, side: &Expr) -> bool {
        !matches!(&side.kind, ExprKind::StructLit { .. }) && !matches!(&side.kind, ExprKind::Call { name, .. } if name == "fromLong" || name == "fromUlong")
    }

    /// What is written in front of `.method()` of a value: its text, in parentheses when it is
    /// more than a name or a call, and cast when it was not a `decimal`.
    fn receiver(&self, side: &Expr) -> String {
        let text = &self.src[side.span.start..side.span.end];
        if is_decimal_based(&side.ty) && !self.was_decimal(side) {
            return format!("((decimal){text})");
        }
        // An operator or a cast the checker made a call of is written as an operator still.
        let made = matches!(&side.kind, ExprKind::Call { callee: Callee::Static { owner, name }, .. } if owner == DECIMAL && name != "parse");
        match (is_simple(side) && !made) || enclosed(text) {
            true => text.to_string(),
            false => format!("({text})"),
        }
    }
}

/// Whether the type is `decimal` or a distinct type made of it, a value or one lent.
pub(crate) fn is_decimal_based(ty: &Ty) -> bool {
    is_decimal(ty) || matches!(ty.strip_borrow(), Ty::Distinct(_, Num::Decimal))
}
