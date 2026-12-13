#![forbid(unsafe_code)]

// why: an offline check of Vision and the shipped parser. Read only the supplied fixtures, never a live window or the rider's log.
#[cfg(debug_assertions)]
fn main() -> Result<(), String> {
    use spur::app::ride::read_interval;
    use spur_platform::{files, window_text};

    const MAX_FRAMES: usize = 100;
    const MAX_BYTES: u64 = 16 * 1024 * 1024;
    let mut count = 0usize;
    for path in std::env::args_os().skip(1).take(MAX_FRAMES) {
        let bytes = files::read(path.as_ref(), MAX_BYTES).map_err(|e| format!("{e:?}"))?;
        let labels = window_text::replay(&bytes).map_err(|e| format!("{e:?}"))?;
        count = count.saturating_add(1);
        println!("Frame {count}  {:?}", read_interval(&labels));
    }
    if count == 0 {
        return Err("Supply one or more Zwift images".to_owned());
    }
    Ok(())
}

#[cfg(not(debug_assertions))]
fn main() {}
