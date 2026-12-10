use super::install::Stop;
use super::{REDIRECTS, Refusal, TIMEOUT, exit_refusal};
use std::{
    fs,
    io::Read,
    path::Path,
    process::{Command, ExitStatus, Stdio},
    thread,
    time::{Duration, Instant},
};

pub const MAX_ARCHIVE: u64 = 256 * 1024 * 1024;
// why: the whole download, on a slow connection too; the first answer still has to come within the feed's own limit.
const ARCHIVE_TIME: &str = "300";
const DOWNLOAD_LIMIT: Duration = Duration::from_secs(330);
const TOOL_LIMIT: Duration = Duration::from_secs(120);
const POLL: Duration = Duration::from_millis(50);
// why: each tool here prints a line or two; a tool that prints more than a pipe holds is stopped by its time limit, never waited on.
const MAX_OUTPUT: u64 = 64 * 1024;
const MAX_LISTING: u64 = 4 * 1024 * 1024;

pub(super) struct Ran {
    pub status: ExitStatus,
    pub out: String,
    pub err: String,
}

// why: every step is one of macOS's own tools at its full path, given its arguments one by one and never through a shell, so nothing read from the feed or the archive is ever parsed as a command.
pub(super) fn run(
    command: &mut Command,
    out: Option<fs::File>,
    limit: Duration,
    cancelled: &dyn Fn() -> bool,
) -> Result<Ran, Stop> {
    let stdout = out.map_or_else(Stdio::piped, Stdio::from);
    let mut child = command
        .stdin(Stdio::null())
        .stdout(stdout)
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|_error| Stop::Interrupted)?;
    let started = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if !cancelled() && started.elapsed() < limit => thread::sleep(POLL),
            Ok(None) | Err(_) => {
                let _killed = child.kill();
                let _reaped = child.wait();
                return Err(Stop::Interrupted);
            }
        }
    };
    let mut ran = Ran {
        status,
        out: String::new(),
        err: String::new(),
    };
    if let Some(pipe) = child.stdout.take() {
        let _read = pipe.take(MAX_OUTPUT).read_to_string(&mut ran.out);
    }
    if let Some(pipe) = child.stderr.take() {
        let _read = pipe.take(MAX_OUTPUT).read_to_string(&mut ran.err);
    }
    Ok(ran)
}

pub(super) fn download(url: &str, to: &Path, cancelled: &dyn Fn() -> bool) -> Result<(), Stop> {
    let max = MAX_ARCHIVE.to_string();
    let mut curl = Command::new("/usr/bin/curl");
    curl.args([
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
        "--connect-timeout",
        TIMEOUT,
        "--max-time",
        ARCHIVE_TIME,
        "--max-filesize",
        &max,
        "--write-out",
        "%{stderr}%{http_code}",
        "--output",
    ])
    .arg(to)
    .args(["--url", url]);
    let ran = run(&mut curl, None, DOWNLOAD_LIMIT, cancelled)?;
    if !ran.status.success() {
        return Err(Stop::Download(exit_refusal(
            ran.status.code().unwrap_or(-1),
            ran.err.trim().parse().unwrap_or(0),
        )));
    }
    let size = fs::metadata(to)
        .map_err(|_error| Stop::Download(Refusal::Interrupted))?
        .len();
    if size == 0 || size > MAX_ARCHIVE {
        return Err(Stop::Download(Refusal::TooLarge));
    }
    Ok(())
}

// why: the archive is unpacked before its signature can be checked, so its list of entries is read first: only files and folders, each at a path that stays inside the folder it is unpacked into. A link, a device or a path that climbs out stops the update.
pub(super) fn listed(zip: &Path, list: &Path, cancelled: &dyn Fn() -> bool) -> Result<(), Stop> {
    let file = fs::File::create(list).map_err(|_error| Stop::Unpacked)?;
    let mut zipinfo = Command::new("/usr/bin/zipinfo");
    zipinfo.arg("-s").arg(zip);
    let ran = run(&mut zipinfo, Some(file), TOOL_LIMIT, cancelled)?;
    let mut listing = String::new();
    let read = fs::File::open(list)
        .map_err(|_error| Stop::Unpacked)?
        .take(MAX_LISTING)
        .read_to_string(&mut listing)
        .map_err(|_error| Stop::Unpacked)?;
    let whole = u64::try_from(read).is_ok_and(|read| read < MAX_LISTING);
    if ran.status.success() && whole && entries_stay_inside(&listing) {
        Ok(())
    } else {
        Err(Stop::Unpacked)
    }
}

// why: zipinfo's short listing: the archive's name, its size, one line for each entry, then a count. An entry's line starts with its kind, as ls prints it, and ends with its path after eight columns.
pub fn entries_stay_inside(listing: &str) -> bool {
    let mut lines = listing.lines();
    let (Some(name), Some(size), Some(count)) = (lines.next(), lines.next(), lines.next_back())
    else {
        return false;
    };
    name.starts_with("Archive:")
        && size.starts_with("Zip file size:")
        && count.starts_with(|c: char| c.is_ascii_digit())
        && lines.all(entry_stays_inside)
}

const COLUMNS_BEFORE_PATH: usize = 8;

fn entry_stays_inside(line: &str) -> bool {
    if !line.starts_with(['-', 'd']) {
        return false;
    }
    let mut rest = line;
    for _ in 0..COLUMNS_BEFORE_PATH {
        let column = rest.trim_start_matches(' ');
        let Some((_, after)) = column.split_once(' ') else {
            return false;
        };
        rest = after;
    }
    let path = rest.trim_start_matches(' ');
    !path.is_empty()
        && !path.starts_with('/')
        && !path.contains('\\')
        && path.split('/').all(|part| part != "..")
}

pub(super) fn unpack(zip: &Path, into: &Path, cancelled: &dyn Fn() -> bool) -> Result<(), Stop> {
    let mut ditto = Command::new("/usr/bin/ditto");
    ditto.args(["-x", "-k"]).arg(zip).arg(into);
    match run(&mut ditto, None, TOOL_LIMIT, cancelled)? {
        ran if ran.status.success() => Ok(()),
        _ => Err(Stop::Unpacked),
    }
}

pub(super) struct Signer {
    pub identifier: String,
    pub team: String,
}

// why: both names go into the requirement the new copy must meet, between quotes, so each is held to the letters an identifier or a team can have. An unsigned or ad hoc copy has no team and can't update itself.
pub(super) fn signer(bundle: &Path) -> Option<Signer> {
    let mut codesign = Command::new("/usr/bin/codesign");
    codesign.args(["-d", "--verbose=2"]).arg(bundle);
    let ran = run(&mut codesign, None, TOOL_LIMIT, &|| false).ok()?;
    if !ran.status.success() {
        return None;
    }
    let field = |name: &str| {
        ran.err
            .lines()
            .find_map(|line| line.strip_prefix(name))
            .map(str::to_string)
    };
    let identifier = field("Identifier=")?;
    let team = field("TeamIdentifier=")?;
    let named = !identifier.is_empty()
        && identifier
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-');
    let teamed = team.len() == 10 && team.chars().all(|c| c.is_ascii_alphanumeric());
    (named && teamed).then_some(Signer { identifier, team })
}

// why: the new copy must be the same app from the same Developer ID team as the one running, whole and unchanged, and one macOS itself would open: notarized and not revoked. Nothing else about where it came from is trusted.
pub(super) fn trusted(
    bundle: &Path,
    signer: &Signer,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), Stop> {
    let requirement = format!(
        "=identifier \"{}\" and anchor apple generic and certificate 1[field.1.2.840.113635.100.6.2.6] exists and certificate leaf[field.1.2.840.113635.100.6.1.13] exists and certificate leaf[subject.OU] = \"{}\"",
        signer.identifier, signer.team
    );
    let mut codesign = Command::new("/usr/bin/codesign");
    codesign
        .args(["--verify", "--deep", "--strict", "-R", &requirement])
        .arg(bundle);
    let mut spctl = Command::new("/usr/sbin/spctl");
    spctl.args(["--assess", "--type", "execute"]).arg(bundle);
    for tool in [&mut codesign, &mut spctl] {
        if !run(tool, None, TOOL_LIMIT, cancelled)?.status.success() {
            return Err(Stop::Untrusted);
        }
    }
    Ok(())
}

pub(super) fn version(bundle: &Path, cancelled: &dyn Fn() -> bool) -> Result<String, Stop> {
    let mut plutil = Command::new("/usr/bin/plutil");
    plutil
        .args(["-extract", "CFBundleShortVersionString", "raw", "-o", "-"])
        .arg(bundle.join("Contents/Info.plist"));
    let ran = run(&mut plutil, None, TOOL_LIMIT, cancelled)?;
    if ran.status.success() {
        Ok(ran.out.trim().to_string())
    } else {
        Err(Stop::WrongVersion)
    }
}
