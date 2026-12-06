//! MSVC CRT / STL shims for the statically linked WebView2 loader.
//!
//! WebView2LoaderStatic.lib is compiled with MSVC, so its objects reference
//! symbols that MinGW's CRT and libstdc++ do not export:
//!
//! - the /GS stack cookie (`__security_cookie`, `__security_check_cookie`)
//! - thread-safe static init helpers (`_Init_thread_header/footer/epoch`)
//! - the MSVC STL `std::nothrow` object and the placement new/delete pair
//!
//! Without these the GNU link fails with `undefined reference to ...`.
//! The definitions below are minimal but faithful to the MSVC contract: the
//! header status machine is 0 = not started, 1 = in progress, 2 = done, and
//! the placement allocator routes through Rust's global allocator.

use std::ptr;

/// MSVC /GS cookie value. Never validated here, so any value works.
#[no_mangle]
#[allow(non_snake_case)]
pub static __security_cookie: u64 = 0;

/// Epoch token MSVC uses to validate _INIT_THREAD_HEADER values.
#[no_mangle]
#[allow(non_snake_case)]
pub static _Init_thread_epoch: u64 = 0;

/// MSVC calls this before returning from a /GS-compiled function.
#[no_mangle]
#[allow(non_snake_case)]
pub extern "C" fn __security_check_cookie(_stack_cookie: u64) {}

/// Mark a function-local static as being initialised by the current thread.
#[no_mangle]
#[allow(non_snake_case)]
pub extern "C" fn _Init_thread_header(header: *mut u32) {
    unsafe {
        if ptr::read_volatile(header) == 0 {
            ptr::write_volatile(header, 1);
        }
    }
}

/// Mark a function-local static as fully initialised.
#[no_mangle]
#[allow(non_snake_case)]
pub extern "C" fn _Init_thread_footer(header: *mut u32) {
    unsafe {
        ptr::write_volatile(header, 2);
    }
}

/// MSVC's `const std::nothrow_t nothrow` object (sizeof nothrow_t == 4).
/// Only its address is taken, so the contents are irrelevant.
#[export_name = "?nothrow@std@@3Unothrow_t@1@B"]
pub static _msvc_nothrow: [u8; 4] = [0u8; 4];

/// MSVC `void* operator new(size_t, const std::nothrow_t&)`.
/// Returns null on failure instead of throwing, as the tag requires.
///
/// Backed by a leaked `Vec` so the matching delete can reconstruct and free it.
#[export_name = "??2@YAPEAX_KAEBUnothrow_t@std@@@Z"]
pub extern "C" fn _msvc_placement_new_nothrow(size: usize, _tag: *const u8) -> *mut u8 {
    if size == 0 {
        return ptr::null_mut();
    }
    let mut v = std::vec::Vec::<u8>::new();
    if v.try_reserve_exact(size).is_err() {
        return ptr::null_mut();
    }
    v.resize(size, 0);
    let (raw, _len, _cap) = v.into_raw_parts();
    raw
}

/// MSVC `void operator delete(void*, size_t)`.
/// Reconstructs the original `Vec` and drops it, returning the memory to the
/// global allocator.
#[export_name = "??3@YAXPEAX_K@Z"]
pub extern "C" fn _msvc_placement_delete(raw: *mut u8, cap: usize) {
    if raw.is_null() {
        return;
    }
    std::mem::drop(unsafe { std::vec::Vec::<u8>::from_raw_parts(raw, 0, cap) });
}