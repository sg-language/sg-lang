// Values on the heap: made, given one more owner, and let go. The last 1,024 stay, so that what is let go is
// not what was made last. One thread holds them, so the owners are counted with `Rc`, not `Arc`.

use std::rc::Rc;

struct Point {
    x: i64,
    y: i64,
}

const KEPT: usize = 1024;

pub fn owner_new(count: i64, rounds: i64) -> i64 {
    let mut kept: Vec<Option<Box<Point>>> = (0..KEPT).map(|_| None).collect();
    let mut sum = 0;
    for round in 0..rounds {
        for i in 0..count {
            let point = Box::new(Point { x: i, y: round });
            sum += point.x ^ point.y;
            kept[i as usize % KEPT] = Some(point);
        }
    }
    sum
}

pub fn shared_new(count: i64, rounds: i64) -> i64 {
    let mut kept: Vec<Option<Rc<Point>>> = vec![None; KEPT];
    let mut sum = 0;
    for round in 0..rounds {
        for i in 0..count {
            let point = Rc::new(Point { x: i, y: round });
            sum += point.x ^ point.y;
            kept[i as usize % KEPT] = Some(point);
        }
    }
    sum
}

pub fn shared_share(count: i64, rounds: i64) -> i64 {
    let points: Vec<Rc<Point>> = (0..16).map(|i| Rc::new(Point { x: i, y: i })).collect();
    let mut kept: Vec<Option<Rc<Point>>> = vec![None; KEPT];
    let mut sum = 0;
    for round in 0..rounds {
        for i in 0..count {
            let point = Rc::clone(&points[(i + round) as usize % 16]);
            sum += point.x;
            kept[i as usize % KEPT] = Some(point);
        }
    }
    sum
}
