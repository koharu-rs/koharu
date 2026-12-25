use std::ffi::c_int;

/// `value`, or a quarter of the field's limit if that's less, which leaves room
/// for CEF to add fields up.
fn clamp(value: usize) -> c_int {
    value.min((c_int::MAX / 4) as usize) as c_int
}

// Official CEF Linux builds call glibc's legacy 32-bit mallinfo(). Exporting
// the symbol from the executable keeps CEF's diagnostic field arithmetic from
// overflowing once Koharu's in-process ML heap grows beyond 2 GiB.
#[unsafe(no_mangle)]
pub extern "C" fn mallinfo() -> libc::mallinfo {
    // SAFETY: mallinfo2 takes no arguments and returns its statistics by value.
    let info = unsafe { libc::mallinfo2() };
    libc::mallinfo {
        arena: clamp(info.arena),
        ordblks: clamp(info.ordblks),
        smblks: clamp(info.smblks),
        hblks: clamp(info.hblks),
        hblkhd: clamp(info.hblkhd),
        usmblks: clamp(info.usmblks),
        fsmblks: clamp(info.fsmblks),
        uordblks: clamp(info.uordblks),
        fordblks: clamp(info.fordblks),
        keepcost: clamp(info.keepcost),
    }
}
