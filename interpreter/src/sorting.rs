//! The sort of the interpreter: `src/runtime/sort.c` step for step, so that `compare` is called for
//! the same items one after another as in compiled code (choice 1337). A `compare` that prints,
//! counts or panics does so at the same place in both, and one that puts its values in no one order
//! leaves the same items in the same places. What the sort is and why is told at `SORT_RUNTIME` in
//! `emit_c.rs`; a change here is made there too, and the other way round.
//!
//! Compiled code has a way of its own for numbers and for items that are `alike` (`sg_sort_numbers`,
//! `sg_sort_here`): those have a `compare` that does nothing a program sees, and equal items that
//! cannot be told apart, so that this sort leaves the same list.

/// As many items as this are put in order by insertion alone.
const FEW: usize = 20;
/// As many as this the quicksort leaves to `small`.
const SMALL: usize = 32;

/// The two parts of `from`, each in order, merged from the front alone.
fn merge_again<T: Clone, E>(from: &[T], middle: usize, less: &mut impl FnMut(&T, &T) -> Result<bool, E>) -> Result<Vec<T>, E> {
    let (mut i, mut j) = (0, middle);
    let mut to = Vec::with_capacity(from.len());
    for _ in 0..from.len() {
        if i == middle || (j < from.len() && less(&from[j], &from[i])?) {
            to.push(from[j].clone());
            j += 1;
        } else {
            to.push(from[i].clone());
            i += 1;
        }
    }
    Ok(to)
}

/// The two halves of `from`, each in order, merged from both ends at once.
fn merge_half<T: Clone, E>(from: &[T], less: &mut impl FnMut(&T, &T) -> Result<bool, E>) -> Result<Vec<T>, E> {
    let half = from.len() / 2;
    // The ends are one past the last item of each half not taken yet.
    let (mut left, mut right, mut left_end, mut right_end) = (0, half, half, from.len());
    let (mut to, mut back) = (Vec::with_capacity(from.len()), Vec::with_capacity(half));
    for _ in 0..half {
        if less(&from[right], &from[left])? {
            to.push(from[right].clone());
            right += 1;
        } else {
            to.push(from[left].clone());
            left += 1;
        }
        if less(&from[right_end - 1], &from[left_end - 1])? {
            left_end -= 1;
            back.push(from[left_end].clone());
        } else {
            right_end -= 1;
            back.push(from[right_end].clone());
        }
    }
    if from.len() % 2 == 1 {
        let at = if left < left_end { &mut left } else { &mut right };
        to.push(from[*at].clone());
        *at += 1;
    }
    if left != left_end || right != right_end {
        return merge_again(from, half, less);
    }
    to.extend(back.into_iter().rev());
    Ok(to)
}

/// The first four items of `from` in order.
fn four<T: Clone, E>(from: &[T], less: &mut impl FnMut(&T, &T) -> Result<bool, E>) -> Result<[T; 4], E> {
    let (mut a, mut b, mut c, mut d) = (0, 1, 2, 3);
    if less(&from[1], &from[0])? {
        (a, b) = (b, a);
    }
    if less(&from[3], &from[2])? {
        (c, d) = (d, c);
    }
    let (c3, c4) = (less(&from[c], &from[a])?, less(&from[d], &from[b])?);
    let (least, most) = (if c3 { c } else { a }, if c4 { b } else { d });
    let mut x = match (c3, c4) {
        (true, _) => a,
        (false, true) => c,
        (false, false) => b,
    };
    let mut y = match (c4, c3) {
        (true, _) => d,
        (false, true) => b,
        (false, false) => c,
    };
    if less(&from[y], &from[x])? {
        (x, y) = (y, x);
    }
    Ok([least, x, y, most].map(|at| from[at].clone()))
}

/// The first `to.len()` items of `from` are in `to`, in order; the others are put in their places.
fn insert<T: Clone, E>(from: &[T], to: &mut Vec<T>, less: &mut impl FnMut(&T, &T) -> Result<bool, E>) -> Result<(), E> {
    for item in &from[to.len()..] {
        let mut place = to.len();
        while place > 0 && less(item, &to[place - 1])? {
            place -= 1;
        }
        to.insert(place, item.clone());
    }
    Ok(())
}

/// At most `SMALL` items: each half put in order, and the halves merged.
fn small<T: Clone, E>(items: &mut [T], less: &mut impl FnMut(&T, &T) -> Result<bool, E>) -> Result<(), E> {
    if items.len() < 2 {
        return Ok(());
    }
    let (left, right) = items.split_at(items.len() / 2);
    let mut halves = Vec::with_capacity(items.len());
    for half in [left, right] {
        let mut to = match items.len() {
            16.. => {
                let mut fours = four(half, less)?.to_vec();
                fours.extend(four(&half[4..], less)?);
                merge_half(&fours, less)?
            }
            8.. => four(half, less)?.to_vec(),
            _ => vec![half[0].clone()],
        };
        insert(half, &mut to, less)?;
        halves.append(&mut to);
    }
    let merged = merge_half(&halves, less)?;
    items.clone_from_slice(&merged);
    Ok(())
}

/// The place of the item in the middle of three, or of three such.
fn pivot<T, E>(items: &[T], less: &mut impl FnMut(&T, &T) -> Result<bool, E>) -> Result<usize, E> {
    let eighth = items.len() / 8;
    let mut found = [0, eighth * 4, eighth * 7, 0];
    let near = eighth / 8;
    for round in if items.len() < 128 { 3 } else { 0 }..4 {
        let (a, b, c) = if round < 3 { (found[round], found[round] + near * 4, found[round] + near * 7) } else { (found[0], found[1], found[2]) };
        let (x, y) = (less(&items[a], &items[b])?, less(&items[a], &items[c])?);
        found[round] = match x == y {
            true if less(&items[b], &items[c])? != x => c,
            true => b,
            false => a,
        };
    }
    Ok(found[3])
}

/// Parts the items into those before the pivot (with `equal`, those not after it) and the others,
/// each in the order they had, and gives how many the first are.
fn split<T: Clone, E>(items: &mut [T], pivot: &T, equal: bool, less: &mut impl FnMut(&T, &T) -> Result<bool, E>) -> Result<usize, E> {
    let (mut first, mut others) = (Vec::with_capacity(items.len()), Vec::new());
    for item in items.iter() {
        let before = if equal { !less(pivot, item)? } else { less(item, pivot)? };
        if before { &mut first } else { &mut others }.push(item.clone());
    }
    let count = first.len();
    first.append(&mut others);
    items.clone_from_slice(&first);
    Ok(count)
}

/// Items a quicksort does not come to an end with soon enough: a merge sort from single items up.
fn slow<T: Clone, E>(items: &mut [T], less: &mut impl FnMut(&T, &T) -> Result<bool, E>) -> Result<(), E> {
    let mut width = 1;
    while width < items.len() {
        let mut merged = Vec::with_capacity(items.len());
        for part in items.chunks(2 * width) {
            merged.append(&mut merge_again(part, width.min(part.len()), less)?);
        }
        items.clone_from_slice(&merged);
        width *= 2;
    }
    Ok(())
}

fn quick<T: Clone, E>(items: &mut [T], limit: u32, less: &mut impl FnMut(&T, &T) -> Result<bool, E>) -> Result<(), E> {
    // A part: its start, its count, the splits left to it, and the pivot before it.
    let mut parts: Vec<(usize, usize, u32, Option<T>)> = vec![(0, items.len(), limit, None)];
    while let Some((start, count, limit, above)) = parts.pop() {
        let part = &mut items[start..start + count];
        if count <= SMALL {
            small(part, less)?;
            continue;
        }
        if limit == 0 {
            slow(part, less)?;
            continue;
        }
        let limit = limit - 1;
        let pivot = part[pivot(part, less)?].clone();
        let mut first = 0;
        if match &above {
            Some(above) => less(above, &pivot)?,
            None => true,
        } {
            first = split(part, &pivot, false, less)?;
        }
        if first == 0 {
            first = split(part, &pivot, true, less)?;
            parts.push((start + first, count - first, limit, None));
            continue;
        }
        parts.push((start, first, limit, above));
        parts.push((start + first, count - first, limit, Some(pivot)));
    }
    Ok(())
}

/// The items in order; equal items keep the order they had. `less` says whether its first item goes
/// before its second; its first error ends the sort.
pub fn sorted<T: Clone, E>(mut items: Vec<T>, less: &mut impl FnMut(&T, &T) -> Result<bool, E>) -> Result<Vec<T>, E> {
    let count = items.len();
    if count < 2 {
        return Ok(items);
    }
    if count <= FEW {
        let mut to = vec![items[0].clone()];
        insert(&items, &mut to, less)?;
        return Ok(to);
    }
    // A run shorter than `least` is not kept: the square root of the count, about.
    let bits = usize::BITS - count.leading_zeros();
    let root = 1 << (bits / 2);
    let mut least = match count {
        4097.. => (root + count / root) / 2,
        128.. => 64,
        _ => count - count / 2,
    };
    // Most of the list is in order where 32 items from all over it are, but for a few.
    if count > 4096 {
        let step = (count / 32 - 1) | 1;
        let mut ordered = 0;
        for at in (step..32 * step).step_by(step) {
            ordered += usize::from(!less(&items[at], &items[at - step])?);
        }
        if ordered >= 27 {
            least = 32;
        }
    }
    let limit = 2 * bits;
    let mut bounds = Vec::new();
    let (mut start, mut loose) = (0, None);
    while start < count {
        let mut end = start + 1;
        let mut down = false;
        if end < count {
            down = less(&items[end], &items[start])?;
            end += 1;
            while end < count && less(&items[end], &items[end - 1])? == down {
                end += 1;
            }
        }
        if end - start < least {
            // No run: what is put in order later, with what comes before it.
            let from = *loose.get_or_insert(start);
            start = count.min(start + least);
            if start == count {
                quick(&mut items[from..], limit, less)?;
                bounds.push(from);
            }
            continue;
        }
        if let Some(from) = loose.take() {
            quick(&mut items[from..start], limit, less)?;
            bounds.push(from);
        }
        if down {
            items[start..end].reverse();
        }
        bounds.push(start);
        start = end;
    }
    bounds.push(count);
    while bounds.len() > 2 {
        let runs = bounds.len() - 1;
        let mut merged = Vec::new();
        let mut to = Vec::with_capacity(count);
        for r in (0..runs).step_by(2) {
            let (low, middle, high) = (bounds[r], bounds[(r + 1).min(runs)], bounds[(r + 2).min(runs)]);
            merged.push(low);
            if middle == high || !less(&items[middle], &items[middle - 1])? {
                to.extend_from_slice(&items[low..high]);
                continue;
            }
            let (mut i, mut j) = (low, middle);
            while i < middle && j < high {
                let mut steps = 1;
                if middle - i >= 8 && high - j >= 8 {
                    if !less(&items[j], &items[i + 7])? {
                        to.extend_from_slice(&items[i..i + 8]);
                        i += 8;
                        continue;
                    }
                    if less(&items[j + 7], &items[i])? {
                        to.extend_from_slice(&items[j..j + 8]);
                        j += 8;
                        continue;
                    }
                    steps = 8;
                }
                for _ in 0..steps {
                    if less(&items[j], &items[i])? {
                        to.push(items[j].clone());
                        j += 1;
                    } else {
                        to.push(items[i].clone());
                        i += 1;
                    }
                }
            }
            to.extend_from_slice(&items[i..middle]);
            to.extend_from_slice(&items[j..high]);
        }
        merged.push(count);
        bounds = merged;
        items = to;
    }
    Ok(items)
}
