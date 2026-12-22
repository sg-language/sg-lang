// A service that lives long, told on its input what to do; ../../sg/sessions.sg says the words.

use crate::collections::HashMap;
use crate::draw::{below, mixed};
use std::fmt::Write as _;
use std::io::{self, Write as _};

struct Session {
    user: String,
    seen: i64,
    requests: i64,
}

struct Item {
    id: i64,
    name: String,
    cents: i64,
}

pub struct Crowd {
    pub sessions: i64,
    pub scattered: bool,
}

impl Crowd {
    // The session of `group` that is used in `turn`.
    fn used(&self, group: i64, turn: i64) -> i64 {
        if self.scattered {
            group * 10 + below(group + turn * self.sessions, 10)
        } else {
            (9 - turn % 10) * (self.sessions / 10) + group
        }
    }

    fn is_used(&self, place: i64, turn: i64) -> bool {
        let group = if self.scattered { place / 10 } else { place % (self.sessions / 10) };
        self.used(group, turn) == place
    }

    // The turn in which the session that has this place in `turn` began: one that was used was kept.
    fn begun(&self, place: i64, turn: i64) -> i64 {
        (0..turn).rev().take_while(|&before| self.is_used(place, before)).last().unwrap_or(turn)
    }

    // What names a session, which nobody can guess: 32 digits.
    fn token(&self, place: i64, begun: i64) -> String {
        let number = (place + begun * self.sessions) as u64;
        format!("{:016x}{:016x}", mixed(number), mixed(number ^ 0x8000_0000_0000_0000))
    }
}

struct Service {
    sessions: HashMap<String, Session>,
    // Counts what happens, in place of a clock.
    now: i64,
}

impl Service {
    fn fill(&mut self, crowd: &Crowd, turn: i64) {
        for place in 0..crowd.sessions {
            self.now += 1;
            if crowd.begun(place, turn) == turn {
                let user = format!("user{}@example.com", place + turn * crowd.sessions);
                self.sessions.insert(crowd.token(place, turn), Session { user, seen: self.now, requests: 0 });
            }
        }
    }

    // The answer to a request, as JSON; `None` when nobody knows its session.
    fn answer(&mut self, request: &str) -> Option<String> {
        let mut token = "";
        let mut count = 0;
        for line in request.lines() {
            if let Some(asked) = line.strip_prefix("GET /api/items?count=") {
                count = asked.split(' ').next().and_then(|number| number.parse().ok()).unwrap_or(0);
            } else if let Some(named) = line.strip_prefix("Cookie: session=") {
                token = named;
            }
        }
        let session = self.sessions.get_mut(token)?;
        session.seen = self.now;
        session.requests += 1;
        let mut items = Vec::new();
        for i in 0..count {
            let id = below(self.now * 31 + i, 1_000_000);
            items.push(Item { id, name: format!("item {id} of {}", session.user), cents: id * 7 });
        }
        let mut text = String::from("{\"items\":[");
        for (i, item) in items.iter().enumerate() {
            if i > 0 {
                text.push(',');
            }
            write!(text, "{{\"id\":{},\"name\":\"{}\",\"cents\":{}}}", item.id, item.name, item.cents).unwrap();
        }
        text.push_str("]}");
        Some(text)
    }

    // How many sessions were let go of, those last seen before `since`.
    fn expire(&mut self, since: i64) -> usize {
        let before = self.sessions.len();
        self.sessions.retain(|_, session| session.seen >= since);
        before - self.sessions.len()
    }
}

// How many items a request asks for: ten, a thousand once in a hundred, twenty thousand once in ten thousand.
fn wanted(request: i64) -> i64 {
    match request {
        _ if request % 10_000 == 9_999 => 20_000,
        _ if request % 100 == 99 => 1_000,
        _ => 10,
    }
}

pub fn live(crowd: &Crowd, requests: i64) -> io::Result<()> {
    let mut service = Service { sessions: HashMap::default(), now: 0 };
    let groups = crowd.sessions / 10;
    let mut turn = 0;
    let mut since = 0;
    let mut out = io::stdout();
    writeln!(out, "ready")?;
    for word in io::stdin().lines() {
        match word?.as_str() {
            "fill" => {
                service.fill(crowd, turn);
                writeln!(out, "{} sessions", service.sessions.len())?;
            }
            "serve" => {
                since = service.now + 1;
                let (mut bytes, mut unknown) = (0, 0);
                for i in 0..requests {
                    service.now += 1;
                    let place = crowd.used(i * 7_919 % groups, turn);
                    let request = format!(
                        "GET /api/items?count={} HTTP/1.1\r\nHost: shop.example.com\r\nAccept: application/json\r\nCookie: session={}\r\n\r\n",
                        wanted(i),
                        crowd.token(place, crowd.begun(place, turn))
                    );
                    match service.answer(&request) {
                        Some(answer) => bytes += answer.len(),
                        None => unknown += 1,
                    }
                }
                writeln!(out, "{bytes} bytes, {unknown} unknown")?;
            }
            "expire" => {
                let gone = service.expire(since);
                turn += 1;
                writeln!(out, "{gone} gone, {} left", service.sessions.len())?;
            }
            word => {
                eprintln!("core: no such word: {word}");
                std::process::exit(2);
            }
        }
    }
    Ok(())
}
