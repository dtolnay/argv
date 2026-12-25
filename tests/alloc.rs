#![cfg(all(
    any(all(target_os = "linux", target_env = "gnu"), target_os = "macos"),
    not(miri)
))]

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

struct CountingAlloc;
static COUNT: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        COUNT.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: CountingAlloc = CountingAlloc;

#[test]
fn test_no_alloc() {
    let before = COUNT.load(Ordering::Relaxed);
    let args = argv::iter().count();
    let after = COUNT.load(Ordering::Relaxed);
    assert!(args > 0);
    assert_eq!(after, before);
}
