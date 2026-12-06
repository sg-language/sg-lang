//! Where a function lent to a call goes (choices 3014 and 3031). A `read Func<...>` parameter
//! may be given a lambda, which lives only as long as the call it is given to and reaches the
//! variables around it by their addresses; the compiled call runs a copy of the function made
//! for that lambda, which calls its body by its name (choice 3019). So the parameter is only
//! called, or lent on as it is to a `read Func<...>` parameter of the same type, in a call of a
//! function or a method of the program named where it is written: one whose copy can be made.
//! It is not copied into a variable or a field, returned, compared or given anywhere else, for a
//! named function too, since the function cannot tell which it was given.

use std::collections::HashSet;

use crate::ast::*;
use crate::diag::{Diag, Span};
use crate::types::Ty;
use crate::waits::walk_block;

/// Refuses every other use of a `read Func<...>` parameter, of a function or of a lambda.
pub fn check(prog: &Program) -> Result<(), Diag> {
    let own: HashSet<&str> = prog.funcs.iter().filter(|func| func.foreign.is_none()).map(|func| func.name.as_str()).collect();
    let methods = prog.structs.iter().flat_map(|decl| &decl.methods).chain(prog.enums.iter().flat_map(|decl| &decl.methods));
    for func in prog.funcs.iter().filter(|func| func.foreign.is_none()).chain(methods) {
        let mut params: HashSet<&str> = func.params.iter().map(|param| param.name.as_str()).collect();
        body(&func.body, &mut params, &own)?;
    }
    for test in &prog.tests {
        body(&test.body, &mut HashSet::new(), &own)?;
    }
    Ok(())
}

/// Whether a value of this type is a function lent to a call.
fn lent(ty: &Ty) -> bool {
    matches!(ty, Ty::Read(inner) if matches!(**inner, Ty::Func(..)))
}

fn body<'a>(block: &'a Block, params: &mut HashSet<&'a str>, own: &HashSet<&str>) -> Result<(), Diag> {
    // The parameters of the lambdas in it are parameters too (no name hides another).
    walk_block(
        block,
        &mut |expr| {
            if let ExprKind::Lambda(lambda) = &expr.kind {
                params.extend(lambda.params.iter().map(|(name, _)| name.as_str()));
            }
        },
        &mut |_| {},
    );
    let mut passed: HashSet<(usize, usize)> = HashSet::new();
    let mut error = None;
    walk_block(
        block,
        &mut |expr| {
            if error.is_some() {
                return;
            }
            // A call of a function or a method of the program, named: a parameter lent on as it is.
            let args = match &expr.kind {
                ExprKind::Call { name, args, callee: Callee::Plain, .. } if own.contains(name.as_str()) => args,
                ExprKind::Call { args, callee: Callee::Static { .. }, .. } | ExprKind::Method { args, callee: Callee::Method { .. }, .. } => args,
                ExprKind::Var(name) if lent(&expr.ty) && params.contains(name.as_str()) && !passed.contains(&(expr.span.start, expr.span.end)) => {
                    error = Some(misused(name, &expr.ty, expr.span));
                    return;
                }
                _ => return,
            };
            for arg in args.iter().filter(|arg| lent(&arg.ty)) {
                let named = match &arg.kind {
                    ExprKind::Borrow { mutable: false, expr } => expr,
                    _ => arg,
                };
                if let ExprKind::Var(_) = named.kind {
                    passed.insert((named.span.start, named.span.end));
                }
            }
        },
        &mut |_| {},
    );
    error.map_or(Ok(()), Err)
}

fn misused(name: &str, ty: &Ty, span: Span) -> Diag {
    Diag::error(span, format!("`{name}` is a `{ty}`, which is called or lent on to a call, and not used otherwise"))
        .note("a `read Func` parameter may be given a lambda, which lives only as long as the call it is given to: it is not kept, returned or given anywhere it could outlive the call, for a named function too, since the function cannot tell which it was given")
        .hint(format!("call it, `{name}(...)`, or give it on to a `read Func` parameter of a function of the program: `f({name})`; a function that keeps a function takes a `Func<...>` and is given a named one"))
}
