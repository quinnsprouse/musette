pub mod install;
pub mod tools;

use std::{
    io::Read,
    process::{Command, Stdio},
    sync::mpsc,
    thread,
    time::Duration,
};

pub const MAX_RESPONSE: usize = 64 * 1024;
const TIMEOUT: &str = "15";
// why: a host's link to its newest file redirects to the file, as a GitHub release's latest/download link does; each hop must be HTTPS too.
const REDIRECTS: &str = "5";
const POLL: Duration = Duration::from_millis(50);
const CHUNK: usize = 4096;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Offline,
    TimedOut,
    Unavailable,
    Refused,
    TooLarge,
    Interrupted,
}

pub fn https(url: &str) -> bool {
    url.strip_prefix("https://").is_some_and(|rest| {
        !rest.is_empty()
            && !rest.starts_with('/')
            && !rest.chars().any(|c| c.is_whitespace() || c.is_control())
    })
}

// why: curl's exit code for an HTTP error changes with its other options (a 404 ends as a receive failure beside a size limit), and the status it reports doesn't, so the status is read first.
pub fn exit_refusal(code: i32, status: u16) -> Refusal {
    match (status, code) {
        (500.. | 429, _) => Refusal::Unavailable,
        (400..=499, _) => Refusal::Refused,
        (_, 5..=7) => Refusal::Offline,
        (_, 28) => Refusal::TimedOut,
        (_, 63) => Refusal::TooLarge,
        // why: a transfer that started and broke off: a partial file, an empty reply, a failed send or receive.
        (_, 18 | 52 | 55 | 56) => Refusal::Interrupted,
        _ => Refusal::Refused,
    }
}

pub fn get(url: &str, cancelled: &dyn Fn() -> bool) -> Result<Vec<u8>, Refusal> {
    if !https(url) {
        return Err(Refusal::Refused);
    }
    if cancelled() {
        return Err(Refusal::Interrupted);
    }
    let child = Command::new("/usr/bin/curl")
        .args([
            "--disable",
            "--globoff",
            "--silent",
            "--fail",
            "--location",
            "--max-redirs",
            REDIRECTS,
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--max-time",
            TIMEOUT,
            "--max-filesize",
            &MAX_RESPONSE.to_string(),
            "--write-out",
            "%{stderr}%{http_code}",
            "--url",
            url,
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|_error| Refusal::Refused)?;
    read_child(child, cancelled)
}

fn read_child(
    mut child: std::process::Child,
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<u8>, Refusal> {
    let stdout = child.stdout.take().ok_or(Refusal::Interrupted)?;
    // why: one scoped reader and one bounded slot let the owner kill and reap curl even while a pipe read is blocked.
    thread::scope(|scope| {
        let (send, receive) = mpsc::sync_channel(1);
        scope.spawn(move || {
            let mut stdout = stdout;
            loop {
                let mut chunk = [0; CHUNK];
                let read = stdout.read(&mut chunk);
                let done = !matches!(read, Ok(n) if n > 0);
                if send
                    .send(read.map(|n| chunk.get(..n).unwrap_or_default().to_vec()))
                    .is_err()
                    || done
                {
                    break;
                }
            }
        });
        let mut bytes = Vec::new();
        let result = loop {
            if cancelled() {
                break Err(Refusal::Interrupted);
            }
            match receive.recv_timeout(POLL) {
                Ok(Ok(chunk)) if chunk.is_empty() => break Ok(()),
                Ok(Ok(chunk)) => {
                    if bytes.len().saturating_add(chunk.len()) > MAX_RESPONSE {
                        break Err(Refusal::TooLarge);
                    }
                    bytes.extend(chunk);
                }
                Ok(Err(_)) => break Err(Refusal::Interrupted),
                Err(mpsc::RecvTimeoutError::Timeout) => continue,
                Err(mpsc::RecvTimeoutError::Disconnected) => break Err(Refusal::Interrupted),
            }
        };
        if result.is_err() {
            let _killed = child.kill();
        }
        drop(receive);
        let status = child.wait().map_err(|_error| Refusal::Interrupted)?;
        result?;
        // why: curl writes only its three-digit HTTP status to stderr; cap even that read.
        const MAX_STATUS: u64 = 16;
        let mut http = String::new();
        if let Some(stderr) = child.stderr.take() {
            let _read = stderr.take(MAX_STATUS).read_to_string(&mut http);
        }
        // why: curl 8.7 ends a transfer of unknown length at the size limit with a receive failure, not its own too-large code.
        if !status.success() && bytes.len() >= MAX_RESPONSE {
            return Err(Refusal::TooLarge);
        }
        if !status.success() {
            return Err(exit_refusal(
                status.code().unwrap_or(-1),
                http.parse().unwrap_or(0),
            ));
        }
        Ok(bytes)
    })
}

pub fn open(url: &str) -> Result<(), Refusal> {
    if !https(url) {
        return Err(Refusal::Refused);
    }
    Command::new("/usr/bin/open")
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|_error| Refusal::Refused)
        .and_then(|s| {
            if s.success() {
                Ok(())
            } else {
                Err(Refusal::Refused)
            }
        })
}
