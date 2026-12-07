//! Test-only counting allocator: one global, shared by every test module that needs it.
//!
//! A second `#[global_allocator]` in another module is a hard error, so the audio tests and
//! the effects tests measure allocations through this one. Counting is per-thread and only
//! while armed, so a test running in parallel cannot be blamed for another's allocations.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::atomic::{AtomicUsize, Ordering};

thread_local! {
    static ARMED: Cell<bool> = const { Cell::new(false) };
}
static ALLOCS: AtomicUsize = AtomicUsize::new(0);

struct Counting;

fn bump() {
    if ARMED.try_with(|m| m.get()).unwrap_or(false) {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
    }
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        bump();
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new: usize) -> *mut u8 {
        bump();
        unsafe { System.realloc(ptr, layout, new) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

/// Start or stop counting this thread's allocations.
pub fn arm(on: bool) {
    ARMED.with(|m| m.set(on));
}

/// This thread's running count since the counter last reset (never reset by `arm(false)`).
pub fn count() -> usize {
    ALLOCS.load(Ordering::Relaxed)
}
