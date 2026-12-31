//! A `lock` block does not wait: inside it there is no other `lock`, no `wait`, and no call of
//! a function that does one of these, followed through the calls. A task that holds a lock
//! then waits for no other lock, task or channel, and these cannot deadlock one another; a
//! read or a write in the block may still wait for its other end (choices 3156, 3159). A way out
//! with an error that lets a task go waits for it (choice 357), so it is held to the same: in the
//! block, for a task made there, and in a function that is called there (choice 4355).
//!
//! An async function does not hold its thread: inside it there is no `wait`, no input or
//! output that holds the thread until it is done, and no call of a function that does one of
//! these. A function that is not async and lets a task go, as it leaves with an error, waits for
//! it there (choice 357): it is one of them (choice 4353). And an async function does not await
//! itself, directly or around: the task of a call that is awaited lies inside the task of the
//! caller, which would then have no end.
//!
//! Runs after the checker, on the whole program: whether a function waits depends on the
//! functions it calls, wherever they are written. A call through a `Func` is taken to wait
//! when any function whose address the program takes, with as many parameters and the same
//! return type, waits.

use crate::quick::{HashMap, HashSet};

use crate::ast::*;
use crate::diag::{Diag, Span};
use crate::sums::children;
use crate::types::Ty;
use crate::unwritten::{Fields, Finder, Site};

type Res<T> = Result<T, Diag>;

/// How a function waits by itself.
#[derive(Clone, Copy, PartialEq)]
enum How {
    Lock,
    Wait,
    Await,
    /// It sends or receives on a channel, or goes over one with `for`.
    Channel,
    /// It waits on an atomic value (`count.wait(old)`).
    Atomic,
}

/// A way out with an error that lets a task go and waits for it there (choices 357, 4353), as the
/// checker found it.
#[derive(Clone)]
pub struct LetGo {
    /// The expression it is found by in a body: the `try`, or the `Error(...)` of a `return`.
    pub key: Span,
    /// The `try` or the `return`.
    pub at: Span,
    pub word: &'static str,
    /// The task, as a message names it.
    pub what: String,
    /// The task that was made, or given on, in the `lock` block around the way out: it is waited
    /// for before the lock is given back (choice 4355).
    pub locked: Option<String>,
}

/// Why a function waits, or holds its thread.
#[derive(Clone)]
enum Why {
    /// It takes a lock, waits for a task or awaits one here; or, for holding the thread, it
    /// does what the text says here.
    Itself(Span, How),
    Holds(Span, String),
    /// It leaves with an error here, and waits for a task it lets go.
    LetsGo(LetGo),
    /// It calls this function, which waits.
    Calls(String),
    /// It calls a function value that could be this function, which waits.
    CallsValue(String),
}

/// How a function reached by a call through a value was given to it: to a `Func` that does
/// not wait, lent to a `read Func<..., async R>` (choice 3039), or kept as an async function value of the
/// program (choice 3604), or the calls of a template lent, which `into` runs. A call through a
/// value may run one given the way it is called.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Given {
    Plain,
    Lent,
    Kept,
    /// The calls of a template lent, which only `into` runs: never a function value of the same
    /// shape (choice 3989).
    Template,
}

/// What one body does that matters here, in the order it is written.
#[derive(Default)]
struct Body {
    /// The first `lock`, `wait` or `await` written in it (not counting what calls do).
    itself: Option<(Span, How)>,
    /// The first thing written in it that holds the thread until it is done: a `wait`, input
    /// or output that is not async. What it is, for the message.
    holds: Option<(Span, String)>,
    /// The first way out with an error in it that lets a task go: it waits, and holds the thread
    /// where the function is not async.
    let_go: Option<LetGo>,
    /// The async functions it awaits by name, with where.
    awaits: Vec<(String, Span)>,
    /// The functions it calls by name, with where: those the language calls without a call
    /// written too (`==` calls `equals`).
    calls: Vec<(String, Span)>,
    /// Of those, the ones not written, with what calls them, for the message.
    unwritten: Vec<(String, Span, Site)>,
    /// The calls through a function value: how many arguments, the return type, where, and
    /// what kind of value it is.
    values: Vec<(usize, Ty, Span, Given)>,
    /// A function name lent to a `read Func<..., async R>` just found, under its borrow: not counted
    /// again as a value kept.
    lent_ref: Option<Span>,
    /// Whether it calls C, which may call any `export` function back.
    calls_c: bool,
    /// Whether a `lock` is anywhere in it, and one with a `when`.
    locks: bool,
    whens: bool,
    /// Whether a task is waited for with `wait` anywhere in it.
    waits: bool,
}

pub fn check(prog: &Program, fields: &Fields, let_go: &[LetGo]) -> Res<()> {
    let let_go: HashMap<(usize, usize), &LetGo> = let_go.iter().map(|found| ((found.key.start, found.key.end), found)).collect();
    // What a call of C may call back.
    let exports: Vec<String> = prog.funcs.iter().filter(|func| func.export).map(|func| func.name.clone()).collect();
    // Every body, under the name a call reaches it by.
    let mut bodies: Vec<(String, &Block)> = Vec::new();
    for func in &prog.funcs {
        bodies.push((func.name.clone(), &func.body));
    }
    for decl in &prog.structs {
        for method in &decl.methods {
            bodies.push((format!("{}.{}", decl.name, method.name), &method.body));
        }
    }
    for decl in &prog.enums {
        for method in &decl.methods {
            bodies.push((format!("{}.{}", decl.name, method.name), &method.body));
        }
    }
    // The lambdas, each a body a call through a `read Func` may run (choice 3021), as a
    // function whose address is taken may be: looked at after the others, and its `lock`
    // blocks with the body it is written in.
    // A lambda given to a method of the items (choice 3023) runs only where it is written, and
    // is looked at there.
    let own = bodies.len();
    let mut lambdas: Vec<(String, &Block, usize, Ty, Given)> = Vec::new();
    let mut in_place: HashSet<usize> = HashSet::default();
    // What the language calls without a call written reaches these bodies too.
    let names: HashSet<String> = bodies.iter().map(|(name, _)| name.clone()).collect();
    let mut finder = Finder::new(fields, &names);
    // Each body is walked once, for the lambdas and all a scan holds; what looks closer at one
    // below does so only where its scan says there is something to see.
    let mut taken: Vec<(String, usize, Ty, Given)> = Vec::new();
    let mut found: Vec<Body> = Vec::with_capacity(own);
    for (name, body) in &bodies {
        found.push(scanned(name, body, &let_go, &mut taken, &mut finder, &mut |expr| lambda_of(expr, &mut lambdas, &mut in_place)));
    }
    for test in &prog.tests {
        walk_block(&test.body, &mut |expr| lambda_of(expr, &mut lambdas, &mut in_place), &mut |_| {});
    }
    lambdas.retain(|(name, ..)| !name.strip_prefix(LAMBDA).and_then(|id| id.parse().ok()).is_some_and(|id: usize| in_place.contains(&id)));
    // The lambdas are told before the functions whose addresses are taken.
    let mut given: Vec<(String, usize, Ty, Given)> = Vec::new();
    for (name, body, params, ret, waits) in lambdas {
        given.push((name.clone(), params, ret, waits));
        bodies.push((name, body));
    }
    given.append(&mut taken);
    let mut taken = given;
    for (name, body) in &bodies[own..] {
        found.push(scanned(name, body, &let_go, &mut taken, &mut finder, &mut |_| {}));
    }
    let scans: HashMap<&str, Body> = bodies.iter().map(|(name, _)| name.as_str()).zip(found).collect();
    // The `lock` blocks and the conditions of `when` in the tests, which no call reaches.
    let mut tested: Vec<Body> = Vec::new();
    for test in &prog.tests {
        finder.begin();
        let mut scan = Body::default();
        let (mut locks, mut whens) = (false, false);
        walk_block(&test.body, &mut |expr| look(expr, &mut scan, &mut taken, &mut finder), &mut |stmt| {
            locks = true;
            whens |= matches!(stmt.kind, StmtKind::Lock { when: Some(_), .. });
        });
        tested.push(Body { locks, whens, ..scan });
    }

    // Which functions wait: those that do it themselves, then those that call them, until
    // nothing more is found.
    let mut waits: HashMap<String, Why> = HashMap::default();
    for (name, scan) in &scans {
        if let Some((span, lock)) = scan.itself {
            waits.insert(name.to_string(), Why::Itself(span, lock));
        } else if let Some(left) = &scan.let_go {
            waits.insert(name.to_string(), Why::LetsGo(left.clone()));
        }
    }
    loop {
        let mut found = Vec::new();
        for (name, scan) in &scans {
            if waits.contains_key(*name) {
                continue;
            }
            if let Some((callee, _)) = scan.calls.iter().find(|(callee, _)| waits.contains_key(callee)) {
                found.push((name.to_string(), Why::Calls(callee.clone())));
            } else if let Some(target) = scan.values.iter().find_map(|(count, ret, _, lent)| value_target(&taken, &waits, *count, ret, *lent)) {
                found.push((name.to_string(), Why::CallsValue(target)));
            } else if let Some(target) = exports.iter().find(|export| scan.calls_c && waits.contains_key(*export)) {
                found.push((name.to_string(), Why::CallsValue(target.clone())));
            }
        }
        if found.is_empty() {
            break;
        }
        waits.extend(found);
    }

    for (_, body) in bodies[..own].iter().filter(|(name, _)| scans[name.as_str()].locks) {
        locks_in(body, &waits, &let_go, &taken, &exports, &mut finder)?;
    }
    let whens: Vec<&Block> = bodies[..own].iter().filter(|(name, _)| scans[name.as_str()].whens).map(|(_, body)| *body).chain(prog.tests.iter().zip(&tested).filter(|(_, scan)| scan.whens).map(|(test, _)| &test.body)).collect();
    if !whens.is_empty() {
        let outside = read_outside(&bodies[..own], &scans);
        for body in whens {
            whens_in(body, &outside)?;
        }
    }
    // What gives the value of a static does not wait either: a task that finds it holds up
    // every task that reads it meanwhile.
    for decl in &prog.statics {
        static_waits(decl, &scans[decl.init.as_str()], &waits, &taken, &exports)?;
    }
    for (test, _) in prog.tests.iter().zip(&tested).filter(|(_, scan)| scan.locks) {
        locks_in(&test.body, &waits, &let_go, &taken, &exports, &mut finder)?;
    }

    // Which functions hold their thread, found the same way. An async function never does
    // (that is refused below), and its call only starts a task.
    // The async functions and methods, under the name a call reaches them by.
    let mut async_bodies: Vec<(String, &Block)> = prog.funcs.iter().filter(|func| func.is_async).map(|func| (func.name.clone(), &func.body)).collect();
    for (owner, methods) in prog.structs.iter().map(|decl| (&decl.name, &decl.methods)).chain(prog.enums.iter().map(|decl| (&decl.name, &decl.methods))) {
        async_bodies.extend(methods.iter().filter(|method| method.is_async).map(|method| (format!("{owner}.{}", method.name), &method.body)));
    }
    let asyncs: crate::quick::HashSet<&str> = async_bodies.iter().map(|(name, _)| name.as_str()).collect();
    let mut holds: HashMap<String, Why> = HashMap::default();
    for (name, scan) in &scans {
        if let Some((span, what)) = &scan.holds {
            holds.insert(name.to_string(), Why::Holds(*span, what.clone()));
        } else if let Some(left) = scan.let_go.as_ref().filter(|_| !asyncs.contains(name)) {
            holds.insert(name.to_string(), Why::LetsGo(left.clone()));
        }
    }
    loop {
        let mut found = Vec::new();
        for (name, scan) in &scans {
            if holds.contains_key(*name) || asyncs.contains(name) {
                continue;
            }
            if let Some((callee, _)) = scan.calls.iter().find(|(callee, _)| holds.contains_key(callee) && !ends_at_once(callee)) {
                found.push((name.to_string(), Why::Calls(callee.clone())));
            } else if let Some(target) = scan.values.iter().find_map(|(count, ret, _, lent)| value_target(&taken, &holds, *count, ret, *lent)) {
                found.push((name.to_string(), Why::CallsValue(target)));
            } else if let Some(target) = exports.iter().find(|export| scan.calls_c && holds.contains_key(*export)) {
                found.push((name.to_string(), Why::CallsValue(target.clone())));
            }
        }
        if found.is_empty() {
            break;
        }
        holds.extend(found);
    }
    // Only a body whose scan has something that may hold is looked at again.
    let may_hold = |scan: &Body| {
        scan.holds.is_some()
            || scan.waits
            || scan.let_go.is_some()
            || scan.calls.iter().any(|(callee, _)| holds.contains_key(callee))
            || scan.values.iter().any(|(count, ret, _, lent)| value_target(&taken, &holds, *count, ret, *lent).is_some())
            || (scan.calls_c && exports.iter().any(|export| holds.contains_key(export)))
    };
    for (_, body) in async_bodies.iter().filter(|(name, _)| may_hold(&scans[name.as_str()])) {
        held_in(body, &holds, &let_go, &taken, &exports, &mut finder)?;
    }
    for (name, _) in &async_bodies {
        awaits_itself(name, &scans, &asyncs, &taken)?;
    }
    Ok(())
}

/// Notes a lambda that a call through a `read Func` may run, a template lent, and a lambda given
/// to a method of the items, which runs where it is written.
fn lambda_of<'a>(expr: &'a Expr, lambdas: &mut Vec<(String, &'a Block, usize, Ty, Given)>, in_place: &mut HashSet<usize>) {
    if let Some(ExprKind::Lambda(lambda)) = crate::lent::item_func(expr).map(|arg| &arg.kind) {
        in_place.insert(lambda.id);
    }
    if let (ExprKind::Lambda(lambda), Ty::Read(func)) = (&expr.kind, &expr.ty) {
        if let Ty::Func(params, ret, waits) = &**func {
            let given = if *waits { Given::Lent } else { Given::Plain };
            lambdas.push((format!("{LAMBDA}{}", lambda.id), &lambda.body, params.len(), (**ret).clone(), given));
        }
    }
    // The calls of a template lent run where the function it is lent to calls
    // `into` (choice 3989), as a lambda's run where it is called.
    if let ExprKind::LentTemplate { lambda, .. } = &expr.kind {
        lambdas.push((format!("{LAMBDA}{}{TEMPLATE}", lambda.id), &lambda.body, 1, Ty::Void, Given::Template));
    }
}

/// What one body does that matters here, found in one walk; `also` sees each expression too.
fn scanned<'a>(name: &str, body: &'a Block, let_go: &HashMap<(usize, usize), &LetGo>, taken: &mut Vec<(String, usize, Ty, Given)>, finder: &mut Finder, also: &mut dyn FnMut(&'a Expr)) -> Body {
    let mut scan = Body::default();
    let mut lock = None;
    let mut when = None;
    let mut whens = false;
    finder.begin();
    let mut left = None;
    // The blocks inside expressions, whose statements are looked at after this one's.
    let mut blocks: Vec<&Block> = vec![body];
    let mut each = |expr: &'a Expr| {
        also(expr);
        match &expr.kind {
            ExprKind::Match { arms, .. } => blocks.extend(arms.iter().map(|arm| &arm.body)),
            ExprKind::Select { arms, .. } => blocks.extend(arms.iter().map(|arm| &arm.body)),
            ExprKind::Lambda(lambda) | ExprKind::LentTemplate { lambda, .. } => blocks.push(&lambda.body),
            _ => {}
        }
        if !let_go.is_empty() {
            left = left.or_else(|| let_go.get(&(expr.span.start, expr.span.end)).copied());
        }
        look(expr, &mut scan, taken, finder);
    };
    walk_block(body, &mut each, &mut |stmt| {
        lock.get_or_insert(stmt.span);
        // `lock ... when` that is not awaited waits on its thread.
        if let StmtKind::Lock { when: Some(_), awaited, .. } = &stmt.kind {
            whens = true;
            if !awaited {
                when.get_or_insert(stmt.span);
            }
        }
    });
    scan.locks = lock.is_some();
    scan.whens = whens;
    scan.let_go = left.cloned();
    // The C that the language's own module calls (HACL*, fiat, its runtime) calls no function
    // of a program back: only a program's own call of C may reach one it exports.
    if crate::source::names_std(module_of(name)) {
        scan.calls_c = false;
    }
    if let Some(span) = when {
        if scan.holds.as_ref().is_none_or(|(other, _)| span.start < other.start) {
            scan.holds = Some((span, "`lock ... when`".to_string()));
        }
    }
    // `await for x in lines(...)` awaits the function, whose copy runs in the frame of
    // this one (choice 3044).
    let mut channel_loop = false;
    let mut stmt = |stmt: &Stmt| {
        let StmtKind::ForEach { awaited, iter, .. } = &stmt.kind else { return };
        channel_loop |= matches!(iter.ty.strip_borrow(), Ty::Channel(_));
        if !awaited {
            return;
        }
        if scan.itself.is_none_or(|(other, _)| stmt.span.start < other.start) {
            scan.itself = Some((stmt.span, How::Await));
        }
        match &iter.kind {
            ExprKind::Call { name, name_span, callee: Callee::Plain, .. } => scan.awaits.push((name.clone(), *name_span)),
            ExprKind::Call { name_span, callee: Callee::Static { owner, name }, .. }
            | ExprKind::Method { name_span, callee: Callee::Static { owner, name }, .. } => scan.awaits.push((format!("{owner}.{name}"), *name_span)),
            ExprKind::Method { name, name_span, callee: Callee::Method { owner, .. }, .. } => scan.awaits.push((format!("{owner}.{name}"), *name_span)),
            _ => {}
        }
    };
    for block in blocks {
        each_stmt_here(block, &mut stmt);
    }
    // `for x in jobs` receives from the channel in each round.
    if let Some(span) = channel_loop.then(|| first_channel_loop(body)).flatten() {
        if scan.holds.as_ref().is_none_or(|(other, _)| span.start < other.start) {
            scan.holds = Some((span, "a `for` over a channel".to_string()));
        }
        if scan.itself.is_none_or(|(other, _)| span.start < other.start) {
            scan.itself = Some((span, How::Channel));
        }
    }
    // The one written first.
    if let Some(span) = lock {
        if scan.itself.is_none_or(|(wait, _)| span.start < wait.start) {
            scan.itself = Some((span, How::Lock));
        }
    }
    scan
}

/// What the language's own functions read that changes while no `lock` block ends: the
/// conditions of `when` do not call them.
fn read_outside<'a>(bodies: &'a [(String, &Block)], scans: &HashMap<&'a str, Body>) -> HashMap<&'a str, &'static str> {
    let mut outside: HashMap<&str, &'static str> = HashMap::default();
    for (name, body) in bodies.iter().filter(|(name, _)| in_std(name)) {
        let mut found = None;
        walk_block(body, &mut |expr| found = found.or_else(|| unwoken_here(expr).map(|(_, what)| what)), &mut |_| {});
        if let Some(what) = found {
            outside.insert(name, what);
        }
    }
    loop {
        let found: Vec<(&str, &'static str)> = scans
            .iter()
            .filter(|(name, _)| in_std(name) && !outside.contains_key(*name))
            .filter_map(|(name, scan)| scan.calls.iter().find_map(|(callee, _)| outside.get(callee.as_str())).map(|what| (*name, *what)))
            .collect();
        if found.is_empty() {
            break;
        }
        outside.extend(found);
    }
    outside
}

/// Refuses what holds the thread in the body of an async function.
fn held_in(
    body: &Block,
    holds: &HashMap<String, Why>,
    let_go: &HashMap<(usize, usize), &LetGo>,
    taken: &[(String, usize, Ty, Given)],
    exports: &[String],
    finder: &mut Finder,
) -> Res<()> {
    let mut error: Option<Diag> = None;
    finder.begin();
    // The calls a `.name`, `[i]` or `[a..b]` follows: `await` takes all of what follows it, so
    // one of them is awaited in parentheses.
    let mut followed: HashSet<(usize, usize)> = HashSet::default();
    let lambdas = item_lambdas(body);
    walk_block(
        body,
        &mut |expr| {
            // What the language calls without a call written, before the expression itself.
            let unwritten = finder.calls(expr);
            if error.is_some() {
                return;
            }
            if let Some(call) = unwritten.iter().find(|call| holds.contains_key(&call.name) && !ends_at_once(&call.name)) {
                let diag = Diag::error(call.span, format!("{} `{}`, which holds the thread until it is done, and an async function does not hold its thread", call.site.calls(), shown_std(&call.name)));
                error = Some(held(diag, &call.name, holds));
                return;
            }
            if let ExprKind::Field { recv, .. } | ExprKind::Method { recv, .. } | ExprKind::Index { recv, .. } | ExprKind::Slice { recv, .. } = &expr.kind {
                followed.insert((recv.span.start, recv.span.end));
            }
            // The async version of a call, awaited, as a hint and as its fix (choice 2526).
            let instead = |diag: Diag, version: String| {
                let code = match followed.contains(&(expr.span.start, expr.span.end)) {
                    true => format!("(await {version})"),
                    false => format!("await {version}"),
                };
                diag.hint(format!("`{code}` does the same work without holding the thread")).fix(expr.span, code)
            };
            let call = |name: &str, span: Span| {
                holds.get(name)?;
                let diag = Diag::error(span, format!("`{}` holds the thread until it is done, and an async function does not hold its thread", shown(name)));
                Some(held(diag, name, holds))
            };
            let runs_here = lambdas.iter().any(|lambda| lambda.start <= expr.span.start && expr.span.end <= lambda.end);
            error = match &expr.kind {
                // So does what such a lambda lets go as it leaves with an error (choice 4353).
                _ if runs_here && let_go.contains_key(&(expr.span.start, expr.span.end)) => {
                    let LetGo { at, word, what, .. } = let_go[&(expr.span.start, expr.span.end)];
                    Some(
                        Diag::error(*at, format!("this lambda runs where the method it is given to is called, in an async function, and this `{word}` waits for {what}, which it lets go"))
                            .note(NO_HOLD)
                            .hint(LEAVE_FIRST),
                    )
                }
                // A lambda given to a method of the items runs here (choice 3023); the checker
                // does not look for `wait` in a lambda, which may run elsewhere.
                ExprKind::Method { callee: Callee::Wait, name_span, .. } if runs_here => Some(
                    Diag::error(*name_span, "this lambda runs where the method it is given to is called, in an async function, and an async function does not `wait`")
                        .note(NO_HOLD)
                        .hint("wait for the task before the call or after it"),
                ),
                // `wait` itself is refused by the checker, with its own hint.
                ExprKind::Method { callee: Callee::Wait, .. } => None,
                // A method of the items calls the function it is given (choice 3023).
                _ if item_func(expr).is_some() => match item_func(expr).expect("tested") {
                    ItemFunc::Named(name, span) => call(name, span),
                    ItemFunc::Value(count, ret, span) => value_target(taken, holds, count, &ret, Given::Plain).map(|target| {
                        let diag = Diag::error(span, format!("this function value could be {}, which holds the thread until it is done, and an async function does not hold its thread", could_be(&target)));
                        held(diag, &target, holds)
                    }),
                },
                _ if holding(expr).is_some() => {
                    let (span, what) = holding(expr).expect("just seen");
                    let diag = Diag::error(span, format!("{what} holds the thread until it is done, and an async function does not hold its thread")).note(NO_HOLD);
                    Some(match async_version(expr) {
                        Some(version) => instead(diag, version),
                        None => diag.hint(RUN_APART),
                    })
                }
                // A call through an interface may run the method of any type that has it.
                ExprKind::Method { callee: Callee::Interface { .. }, .. } => known_first(expr).into_iter().find_map(|(full, span)| call(&full, span)),
                // `cmd.run()` and `process.wait()` have async versions of the same name.
                ExprKind::Method { recv, name, name_span, callee: Callee::Method { owner, .. }, args } => {
                    let full = format!("{owner}.{name}");
                    call(&full, *name_span).map(|diag| match (ASYNC_METHODS.contains(&full.as_str()), short_reader(recv)) {
                        (true, Some(recv)) => {
                            let shown: Vec<String> = args.iter().map(written_arg).collect();
                            instead(diag, format!("{recv}.{name}Async({})", shown.join(", ")))
                        }
                        _ => diag,
                    })
                }
                // `File.info(path)` is `FileInfo.of(path)`, and is named as it is written (1871).
                ExprKind::Call { callee: Callee::Static { owner, name }, name_span, args, .. } | ExprKind::Method { callee: Callee::Static { owner, name }, name_span, args, .. }
                    if file_alias(&format!("{owner}.{name}")).is_some() =>
                {
                    let full = format!("{owner}.{name}");
                    let alias = file_alias(&full).expect("tested");
                    holds.get(&full).map(|_| {
                        let shown: Vec<String> = args.iter().map(written_arg).collect();
                        let unsafe_word = if alias == "mapRead" { "unsafe " } else { "" };
                        let diag = Diag::error(*name_span, format!("`File.{alias}` holds the thread until it is done, and an async function does not hold its thread")).note(NO_HOLD);
                        instead(diag, format!("{unsafe_word}File.{alias}Async({})", shown.join(", ")))
                    })
                }
                ExprKind::Call { callee: Callee::Static { owner, name }, name_span, args, .. } | ExprKind::Method { callee: Callee::Static { owner, name }, name_span, args, .. } => {
                    let full = format!("{owner}.{name}");
                    call(&full, *name_span).map(|diag| match ASYNC_FUNCTIONS.contains(&full.as_str()) {
                        true => {
                            let shown: Vec<String> = args.iter().map(written_arg).collect();
                            instead(diag, format!("{}.{name}Async({})", short_name(owner), shown.join(", ")))
                        }
                        false => diag,
                    })
                }
                ExprKind::Call { name, name_span, callee: Callee::Plain, .. } => call(name, *name_span),
                ExprKind::Call { args, name_span, callee: Callee::Value { .. } | Callee::FieldValue(..), .. }
                | ExprKind::Method { args, name_span, callee: Callee::FieldValue(..), .. } => value_target(taken, holds, args.len(), &expr.ty, lent_async(expr)).map(|target| {
                    let diag = Diag::error(*name_span, format!("this function value could be {}, which holds the thread until it is done, and an async function does not hold its thread", could_be(&target)));
                    held(diag, &target, holds)
                }),
                _ if template_into(expr).is_some() => value_target(taken, holds, 1, &Ty::Void, Given::Template).map(|target| {
                    let diag = Diag::error(template_into(expr).expect("tested"), format!("`into` could run {}, which holds the thread until it is done, and an async function does not hold its thread", could_be(&target)));
                    held(diag, &target, holds)
                }),
                _ if calls_c(expr).is_some() => exports.iter().find(|export| holds.contains_key(*export)).map(|target| {
                    let diag = Diag::error(calls_c(expr).expect("tested"), format!("this call of C may call `{}` back, which holds the thread until it is done, and an async function does not hold its thread", short_name(target)));
                    held(diag, target, holds)
                }),
                _ => None,
            };
        },
        &mut |_| {},
    );
    if let (None, Some(span)) = (&error, first_channel_loop(body)) {
        error = Some(
            Diag::error(span, "a `for` over a channel holds the thread while it waits for an item, and an async function does not hold its thread")
                .note(NO_HOLD)
                .hint("receive in a loop: `while true { var item = await jobs.receiveAsync(); if item is null { break } ... }`"),
        );
    }
    error.map_or(Ok(()), Err)
}

/// Where the first `for` over a channel is in the block, also inside the blocks in it.
fn first_channel_loop(block: &Block) -> Option<Span> {
    let mut first: Option<Span> = None;
    channel_loops(block, &mut |stmt| {
        if first.is_none_or(|other| stmt.span.start < other.start) {
            first = Some(stmt.span);
        }
    });
    first
}

/// Calls `each` with every `for` over a channel in `block`, also inside the blocks in it.
fn channel_loops<'a>(block: &'a Block, each: &mut dyn FnMut(&'a Stmt)) {
    for stmt in block {
        match &stmt.kind {
            StmtKind::ForEach { iter, body, .. } => {
                if matches!(iter.ty.strip_borrow(), Ty::Channel(_)) {
                    each(stmt);
                }
                channel_loops(body, each);
            }
            StmtKind::If { then, els, .. } => {
                channel_loops(then, each);
                if let Some(els) = els {
                    channel_loops(els, each);
                }
            }
            StmtKind::Lock { body, cancelled: Some(cancelled), .. } => {
                channel_loops(body, each);
                channel_loops(cancelled, each);
            }
            StmtKind::While { body, .. } | StmtKind::For { body, .. } | StmtKind::As { body, .. } | StmtKind::Unsafe(body) | StmtKind::Lock { body, .. } => channel_loops(body, each),
            _ => {}
        }
        let mut arms: Vec<&'a Block> = Vec::new();
        stmt_arms(stmt, &mut arms);
        for arm in arms {
            channel_loops(arm, each);
        }
    }
}

/// Whether a function comes with the compiler, by its full name: of the language's own module or of
/// a module inside `std`, which are looked into alike (choice 2969).
fn in_std(name: &str) -> bool {
    crate::source::of_core(name)
}

/// The methods a call through an interface may run, for a message that names one of them: those of the
/// program and of the streams of the language first, then those the language's own module has for
/// itself, as the half of a connection that was split, whose names a program does not know.
fn known_first(expr: &Expr) -> Vec<(String, Span)> {
    let known = |(name, _): &(String, Span)| !in_std(name) || name.rsplit_once('.').is_some_and(|(owner, _)| Ty::of_contracts(owner).is_some());
    let (mut first, then): (Vec<_>, Vec<_>) = interface_targets(expr).partition(known);
    first.extend(then);
    first
}

/// Whether this is the end of a value of the language's own module, which does not hold the
/// thread: a `Process` let go of is stopped before it is waited for, so the wait is over at once.
/// (It may still wait, for a lock block: the rule of locks counts it.)
fn ends_at_once(name: &str) -> bool {
    in_std(name) && name.ends_with(".dispose")
}

/// What a function of the language's own module does at the end of its calls that holds the
/// thread, as `holding` names it.
fn inner_hold(name: &str, waits: &HashMap<String, Why>) -> Option<String> {
    let mut at = name.to_string();
    for _ in 0..waits.len() {
        match waits.get(&at)? {
            Why::Holds(_, what) => return Some(what.clone()),
            Why::Itself(..) | Why::LetsGo(_) => return None,
            Why::Calls(callee) | Why::CallsValue(callee) => at = callee.clone(),
        }
    }
    None
}

/// The methods of the language's own module that hold the thread and have an async version,
/// named with `Async` after them.
const ASYNC_METHODS: [&str; 24] = [
    "std.os.Command.run",
    "std.os.Command.output",
    "std.os.Command.status",
    "std.os.Process.wait",
    "std.net.UdpSocket.sendTo",
    "std.net.UdpSocket.receiveFrom",
    "std.net.UdpSocket.send",
    "std.net.UdpSocket.receive",
    "std.os.SignalListener.next",
    "std.files.DirectoryWatcher.next",
    "std.files.DirectoryWalk.next",
    "std.files.DirectoryRoot.open",
    "std.files.DirectoryRoot.openRegular",
    "std.files.DirectoryRoot.create",
    "std.files.DirectoryRoot.openAppend",
    "std.files.DirectoryRoot.openWrite",
    "std.files.DirectoryRoot.info",
    "std.files.DirectoryRoot.linkInfo",
    "std.files.DirectoryRoot.exists",
    "std.files.DirectoryRoot.list",
    "std.files.DirectoryRoot.createDirectory",
    "std.files.DirectoryRoot.delete",
    "std.files.DirectoryRoot.deleteDirectory",
    "std.files.DirectoryRoot.openRoot",
];

/// The functions of the language's own module that hold the thread and have an async version.
const ASYNC_FUNCTIONS: [&str; 12] = [
    "std.net.SocketAddress.lookup",
    "std.files.Directory.create",
    "std.files.Directory.createAll",
    "std.files.Directory.delete",
    "std.files.Directory.deleteAll",
    "std.files.Directory.sync",
    "std.files.Directory.list",
    "std.files.Directory.exists",
    "std.files.Directory.createTemp",
    "std.files.Directory.watch",
    "std.files.Directory.watchAll",
    "std.files.Directory.openRoot",
];

/// The calls of the file system the language's own module makes, which wait for the disk (1871).
const DISK: [&str; 19] = [
    "status",
    "linkStatus",
    "list",
    "createDirectory",
    "removeDirectory",
    "removeAll",
    "syncDirectory",
    "makeTemp",
    "makeTempFile",
    "mapRead",
    "watchStart",
    "rootOpen",
    "rootReader",
    "rootWriter",
    "rootStatus",
    "rootList",
    "rootMake",
    "rootRemove",
    "openTemp",
];

/// A function as a message names it: as the program writes it, `Directory.list` and `File.info`
/// for those of the language's own module, the name alone for the program's own.
/// The name a lambda is looked at under, with its number after it (`Lambda::id`).
const LAMBDA: &str = "#lambda";

/// After the name of a lambda, one that makes the calls of a template lent (choice 3989).
const TEMPLATE: &str = " template";

/// A lambda, named in a message.
const LAMBDA_SHOWN: &str = "the lambda";

/// The calls of a template lent, named in a message.
const TEMPLATE_SHOWN: &str = "a value of a template lent";

/// A name as a message shows it: in quotes, but for a lambda.
fn quoted(shown: &str) -> String {
    match shown == LAMBDA_SHOWN || shown == TEMPLATE_SHOWN {
        true => shown.to_string(),
        false => format!("`{shown}`"),
    }
}

/// What a call through a function value could run, named in a message.
fn could_be(target: &str) -> String {
    match (target.starts_with(LAMBDA), target.ends_with(TEMPLATE)) {
        (true, true) => TEMPLATE_SHOWN.to_string(),
        (true, false) => "a lambda given to the function".to_string(),
        (false, _) => format!("`{}`", short_name(target)),
    }
}

/// The function a method of the items is given (choice 3023), which the method calls where it
/// is called: a function of the program named there, or a function value, with how many
/// parameters it has and what it returns. A lambda given to it is looked at where it is written.
enum ItemFunc<'a> {
    Named(&'a str, Span),
    Value(usize, Ty, Span),
}

fn item_func(expr: &Expr) -> Option<ItemFunc<'_>> {
    let arg = crate::lent::item_func(expr)?;
    let named = match &arg.kind {
        ExprKind::Borrow { mutable: false, expr } => &**expr,
        _ => arg,
    };
    match &named.kind {
        ExprKind::FuncRef(name) => Some(ItemFunc::Named(name, arg.span)),
        ExprKind::Lambda(_) => None,
        _ => match arg.ty.strip_borrow() {
            Ty::Func(params, ret, _) => Some(ItemFunc::Value(params.len(), (**ret).clone(), arg.span)),
            _ => None,
        },
    }
}

/// Where the lambdas given to the methods of the items are written in a block: their bodies
/// run where the method is called.
fn item_lambdas(block: &Block) -> Vec<Span> {
    let mut spans = Vec::new();
    walk_block(
        block,
        &mut |expr| {
            if let Some(arg) = crate::lent::item_func(expr).filter(|arg| matches!(arg.kind, ExprKind::Lambda(_))) {
                spans.push(arg.span);
            }
        },
        &mut |_| {},
    );
    spans
}

fn shown(name: &str) -> String {
    if name.starts_with(LAMBDA) {
        return match name.ends_with(TEMPLATE) {
            true => TEMPLATE_SHOWN.to_string(),
            false => LAMBDA_SHOWN.to_string(),
        };
    }
    match (crate::source::of_core(name), file_alias(name)) {
        (_, Some(alias)) => format!("File.{alias}"),
        (true, None) => shown_std(name),
        (false, None) => short_name(name).to_string(),
    }
}

/// What a program writes for the functions of `FileInfo` that `File.info`, `File.exists` and
/// `File.createTempPath` are.
fn file_alias(full: &str) -> Option<&'static str> {
    match full {
        "std.files.FileInfo.of" => Some("info"),
        "std.files.FileInfo.isFile" => Some("exists"),
        "std.files.FileInfo.makeTemp" => Some("createTempPath"),
        "std.files.FileInfo.openTemp" => Some("openTemp"),
        "std.files.FileInfo.ofLink" => Some("linkInfo"),
        "std.files.MappedFile.open" => Some("mapRead"),
        _ => None,
    }
}

const NO_HOLD: &str = "the tasks of async functions share a few threads: one that holds its thread keeps the others from running";
const RUN_APART: &str = "a function that does it runs on a thread of its own with `await Task.run(work, x)`";
const LEAVE_FIRST: &str = "start the task after the last line that may leave with an error";

/// `explained` for a call of `name`, which holds the thread of an async function, with what the
/// program can do instead.
fn held(diag: Diag, name: &str, holds: &HashMap<String, Why>) -> Diag {
    let diag = explained(diag, name, holds).note(NO_HOLD);
    let mut at = name;
    for _ in 0..holds.len() {
        match &holds[at] {
            Why::Calls(callee) | Why::CallsValue(callee) => at = callee,
            // An async function awaits what it lets go. A lambda is async only where it is asked to be.
            Why::LetsGo(_) if at.starts_with(LAMBDA) => return diag.hint(LEAVE_FIRST),
            Why::LetsGo(_) => return diag.hint(format!("{LEAVE_FIRST}, or make `{}` async: it then awaits the task there", shown(at))),
            Why::Holds(..) | Why::Itself(..) => break,
        }
    }
    diag.hint(RUN_APART)
}

/// What an expression does by itself that holds the thread until it is done, as the
/// message names it: input or output that is not async, or a `wait`. Writing to the output
/// and to the standard error is not counted, as `print` is not.
fn holding(expr: &Expr) -> Option<(Span, String)> {
    match &expr.kind {
        ExprKind::Method { callee: Callee::Wait, name_span, .. } => Some((*name_span, "`wait`".to_string())),
        ExprKind::Method { callee: Callee::Atomic { op: AtomicOp::Wait, .. }, name_span, .. } => Some((*name_span, "`wait` on an atomic value".to_string())),
        // Inside the language's own module: `Command.run` and the others wait for the program.
        ExprKind::Call { callee: Callee::System(SystemCall::Run), name_span, .. } | ExprKind::Method { callee: Callee::System(SystemCall::Run), name_span, .. } => {
            Some((*name_span, "`System.run`".to_string()))
        }
        ExprKind::Call { callee: Callee::System(SystemCall::Wait), name_span, .. } | ExprKind::Method { callee: Callee::System(SystemCall::Wait), name_span, .. } => {
            Some((*name_span, "`System.wait`".to_string()))
        }
        // `Process.waitChange` waits for the next change of the program; asked with `false`, as
        // `tryWaitChange` asks, it does not wait.
        ExprKind::Call { callee: Callee::System(SystemCall::WaitChange), name_span, args, .. } | ExprKind::Method { callee: Callee::System(SystemCall::WaitChange), name_span, args, .. }
            if !args.get(1).is_some_and(|block| matches!(block.kind, ExprKind::Bool(false))) =>
        {
            Some((*name_span, "`System.wait`".to_string()))
        }
        // `SignalListener.next` waits for a signal.
        ExprKind::Call { callee: Callee::System(SystemCall::SignalNext), name_span, .. } | ExprKind::Method { callee: Callee::System(SystemCall::SignalNext), name_span, .. } => {
            Some((*name_span, "`System.signalNext`".to_string()))
        }
        // `DirectoryWatcher.next` waits for a change; asked with `false`, as `nextAsync` asks after
        // its wait, it does not wait.
        ExprKind::Call { callee: Callee::System(SystemCall::WatchNext), name_span, args, .. } | ExprKind::Method { callee: Callee::System(SystemCall::WatchNext), name_span, args, .. }
            if !args.get(1).is_some_and(|block| matches!(block.kind, ExprKind::Bool(false))) =>
        {
            Some((*name_span, "`System.watchNext`".to_string()))
        }
        // `UdpSocket` and `SocketAddress.lookup` wait for the network.
        ExprKind::Call { callee: Callee::System(call @ (SystemCall::UdpSend | SystemCall::UdpReceive | SystemCall::Lookup)), name_span, .. }
        | ExprKind::Method { callee: Callee::System(call @ (SystemCall::UdpSend | SystemCall::UdpReceive | SystemCall::Lookup)), name_span, .. } => {
            let name = match call {
                SystemCall::UdpSend => "udpSend",
                SystemCall::UdpReceive => "udpReceive",
                _ => "lookup",
            };
            Some((*name_span, format!("`System.{name}`")))
        }
        ExprKind::Call { callee: Callee::Io(call), name_span, .. } | ExprKind::Method { callee: Callee::Io(call), name_span, .. } => {
            Some((*name_span, format!("`File.{}`", call.name())))
        }
        // The calls of the file system wait for the disk (1871): `File.delete` and the others a
        // program writes, and those `Directory` and `FileInfo` are built on.
        ExprKind::Call { callee: Callee::System(call), name_span, .. } | ExprKind::Method { callee: Callee::System(call), name_span, .. } if call.on_disk().is_some() => {
            let owner = if call.of_file() { "File" } else { "System" };
            Some((*name_span, format!("`{owner}.{}`", call.on_disk().expect("tested"))))
        }
        // A reader seeks without writing or reading: it only asks the system where the file stands.
        ExprKind::Method { recv, callee: Callee::Stream(StreamCall::Seek), .. } if matches!(recv.ty.strip_borrow(), crate::types::Ty::Reader(_)) => None,
        // Looking at the block of a reader, and giving out of it, do not read; nor does asking
        // whether a stream is a terminal (`isatty`), `Stdin`'s too.
        // Nor does asking where a stream stands, or for one more handle of an open file (2074, 2075).
        ExprKind::Method { callee: Callee::Stream(StreamCall::Buffered | StreamCall::Consume | StreamCall::IsTerminal | StreamCall::Position | StreamCall::OpenReader), .. } => None,
        // A lock tried, and the lock of a reader let go, wait for nothing (1979).
        ExprKind::Method { callee: Callee::Stream(StreamCall::TryLock | StreamCall::TryLockShared), .. } => None,
        ExprKind::Method { recv, callee: Callee::Stream(StreamCall::Unlock), .. } if matches!(recv.ty.strip_borrow(), crate::types::Ty::Reader(_)) => None,
        ExprKind::Method { recv, name, name_span, callee: Callee::Stream(_), .. } => match stream_name(recv) {
            Some("Stdout" | "Stderr") => None,
            Some("Stdin") => Some((*name_span, format!("`Stdin.{name}`"))),
            _ if matches!(recv.ty.strip_borrow(), crate::types::Ty::Reader(true)) => Some((*name_span, format!("`{name}` on the reader of a connection"))),
            _ => Some((*name_span, format!("`{name}` on a file"))),
        },
        // Binding and asking for the port do not wait for the network.
        ExprKind::Call { callee: Callee::Net(NetCall::Connect), name_span, .. } | ExprKind::Method { callee: Callee::Net(NetCall::Connect), name_span, .. } => {
            Some((*name_span, "`TcpStream.connect`".to_string()))
        }
        // A connection at a path is made at once, but may still wait for the listener (1960).
        ExprKind::Call { callee: Callee::Net(NetCall::UnixConnect), name_span, .. } | ExprKind::Method { callee: Callee::Net(NetCall::UnixConnect), name_span, .. } => {
            Some((*name_span, "`UnixStream.connect`".to_string()))
        }
        ExprKind::Method { name, name_span, callee: Callee::Net(NetCall::Accept), .. } => Some((*name_span, format!("`{name}` on a listener"))),
        ExprKind::Method { name, name_span, callee: Callee::Net(NetCall::Receive | NetCall::Send | NetCall::SendPieces), .. } => Some((*name_span, format!("`{name}` on a connection"))),
        ExprKind::Method { name, name_span, callee: Callee::Chan(ChanCall::Send | ChanCall::Receive, _), .. } => Some((*name_span, format!("`{name}` on a channel"))),
        ExprKind::Select { awaited: false, .. } => Some((Span::new(expr.span.start, expr.span.start + "select".len()), "`select`".to_string())),
        _ => None,
    }
}

/// The async call that does what a call of input or output that holds the thread does:
/// `File.readTextAsync(path)` for `File.readText(path)`.
fn async_version(expr: &Expr) -> Option<String> {
    let (written, args) = match &expr.kind {
        ExprKind::Call { callee: Callee::Io(call), args, .. } | ExprKind::Method { callee: Callee::Io(call), args, .. } => (format!("File.{}Async", call.name()), args),
        ExprKind::Call { callee: Callee::System(call), args, .. } | ExprKind::Method { callee: Callee::System(call), args, .. } if call.of_file() => {
            (format!("File.{}Async", call.on_disk().expect("a call of the file system")), args)
        }
        ExprKind::Method { callee: Callee::Stream(StreamCall::Lines), .. } => return None,
        ExprKind::Call { callee: Callee::Net(NetCall::Connect), args, .. } | ExprKind::Method { callee: Callee::Net(NetCall::Connect), args, .. } => ("TcpStream.connectAsync".to_string(), args),
        ExprKind::Call { callee: Callee::Net(NetCall::UnixConnect), args, .. } | ExprKind::Method { callee: Callee::Net(NetCall::UnixConnect), args, .. } => ("UnixStream.connectAsync".to_string(), args),
        ExprKind::Method { recv, name, callee: Callee::Net(NetCall::Accept | NetCall::Receive | NetCall::Send | NetCall::SendPieces), args, .. } => (format!("{}.{name}Async", short_reader(recv)?), args),
        ExprKind::Method { recv, name, callee: Callee::Chan(ChanCall::Send | ChanCall::Receive, _), args, .. } => (format!("{}.{name}Async", short_reader(recv)?), args),
        ExprKind::Method { recv, name, callee: Callee::Stream(_), args, .. } => {
            let reader = match stream_name(recv) {
                Some(name) => name.to_string(),
                None => short_reader(recv)?,
            };
            (format!("{reader}.{name}Async"), args)
        }
        _ => return None,
    };
    let shown: Vec<String> = args.iter().map(written_arg).collect();
    Some(format!("{written}({})", shown.join(", ")))
}

/// The stream as the program names it, when it is a variable: `reader` in `reader.readLine(ref line)`.
fn short_reader(expr: &Expr) -> Option<String> {
    match &expr.kind {
        ExprKind::Var(name) => Some(name.clone()),
        ExprKind::Borrow { expr: inner, .. } | ExprKind::Load(inner) | ExprKind::Unbox(inner) => short_reader(inner),
        _ => None,
    }
}

/// An argument as the hint writes it: a variable, with `ref` in front of one that is changed
/// (one that is only looked at is lent as it is written, choice 3354), anything else as `...`.
fn written_arg(arg: &Expr) -> String {
    match &arg.kind {
        ExprKind::Borrow { expr: inner, mutable } => match &inner.kind {
            ExprKind::Var(name) if *mutable => format!("ref {name}"),
            ExprKind::Var(name) => name.clone(),
            ExprKind::AsSlice(array) if matches!(&array.kind, ExprKind::Var(_)) => match mutable {
                true => format!("ref {}", written_arg(array)),
                false => written_arg(array),
            },
            ExprKind::Str(_) => written_arg(inner),
            _ => "...".to_string(),
        },
        ExprKind::AsSlice(array) => written_arg(array),
        ExprKind::Var(name) => name.clone(),
        ExprKind::Str(text) => format!("{text:?}"),
        _ => "...".to_string(),
    }
}

/// `Stdin`, `Stdout` or `Stderr`, when the expression is one of them.
fn stream_name(expr: &Expr) -> Option<&str> {
    match &expr.kind {
        ExprKind::Var(name) if matches!(name.as_str(), "Stdin" | "Stdout" | "Stderr") => Some(name),
        ExprKind::Borrow { expr: inner, .. } | ExprKind::Load(inner) | ExprKind::Unbox(inner) => stream_name(inner),
        _ => None,
    }
}

/// Refuses an async function that awaits itself, directly or through other async functions.
/// An await of a `read Func<..., async R>` may run any async function lent to one of its kind (choice
/// 3041), whose frame would lie in the frame of the copy that awaits it.
fn awaits_itself(start: &str, scans: &HashMap<&str, Body>, asyncs: &crate::quick::HashSet<&str>, taken: &[(String, usize, Ty, Given)]) -> Res<()> {
    // Breadth first, with the way back to `start` for the message.
    let mut came_from: HashMap<&str, (&str, Span)> = HashMap::default();
    let mut queue: Vec<&str> = vec![start];
    let mut at = 0;
    while at < queue.len() {
        let name = queue[at];
        at += 1;
        let lent = scans[name].values.iter().filter(|(.., given)| *given == Given::Lent).flat_map(|(count, ret, span, _)| {
            taken.iter().filter(move |(_, params, returns, given)| *given == Given::Lent && params == count && returns == ret).map(move |(target, ..)| (target, span))
        });
        for (callee, span) in scans[name].awaits.iter().map(|(callee, span)| (callee, span)).chain(lent) {
            let Some(callee_name) = asyncs.get(callee.as_str()) else {
                continue;
            };
            if callee == start {
                // The chain from `start` to here.
                let mut chain = vec![(name, *span)];
                let mut back = name;
                while back != start {
                    let (from, span) = came_from[back];
                    chain.push((from, span));
                    back = from;
                }
                chain.reverse();
                let (_, first) = chain[0];
                let short = short_name(start);
                let diag = match chain.len() {
                    1 => Diag::error(first, format!("the async function `{short}` awaits itself")),
                    _ => {
                        let names: Vec<String> = chain.iter().map(|(name, _)| format!("`{}`", short_name(name))).collect();
                        let (last_name, last_span) = chain[chain.len() - 1];
                        Diag::error(first, format!("the async function `{short}` awaits itself around: {} awaits `{short}`", names.join(" awaits ")))
                            .related(last_span, format!("`{}` awaits `{short}` here", short_name(last_name)))
                    }
                };
                // A function lent to a `read Func<..., async R>` is awaited in the copy it is lent to;
                // a lambda that starts it as a task gives it a task of its own instead.
                let lent = chain.iter().any(|(name, span)| scans[name].values.iter().any(|(.., at, given)| *given == Given::Lent && at == span));
                return Err(diag.note("an awaited call runs inside the task of its caller, so a task that holds itself would have no end").hint(match lent {
                    true => "lend a lambda that starts the function as a task of its own and awaits the task: `x => { var task = f(x); return await task }`",
                    false => "keep the call's task in a variable, which gives it a task of its own: `var task = f(x)`, then `await task`",
                }));
            }
            let callee = *callee_name;
            if !came_from.contains_key(callee) && callee != start {
                came_from.insert(callee, (name, *span));
                queue.push(callee);
            }
        }
    }
    Ok(())
}

/// A function a call through a value may run, among those whose address is taken and the
/// lambdas: one of as many parameters and the same result, given the way the call is through
/// (`how`): lent to a `read Func<..., async R>` (choice 3039), kept as an async function value (choice 3610), or
/// to a function value that does not wait.
fn value_target(taken: &[(String, usize, Ty, Given)], waits: &HashMap<String, Why>, count: usize, ret: &Ty, how: Given) -> Option<String> {
    taken.iter().find(|(name, params, returns, given)| *params == count && returns == ret && *given == how && waits.contains_key(name)).map(|(name, ..)| name.clone())
}

/// What kind of value a call through a value is through.
fn lent_async(call: &Expr) -> Given {
    match &call.kind {
        ExprKind::Call { callee: Callee::Value { is_async: true, lent: true }, .. } => Given::Lent,
        ExprKind::Call { callee: Callee::Value { is_async: true, lent: false }, .. } | ExprKind::Method { callee: Callee::FieldValue(_, true), .. } => Given::Kept,
        _ => Given::Plain,
    }
}

/// Where `text.into(ref made)` is called on a template lent, which runs its calls.
fn template_into(expr: &Expr) -> Option<Span> {
    match &expr.kind {
        ExprKind::Method { recv, name, name_span, callee: Callee::Plain, .. } if name == "into" && matches!(recv.ty.strip_borrow(), Ty::Template(_)) => Some(*name_span),
        _ => None,
    }
}

/// Records what one expression does: a `wait`, a call, a call through a value, a function
/// whose address is taken.
fn look(expr: &Expr, scan: &mut Body, taken: &mut Vec<(String, usize, Ty, Given)>, finder: &mut Finder) {
    for call in finder.calls(expr) {
        scan.calls.push((call.name.clone(), call.span));
        scan.unwritten.push((call.name, call.span, call.site));
    }
    if scan.holds.is_none() {
        scan.holds = holding(expr);
    }
    scan.calls_c |= calls_c(expr).is_some();
    match &expr.kind {
        ExprKind::Method { callee: Callee::Wait, name_span, .. } => {
            scan.waits = true;
            scan.itself.get_or_insert((*name_span, How::Wait));
        }
        ExprKind::Method { callee: Callee::Chan(ChanCall::Send | ChanCall::Receive, _), name_span, .. } => {
            scan.itself.get_or_insert((*name_span, How::Channel));
        }
        ExprKind::Method { callee: Callee::Atomic { op: AtomicOp::Wait, .. }, name_span, .. } => {
            scan.itself.get_or_insert((*name_span, How::Atomic));
        }
        // The calls of a `select` that is not awaited are those of a channel, seen above.
        ExprKind::Select { awaited: true, .. } => {
            scan.itself.get_or_insert((expr.span, How::Await));
        }
        ExprKind::Await(inner) => {
            scan.itself.get_or_insert((expr.span, How::Await));
            match &inner.kind {
                ExprKind::Call { name, name_span, callee: Callee::Plain, .. } => scan.awaits.push((name.clone(), *name_span)),
                ExprKind::Method { name, name_span, callee: Callee::Method { owner, .. }, .. }
                | ExprKind::Call { name_span, callee: Callee::Static { owner, name }, .. }
                | ExprKind::Method { name_span, callee: Callee::Static { owner, name }, .. } => scan.awaits.push((format!("{owner}.{name}"), *name_span)),
                _ => {}
            }
        }
        ExprKind::Method { name, name_span, callee: Callee::Method { owner, .. }, .. } => scan.calls.push((format!("{owner}.{name}"), *name_span)),
        // A call through an interface may run the method of any type that has it.
        ExprKind::Method { callee: Callee::Interface { .. }, .. } => scan.calls.extend(known_first(expr)),
        // `Directory.list(path)` and `File.info(path)` are written as methods of their type.
        ExprKind::Call { callee: Callee::Static { owner, name }, name_span, .. } | ExprKind::Method { callee: Callee::Static { owner, name }, name_span, .. } => {
            scan.calls.push((format!("{owner}.{name}"), *name_span))
        }
        ExprKind::Call { name, name_span, callee: Callee::Plain, .. } => scan.calls.push((name.clone(), *name_span)),
        ExprKind::Call { args, name_span, callee: Callee::Value { .. } | Callee::FieldValue(..), .. }
        | ExprKind::Method { args, name_span, callee: Callee::FieldValue(..), .. } => scan.values.push((args.len(), expr.ty.clone(), *name_span, lent_async(expr))),
        // `text.into(ref made)` runs the calls of a template lent, as a function value.
        _ if template_into(expr).is_some() => scan.values.push((1, Ty::Void, template_into(expr).expect("tested"), Given::Template)),
        // A method of the items calls the function it is given (choice 3023).
        _ if item_func(expr).is_some() => match item_func(expr).expect("tested") {
            ItemFunc::Named(name, span) => scan.calls.push((name.to_string(), span)),
            ItemFunc::Value(count, ret, span) => scan.values.push((count, ret, span, Given::Plain)),
        },
        // A function lent to a `read Func<..., async R>` is borrowed where it is given; by value, an
        // async function is kept (choice 3604).
        ExprKind::Borrow { expr: inner, .. } if matches!((&inner.kind, &inner.ty), (ExprKind::FuncRef(_), Ty::Func(_, _, true))) => {
            let (ExprKind::FuncRef(name), Ty::Func(params, ret, _)) = (&inner.kind, &inner.ty) else { unreachable!("matched above") };
            taken.push((name.clone(), params.len(), (**ret).clone(), Given::Lent));
            scan.lent_ref = Some(inner.span);
        }
        ExprKind::FuncRef(name) => {
            if let Ty::Func(params, ret, waits) = &expr.ty {
                let given = match waits {
                    false => Given::Plain,
                    true if scan.lent_ref.take() == Some(expr.span) => return,
                    true => Given::Kept,
                };
                taken.push((name.clone(), params.len(), (**ret).clone(), given));
            }
        }
        _ => {}
    }
}

/// Refuses a condition of `lock ... when` that reads what may change while no `lock` block on
/// the value ends: a task that waits for it would not be woken. What it reads itself counts,
/// and what the language's own functions it calls read (`outside`); the functions of the
/// program it calls are not looked into.
fn whens_in(block: &Block, outside: &HashMap<&str, &'static str>) -> Res<()> {
    let mut error: Option<(Span, String)> = None;
    walk_block(block, &mut |_| {}, &mut |stmt| {
        let StmtKind::Lock { when: Some(cond), .. } = &stmt.kind else { return };
        walk_expr(
            cond,
            &mut |expr| {
                // The first written, of the first condition.
                let found = unwoken_here(expr).map(|(span, what)| (span, what.to_string())).or_else(|| {
                    let (name, span) = reached_by(expr)?;
                    let what = outside.get(name.as_str())?;
                    Some((span, format!("calls `{}`, which {what}", shown_std(&name))))
                });
                if let Some((span, what)) = found {
                    if error.as_ref().is_none_or(|(first, _)| span.start < first.start) {
                        error = Some((span, what));
                    }
                }
            },
            &mut |_| {},
        );
    });
    match error {
        Some((span, what)) => Err(Diag::error(span, format!("the condition of `when` {what}, and a task waiting for it is woken only when a `lock` block on the same value ends"))
            .note("a change outside the locked value would not wake it, and it would wait for ever")
            .hint("keep what the condition looks at inside the locked value, and change it in a `lock` block")),
        None => Ok(()),
    }
}

/// What an expression does by itself that may change while no `lock` block ends: it reads an
/// `atomic`, the clock or random bytes of the system, or reads or writes outside the program.
fn unwoken_here(expr: &Expr) -> Option<(Span, &'static str)> {
    if holds_atomic(&expr.ty) {
        return Some((expr.span, "reads an `atomic`"));
    }
    let (ExprKind::Call { callee, name, name_span, .. } | ExprKind::Method { callee, name, name_span, .. }) = &expr.kind else { return None };
    match callee {
        Callee::Clock(_) => Some((*name_span, "reads the clock")),
        Callee::Entropy => Some((*name_span, "draws random bytes of the system")),
        Callee::Io(_) | Callee::IoAsync(_) | Callee::Stream(_) | Callee::StreamAsync(_) | Callee::Net(_) | Callee::NetAsync(_) | Callee::System(_) | Callee::SystemAsync(_) => {
            Some((*name_span, "reads or writes outside the program"))
        }
        Callee::Plain if matches!(expr.kind, ExprKind::Call { .. }) && (name == "print" || name == "printError") => Some((*name_span, "writes out")),
        _ => None,
    }
}

/// Whether a value of this type is an `atomic` or reaches one as it is: `atomic int`, `shared
/// atomic int`, `weak atomic int`, `shared atomic int?`, behind a borrow or not.
fn holds_atomic(ty: &Ty) -> bool {
    match ty.strip_borrow() {
        Ty::Atomic(_) => true,
        Ty::Shared(inner, _) | Ty::Weak(inner, _) | Ty::Nullable(inner) => holds_atomic(inner),
        _ => false,
    }
}

/// The function a call reaches, by the name `bodies` gives it, and where its name is written.
fn reached_by(expr: &Expr) -> Option<(String, Span)> {
    match &expr.kind {
        ExprKind::Method { name, name_span, callee: Callee::Method { owner, .. }, .. }
        | ExprKind::Call { name_span, callee: Callee::Static { owner, name }, .. }
        | ExprKind::Method { name_span, callee: Callee::Static { owner, name }, .. } => Some((format!("{owner}.{name}"), *name_span)),
        ExprKind::Call { name, name_span, callee: Callee::Plain, .. } => Some((name.clone(), *name_span)),
        _ => None,
    }
}

/// A function of the language's own module as a program writes it: `Instant.now`.
fn shown_std(name: &str) -> String {
    match name.rsplit_once('.') {
        // What does a method of a contract for a stream of the language is named as the
        // method of the stream (choice 2944).
        Some((owner, method)) => match Ty::of_contracts(owner) {
            Some(stream) => format!("{stream}.{method}"),
            None => format!("{}.{method}", short_name(owner)),
        },
        None => name.to_string(),
    }
}

/// Where the expression calls C, if it does: a function of C, or one through a `CFunc`.
fn calls_c(expr: &Expr) -> Option<Span> {
    match &expr.kind {
        ExprKind::Call { name_span, callee: Callee::Extern | Callee::Variadic(_) | Callee::CValue(_), .. } | ExprKind::Method { name_span, callee: Callee::CFieldValue(..), .. } => Some(*name_span),
        _ => None,
    }
}

thread_local! {
    /// Whether the walk sees only the branch of this system of an `if` on the operating system
    /// (see `walk_here`).
    static HERE_ONLY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Walks a statement as `walk_stmt` does, but of an `if` on the operating system
/// (`OperatingSystem.isWindows()`) only the branch of the system the program is built for: what
/// is built from it, as the C of compiled code is, may call only what this system has. The
/// checker walks both.
pub(crate) fn walk_here<'a>(stmt: &'a Stmt, each: &mut dyn FnMut(&'a Expr)) {
    let before = HERE_ONLY.with(|here| here.replace(true));
    walk_stmt(stmt, each, &mut |_| {});
    HERE_ONLY.with(|here| here.set(before));
}

/// Walks a block: `each` sees every expression, `lock` every `lock` statement.
/// Each statement of a block and of every block inside it: those of the statements, of the
/// arms of a `match` or a `select`, and of the lambdas.
pub(crate) fn each_stmt<'a>(block: &'a Block, f: &mut dyn FnMut(&'a Stmt)) {
    let mut blocks: Vec<&'a Block> = vec![block];
    walk_block(
        block,
        &mut |expr| match &expr.kind {
            ExprKind::Match { arms, .. } => blocks.extend(arms.iter().map(|arm| &arm.body)),
            ExprKind::Select { arms, .. } => blocks.extend(arms.iter().map(|arm| &arm.body)),
            ExprKind::Lambda(lambda) | ExprKind::LentTemplate { lambda, .. } => blocks.push(&lambda.body),
            _ => {}
        },
        &mut |_| {},
    );
    for block in blocks {
        each_stmt_here(block, f);
    }
}

/// The statements of a block and of the blocks of its statements, not those of its expressions.
fn each_stmt_here<'a>(block: &'a Block, f: &mut dyn FnMut(&'a Stmt)) {
    for stmt in block {
        f(stmt);
        match &stmt.kind {
            StmtKind::If { then, els, .. } => {
                each_stmt_here(then, f);
                if let Some(els) = els {
                    each_stmt_here(els, f);
                }
            }
            StmtKind::While { body, .. } | StmtKind::For { body, .. } | StmtKind::ForEach { body, .. } | StmtKind::As { body, .. } | StmtKind::Unsafe(body) => each_stmt_here(body, f),
            StmtKind::Lock { body, cancelled, .. } => {
                each_stmt_here(body, f);
                if let Some(cancelled) = cancelled {
                    each_stmt_here(cancelled, f);
                }
            }
            _ => {}
        }
    }
}

/// Whether a body waits: an `await`, an `await select`, an `await lock` or an `await for` in it.
pub(crate) fn block_waits(block: &Block) -> bool {
    let mut waits = false;
    walk_block(block, &mut |expr| waits |= matches!(expr.kind, ExprKind::Await(_) | ExprKind::Select { awaited: true, .. }), &mut |_| {});
    each_stmt(block, &mut |stmt| waits |= matches!(stmt.kind, StmtKind::Lock { awaited: true, .. } | StmtKind::ForEach { awaited: true, .. }));
    waits
}

pub(crate) fn walk_block<'a>(block: &'a Block, each: &mut dyn FnMut(&'a Expr), lock: &mut dyn FnMut(&'a Stmt)) {
    for stmt in block {
        walk_stmt(stmt, each, lock);
    }
}

pub(crate) fn walk_stmt<'a>(stmt: &'a Stmt, each: &mut dyn FnMut(&'a Expr), lock: &mut dyn FnMut(&'a Stmt)) {
    match &stmt.kind {
        StmtKind::Let { init, .. } => walk_expr(init, each, lock),
        StmtKind::Assign { target, value, .. } => {
            walk_expr(target, each, lock);
            walk_expr(value, each, lock);
        }
        StmtKind::If { cond: Expr { kind: ExprKind::Call { callee: Callee::Os(os), .. } | ExprKind::Method { callee: Callee::Os(os), .. }, .. }, then, els, .. }
            if HERE_ONLY.with(|here| here.get()) =>
        {
            let taken = match os.here() {
                true => Some(then),
                false => els.as_ref(),
            };
            if let Some(taken) = taken {
                walk_block(taken, each, lock);
            }
        }
        StmtKind::If { cond, then, els, .. } => {
            walk_expr(cond, each, lock);
            walk_block(then, each, lock);
            if let Some(els) = els {
                walk_block(els, each, lock);
            }
        }
        StmtKind::While { cond, body, .. } => {
            walk_expr(cond, each, lock);
            walk_block(body, each, lock);
        }
        StmtKind::For { from, to, body, .. } => {
            walk_expr(from, each, lock);
            walk_expr(to, each, lock);
            walk_block(body, each, lock);
        }
        StmtKind::ForEach { iter, body, .. } => {
            walk_expr(iter, each, lock);
            walk_block(body, each, lock);
        }
        StmtKind::As { value, body, .. } => {
            walk_expr(value, each, lock);
            walk_block(body, each, lock);
        }
        StmtKind::Lock { items, when, body, token, cancelled, .. } => {
            lock(stmt);
            if let Some(token) = token {
                walk_expr(token, each, lock);
            }
            for item in items {
                walk_expr(&item.value, each, lock);
            }
            if let Some(when) = when {
                walk_expr(when, each, lock);
            }
            walk_block(body, each, lock);
            if let Some(cancelled) = cancelled {
                walk_block(cancelled, each, lock);
            }
        }
        StmtKind::Unsafe(body) => walk_block(body, each, lock),
        StmtKind::Return(value) => {
            if let Some(value) = value {
                walk_expr(value, each, lock);
            }
        }
        StmtKind::Break(_) | StmtKind::Continue(_) | StmtKind::Const { .. } | StmtKind::Static { .. } => {}
        StmtKind::Expr(value) | StmtKind::Discard(value) | StmtKind::Yield(value) => walk_expr(value, each, lock),
    }
}

pub(crate) fn walk_expr<'a>(expr: &'a Expr, each: &mut dyn FnMut(&'a Expr), lock: &mut dyn FnMut(&'a Stmt)) {
    each(expr);
    if let ExprKind::Match { arms, .. } = &expr.kind {
        for arm in arms {
            walk_block(&arm.body, each, lock);
        }
    }
    if let ExprKind::Select { arms, .. } = &expr.kind {
        for arm in arms {
            walk_block(&arm.body, each, lock);
        }
    }
    if let ExprKind::Lambda(lambda) | ExprKind::LentTemplate { lambda, .. } = &expr.kind {
        walk_block(&lambda.body, each, lock);
    }
    children(expr, &mut |child| walk_expr(child, each, lock));
}

/// Finds every `lock` block in a body and refuses what waits inside it.
fn locks_in(
    block: &Block,
    waits: &HashMap<String, Why>,
    let_go: &HashMap<(usize, usize), &LetGo>,
    taken: &[(String, usize, Ty, Given)],
    exports: &[String],
    finder: &mut Finder,
) -> Res<()> {
    let mut error = None;
    each_lock(block, &mut |stmt| {
        let StmtKind::Lock { when, body, .. } = &stmt.kind else { unreachable!("a `lock` statement") };
        if error.is_none() {
            // The condition of `when` is computed under the locks, as the block runs.
            if let Some(when) = when {
                let cond = vec![Stmt { kind: StmtKind::Expr((**when).clone()), span: when.span }];
                // The condition cannot be moved before or after the block: no hint says so.
                error = inside(&cond, waits, let_go, taken, exports, finder).err().map(|mut diag| {
                    if diag.hint.as_deref().is_some_and(|hint| hint.ends_with("before the block or after it")) {
                        diag.hint = None;
                    }
                    diag
                });
            }
        }
        if error.is_none() {
            error = inside(body, waits, let_go, taken, exports, finder).err();
        }
    });
    error.map_or(Ok(()), Err)
}

/// Calls `each` with every outermost `lock` statement in `block`.
fn each_lock<'a>(block: &'a Block, each: &mut dyn FnMut(&'a Stmt)) {
    for stmt in block {
        match &stmt.kind {
            StmtKind::Lock { cancelled, .. } => {
                each(stmt);
                // The `cancelled` block runs without the locks: a `lock` in it is outermost.
                if let Some(cancelled) = cancelled {
                    each_lock(cancelled, each);
                }
            }
            StmtKind::If { then, els, .. } => {
                each_lock(then, each);
                if let Some(els) = els {
                    each_lock(els, each);
                }
            }
            StmtKind::While { body, .. } | StmtKind::For { body, .. } | StmtKind::ForEach { body, .. } | StmtKind::As { body, .. } | StmtKind::Unsafe(body) => each_lock(body, each),
            _ => {}
        }
        // A `match` arm is a block too.
        let mut arms: Vec<&'a Block> = Vec::new();
        stmt_arms(stmt, &mut arms);
        for arm in arms {
            each_lock(arm, each);
        }
    }
}

/// The blocks of the `match` arms anywhere in the expressions of a statement.
fn stmt_arms<'a>(stmt: &'a Stmt, arms: &mut Vec<&'a Block>) {
    let mut exprs: Vec<&'a Expr> = Vec::new();
    match &stmt.kind {
        StmtKind::Let { init, .. } => exprs.push(init),
        StmtKind::Assign { target, value, .. } => exprs.extend([target, value]),
        StmtKind::If { cond, .. } | StmtKind::While { cond, .. } => exprs.push(cond),
        StmtKind::For { from, to, .. } => exprs.extend([from, to]),
        StmtKind::ForEach { iter, .. } => exprs.push(iter),
        StmtKind::As { value, .. } | StmtKind::Return(Some(value)) | StmtKind::Expr(value) | StmtKind::Discard(value) => exprs.push(value),
        _ => {}
    }
    for expr in exprs {
        arms_in(expr, arms);
    }
}

fn arms_in<'a>(expr: &'a Expr, arms: &mut Vec<&'a Block>) {
    if let ExprKind::Match { arms: found, .. } = &expr.kind {
        arms.extend(found.iter().map(|arm| &arm.body));
    }
    if let ExprKind::Select { arms: found, .. } = &expr.kind {
        arms.extend(found.iter().map(|arm| &arm.body));
    }
    children(expr, &mut |child| arms_in(child, arms));
}

/// What waits inside the body of one `lock` block, as an error.
fn inside(
    body: &Block,
    waits: &HashMap<String, Why>,
    let_go: &HashMap<(usize, usize), &LetGo>,
    taken: &[(String, usize, Ty, Given)],
    exports: &[String],
    finder: &mut Finder,
) -> Res<()> {
    let mut error: Option<Diag> = None;
    let mut nested = None;
    finder.begin();
    walk_block(
        body,
        &mut |expr| {
            // What the language calls without a call written: `==` calls `equals`.
            let unwritten = finder.calls(expr);
            if error.is_some() {
                return;
            }
            if let Some(call) = unwritten.iter().find(|call| waits.contains_key(&call.name)) {
                let diag = Diag::error(call.span, format!("{} `{}`, which waits, and a `lock` block does not wait", call.site.calls(), shown_std(&call.name)));
                let hint = match call.site {
                    Site::Ends => "let the value end before the block or after it",
                    _ => "do it before the block or after it",
                };
                error = Some(explained(diag, &call.name, waits).note(NO_WAIT).hint(hint));
                return;
            }
            // The way out waits for what it lets go before the lock is given back (choice 4355).
            if let Some(LetGo { at, word, locked: Some(what), .. }) = let_go.get(&(expr.span.start, expr.span.end)) {
                let diag = Diag::error(*at, format!("this `{word}` waits for {what}, which it lets go, and a `lock` block does not wait"));
                error = Some(diag.note(NO_WAIT).hint(LEAVE_FIRST));
                return;
            }
            error = match &expr.kind {
                ExprKind::Method { callee: Callee::Wait, name_span, .. } => Some(
                    Diag::error(*name_span, "a `lock` block does not wait for a task")
                        .note(NO_WAIT)
                        .hint("wait for the task before the block or after it"),
                ),
                ExprKind::Await(_) => Some(
                    Diag::error(expr.span, "a `lock` block does not await a task")
                        .note(NO_WAIT)
                        .hint("await the task before the block or after it"),
                ),
                ExprKind::Select { awaited, .. } => {
                    let word = if *awaited { "await select" } else { "select" };
                    Some(
                        Diag::error(Span::new(expr.span.start, expr.span.start + word.len()), format!("`{word}` waits on channels, and a `lock` block does not wait"))
                            .note(NO_WAIT)
                            .hint("wait on the channels before the block or after it"),
                    )
                }
                ExprKind::Method { name, name_span, callee: Callee::Chan(ChanCall::Send | ChanCall::Receive, _), .. } => Some(
                    Diag::error(*name_span, format!("`{name}` waits on a channel, and a `lock` block does not wait"))
                        .note(NO_WAIT)
                        .hint(format!("{name} before the block or after it")),
                ),
                ExprKind::Method { name_span, callee: Callee::Atomic { op: AtomicOp::Wait, .. }, .. } => Some(
                    Diag::error(*name_span, "`wait` sleeps until an atomic value changes, and a `lock` block does not wait")
                        .note(NO_WAIT)
                        .hint("wait before the block or after it; `lock ... when` waits for a condition of the locked value"),
                ),
                ExprKind::Method { name, name_span, callee: Callee::Method { owner, .. }, .. }
                | ExprKind::Call { callee: Callee::Static { owner, name }, name_span, .. }
                | ExprKind::Method { callee: Callee::Static { owner, name }, name_span, .. } => called(&format!("{owner}.{name}"), *name_span, waits),
                ExprKind::Call { name, name_span, callee: Callee::Plain, .. } => called(name, *name_span, waits),
                // A method of the items calls the function it is given (choice 3023).
                _ if item_func(expr).is_some() => match item_func(expr).expect("tested") {
                    ItemFunc::Named(name, span) => called(name, span, waits),
                    ItemFunc::Value(count, ret, span) => value_target(taken, waits, count, &ret, Given::Plain).map(|target| {
                        let diag = Diag::error(span, format!("this function value could be {}, which waits, and a `lock` block does not wait", could_be(&target)));
                        explained(diag, &target, waits).note(NO_WAIT).hint("call it before the block or after it")
                    }),
                },
                // A call through an interface may run the method of any type that has it.
                ExprKind::Method { name_span, callee: Callee::Interface { interface, .. }, .. } => known_first(expr).into_iter().find(|(target, _)| waits.contains_key(target)).map(|(target, _)| {
                    // `Slow.step`: the type says which of the methods of that name it is.
                    let method = target.rsplit_once('.').map_or(target.clone(), |(owner, method)| format!("{}.{method}", short_name(owner)));
                    let diag = Diag::error(*name_span, format!("this call through `{}` could run `{method}`, which waits, and a `lock` block does not wait", short_name(interface)));
                    explained(diag, &target, waits).note(NO_WAIT).hint("call it before the block or after it")
                }),
                ExprKind::Call { args, name_span, callee: Callee::Value { .. } | Callee::FieldValue(..), .. }
                | ExprKind::Method { args, name_span, callee: Callee::FieldValue(..), .. } => value_target(taken, waits, args.len(), &expr.ty, lent_async(expr)).map(|target| {
                    let diag = Diag::error(*name_span, format!("this function value could be {}, which waits, and a `lock` block does not wait", could_be(&target)));
                    explained(diag, &target, waits).note(NO_WAIT).hint("call it before the block or after it")
                }),
                _ if template_into(expr).is_some() => value_target(taken, waits, 1, &Ty::Void, Given::Template).map(|target| {
                    let diag = Diag::error(template_into(expr).expect("tested"), format!("`into` could run {}, which waits, and a `lock` block does not wait", could_be(&target)));
                    explained(diag, &target, waits).note(NO_WAIT).hint("make it before the block or after it")
                }),
                _ if calls_c(expr).is_some() => exports.iter().find(|export| waits.contains_key(*export)).map(|target| {
                    let diag = Diag::error(calls_c(expr).expect("tested"), format!("this call of C may call `{}` back, which waits, and a `lock` block does not wait", short_name(target)));
                    explained(diag, target, waits).note(NO_WAIT).hint("call it before the block or after it")
                }),
                _ => None,
            };
        },
        &mut |stmt| {
            nested.get_or_insert(stmt.span);
        },
    );
    // `await for` awaits the function at each item (choice 3044), whether or not it waits.
    let mut awaited_for = None;
    each_stmt(body, &mut |stmt| {
        if let StmtKind::ForEach { awaited: true, iter, .. } = &stmt.kind {
            awaited_for.get_or_insert(iter.span);
        }
    });
    if let Some(span) = awaited_for.filter(|span| error.as_ref().is_none_or(|diag| span.start <= diag.span.start)) {
        return Err(Diag::error(span, "`await for` awaits the function for each item, and a `lock` block does not wait")
            .note(NO_WAIT)
            .hint("go over the items before the block or after it"));
    }
    if let Some(diag) = error {
        return Err(diag);
    }
    if let Some(span) = first_channel_loop(body) {
        return Err(Diag::error(span, "a `for` over a channel waits for each item, and a `lock` block does not wait")
            .note(NO_WAIT)
            .hint("go over the channel before the block or after it"));
    }
    if let Some(span) = nested {
        return Err(Diag::error(span, "a `lock` block does not take another lock")
            .note(NO_WAIT)
            .hint("lock both in one block, which takes them in a fixed order: `lock a as x, b as y { ... }`"));
    }
    Ok(())
}

/// The error for the function that gives the value of a static, when it waits.
fn static_waits(decl: &StaticDecl, scan: &Body, waits: &HashMap<String, Why>, taken: &[(String, usize, Ty, Given)], exports: &[String]) -> Res<()> {
    let Some(why) = waits.get(&decl.init) else { return Ok(()) };
    let name = decl.local.clone().unwrap_or_else(|| short_name(&decl.name).to_string());
    let diag = match why {
        Why::Itself(span, how) => {
            let what = match how {
                How::Lock => "takes a lock",
                How::Wait => "waits for a task",
                How::Await => "awaits a task",
                How::Channel => "waits on a channel",
                How::Atomic => "waits on an atomic value",
            };
            Diag::error(*span, format!("the value of the static `{name}` is found where it is first used, and this {what}"))
        }
        Why::Calls(callee) => {
            let span = scan.calls.iter().find(|(called, _)| called == callee).map_or(decl.name_span, |(_, span)| *span);
            // `==` calls `equals` without a call written.
            let diag = match scan.unwritten.iter().find(|(called, at, _)| called == callee && *at == span) {
                Some((_, _, site)) => Diag::error(span, format!("the value of the static `{name}` is found where it is first used, and {} `{}`, which waits", site.calls(), shown_std(callee))),
                None => Diag::error(span, format!("the value of the static `{name}` is found where it is first used, and `{}` waits", short_name(callee))),
            };
            explained(diag, callee, waits)
        }
        Why::CallsValue(target) => {
            let span = scan.values.iter().find(|(count, ret, _, lent)| value_target(taken, waits, *count, ret, *lent).is_some()).map(|(_, _, span, _)| *span);
            let span = span.unwrap_or(decl.name_span);
            let what = match scan.calls_c && exports.contains(target) {
                true => "this call of C may call",
                false => "this function value could be",
            };
            explained(Diag::error(span, format!("the value of the static `{name}` is found where it is first used, and {what} {}, which waits", could_be(target))), target, waits)
        }
        // In a lambda written in the value: only a function leaves with an error.
        Why::LetsGo(LetGo { at, word, what, .. }) => {
            Diag::error(*at, format!("the value of the static `{name}` is found where it is first used, and this `{word}` waits for {what}, which it lets go"))
        }
        Why::Holds(..) => unreachable!("what holds the thread is found apart"),
    };
    Err(diag.note("a task that finds the value of a static never waits, so every task that reads the static meanwhile goes on"))
}

/// What a `lock` block that does not wait gives (choice 3159): a read or a write in it may still
/// wait for its other end, which is not a lock, a task or a channel (choice 3156).
const NO_WAIT: &str = "a task that holds a lock waits for no other lock, task or channel, so locks, tasks and channels cannot deadlock one another";

/// The error for a call, inside a `lock` block, of a function that waits.
fn called(name: &str, span: Span, waits: &HashMap<String, Why>) -> Option<Diag> {
    waits.get(name)?;
    let diag = Diag::error(span, format!("`{}` waits, and a `lock` block does not wait", short_name(name)));
    Some(explained(diag, name, waits).note(NO_WAIT).hint(format!("call `{}` before the block or after it", short_name(name))))
}

/// Shows where the function named `name` waits, following its calls to the `lock` or the
/// `wait` that makes it wait.
fn explained(diag: Diag, name: &str, waits: &HashMap<String, Why>) -> Diag {
    let mut chain = vec![shown(name)];
    let mut at = name.to_string();
    for _ in 0..waits.len() {
        // What a function of the language's own module does inside is not shown: the message
        // says what it does, at the call the program wrote.
        if in_std(&at) {
            let what = match inner_hold(&at, waits).as_deref() {
                Some("`System.run`" | "`System.wait`") => "waits for another program to end".to_string(),
                Some("`System.udpSend`" | "`System.udpReceive`") => "waits for the network".to_string(),
                Some("`System.lookup`") => "waits for a name to be looked up".to_string(),
                Some("`System.signalNext`") => "waits for a signal".to_string(),
                Some("`System.watchNext`") => "waits for a change in the folder".to_string(),
                Some(what) if what.starts_with("`System.") && DISK.iter().any(|call| what == format!("`System.{call}`")) => "waits for the disk".to_string(),
                Some(what) => format!("does {what}"),
                None => "waits".to_string(),
            };
            let path = match chain.len() {
                1 => format!("{} {what}", quoted(&chain[0])),
                _ => format!("{}, which {what}", chain.iter().map(|name| quoted(name)).collect::<Vec<_>>().join(" calls ")),
            };
            return diag.note(path);
        }
        match &waits[&at] {
            Why::Holds(span, what) => {
                let path = match chain.len() {
                    1 => format!("{} does {what} here", quoted(&chain[0])),
                    _ => format!("{}, which does {what} here", chain.iter().map(|name| quoted(name)).collect::<Vec<_>>().join(" calls ")),
                };
                return diag.related(*span, path);
            }
            Why::LetsGo(LetGo { at, word, what, .. }) => {
                let path = match chain.len() {
                    1 => format!("{} waits here for {what}, which this `{word}` lets go", quoted(&chain[0])),
                    _ => format!("{}, which waits here for {what}, which this `{word}` lets go", chain.iter().map(|name| quoted(name)).collect::<Vec<_>>().join(" calls ")),
                };
                return diag.related(*at, path);
            }
            Why::Itself(span, how) => {
                let what = match how {
                    How::Lock => "takes a lock",
                    How::Wait => "waits for a task",
                    How::Await => "awaits a task",
                    How::Channel => "waits on a channel",
                    How::Atomic => "waits on an atomic value",
                };
                let path = match chain.len() {
                    1 => format!("{} {what} here", quoted(&chain[0])),
                    _ => format!("{}, which {what} here", chain.iter().map(|name| quoted(name)).collect::<Vec<_>>().join(" calls ")),
                };
                return diag.related(*span, path);
            }
            Why::Calls(callee) | Why::CallsValue(callee) => {
                chain.push(shown(callee));
                at = callee.clone();
            }
        }
    }
    diag
}
