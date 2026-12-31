//! The allocator of `sg` itself (choice 4621): the one a program built for release brings (`src/mimalloc.rs`), which `build.rs` links
//! in where it made one for the place `sg` is built for. Checking a program and writing its C, and running it in the interpreter, take
//! and give back millions of small blocks.
//!
//! It is the memory of `sg`'s own values alone. What C's `malloc` gives, to a library `sg` calls and to the program it interprets
//! (`src/raw.rs`), stays C's.

use std::alloc::{GlobalAlloc, Layout, System};
use std::ffi::c_void;

#[link(name = "sg_allocator", kind = "static")]
extern "C" {
    fn mi_malloc(size: usize) -> *mut c_void;
    fn mi_zalloc(size: usize) -> *mut c_void;
    fn mi_realloc(block: *mut c_void, size: usize) -> *mut c_void;
    fn mi_free(block: *mut c_void);
    fn mi_collect(force: bool);
}

/// From here on a block is the system's, as in a program (`SG_LARGE` in `core.c`): its `realloc` makes a block longer where it lies
/// or moves its pages, where mimalloc copies it each time it grows.
const LARGE: usize = 1 << 18;

/// Gives the memory back to the system that holds no block. mimalloc does so by itself a second after it was let go of, but only while
/// more is asked of it, and the language server may then do nothing for an hour. The system's own allocator keeps the large blocks.
pub fn give_back() {
    #[cfg(target_os = "macos")]
    extern "C" {
        fn malloc_zone_pressure_relief(zone: *mut c_void, bytes: usize) -> usize;
    }
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    extern "C" {
        fn malloc_trim(kept: usize) -> i32;
    }
    // SAFETY: each may be called on any thread, whatever the others do; null is every zone, and 0 bytes all there is.
    unsafe {
        mi_collect(true);
        #[cfg(target_os = "macos")]
        malloc_zone_pressure_relief(std::ptr::null_mut(), 0);
        #[cfg(all(target_os = "linux", target_env = "gnu"))]
        malloc_trim(0);
    }
}

struct Own;

/// Whether a block is mimalloc's. That follows from what was asked for, which Rust says again when it gives the block back.
fn is_own(layout: Layout) -> bool {
    layout.size() < LARGE && (layout.align() <= 8 || layout.align() == 16 && layout.size().is_multiple_of(16))
}

// SAFETY: a block is taken, grown and given back by one of the two allocators, which `is_own` tells from its layout alone, and each
// gives blocks as long and as aligned as the layout says: mimalloc's are aligned to 8, and to 16 where their size is a multiple of it.
unsafe impl GlobalAlloc for Own {
    #[inline]
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if is_own(layout) { mi_malloc(layout.size()).cast() } else { System.alloc(layout) }
    }

    #[inline]
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if is_own(layout) { mi_zalloc(layout.size()).cast() } else { System.alloc_zeroed(layout) }
    }

    #[inline]
    unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
        if is_own(layout) { mi_free(block.cast()) } else { System.dealloc(block, layout) }
    }

    #[inline]
    unsafe fn realloc(&self, block: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        let new = Layout::from_size_align_unchecked(size, layout.align());
        match (is_own(layout), is_own(new)) {
            (true, true) => mi_realloc(block.cast(), size).cast(),
            (false, false) => System.realloc(block, layout, size),
            _ => {
                let to = self.alloc(new);
                if !to.is_null() {
                    std::ptr::copy_nonoverlapping(block, to, layout.size().min(size));
                    self.dealloc(block, layout);
                }
                to
            }
        }
    }
}

#[global_allocator]
static OWN: Own = Own;

#[cfg(test)]
mod tests {
    use super::*;

    /// Blocks of every size and alignment there may be, on both sides of `LARGE`: each as aligned as was asked, zeroed where that was
    /// asked, and what it held still there when it has grown or shrunk from one allocator into the other.
    #[test]
    fn a_block_keeps_what_it_holds() {
        let sizes = [1, 7, 8, 9, 16, 20, 24, 40, 48, 100, 1000, 4096, 70_000, LARGE - 1, LARGE, LARGE + 1, 3 * LARGE];
        for align in [1, 2, 4, 8, 16, 32, 64, 4096] {
            for (size, to) in sizes.iter().flat_map(|size| sizes.map(|to| (*size, to))) {
                let layout = Layout::from_size_align(size, align).unwrap();
                // SAFETY: each block is written and read within its layout, and given back with the one it was last given.
                unsafe {
                    let zeroed = OWN.alloc_zeroed(layout);
                    assert!((0..size).all(|at| *zeroed.add(at) == 0), "{size} bytes at {align}");
                    let block = OWN.alloc(layout);
                    assert!((block as usize | zeroed as usize).is_multiple_of(align), "{size} bytes at {align}");
                    (0..size).for_each(|at| block.add(at).write(at as u8));
                    let moved = OWN.realloc(block, layout, to);
                    assert!((moved as usize).is_multiple_of(align) && (0..size.min(to)).all(|at| *moved.add(at) == at as u8), "{size} bytes at {align} to {to}");
                    OWN.dealloc(moved, Layout::from_size_align(to, align).unwrap());
                    OWN.dealloc(zeroed, layout);
                }
            }
        }
        give_back();
    }

    /// The values of `sg` lie in mimalloc's blocks, and those it hands to C do not.
    #[test]
    fn a_value_lies_in_it() {
        extern "C" {
            fn mi_is_in_heap_region(block: *const c_void) -> bool;
        }
        let (small, large) = (Box::new([1_u64; 5]), vec![1_u8; LARGE]);
        // SAFETY: it only looks where the address lies.
        let is_in = |block: *const c_void| unsafe { mi_is_in_heap_region(block) };
        assert!(is_in((&raw const *small).cast()) && !is_in(large.as_ptr().cast()));
    }
}
