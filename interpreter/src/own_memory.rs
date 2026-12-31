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
}

/// From here on a block is the system's, as in a program (`SG_LARGE` in `core.c`): its `realloc` makes a block longer where it lies
/// or moves its pages, where mimalloc copies it each time it grows.
const LARGE: usize = match option_env!("SG_OWN_LARGE") { Some(_) => usize::MAX, None => 1 << 18 };

struct Own;

/// Whether a block is mimalloc's. That follows from what was asked for, which Rust says again when it gives the block back.
fn is_own(layout: Layout) -> bool {
    layout.size() < LARGE && (layout.align() <= 8 || layout.align() == 16 && layout.size() % 16 == 0)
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
