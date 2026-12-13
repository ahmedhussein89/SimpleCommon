//! Process self-measurement for `--budget` (the only `unsafe` in this crate lives here).

use std::time::Duration;

/// Defaults `WGPU_BACKEND` to `dx12` on Windows unless the user set it (no-op elsewhere).
/// DX12 idles at half the RSS of wgpu's default (all backends enumerated) and starts faster.
/// Call it as the very first statement of `main`, before any other thread exists.
pub fn default_wgpu_backend() {
    #[cfg(windows)]
    if std::env::var_os("WGPU_BACKEND").is_none() {
        // SAFETY: documented to run first in `main`, when no other thread exists yet, so
        // nothing reads the environment concurrently.
        unsafe { std::env::set_var("WGPU_BACKEND", "dx12") };
    }
}

/// CPU time (user + kernel) used so far by this process.
#[cfg(windows)]
pub fn cpu_time() -> Option<Duration> {
    use windows_sys::Win32::{
        Foundation::FILETIME,
        System::Threading::{GetCurrentProcess, GetProcessTimes},
    };
    let zero = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };
    let (mut created, mut exited, mut kernel, mut user) = (zero, zero, zero, zero);
    // SAFETY: `GetCurrentProcess` returns a valid pseudo-handle and all four
    // out-pointers refer to writable FILETIMEs.
    let ok = unsafe {
        GetProcessTimes(
            GetCurrentProcess(),
            &mut created,
            &mut exited,
            &mut kernel,
            &mut user,
        )
    };
    let ticks = |t: FILETIME| (u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime);
    // FILETIME counts 100 ns intervals.
    (ok != 0).then(|| Duration::from_nanos((ticks(kernel) + ticks(user)) * 100))
}

/// Peak resident set size of this process in MB.
#[cfg(windows)]
pub fn peak_rss_mb() -> Option<f64> {
    use windows_sys::Win32::System::{
        ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS},
        Threading::GetCurrentProcess,
    };
    let mut c = PROCESS_MEMORY_COUNTERS {
        cb: std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
        // SAFETY: PROCESS_MEMORY_COUNTERS is plain data; all-zero is valid.
        ..unsafe { std::mem::zeroed() }
    };
    // SAFETY: `GetCurrentProcess` returns a valid pseudo-handle and `c` is a writable,
    // properly sized PROCESS_MEMORY_COUNTERS with `cb` set to its size.
    let ok = unsafe { GetProcessMemoryInfo(GetCurrentProcess(), &mut c, c.cb) };
    (ok != 0).then(|| c.PeakWorkingSetSize as f64 / (1024.0 * 1024.0))
}

/// CPU time (user + kernel) used so far by this process (assumes 100 ticks/s).
#[cfg(not(windows))]
pub fn cpu_time() -> Option<Duration> {
    let stat = std::fs::read_to_string("/proc/self/stat").ok()?;
    // Skip past the ')' ending the command name; utime and stime are fields 14 and 15.
    let rest: Vec<&str> = stat[stat.rfind(')')? + 1..].split_whitespace().collect();
    let ticks: u64 = rest.get(11)?.parse::<u64>().ok()? + rest.get(12)?.parse::<u64>().ok()?;
    Some(Duration::from_millis(ticks * 10))
}

/// Peak resident set size of this process in MB (`VmHWM`).
#[cfg(not(windows))]
pub fn peak_rss_mb() -> Option<f64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let kb: f64 = status
        .lines()
        .find_map(|l| l.strip_prefix("VmHWM:"))?
        .split_whitespace()
        .next()?
        .parse()
        .ok()?;
    Some(kb / 1024.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_own_process() {
        // Burn a little CPU so the counters are non-zero on coarse clocks.
        let t = std::time::Instant::now();
        while t.elapsed() < Duration::from_millis(30) {}
        assert!(cpu_time().is_some());
        assert!(peak_rss_mb().is_some_and(|mb| mb > 0.0));
    }
}
