//! Sums in a loop that cannot overflow for a number of rounds, in a checked build.
//!
//! `sum += b` inside a loop is tested for overflow at every step, and the test keeps the C
//! compiler from adding several numbers at once. When the body only adds to a variable
//! declared before the loop, each statement at most once a round, and every value added
//! comes from a type narrower than the sum (or is a constant), then before the loop starts
//! it is known how many rounds can run without the sum overflowing: a `long` that starts at
//! 0 and adds a `byte` a round has room for 2^63 / 255 rounds. The back end writes the loop
//! twice: one copy runs that many rounds without the test, the other takes over with it, so
//! a sum that does overflow stops the program at the same step and with the same message.
//! Java's and Swift's compilers split loops the same way for their index checks.
//!
//! This module only finds the sums; `emit_c` writes the two copies. In a build without the tests it
//! finds the `if`s that only count (`counts`), which `emit_c` writes without a branch.

use crate::quick::{HashMap, HashSet};

use crate::ast::{BinOp, Block, Expr, ExprKind, IndexKind, InterpPart, Stmt, StmtKind, UnOp};
use crate::types::{IntTy, Ty};
use crate::waits::{each_stmt, walk_block, walk_expr};

/// A variable the body of a loop adds to (or takes from), with what one round can change it
/// by at most.
pub struct Sum<'a> {
    pub name: &'a str,
    /// The least and the most one round adds: `lo <= 0 <= hi`, since a statement may not run.
    pub lo: i128,
    pub hi: i128,
    /// The statements that change it: in the copy of the loop that runs without the test,
    /// these are written without one.
    pub steps: Vec<&'a Stmt>,
}

/// The sums of a loop body. `var` is the loop's own variable, never a sum: a copy made in each
/// round, which the body may change without changing the count of rounds. `type_of` gives the type of a variable declared before the loop, when it is an integer the
/// loop can reach only by its name (not a borrow). An empty answer means the loop is written
/// once.
pub fn sums<'a>(body: &'a Block, var: &str, type_of: impl Fn(&str) -> Option<IntTy>) -> Vec<Sum<'a>> {
    let mut scan = Scan::default();
    scan.block(body);
    // A loop inside the body would run a step many times in one round. A call keeps the C
    // compiler from doing several rounds at once whatever the test does, so the test costs
    // little next to it, while a second copy of the loop calls a function from two places,
    // which the C compiler may then stop putting where it is called (`classes` went from
    // 0.30 s to 0.40 s that way).
    if scan.loops || scan.calls {
        return Vec::new();
    }
    let mut found: Vec<Sum<'a>> = Vec::new();
    let mut unbounded = HashSet::default();
    for &(name, stmt, op, value) in &scan.steps {
        if scan.bound.contains(name) || scan.spoiled.contains(name) || name == var {
            continue;
        }
        let Some(sum_ty) = type_of(name) else { continue };
        let at = match found.iter().position(|sum| sum.name == name) {
            Some(at) => at,
            None => {
                found.push(Sum { name, lo: 0, hi: 0, steps: Vec::new() });
                found.len() - 1
            }
        };
        let sum = &mut found[at];
        match bounds(value, sum_ty) {
            Some((least, most)) => {
                let (least, most) = if op == BinOp::Sub { (-most, -least) } else { (least, most) };
                sum.lo += least.min(0);
                sum.hi += most.max(0);
                sum.steps.push(stmt);
            }
            // A step with no small bound: this sum keeps its test.
            None => {
                unbounded.insert(name);
            }
        }
    }
    // A sum with a step of no small bound is left out, and so is one whose bounds would not
    // fit in a C `long long`, which no sum of a few narrow values comes near.
    let far = i128::from(i64::MAX);
    found.retain(|sum| !unbounded.contains(sum.name) && sum.hi <= far && -sum.lo <= far);
    found
}

/// The most statements and expressions the body of a loop that only adds up has (`adds_up`).
const SMALL: usize = 16;

/// Whether the body of a loop only adds to sums: each of its statements is `name += value` or
/// `name -= value` of an integer declared before the loop, which the loop reaches only by its
/// name (`type_of`, as for `sums`), and nothing in it is a loop, a call or a way out of the
/// round. `var` is the loop's own variable, never a sum.
///
/// GCC writes such a loop once and keeps one sum, each step of which waits for the step before,
/// where Clang writes it several times over and gives each copy a sum of its own; `emit_c` marks
/// it for GCC.
pub fn adds_up(body: &Block, var: &str, type_of: impl Fn(&str) -> Option<IntTy>) -> bool {
    let mut scan = Scan::default();
    scan.block(body);
    if scan.loops || scan.calls || scan.leaves || scan.size > SMALL || scan.steps.is_empty() {
        return false;
    }
    // A statement inside an `if` is a step too, and such a body is left as it is: only the
    // statements of the body itself count.
    let mut steps = 0;
    for stmt in body {
        if !scan.steps.iter().any(|&(_, step, _, _)| std::ptr::eq(step, stmt)) {
            return false;
        }
        steps += 1;
    }
    steps == scan.steps.len() && scan.steps.iter().all(|&(name, ..)| !scan.bound.contains(name) && !scan.spoiled.contains(name) && name != var && type_of(name).is_some())
}

/// The `if`s of a loop that only count: `if c { name += 1 }`, with a constant and no `else`, where
/// nothing in the loop reads `name`. A build without overflow tests adds the constant or 0 in place
/// of leaving the addition out (`emit_c`): the processor then has no way to guess, which it guesses
/// wrong every other time where `c` is as good as random, and the C compiler may do several rounds
/// at once.
///
/// A name the loop reads is left alone: `if s[i] == ' ' { i += 1 }` moves on, and the next round
/// would wait for the comparison of this one, where a guess, mostly right, does not. So is a
/// condition of several parts (`a && b`): where `a` seldom holds, the branch spares the rest of it,
/// which would be computed in every round.
pub fn counts<'a>(round: &'a Stmt) -> Vec<&'a Stmt> {
    let (cond, body) = match &round.kind {
        StmtKind::While { cond, body, .. } => (Some(cond), body),
        StmtKind::For { body, .. } | StmtKind::ForEach { body, .. } => (None, body),
        _ => return Vec::new(),
    };
    let mut found = Vec::new();
    // How many times the loop adds to each name, and how many times it names it: where the two
    // are the same, it does nothing else with it.
    let (mut added, mut named) = (HashMap::default(), HashMap::default());
    each_stmt(body, &mut |stmt| {
        if let Some((name, _)) = step(stmt) {
            *added.entry(name).or_insert(0) += 1;
        }
        if let Some(count) = count(stmt) {
            found.push((count.name, stmt));
        }
    });
    if found.is_empty() {
        return Vec::new();
    }
    let mut name = |expr: &'a Expr| {
        if let ExprKind::Var(name) = &expr.kind {
            *named.entry(name.as_str()).or_insert(0) += 1;
        }
    };
    walk_block(body, &mut name, &mut |_| {});
    if let Some(cond) = cond {
        walk_expr(cond, &mut name, &mut |_| {});
    }
    found.retain(|(name, _)| added.get(name) == named.get(name));
    found.into_iter().map(|(_, stmt)| stmt).collect()
}

/// The name and the value of `name += value` and `name -= value`.
fn step(stmt: &Stmt) -> Option<(&str, &Expr)> {
    match &stmt.kind {
        StmtKind::Assign { target: Expr { kind: ExprKind::Var(name), .. }, op: Some(BinOp::Add | BinOp::Sub), value, through: false } => Some((name, value)),
        _ => None,
    }
}

/// What an `if` that only counts does: `if c { name += value }` or `name -= value`.
pub struct Count<'a> {
    pub name: &'a str,
    /// `name`, as it is written there.
    pub target: &'a Expr,
    pub op: BinOp,
    /// A number written in the program.
    pub value: &'a Expr,
}

/// `if c { name += 1 }`, with no `else`, a condition computed whole each time, and no name of it
/// used after the statement.
pub fn count(stmt: &Stmt) -> Option<Count<'_>> {
    let StmtKind::If { cond, then, els: None, after } = &stmt.kind else { return None };
    let ([only], true) = (&then[..], after.is_empty()) else { return None };
    let mut in_parts = false;
    walk_expr(
        cond,
        &mut |expr| {
            in_parts |= matches!(
                expr.kind,
                ExprKind::Binary(BinOp::And | BinOp::Or, ..) | ExprKind::Cond { .. } | ExprKind::Coalesce { .. } | ExprKind::Match { .. } | ExprKind::Select { .. } | ExprKind::Try { .. }
            );
        },
        &mut |_| {},
    );
    if in_parts {
        return None;
    }
    let (name, value) = step(only)?;
    let StmtKind::Assign { target, op: Some(op), .. } = &only.kind else { return None };
    let number = match &value.kind {
        ExprKind::Unary(UnOp::Neg, inner) => &inner.kind,
        kind => kind,
    };
    matches!(number, ExprKind::Int(..)).then_some(Count { name, target, op: *op, value })
}

/// The least and the most a value added to a sum of type `sum` can be, when that is small:
/// a constant, or a value of a narrower integer type (widened to the sum's, or cast to it).
fn bounds(value: &Expr, sum: IntTy) -> Option<(i128, i128)> {
    let mut value = value;
    loop {
        match &value.kind {
            ExprKind::Widen(_, inner) | ExprKind::Load(inner) => value = inner,
            ExprKind::Cast { ty: Ty::Int(to), expr } if matches!(expr.ty.strip_borrow(), Ty::Int(from) if to.min() <= from.min() && from.max() <= to.max()) => value = expr,
            _ => break,
        }
    }
    match &value.kind {
        ExprKind::Int(number, _) => return Some((*number, *number)),
        ExprKind::Unary(UnOp::Neg, inner) => {
            if let ExprKind::Int(number, _) = inner.kind {
                return Some((-number, -number));
            }
        }
        _ => {}
    }
    match value.ty.strip_borrow() {
        Ty::Int(ty) if ty.bits() < sum.bits() && sum.min() <= ty.min() && ty.max() <= sum.max() => Some((ty.min(), ty.max())),
        _ => None,
    }
}

/// What a walk over the body finds.
#[derive(Default)]
struct Scan<'a> {
    /// A loop is written inside the body.
    loops: bool,
    /// Something in the body is a call in C: a function or a method, a lookup in a map, a
    /// collection, a `new`, a formatted text.
    calls: bool,
    /// Names the body declares: such a name may be another variable than the one before the loop.
    bound: HashSet<&'a str>,
    /// Names the body changes other than by adding to them: assigned, or lent as `ref`.
    spoiled: HashSet<&'a str>,
    /// `name += value` and `name -= value`.
    steps: Vec<(&'a str, &'a Stmt, BinOp, &'a Expr)>,
    /// Something in the body leaves the round or the loop: `break`, `continue`, `return`, `yield`, a `try`.
    leaves: bool,
    /// How many statements and expressions the body has.
    size: usize,
}

impl<'a> Scan<'a> {
    fn block(&mut self, block: &'a Block) {
        for stmt in block {
            self.stmt(stmt);
        }
    }

    fn stmt(&mut self, stmt: &'a Stmt) {
        self.size += 1;
        match &stmt.kind {
            StmtKind::Let { name, init, .. } => {
                self.bound.insert(name);
                self.expr(init);
            }
            StmtKind::Assign { target, op, value, through } => {
                match &target.kind {
                    ExprKind::Var(name) => match op {
                        Some(op @ (BinOp::Add | BinOp::Sub)) if !through => self.steps.push((name, stmt, *op, value)),
                        _ => {
                            self.spoiled.insert(name);
                        }
                    },
                    _ => self.expr(target),
                }
                self.expr(value);
            }
            StmtKind::If { cond, then, els, .. } => {
                self.expr(cond);
                self.block(then);
                if let Some(els) = els {
                    self.block(els);
                }
            }
            StmtKind::While { .. } | StmtKind::For { .. } | StmtKind::ForEach { .. } => self.loops = true,
            // What it opens is `shared`, which compiled code does not take yet.
            StmtKind::As { value, body, .. } => {
                self.expr(value);
                self.block(body);
            }
            StmtKind::Lock { items, when, body, token, cancelled, .. } => {
                if let Some(token) = token {
                    self.expr(token);
                }
                for item in items {
                    self.expr(&item.value);
                }
                if let Some(when) = when {
                    self.expr(when);
                }
                self.block(body);
                if let Some(cancelled) = cancelled {
                    self.block(cancelled);
                }
            }
            StmtKind::Unsafe(body) => self.block(body),
            StmtKind::Return(value) => {
                self.leaves = true;
                if let Some(value) = value {
                    self.expr(value);
                }
            }
            StmtKind::Break(_) | StmtKind::Continue(_) => self.leaves = true,
            StmtKind::Const { .. } | StmtKind::Static { .. } => {}
            StmtKind::Yield(value) => {
                self.leaves = true;
                self.expr(value);
            }
            StmtKind::Expr(value) | StmtKind::Discard(value) => self.expr(value),
        }
    }

    /// What is lent as `ref` may be changed: every name inside it is taken as changed (a name
    /// only read there, as in `ref xs[sum]`, too: being careful costs no more than a loop
    /// written once).
    fn lent(&mut self, expr: &'a Expr) {
        self.expr(expr);
        let mut names = Vec::new();
        names_in(expr, &mut names);
        self.spoiled.extend(names);
    }

    fn expr(&mut self, expr: &'a Expr) {
        self.size += 1;
        match &expr.kind {
            ExprKind::Borrow { mutable: true, expr: inner } => self.lent(inner),
            // A `try` returns from the function where its value is an error.
            ExprKind::Try { expr: inner, .. } => {
                self.leaves = true;
                self.expr(inner);
            }
            ExprKind::IsVariant { expr: inner, pattern, by_ref, .. } => {
                self.bound.extend(pattern.names());
                // `ref` names change what they point into.
                if *by_ref {
                    self.lent(inner);
                } else {
                    self.expr(inner);
                }
            }
            // A `select` waits on channels: it is a call as far as a sum is concerned.
            ExprKind::Select { arms, token, .. } => {
                self.calls = true;
                if let Some(token) = token {
                    self.expr(token);
                }
                for arm in arms {
                    if let Some(call) = arm.op.call() {
                        self.expr(call);
                    }
                }
                for arm in arms {
                    if let crate::ast::SelectOp::Receive { name, .. } = &arm.op {
                        self.bound.insert(name);
                    }
                    self.block(&arm.body);
                    if let Some(value) = &arm.value {
                        self.expr(value);
                    }
                }
            }
            ExprKind::Match { subject, arms, .. } => {
                self.expr(subject);
                for arm in arms {
                    self.bound.extend(arm.pattern.names());
                    if let Some(guard) = &arm.guard {
                        self.expr(guard);
                    }
                    self.block(&arm.body);
                    if let Some(value) = &arm.value {
                        self.expr(value);
                    }
                }
            }
            _ => {
                if matches!(
                    expr.kind,
                    ExprKind::Call { .. } | ExprKind::Method { .. } | ExprKind::Collection { .. } | ExprKind::New(_) | ExprKind::Interp(_) | ExprKind::Index { kind: IndexKind::Map, .. }
                ) {
                    self.calls = true;
                }
                children(expr, &mut |child| self.expr(child));
            }
        }
    }
}

/// The names read anywhere inside an expression.
fn names_in<'a>(expr: &'a Expr, found: &mut Vec<&'a str>) {
    if let ExprKind::Var(name) = &expr.kind {
        found.push(name);
    }
    children(expr, &mut |child| names_in(child, found));
}

/// Calls `each` on the expressions directly inside `expr`; the blocks of a `match` are not
/// expressions and are left to the caller.
pub(crate) fn children<'a>(expr: &'a Expr, each: &mut dyn FnMut(&'a Expr)) {
    match &expr.kind {
        ExprKind::Int(..)
        | ExprKind::Float(..)
        | ExprKind::Bool(_)
        | ExprKind::Str(_)
        | ExprKind::Char(_)
        | ExprKind::Null
        | ExprKind::SizeOf { .. }
        | ExprKind::Var(_)
        | ExprKind::Constant { .. }
        | ExprKind::Const(_)
        | ExprKind::Static(_)
        | ExprKind::Embed(_)
        | ExprKind::FuncRef(_)
        | ExprKind::CVar(_)
        | ExprKind::Zero(None)
        | ExprKind::End => {}
        ExprKind::Interp(parts) => {
            for part in parts {
                if let InterpPart::Expr(value, _) = part {
                    each(value);
                }
            }
        }
        ExprKind::Template { begin, calls, .. } => {
            each(begin);
            calls.iter().for_each(&mut *each);
        }
        ExprKind::Record { .. } => {}
        ExprKind::Field { recv: inner, .. }
        | ExprKind::Unary(_, inner)
        | ExprKind::Cast { expr: inner, .. }
        | ExprKind::New(inner)
        | ExprKind::Atomic(inner)
        | ExprKind::NewShared { value: inner, .. }
        | ExprKind::Open { inner, .. }
        | ExprKind::Within(inner)
        | ExprKind::Share(inner)
        | ExprKind::WeakOf(inner)
        | ExprKind::IsNull { expr: inner, .. }
        | ExprKind::Try { expr: inner, .. }
        | ExprKind::Await(inner)
        | ExprKind::Unsafe(inner)
        | ExprKind::Zero(Some(inner))
        | ExprKind::RawCast { expr: inner, .. }
        | ExprKind::Unbox(inner)
        | ExprKind::AsSlice(inner)
        | ExprKind::AsInterface { inner, .. }
        | ExprKind::Widen(_, inner)
        | ExprKind::FitIndex { expr: inner, .. }
        | ExprKind::Load(inner)
        | ExprKind::Borrow { expr: inner, .. }
        | ExprKind::IsVariant { expr: inner, .. } => each(inner),
        ExprKind::Binary(_, left, right) | ExprKind::Coalesce { left, right, .. } | ExprKind::Index { recv: left, index: right, .. } => {
            each(left);
            each(right);
        }
        ExprKind::Cond { cond, then, els } => {
            each(cond);
            each(then);
            each(els);
        }
        ExprKind::Call { args, .. } | ExprKind::Variant { args, .. } | ExprKind::Allocate { args, .. } | ExprKind::Tuple(args) => args.iter().for_each(each),
        ExprKind::Method { recv, args, .. } => {
            each(recv);
            args.iter().for_each(each);
        }
        ExprKind::Collection { args, items, .. } => {
            args.iter().for_each(&mut *each);
            for item in items.iter().flatten() {
                item.values.iter().for_each(&mut *each);
            }
        }
        ExprKind::Array { args, items, .. } => {
            args.iter().for_each(&mut *each);
            items.iter().flatten().for_each(&mut *each);
        }
        ExprKind::Slice { recv, from, to } => {
            each(recv);
            from.iter().chain(to.iter()).for_each(|end| each(end));
        }
        ExprKind::StructLit { fields, .. } => fields.iter().for_each(|field| each(&field.value)),
        ExprKind::With { base, fields } => std::iter::once(&**base).chain(fields.iter().map(|field| &field.value)).for_each(each),
        ExprKind::Return(value) => value.iter().for_each(|value| each(value)),
        ExprKind::Match { subject, arms, .. } => {
            each(subject);
            for arm in arms {
                arm.guard.iter().for_each(&mut *each);
                arm.value.iter().for_each(&mut *each);
            }
        }
        ExprKind::Select { arms, token, .. } => {
            token.iter().for_each(|token| each(token));
            arms.iter().filter_map(|arm| arm.op.call()).for_each(&mut *each);
            arms.iter().filter_map(|arm| arm.value.as_ref()).for_each(&mut *each);
        }
        ExprKind::Lambda(lambda) | ExprKind::LentTemplate { lambda, .. } => lambda.value.iter().for_each(each),
        ExprKind::KeptPlace { .. } => {}
    }
}
