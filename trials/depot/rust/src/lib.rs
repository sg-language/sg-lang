//! What the server and the client of `depot` in Rust share: the generator, and the safe name of a
//! file, as `../README.md` describes them.

/// SplitMix64; each number gives eight bytes, the low one first, and a fill takes up where the one
/// before stopped.
pub struct Generator {
    state: u64,
    word: u64,
    left: u32,
}

impl Generator {
    pub fn new(seed: u64) -> Generator {
        Generator { state: seed, word: 0, left: 0 }
    }

    pub fn fill(&mut self, buf: &mut [u8]) {
        for byte in buf {
            if self.left == 0 {
                self.state = self.state.wrapping_add(0x9E3779B97F4A7C15);
                let mut z = self.state;
                z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
                z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
                self.word = z ^ (z >> 31);
                self.left = 8;
            }
            *byte = self.word as u8;
            self.word >>= 8;
            self.left -= 1;
        }
    }
}

fn unsafe_in_name(c: char) -> bool {
    let n = c as u32;
    n < 32 || (127..160).contains(&n) || "<>:\"|?*".contains(c) || matches!(n, 0x061C | 0x200E | 0x200F | 0xFEFF) || (0x2028..=0x202E).contains(&n) || (0x2066..=0x2069).contains(&n)
}

/// Cut to `most` bytes, not within a character, then the dots and spaces at its end taken away.
fn cut(name: &str, most: usize) -> &str {
    let mut end = name.len().min(most);
    while !name.is_char_boundary(end) {
        end -= 1;
    }
    name[..end].trim_end_matches(['.', ' '])
}

fn is_device(part: &str) -> bool {
    let base = part.split('.').next().unwrap_or("").trim_end_matches(' ');
    if ["CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$"].iter().any(|device| base.eq_ignore_ascii_case(device)) {
        return true;
    }
    let head = base.as_bytes().get(..3);
    if !head.is_some_and(|head| head.eq_ignore_ascii_case(b"COM") || head.eq_ignore_ascii_case(b"LPT")) {
        return false;
    }
    let tail = &base[3..];
    (tail.len() == 1 && tail.as_bytes()[0].is_ascii_digit()) || matches!(tail, "¹" | "²" | "³")
}

fn stays_inside(part: &str) -> bool {
    !part.is_empty() && !part.ends_with('.') && !part.ends_with(' ') && !part.chars().any(|c| (c as u32) < 32 || (127..160).contains(&(c as u32))) && !is_device(part)
}

/// The name a client sent made a safe name of one file; `None` when nothing is left.
pub fn safe_file_name(name: &str) -> Option<String> {
    let name = name.rsplit(['/', '\\']).next().unwrap_or("");
    let out: String = name.chars().map(|c| if unsafe_in_name(c) { '_' } else { c }).collect();
    let out = cut(&out, 255);
    if out.is_empty() {
        return None;
    }
    let safe = if let Some(rest) = out.strip_prefix('.') { format!("_{rest}") } else { out.to_string() };
    if stays_inside(&safe) {
        return Some(safe);
    }
    let device = cut(&format!("_{safe}"), 255).to_string();
    stays_inside(&device).then_some(device)
}
