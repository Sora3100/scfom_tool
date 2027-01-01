//! Hard limit on the memory of this process, on every platform.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::io::Write;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

thread_local! { static JOB: Cell<(*const u8, usize)> = const { Cell::new((std::ptr::null(), 0)) }; }

/// Runs a job; its name is told if the memory runs out.
pub fn named<T>(name: &str, f: impl FnOnce() -> T) -> T {
    JOB.set((name.as_ptr(), name.len()));
    let r = f();
    JOB.set((std::ptr::null(), 0));
    r
}

/// Counts what is in use; a request over the limit fails and ends the program.
pub struct Capped { used: AtomicUsize, limit: usize }

impl Capped {
    pub const fn new(limit: usize) -> Self { Capped { used: AtomicUsize::new(0), limit } }

    fn take(&self, n: usize) -> bool {
        let ok = self.used.fetch_add(n, Relaxed).saturating_add(n) <= self.limit;
        if !ok {
            self.used.fetch_sub(n, Relaxed);
            let (p, n) = JOB.try_with(|j| j.get()).unwrap_or((std::ptr::null(), 0));
            if !p.is_null() {
                let _ = std::io::stderr().write_all(unsafe { std::slice::from_raw_parts(p, n) });
                let _ = std::io::stderr().write_all(b": out of memory\n");
            }
        }
        ok
    }
}

unsafe impl GlobalAlloc for Capped {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        if !self.take(l.size()) { return std::ptr::null_mut() }
        let p = unsafe { System.alloc(l) };
        if p.is_null() { self.used.fetch_sub(l.size(), Relaxed); }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) };
        self.used.fetch_sub(l.size(), Relaxed);
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        // both blocks can exist while the contents move
        if !self.take(n) { return std::ptr::null_mut() }
        let q = unsafe { System.realloc(p, l, n) };
        self.used.fetch_sub(if q.is_null() { n } else { l.size() }, Relaxed);
        q
    }
}
