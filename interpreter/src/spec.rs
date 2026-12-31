//! How a value inside a `$"..."` is written. A file of its own, which `build.rs` reads the files of
//! `std` with too (see `brought.rs`).

use crate::diag::Span;

/// What follows the value inside `{ }`: `{n,5}`, `{name,-10}`, `{b:X2}`, `{price,8:F2}`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Spec {
    /// Characters the value takes at least, filled with spaces: on the left (the value
    /// stands to the right) when positive, on the right when negative. 0 when none is written.
    pub width: i32,
    /// The letter after `:` and the number after it.
    pub letter: Option<(Letter, Option<u32>)>,
    /// Where the part after the value is written, for the errors about it.
    pub span: Span,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Letter {
    /// `x`: an integer in hex with small letters; the number is the digits it has at least.
    Hex,
    /// `X`: the same with capital letters.
    HexUpper,
    /// `b`: an integer in binary.
    Binary,
    /// `D`: an integer in decimal, with at least this many digits.
    Decimal,
    /// `F`: a fractional number with exactly this many digits after the point.
    Fixed,
    /// `e`: a fractional number as C's `%e` writes it, this many digits after the point (6 when
    /// none is written): `3.142e+00` (1892).
    Exponent,
    /// `E`: the same with a capital `E`.
    ExponentUpper,
    /// `g`: as C's `%g` writes it, this many significant digits (6 when none is written; 0 is
    /// 1), in the shorter of the two forms, trailing zeros left out: `3.14159`, `1e+21` (1892).
    General,
    /// `G`: the same with a capital `E`.
    GeneralUpper,
}

impl Letter {
    /// As it is written after `:`.
    pub fn name(self) -> char {
        match self {
            Letter::Hex => 'x',
            Letter::HexUpper => 'X',
            Letter::Binary => 'b',
            Letter::Decimal => 'D',
            Letter::Fixed => 'F',
            Letter::Exponent => 'e',
            Letter::ExponentUpper => 'E',
            Letter::General => 'g',
            Letter::GeneralUpper => 'G',
        }
    }

    /// The digits when none follow the letter: C's 6 for `e` and `g`, the least for the rest.
    pub fn default_digits(self) -> u32 {
        match self {
            Letter::Exponent | Letter::ExponentUpper | Letter::General | Letter::GeneralUpper => 6,
            _ => 0,
        }
    }

    /// `F`, `e`, `E`, `g` and `G`: the letters of a fractional number.
    pub fn fractional(self) -> bool {
        matches!(self, Letter::Fixed | Letter::Exponent | Letter::ExponentUpper | Letter::General | Letter::GeneralUpper)
    }
}
