// Measurement executable only. Linux x86_64 defines time_t and long as i64.
#[cfg(not(all(
    target_arch = "x86_64",
    target_os = "linux",
    target_pointer_width = "64"
)))]
compile_error!("The CPU clock probe requires Linux x86_64.");

#[repr(C)]
struct Timespec {
    seconds: i64,
    nanos: i64,
}

// SAFETY: Linux x86-64 LP64 uses a 32-bit clockid_t and two signed
// 64-bit fields in struct timespec. The target guard excludes x32.
unsafe extern "C" {
    fn clock_gettime(clock: i32, out: *mut Timespec) -> i32;
}

pub fn now() -> u64 {
    read(3).expect("CLOCK_THREAD_CPUTIME_ID")
}

fn read(clock: i32) -> Result<u64, std::io::Error> {
    let mut t = Timespec {
        seconds: 0,
        nanos: 0,
    };
    // SAFETY: t is initialized, aligned and exclusively borrowed for this call.
    // The Linux clock_gettime ABI writes one timespec and retains no pointer.
    if unsafe { clock_gettime(clock, &mut t) } != 0 {
        return Err(std::io::Error::last_os_error());
    }
    assert!(t.seconds >= 0 && (0..1_000_000_000).contains(&t.nanos));
    Ok(t.seconds as u64 * 1_000_000_000 + t.nanos as u64)
}

#[test]
fn clock_advances_and_rejects_an_invalid_id() {
    let start = now();
    assert!(read(i32::MAX).is_err());
    assert!(now() > start);
}
