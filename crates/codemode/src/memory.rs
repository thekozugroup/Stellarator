//! The memory limit of a sandbox's QuickJS runtime, kept by its allocator.
//!
//! QuickJS's own limit (`JS_SetMemoryLimit`) refuses an allocation before it reaches the
//! allocator, and then throws an `InternalError: out of memory`; when that error cannot be made
//! either, it throws `null`. Code that reads the thrown value cannot tell the two from any other
//! error. So the runtimes here run without QuickJS's limit, on an allocator that keeps the limit
//! itself and records that it refused an allocation: whatever was thrown, the host knows for
//! certain that the code hit the limit.

use std::cell::Cell;
use std::ptr;
use std::rc::Rc;

use rquickjs::allocator::{Allocator, RustAllocator};
use rquickjs::Runtime;

/// What [`RustAllocator`] adds to each allocation: a header of 8 bytes, and the size rounded up to
/// a multiple of 8.
fn footprint(size: usize) -> usize {
    size.div_ceil(8).saturating_mul(8).saturating_add(8)
}

/// A runtime's memory: how much is in use, its limit, and whether an allocation was refused.
#[derive(Debug)]
pub(crate) struct Memory {
    limit: Cell<usize>,
    used: Cell<usize>,
    refused: Cell<bool>,
}

impl Memory {
    /// The limit from now on: what is already allocated stays, and nothing more is given past it.
    pub(crate) fn set_limit(&self, bytes: usize) {
        self.limit.set(bytes);
    }

    /// Bytes allocated now.
    pub(crate) fn used(&self) -> usize {
        self.used.get()
    }

    /// An allocation was refused since the last [`Memory::clear_refused`].
    pub(crate) fn refused(&self) -> bool {
        self.refused.get()
    }

    pub(crate) fn clear_refused(&self) {
        self.refused.set(false);
    }

    fn reserve(&self, bytes: usize) -> bool {
        match self.used.get().checked_add(bytes) {
            Some(total) if total <= self.limit.get() => {
                self.used.set(total);
                true
            }
            _ => {
                self.refused.set(true);
                false
            }
        }
    }

    fn release(&self, bytes: usize) {
        self.used.set(self.used.get().saturating_sub(bytes));
    }
}

/// Rust's allocator, counted against a [`Memory`].
struct Counted(Rc<Memory>);

// SAFETY: every pointer comes from RustAllocator, which meets the trait's rules; this only refuses
// some allocations (a null pointer, which the trait allows) and counts the others.
unsafe impl Allocator for Counted {
    fn alloc(&mut self, size: usize) -> *mut u8 {
        let need = footprint(size);
        if !self.0.reserve(need) {
            return ptr::null_mut();
        }
        let p = RustAllocator.alloc(size);
        if p.is_null() {
            self.0.release(need);
        }
        p
    }

    fn calloc(&mut self, count: usize, size: usize) -> *mut u8 {
        let Some(total) = count.checked_mul(size) else {
            self.0.refused.set(true);
            return ptr::null_mut();
        };
        if total == 0 {
            return ptr::null_mut();
        }
        let need = footprint(total);
        if !self.0.reserve(need) {
            return ptr::null_mut();
        }
        let p = RustAllocator.calloc(count, size);
        if p.is_null() {
            self.0.release(need);
        }
        p
    }

    unsafe fn dealloc(&mut self, ptr: *mut u8) {
        // SAFETY: the caller hands back a pointer this allocator gave.
        let size = unsafe { RustAllocator::usable_size(ptr) } + 8;
        unsafe { RustAllocator.dealloc(ptr) };
        self.0.release(size);
    }

    unsafe fn realloc(&mut self, ptr: *mut u8, new_size: usize) -> *mut u8 {
        // SAFETY: as in dealloc.
        let old = unsafe { RustAllocator::usable_size(ptr) } + 8;
        let new = footprint(new_size);
        if new > old && !self.0.reserve(new - old) {
            // The old block stays as it was, as realloc's failure leaves it.
            return ptr::null_mut();
        }
        let p = unsafe { RustAllocator.realloc(ptr, new_size) };
        if p.is_null() {
            if new > old {
                self.0.release(new - old);
            }
        } else if new < old {
            self.0.release(old - new);
        }
        p
    }

    unsafe fn usable_size(ptr: *mut u8) -> usize {
        // SAFETY: as in dealloc.
        unsafe { RustAllocator::usable_size(ptr) }
    }
}

/// A runtime whose memory is limited to `limit` bytes by its allocator, and that memory.
pub(crate) fn runtime(limit: usize) -> rquickjs::Result<(Runtime, Rc<Memory>)> {
    let memory = Rc::new(Memory { limit: Cell::new(limit), used: Cell::new(0), refused: Cell::new(false) });
    let rt = Runtime::new_with_alloc(Counted(memory.clone()))?;
    Ok((rt, memory))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_allocator_keeps_the_limit_and_says_when_it_refused() {
        let (rt, memory) = runtime(16 << 20).unwrap();
        let ctx = rquickjs::Context::full(&rt).unwrap();
        let base = memory.used();
        assert!(base > 0 && !memory.refused());
        ctx.with(|ctx| {
            let n: usize = ctx.eval("'x'.repeat(1 << 20).length").unwrap();
            assert_eq!(n, 1 << 20);
        });
        assert!(!memory.refused());
        // Over the limit: refused, whatever QuickJS throws for it.
        ctx.with(|ctx| {
            let grown: rquickjs::Result<()> = ctx.eval("(() => { const a = []; for (;;) a.push('x'.repeat(1 << 16) + a.length); })()");
            assert!(grown.is_err());
            let _ = ctx.catch();
        });
        assert!(memory.refused() && memory.used() <= 16 << 20);
        memory.clear_refused();
        rt.run_gc();
        assert!(memory.used() < 4 << 20, "{}", memory.used());
        // More room: the same allocation is given.
        memory.set_limit(64 << 20);
        ctx.with(|ctx| {
            let n: usize = ctx.eval("'y'.repeat(20 << 20).length").unwrap();
            assert_eq!(n, 20 << 20);
        });
        assert!(!memory.refused());
    }
}
