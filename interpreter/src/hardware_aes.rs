//! AES-GCM by the processor's own instructions on ARM64, for an interpreted program: the three
//! functions of `runtime/hardware_aes.c` (choice 3333) written again over Rust's intrinsics, so
//! that `System.aesKeyHardware`, `System.aesCounterHardware` and `System.ghashHardware` answer
//! as they do in a compiled program; the whole blocks of a text go through the machine code of
//! s2n-bignum there and here (choice 4422). They take the same lengths and refuse the same others,
//! so `std` falls back to its own code in the same cases. Elsewhere (x86-64, where what is compiled
//! runs interpreted too, and any other processor) each answers `false` with nothing done, as it
//! does where `SG_HARDWARE=none` is set: the tests run every program a second time that way,
//! so that the code of `std` without the instructions is still run on a processor that has them.
//! `aes_here` is `System.aesHardware`, which answers on x86-64 too (choice 4049).
//!
//! `SG_HARDWARE=none` leaves aside the interpreter's own SHA-256 and SHA-512 as well (`allowed`,
//! which `interp.rs` asks; choice 4431): they are Rust and no instruction of the processor, but
//! they stand where a compiled program has its instructions, and the rounds of `std` are to stay
//! run by the interpreter too.

use std::sync::atomic::{AtomicU8, Ordering};

/// Whether the instructions may be used: 0 not yet asked, 1 yes, 2 no.
static HARDWARE: AtomicU8 = AtomicU8::new(0);

/// Whether what stands for the processor's instructions here may be used: not with
/// `SG_HARDWARE=none`, which leaves them unused.
pub(crate) fn allowed() -> bool {
    match HARDWARE.load(Ordering::Relaxed) {
        0 => {
            let none = std::env::var_os("SG_HARDWARE").is_some_and(|how| how == "none");
            HARDWARE.store(if none { 2 } else { 1 }, Ordering::Relaxed);
            !none
        }
        how => how == 1,
    }
}

/// Uses the processor's instructions and the interpreter's own SHA from now on, or not, whatever
/// `SG_HARDWARE` says: for the tests, which run the programs both ways in one process.
#[doc(hidden)]
pub fn use_hardware(hardware: bool) {
    HARDWARE.store(if hardware { 1 } else { 2 }, Ordering::Relaxed);
}

#[cfg(target_arch = "aarch64")]
fn has_aes() -> bool {
    // Rust's `aes` is the AES instructions and the product without carries (PMULL) together,
    // the two the C asks for.
    allowed() && std::arch::is_aarch64_feature_detected!("aes")
}

#[cfg(not(target_arch = "aarch64"))]
fn has_aes() -> bool {
    false
}

/// Whether AES-GCM runs by the processor's own instructions (choice 4049): those above on ARM64,
/// and on x86-64 the ones the proven code asks for, which an interpreted program calls too.
pub fn aes_here() -> bool {
    #[cfg(target_arch = "x86_64")]
    return allowed() && is_x86_feature_detected!("aes") && is_x86_feature_detected!("pclmulqdq") && is_x86_feature_detected!("sse") && is_x86_feature_detected!("movbe") && is_x86_feature_detected!("avx");
    #[cfg(not(target_arch = "x86_64"))]
    return has_aes();
}

/// The round keys of a key of AES of 16 or 32 bytes into `rounds`, 16 bytes for each of its 11
/// or 15, or `false` where `std` works them out itself.
pub fn aes_key(key: &[u8], rounds: &mut [u8]) -> bool {
    let n = key.len();
    if !((n == 16 || n == 32) && rounds.len() == if n == 16 { 176 } else { 240 } && has_aes()) {
        return false;
    }
    #[cfg(target_arch = "aarch64")]
    // SAFETY: the processor has the instructions (`has_aes`), and the lengths are those above.
    unsafe {
        arm::key(key, rounds);
    }
    true
}

/// `text`, where it is, in counter mode under round keys (176 or 240 bytes of them), the count
/// in the last four bytes of the 16 of `counter` left where the next block takes it, or `false`
/// where `std` does it itself.
#[cfg_attr(not(target_arch = "aarch64"), allow(unused_variables))]
pub fn aes_counter(rounds: &[u8], counter: &mut [u8], text: &mut [u8]) -> bool {
    if !((rounds.len() == 176 || rounds.len() == 240) && counter.len() == 16 && has_aes()) {
        return false;
    }
    #[cfg(target_arch = "aarch64")]
    // SAFETY: as above.
    unsafe {
        arm::counter(rounds, if rounds.len() == 176 { 10 } else { 14 }, counter, text);
    }
    true
}

/// The whole blocks of 16 bytes of `blocks` taken into the 16 bytes of `y` under the 16 of `h`,
/// or `false` where `std` does it itself.
pub fn ghash(h: &[u8], y: &mut [u8], blocks: &[u8]) -> bool {
    if !(h.len() == 16 && y.len() == 16 && blocks.len().is_multiple_of(16) && has_aes()) {
        return false;
    }
    #[cfg(target_arch = "aarch64")]
    // SAFETY: as above.
    unsafe {
        arm::ghash(h, y, blocks);
    }
    true
}

#[cfg(target_arch = "aarch64")]
mod arm {
    use std::arch::aarch64::*;

    /// The 16 bytes of `bytes` from `at`, which the slice holds: the index panics otherwise.
    #[inline(always)]
    unsafe fn load(bytes: &[u8], at: usize) -> uint8x16_t {
        vld1q_u8(bytes[at..at + 16].as_ptr())
    }

    #[inline(always)]
    unsafe fn store(bytes: &mut [u8], at: usize, block: uint8x16_t) {
        vst1q_u8(bytes[at..at + 16].as_mut_ptr(), block)
    }

    /// The four bytes of a word through the S-box. `AESE` adds a key (none here), moves the rows
    /// and takes each byte through the S-box: with the four columns alike, moving the rows
    /// changes nothing.
    #[target_feature(enable = "aes")]
    unsafe fn sub_word(word: u32) -> u32 {
        let block = vaeseq_u8(vreinterpretq_u8_u32(vdupq_n_u32(word)), vdupq_n_u8(0));
        vgetq_lane_u32::<0>(vreinterpretq_u32_u8(block))
    }

    fn word(bytes: &[u8], at: usize) -> u32 {
        u32::from_le_bytes(bytes[at..at + 4].try_into().expect("four bytes"))
    }

    /// The round keys of a key of 16 or 32 bytes (FIPS 197, section 5.2). A word is its four
    /// bytes, the first the lowest.
    #[target_feature(enable = "aes")]
    pub(super) unsafe fn key(key: &[u8], rounds: &mut [u8]) {
        const RCON: [u32; 10] = [0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80, 0x1B, 0x36];
        let in_key = key.len() / 4;
        let words = if key.len() == 16 { 44 } else { 60 };
        rounds[..key.len()].copy_from_slice(key);
        for i in in_key..words {
            let mut before = word(rounds, 4 * (i - 1));
            let back = word(rounds, 4 * (i - in_key));
            if i % in_key == 0 {
                before = sub_word(before.rotate_right(8)) ^ RCON[i / in_key - 1];
            } else if in_key > 6 && i % in_key == 4 {
                before = sub_word(before);
            }
            rounds[4 * i..4 * i + 4].copy_from_slice(&(before ^ back).to_le_bytes());
        }
    }

    /// One block through the cipher, with `count` rounds (10 or 14) after the first key. `AESE`
    /// adds a key, moves the rows and takes the S-box; `AESMC` mixes the columns.
    #[target_feature(enable = "aes")]
    unsafe fn block(rounds: &[u8], count: usize, mut block: uint8x16_t) -> uint8x16_t {
        for r in 0..count - 1 {
            block = vaesmcq_u8(vaeseq_u8(block, load(rounds, 16 * r)));
        }
        block = vaeseq_u8(block, load(rounds, 16 * (count - 1)));
        veorq_u8(block, load(rounds, 16 * count))
    }

    /// The counter block: twelve bytes that stay and a count of 32 bits, its highest byte first.
    #[target_feature(enable = "aes")]
    unsafe fn counted(block: uint8x16_t, count: u32) -> uint8x16_t {
        vreinterpretq_u8_u32(vsetq_lane_u32::<3>(count.swap_bytes(), vreinterpretq_u32_u8(block)))
    }

    /// Each block of 16 bytes of `input` to `output`, added to the cipher of the counter block,
    /// whose count goes up by one a block (a part of a block at the end takes one too); four
    /// blocks go through the rounds together.
    #[target_feature(enable = "aes")]
    pub(super) unsafe fn counter(rounds: &[u8], count: usize, counter: &mut [u8], text: &mut [u8]) {
        let start = load(counter, 0);
        let mut at = vgetq_lane_u32::<3>(vreinterpretq_u32_u8(start)).swap_bytes();
        let mut done = 0;
        while text.len() - done >= 64 {
            let mut b = [counted(start, at), counted(start, at.wrapping_add(1)), counted(start, at.wrapping_add(2)), counted(start, at.wrapping_add(3))];
            for r in 0..count - 1 {
                let key = load(rounds, 16 * r);
                for one in &mut b {
                    *one = vaesmcq_u8(vaeseq_u8(*one, key));
                }
            }
            let key = load(rounds, 16 * (count - 1));
            let last = load(rounds, 16 * count);
            for (i, one) in b.into_iter().enumerate() {
                let at = done + 16 * i;
                let sealed = veorq_u8(load(text, at), veorq_u8(vaeseq_u8(one, key), last));
                store(text, at, sealed);
            }
            done += 64;
            at = at.wrapping_add(4);
        }
        while text.len() - done >= 16 {
            let sealed = veorq_u8(load(text, done), block(rounds, count, counted(start, at)));
            store(text, done, sealed);
            done += 16;
            at = at.wrapping_add(1);
        }
        let left = text.len() - done;
        if left > 0 {
            let mut part = [0u8; 16];
            part[..left].copy_from_slice(&text[done..]);
            let sealed = veorq_u8(load(&part, 0), block(rounds, count, counted(start, at)));
            store(&mut part, 0, sealed);
            text[done..].copy_from_slice(&part[..left]);
            at = at.wrapping_add(1);
        }
        store(counter, 0, counted(start, at));
    }

    fn be64(bytes: &[u8], at: usize) -> u64 {
        u64::from_be_bytes(bytes[at..at + 8].try_into().expect("eight bytes"))
    }

    /// The product without carries of two words of 64 bits, its low word and its high.
    #[target_feature(enable = "aes")]
    unsafe fn product(a: u64, b: u64) -> (u64, u64) {
        let whole = vmull_p64(a, b);
        (whole as u64, (whole >> 64) as u64)
    }

    /// Each block of 16 bytes of `p` taken into `y`: `y` plus the block, times `h`, in the field
    /// of GCM (NIST SP 800-38D, section 6.4). The three products without carries are `PMULL`'s;
    /// the rest is the arithmetic of the C: the 255 bits of the product moved up by one (the
    /// field counts its bits from the other end), then taken modulo x^128 + x^7 + x^2 + x + 1.
    #[target_feature(enable = "aes")]
    pub(super) unsafe fn ghash(h: &[u8], y: &mut [u8], p: &[u8]) {
        let (h1, h0) = (be64(h, 0), be64(h, 8));
        let h2 = h0 ^ h1;
        let (mut y1, mut y0) = (be64(y, 0), be64(y, 8));
        for block in p.as_chunks::<16>().0 {
            y1 ^= be64(block, 0);
            y0 ^= be64(block, 8);
            let (z0, z0h) = product(y0, h0);
            let (z1, z1h) = product(y1, h1);
            let (both, both_h) = product(y0 ^ y1, h2);
            let (z2, z2h) = (both ^ z0 ^ z1, both_h ^ z0h ^ z1h);
            let (mut v0, mut v1, mut v2, mut v3) = (z0, z0h ^ z2, z1 ^ z2h, z1h);
            v3 = (v3 << 1) | (v2 >> 63);
            v2 = (v2 << 1) | (v1 >> 63);
            v1 = (v1 << 1) | (v0 >> 63);
            v0 <<= 1;
            v2 ^= v0 ^ (v0 >> 1) ^ (v0 >> 2) ^ (v0 >> 7);
            v1 ^= (v0 << 63) ^ (v0 << 62) ^ (v0 << 57);
            v3 ^= v1 ^ (v1 >> 1) ^ (v1 >> 2) ^ (v1 >> 7);
            v2 ^= (v1 << 63) ^ (v1 << 62) ^ (v1 << 57);
            y0 = v2;
            y1 = v3;
        }
        y[..8].copy_from_slice(&y1.to_be_bytes());
        y[8..].copy_from_slice(&y0.to_be_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(text: &str) -> Vec<u8> {
        (0..text.len()).step_by(2).map(|at| u8::from_str_radix(&text[at..at + 2], 16).unwrap()).collect()
    }

    /// `x` times `y` in the field of GCM, a bit at a time (NIST SP 800-38D, algorithm 1).
    fn times(x: [u8; 16], y: [u8; 16]) -> [u8; 16] {
        let (x, mut v) = (u128::from_be_bytes(x), u128::from_be_bytes(y));
        let mut z = 0u128;
        for bit in 0..128 {
            if x >> (127 - bit) & 1 == 1 {
                z ^= v;
            }
            v = if v & 1 == 1 { (v >> 1) ^ (0xe1 << 120) } else { v >> 1 };
        }
        z.to_be_bytes()
    }

    // Test case 4 of the paper of GCM (McGrew and Viega), under the key of 16 bytes and that of
    // 32: the cipher text, the key of GHASH, and GHASH against the arithmetic of the standard.
    #[test]
    fn the_test_cases_of_gcm() {
        if !has_aes() {
            return;
        }
        let plain = hex("d9313225f88406e5a55909c5aff5269a86a7a9531534f7da2e4c303d8a318a721c3c0c95956809532fcf0e2449a6b525b16aedf5aa0de657ba637b39");
        for (key, sealed) in [
            ("feffe9928665731c6d6a8f9467308308", "42831ec2217774244b7221b784d0d49ce3aa212f2c02a4e035c17e2329aca12e21d514b25466931c7d8f6a5aac84aa051ba30b396a0aac973d58e091"),
            ("feffe9928665731c6d6a8f9467308308feffe9928665731c6d6a8f9467308308", "522dc1f099567d07f47f37a32a84427d643a8cdcbfe5c0c97598a2bd2555d1aa8cb08e48590dbb3da7b08b1056828838c5f61e6393ba7a0abcc9f662"),
        ] {
            let key = hex(key);
            let mut rounds = vec![0u8; if key.len() == 16 { 176 } else { 240 }];
            assert!(aes_key(&key, &mut rounds));
            // The first counter block is J0 + 1: the nonce, then a count of 2.
            let mut counter = hex("cafebabefacedbaddecaf88800000002");
            let mut out = plain.clone();
            assert!(aes_counter(&rounds, &mut counter, &mut out));
            assert_eq!(out, hex(sealed));
            assert_eq!(counter[12..], [0, 0, 0, 6]);
            // The key of GHASH is the cipher of zeros, H of the paper under the key of 16 bytes.
            let mut h = [0u8; 16];
            let mut at = [0u8; 16];
            assert!(aes_counter(&rounds, &mut at, &mut h));
            if key.len() == 16 {
                assert_eq!(h.to_vec(), hex("b83b533708bf535d0aa6e52980d53b78"));
            }
            // The sum of the cipher text, padded, and of every whole length up to 7 blocks, from a
            // sum that is not zero, against the product a bit at a time.
            for blocks in 0..8 {
                let text: Vec<u8> = (0..16 * blocks).map(|i| out[i % out.len()] ^ i as u8).collect();
                let mut y: [u8; 16] = hex("0123456789abcdeffedcba9876543210").try_into().unwrap();
                let mut slow = y;
                assert!(ghash(&h, &mut y, &text));
                for block in text.as_chunks::<16>().0 {
                    for (s, b) in slow.iter_mut().zip(block) {
                        *s ^= b;
                    }
                    slow = times(slow, h);
                }
                assert_eq!(y, slow, "{blocks} blocks");
            }
        }
    }

    #[test]
    fn other_lengths_are_left_to_std() {
        let mut rounds = [0u8; 176];
        assert!(!aes_key(&[0; 24], &mut [0; 208]));
        assert!(!aes_key(&[0; 16], &mut rounds[..160]));
        assert!(!aes_counter(&rounds, &mut [0; 15], &mut [0; 4]));
        assert!(!aes_counter(&rounds[..160], &mut [0; 16], &mut [0; 4]));
        assert!(!ghash(&[0; 16], &mut [0; 16], &[0; 17]));
    }
}
