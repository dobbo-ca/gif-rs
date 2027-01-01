//! A refused allocation is an error, not an abort. Its own binary: it needs its own global
//! allocator.

mod common;

use common::*;
use gif::{Error, Limits};
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::AtomicBool;

struct Refusing;

// SAFETY: forwards every call to `System` unchanged, or returns null, which `alloc` may do.
unsafe impl GlobalAlloc for Refusing {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        // The size of the LZW tables (16448 bytes). Nothing else in this binary is that size.
        if (16384..17000).contains(&l.size()) {
            return std::ptr::null_mut();
        }
        // SAFETY: same contract as the caller's.
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        // SAFETY: same contract as the caller's.
        unsafe { System.dealloc(p, l) }
    }
}

#[global_allocator]
static A: Refusing = Refusing;

#[test]
fn refused_table_allocation_is_out_of_memory() {
    let d = Gif::new(1, 1, &P2).image(&Img::new(1, 1), &[0]).trailer();
    let r = gif::decode(&d, &Limits::default(), &AtomicBool::new(false));
    assert_eq!(r.unwrap_err(), Error::OutOfMemory);
}
