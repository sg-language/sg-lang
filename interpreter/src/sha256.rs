//! SHA-256 (FIPS 180-4), for the hash of the files of a package (choice 1572): `sg` has no
//! dependencies, so it is written here, as `std/hash/hash.sg` writes it for programs. A program
//! that is interpreted has its blocks taken in by `blocks` and its hash ended by `end` too, with
//! which `System.sha256Hardware` and `System.sha256EndHardware` answer there (choice 4431).

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
    0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
    0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
    0xc67178f2,
];

#[derive(Clone)]
pub struct Sha256 {
    state: [u32; 8],
    block: [u8; 64],
    filled: usize,
    length: u64,
}

impl Default for Sha256 {
    fn default() -> Self {
        Sha256 { state: [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19], block: [0; 64], filled: 0, length: 0 }
    }
}

impl Sha256 {
    pub fn update(&mut self, mut data: &[u8]) {
        self.length = self.length.wrapping_add(data.len() as u64);
        if self.filled > 0 {
            let take = (64 - self.filled).min(data.len());
            self.block[self.filled..self.filled + take].copy_from_slice(&data[..take]);
            self.filled += take;
            data = &data[take..];
            if self.filled < 64 {
                return;
            }
            blocks(&mut self.state, &self.block);
        }
        let (whole, left) = data.split_at(data.len() / 64 * 64);
        blocks(&mut self.state, whole);
        self.block[..left.len()].copy_from_slice(left);
        self.filled = left.len();
    }

    pub fn finish(self) -> [u8; 32] {
        end(&self.state, &self.block[..self.filled], self.length)
    }
}

/// Each block of 64 bytes of `data`, a whole number of them, taken into the eight words: by the
/// processor's own instructions where it has them, ten times as fast. A build takes the sum of all
/// the C it may find in the cache, ten megabytes of it for a program with HTTP.
pub fn blocks(state: &mut [u32; 8], data: &[u8]) {
    #[cfg(any(target_arch = "aarch64", target_arch = "x86_64"))]
    if hardware::here() {
        // SAFETY: the processor has the instructions.
        return unsafe { hardware::blocks(state, data) };
    }
    in_words(state, data);
}

#[cfg(target_arch = "aarch64")]
mod hardware {
    use std::arch::aarch64::*;

    pub fn here() -> bool {
        std::arch::is_aarch64_feature_detected!("sha2")
    }

    /// `blocks` of a processor for which `here` holds.
    #[target_feature(enable = "neon,sha2")]
    pub unsafe fn blocks(state: &mut [u32; 8], data: &[u8]) {
        // SAFETY: each load and store is of four words or sixteen bytes inside an array.
        unsafe {
            let (mut abcd, mut efgh) = (vld1q_u32(state.as_ptr()), vld1q_u32(state.as_ptr().add(4)));
            for block in data.as_chunks::<64>().0 {
                let before = (abcd, efgh);
                let mut w = [vdupq_n_u32(0); 4];
                for (i, words) in w.iter_mut().enumerate() {
                    *words = vreinterpretq_u32_u8(vrev32q_u8(vld1q_u8(block.as_ptr().add(16 * i))));
                }
                for round in 0..16 {
                    let words = w[round % 4];
                    let add = vaddq_u32(words, vld1q_u32(super::K.as_ptr().add(4 * round)));
                    if round < 12 {
                        w[round % 4] = vsha256su1q_u32(vsha256su0q_u32(words, w[(round + 1) % 4]), w[(round + 2) % 4], w[(round + 3) % 4]);
                    }
                    let first = abcd;
                    abcd = vsha256hq_u32(abcd, efgh, add);
                    efgh = vsha256h2q_u32(efgh, first, add);
                }
                (abcd, efgh) = (vaddq_u32(abcd, before.0), vaddq_u32(efgh, before.1));
            }
            vst1q_u32(state.as_mut_ptr(), abcd);
            vst1q_u32(state.as_mut_ptr().add(4), efgh);
        }
    }
}

#[cfg(target_arch = "x86_64")]
mod hardware {
    use std::arch::x86_64::*;

    pub fn here() -> bool {
        is_x86_feature_detected!("sha") && is_x86_feature_detected!("ssse3") && is_x86_feature_detected!("sse4.1")
    }

    /// `blocks` of a processor for which `here` holds.
    #[target_feature(enable = "sha,ssse3,sse4.1")]
    pub unsafe fn blocks(state: &mut [u32; 8], data: &[u8]) {
        // SAFETY: each load and store is of sixteen bytes inside an array, and needs no alignment.
        unsafe {
            let swapped = _mm_set_epi64x(0x0c0d0e0f_08090a0b, 0x04050607_00010203);
            // The instructions take the words as `abef` and `cdgh`, the last named one lowest.
            let cdab = _mm_shuffle_epi32(_mm_loadu_si128(state.as_ptr().cast()), 0xb1);
            let efgh = _mm_shuffle_epi32(_mm_loadu_si128(state.as_ptr().add(4).cast()), 0x1b);
            let (mut abef, mut cdgh) = (_mm_alignr_epi8(cdab, efgh, 8), _mm_blend_epi16(efgh, cdab, 0xf0));
            for block in data.as_chunks::<64>().0 {
                let before = (abef, cdgh);
                let mut w = [_mm_setzero_si128(); 4];
                for (i, words) in w.iter_mut().enumerate() {
                    *words = _mm_shuffle_epi8(_mm_loadu_si128(block.as_ptr().add(16 * i).cast()), swapped);
                }
                for round in 0..16 {
                    let words = w[round % 4];
                    let add = _mm_add_epi32(words, _mm_loadu_si128(super::K.as_ptr().add(4 * round).cast()));
                    if round < 12 {
                        let (next, third, last) = (w[(round + 1) % 4], w[(round + 2) % 4], w[(round + 3) % 4]);
                        w[round % 4] = _mm_sha256msg2_epu32(_mm_add_epi32(_mm_sha256msg1_epu32(words, next), _mm_alignr_epi8(last, third, 4)), last);
                    }
                    cdgh = _mm_sha256rnds2_epu32(cdgh, abef, add);
                    abef = _mm_sha256rnds2_epu32(abef, cdgh, _mm_shuffle_epi32(add, 0x0e));
                }
                (abef, cdgh) = (_mm_add_epi32(abef, before.0), _mm_add_epi32(cdgh, before.1));
            }
            let (feba, dchg) = (_mm_shuffle_epi32(abef, 0x1b), _mm_shuffle_epi32(cdgh, 0xb1));
            _mm_storeu_si128(state.as_mut_ptr().cast(), _mm_blend_epi16(feba, dchg, 0xf0));
            _mm_storeu_si128(state.as_mut_ptr().add(4).cast(), _mm_alignr_epi8(dchg, feba, 8));
        }
    }
}

/// `blocks` in the words of FIPS 180-4, for any processor.
fn in_words(state: &mut [u32; 8], data: &[u8]) {
    for block in data.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for (word, bytes) in w.iter_mut().zip(block.as_chunks::<4>().0) {
            *word = u32::from_be_bytes(*bytes);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *state;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let choose = (e & f) ^ (!e & g);
            let t1 = h.wrapping_add(s1).wrapping_add(choose).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let major = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(major);
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (word, add) in state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
            *word = word.wrapping_add(add);
        }
    }
}

/// The 32 bytes of the SHA-256 whose words before `data` are `start` and whose bytes are `length`
/// in all: the whole blocks among `data`, then its last bytes, a one bit, zeros and the length in
/// bits, in one block or two.
pub fn end(start: &[u32; 8], data: &[u8], length: u64) -> [u8; 32] {
    let mut state = *start;
    let whole = data.len() / 64 * 64;
    blocks(&mut state, &data[..whole]);
    let left = &data[whole..];
    let mut last = [0u8; 128];
    last[..left.len()].copy_from_slice(left);
    last[left.len()] = 0x80;
    let size = if left.len() < 56 { 64 } else { 128 };
    last[size - 8..size].copy_from_slice(&length.wrapping_mul(8).to_be_bytes());
    blocks(&mut state, &last[..size]);
    let mut hash = [0; 32];
    for (chunk, word) in hash.chunks_mut(4).zip(state) {
        chunk.copy_from_slice(&word.to_be_bytes());
    }
    hash
}

/// The bytes in hexadecimal, small letters.
pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(data: &[u8]) -> String {
        let mut sum = Sha256::default();
        sum.update(data);
        hex(&sum.finish())
    }

    /// The instructions of the processor give what the words of the standard do.
    #[test]
    fn both_ways_agree() {
        let data: Vec<u8> = (0..64 * 37u32).map(|i| (i.wrapping_mul(2654435761) >> 13) as u8).collect();
        for count in [0, 1, 2, 37] {
            let (mut one, mut other) = (Sha256::default().state, Sha256::default().state);
            blocks(&mut one, &data[..64 * count]);
            in_words(&mut other, &data[..64 * count]);
            assert_eq!(one, other, "{count} blocks");
        }
        // Given in pieces of every length up to two blocks.
        for piece in 1..130 {
            let mut sum = Sha256::default();
            data.chunks(piece).for_each(|part| sum.update(part));
            assert_eq!(hex(&sum.finish()), of(&data), "in pieces of {piece}");
        }
    }

    #[test]
    fn known_values() {
        assert_eq!(of(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(of(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(of(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"), "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1");
        assert_eq!(of(&[b'a'; 1_000_000]), "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0");
        // Given in pieces of every size, the same.
        let data: Vec<u8> = (0..1000u32).map(|i| (i * 7) as u8).collect();
        let mut sum = Sha256::default();
        for piece in data.chunks(37) {
            sum.update(piece);
        }
        assert_eq!(hex(&sum.finish()), of(&data));
    }

    /// `end` from the first words is the whole hash, at each length around the room the length
    /// takes in the last block; from the words after some of the whole blocks it is the same.
    #[test]
    fn the_end_of_a_hash() {
        let first = Sha256::default().state;
        let known = [
            (55, "9f4390f8d30c2dd92ec9f095b65e2b9ae9b0a925a5258e241c9f1e910f734318"),
            (56, "b35439a4ac6f0948b6d6f9e3c6af0f5f590ce20f1bde7090ef7970686ec6738a"),
            (63, "7d3e74a05d7db15bce4ad9ec0658ea98e3f06eeecf16b4c6fff2da457ddc2f34"),
            (64, "ffe054fe7ae0cb6dc65c3af9b61d5209f439851db43d0ba5997337df154668eb"),
            (119, "31eba51c313a5c08226adf18d4a359cfdfd8d2e816b13f4af952f7ea6584dcfb"),
            (120, "2f3d335432c70b580af0e8e1b3674a7c020d683aa5f73aaaedfdc55af904c21c"),
        ];
        for (length, hash) in known {
            let data = vec![b'a'; length];
            assert_eq!(hex(&end(&first, &data, length as u64)), hash, "{length} bytes");
            assert_eq!(of(&data), hash, "{length} bytes, piece by piece");
        }
        let data: Vec<u8> = (0..1000u32).map(|i| (i * 7) as u8).collect();
        for taken in [0, 64, 640, 960] {
            let mut state = first;
            blocks(&mut state, &data[..taken]);
            assert_eq!(hex(&end(&state, &data[taken..], 1000)), "89f4ff56a25dd1db06a4ce6033603775d705fb96f30f8693733fef602a1ca532", "after {taken} bytes");
        }
        // Bytes after the last whole block are not `blocks`'s to take.
        let mut state = first;
        blocks(&mut state, &data[..700]);
        let mut whole = first;
        blocks(&mut whole, &data[..640]);
        assert_eq!(state, whole);
    }
}
