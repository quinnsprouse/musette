// why: AppKit can omit an executable launched directly by another program. Ask the kernel for this user's processes only. Compare exact executable basenames and never window titles, arguments or partial process names.
const PROC_UID_ONLY: u32 = 4;
const MAX_PROCESSES: usize = 4096;
const MAX_PATH: usize = 4096;

pub(super) fn find(names: &[&str]) -> Option<i32> {
    if names.is_empty() {
        return None;
    }
    let mut pids = [0i32; MAX_PROCESSES];
    let capacity = i32::try_from(size_of_val(&pids)).ok()?;
    // SAFETY: getuid takes no arguments and returns the user running this app.
    let user = unsafe { libc::getuid() };
    // SAFETY: libproc takes the buffer's capacity in bytes and returns the number of bytes written. PROC_UID_ONLY is the selector from sys/proc_info.h.
    let bytes =
        unsafe { libc::proc_listpids(PROC_UID_ONLY, user, pids.as_mut_ptr().cast(), capacity) };
    let count = usize::try_from(bytes).ok()?.checked_div(size_of::<i32>())?;
    let mut path = [0u8; MAX_PATH];
    let limit = u32::try_from(path.len()).ok()?;
    pids.iter()
        .take(count)
        .copied()
        .filter(|pid| *pid > 0)
        .find(|pid| {
            // SAFETY: the path buffer has PROC_PIDPATHINFO_MAXSIZE bytes. Ignore a process that disappeared between the two calls.
            let size = unsafe { libc::proc_pidpath(*pid, path.as_mut_ptr().cast(), limit) };
            let Some(bytes) = usize::try_from(size).ok().and_then(|n| path.get(..n)) else {
                return false;
            };
            let basename = bytes
                .rsplit(|byte| *byte == b'/')
                .next()
                .unwrap_or_default();
            names
                .iter()
                .any(|name| !name.is_empty() && name.as_bytes() == basename)
        })
}
