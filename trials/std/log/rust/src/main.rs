//! `log`: `std`'s log measured against the crates of Rust (choices 1553, 1629-1637, 1667, 1670, 4319). See
//! ../sg/log.sg for the ways of using it and what it prints. What writes the lines is in with_log.rs, and with the
//! feature `appender` in with_appender.rs: their macros have the same names and take the same words. A line of JSON
//! says `request took` with its values beside it, as `tracing` has them, where SG's says `request 12 took 84 ms` too.

use std::cell::Cell;
use std::process::exit;
use std::thread;

#[cfg_attr(feature = "appender", path = "with_appender.rs")]
#[cfg_attr(not(feature = "appender"), path = "with_log.rs")]
mod way;

use way::{debug, info, order};

const USAGE: &str = "usage: log lines COUNT short|long | off COUNT program|category | tasks COUNT TASKS | fields COUNT short|long | context COUNT ten|two";

fn agents(longer: bool) -> [&'static str; 4] {
    if longer {
        return [
            "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/143.0.0.0 Safari/537.36 Edg/143.0.0.0 \"Şirket Tarayıcısı\"\tsürüm 4.1 (kurumsal; İstanbul)",
            "Mozilla/5.0 (Linux; Android 16; SM-S938B Build/BP2A.250605.031; wv) AppleWebKit/537.36 (KHTML, like Gecko) Version/4.0 Chrome/143.0.7499.52 Mobile Safari/537.36 \"買い物\"\tアプリ 12.4.1",
            "Mozilla/5.0 (iPhone; CPU iPhone OS 26_2 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Mobile/15E148 \"Épicerie du marché\"\tversion 7.3 (build 2291; fr_FR; scale 3.00)",
            "Mozilla/5.0 (compatible; \"Жучок\"\t2.1; +https://bot.example.com/about; crawl-delay 10; contact robots@example.com) AppleWebKit/537.36 (KHTML, like Gecko; HeadlessChrome/143.0.0.0)",
        ];
    }
    ["curl/8.9", "okhttp/4.12", "Go-http-client/2.0", "node"]
}

fn paths(longer: bool) -> [&'static str; 4] {
    if longer {
        return [
            "/search?q=%C3%A7ay+barda%C4%9F%C4%B1&sort=price&from=0&to=2500&colour=blue&colour=green&size=small&size=large&seller=all&in_stock=true&shipping=free&view=grid&page=17&per_page=48&ref=campaign-2026-12",
            "/api/v2/shops/istanbul-kadikoy/products/1842/reviews?include=author%2Cphotos%2Canswers&rating=4%2C5&language=tr%2Cen&sort=newest&cursor=eyJpZCI6MTg0MiwidCI6MTc5ODExNjgyOH0%3D&limit=50&fields=title%2Ctext",
            "/files/2026/12/24/exports/orders-2026-12-01-to-2026-12-24-all-branches-with-returns-and-discounts.csv?signature=2c26b46b68ffc68ff99b453c1d30413413422d706483bfa0f98a5e886266e7ae&expires=1798203600&download=1",
            "/login?next=%2Faccount%2Forders%2F1842%3Ftab%3Dinvoices%26print%3D1&error=session_expired&locale=tr-TR&utm_source=newsletter&utm_medium=email&utm_campaign=yeni-y%C4%B1l&utm_content=button-2&device=4f53cda18c2b",
        ];
    }
    ["/", "/orders/1842", "/products?page=2", "/basket"]
}

fn lines(count: i64) {
    for i in 0..count {
        info!("request {i} took {} ms", i * 7 % 1000);
    }
    println!("lines {count}");
}

fn long_lines(count: i64) {
    let names = agents(true);
    for i in 0..count {
        info!("request {i} from {}", names[(i % 4) as usize]);
    }
    println!("lines {count}");
}

fn off(count: i64) {
    let mut sum = 0i64;
    for i in 0..count {
        debug!("request {i} took {} ms", i * 7 % 1000);
        sum += i * 7 % 1000;
    }
    println!("lines 0 of {count}\nsum {sum}");
}

/// What a line that looks for a mistake says: all of an order.
fn described(items: &[&str], times: &Cell<i64>) -> String {
    times.set(times.get() + 1);
    items.join(", ")
}

fn off_category(count: i64) {
    let items = paths(true);
    let times = Cell::new(0i64);
    let mut sum = 0i64;
    for i in 0..count {
        order(i, || described(&items, &times));
        sum += i * 7 % 1000;
    }
    println!("lines 0 of {count}\ndescribed {}\nsum {sum}", times.get());
}

fn work(task: i64, count: i64) -> i64 {
    for i in 0..count {
        info!("task {task} request {i} took {} ms", i * 7 % 1000);
    }
    count
}

fn tasks(count: i64, many: i64) {
    // The last one takes what is left over.
    let share = |task| if task < many - 1 { count / many } else { count - count / many * (many - 1) };
    let running: Vec<_> = (0..many).map(|task| (task, share(task))).map(|(task, share)| thread::spawn(move || work(task, share))).collect();
    let written: i64 = running.into_iter().map(|h| h.join().unwrap()).sum();
    println!("lines {written}");
}

fn fields(count: i64, longer: bool) {
    let methods = ["GET", "POST", "PUT", "DELETE"];
    let all_paths = paths(longer);
    let statuses = [200, 201, 204, 404];
    let clients = ["203.0.113.7", "198.51.100.23", "192.0.2.144", "2001:db8::17"];
    let all_agents = agents(longer);
    let traces = ["4bf92f3577b34da6", "00f067aa0ba902b7", "a3ce929d0e0e4736", "53995c3f42cd8ad8"];
    for i in 0..count {
        let at = (i % 4) as usize;
        let (method, path, status) = (methods[at], all_paths[at], statuses[at]);
        let ms = (i * 7 % 1000) as f64 + 0.125;
        let bytes = i * 31 % 100_000;
        let client = clients[at];
        let user = i % 10_007;
        let (agent, trace) = (all_agents[at], traces[at]);
        let cached = i % 3 == 0;
        tracing::info!(method, path, status, ms, bytes, client, user, agent, trace, cached, "request served");
    }
    println!("lines {count}");
}

/// The fields of the lines around it are those of the span the program is in.
fn context_of_ten(count: i64) {
    let span = tracing::info_span!(
        "shop.http",
        service = "orders",
        version = "4.12.0",
        host = "ist-web-07",
        region = "eu-central-1",
        zone = "eu-central-1b",
        pid = 4821,
        shard = 12,
        canary = false,
        weight = 0.25,
        trace = "4bf92f3577b34da6"
    );
    let _inside = span.enter();
    for i in 0..count {
        tracing::info!(request = i, ms = i * 7 % 1000, "request took");
    }
    println!("lines {count}");
}

fn context_of_two(count: i64) {
    let span = tracing::info_span!("shop.http", service = "orders", version = "4.12.0");
    let _inside = span.enter();
    for _ in 0..count {
        tracing::info!("served");
    }
    println!("lines {count}");
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let [way, count, how] = args[..] else { wrong() };
    let Some(count) = count.parse::<i64>().ok().filter(|&count| count >= 0) else { wrong() };
    // What writes the lines is held until the end of `main`, where the last of them is written.
    let _end;
    match (way, how) {
        ("lines", "short") => {
            _end = way::text();
            lines(count);
        }
        ("lines", "long") => {
            _end = way::text();
            long_lines(count);
        }
        ("off", "program") => {
            _end = way::text();
            off(count);
        }
        ("off", "category") => {
            _end = way::quiet();
            off_category(count);
        }
        ("tasks", many) => {
            let Some(many) = many.parse::<i64>().ok().filter(|many| (1..=1024).contains(many)) else { wrong() };
            _end = way::text();
            tasks(count, many);
        }
        ("fields", "short" | "long") => {
            _end = way::json();
            fields(count, how == "long");
        }
        ("context", "ten") => {
            _end = way::json();
            context_of_ten(count);
        }
        ("context", "two") => {
            _end = way::json();
            context_of_two(count);
        }
        _ => wrong(),
    }
}

fn wrong() -> ! {
    eprintln!("{USAGE}");
    exit(2);
}
