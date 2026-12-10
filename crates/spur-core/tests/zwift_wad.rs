#![forbid(unsafe_code)]

use spur_core::zwift_wad::{
    Entry, HEADER_BYTES, MAX_NAME_BYTES, MAX_UNPACKED_BYTES, VERSION, WadError, checksum, entries,
    unpack,
};

const TABLE_BYTES: usize = 8_192;
const ENTRY_HEADER_BYTES: usize = 0xC0;

fn le(value: usize) -> [u8; 4] {
    u32::try_from(value).unwrap_or(u32::MAX).to_le_bytes()
}

// why: an archive file around a stream, with the header saying what `body` is. A test that wants a refusal passes a `body` the stream does not unpack to.
fn file_with(stream: &[u8], body: &[u8], version: u32) -> Vec<u8> {
    let mut file = b"ZWF!".to_vec();
    file.resize(0xF0, 0);
    file.extend(checksum(body).to_le_bytes());
    file.extend(version.to_le_bytes());
    file.extend(le(body.len()));
    file.extend(le(stream.len()));
    file.extend(stream);
    file
}

fn file(stream: &[u8], body: &[u8]) -> Vec<u8> {
    file_with(stream, body, VERSION)
}

// why: one literal run with the widest count, which holds any body; its count bytes arrive low, then two zeros, then top, second, third.
fn stored(body: &[u8]) -> Vec<u8> {
    let [low, second, third, top] = le(body.len());
    let mut stream = vec![0, low, 0, 0, top, second, third];
    stream.extend(body);
    stream
}

fn patterned(len: usize) -> Vec<u8> {
    (0..len)
        .map(|index| u8::try_from(index.wrapping_mul(7).wrapping_add(3) % 251).unwrap_or(0))
        .collect()
}

// why: the body of an archive holding these entries: the empty table of hash buckets, then each entry on a 64-byte boundary with a link to the next that counts from the start of the file.
fn body_of(items: &[(&[u8], &[u8])]) -> Vec<u8> {
    let mut body = vec![0; TABLE_BYTES];
    for (index, (name, data)) in items.iter().enumerate() {
        let start = body.len();
        let end = start
            .saturating_add(ENTRY_HEADER_BYTES)
            .saturating_add(data.len())
            .next_multiple_of(0x40);
        let last = index.saturating_add(1) == items.len();
        let link = if last {
            0
        } else {
            end.saturating_add(HEADER_BYTES)
        };
        body.extend([0; 4]);
        body.extend(*name);
        body.resize(start.saturating_add(0x68), 0);
        body.extend(le(data.len()));
        body.resize(start.saturating_add(0x78), 0);
        body.extend(u64::try_from(link).unwrap_or(0).to_le_bytes());
        body.resize(start.saturating_add(ENTRY_HEADER_BYTES), 0);
        body.extend(*data);
        body.resize(end, 0);
    }
    body
}

fn names(body: &[u8]) -> Vec<&str> {
    entries(body).map(|entry| entry.name).collect()
}

// why: each stream was also unpacked by a Python port of the game's routine, checked against all 207 archives of a Zwift 1.126 install; the expected bytes are its output.
#[test]
fn each_token_form_unpacks_as_the_game_does() {
    let cases: [(&[u8], &[u8]); 8] = [
        (b"\x02abcd\x00\x04", b"abcdabcd"),
        (b"\x02abcd\x01\x04x", b"abcdabcdx"),
        (b"\x02abcd\x02\x04xy\x20\x06", b"abcdabcdxyabcdx"),
        (b"\x06abcdefgh\xC2\x03\x08\x00\x02", b"abcdefghabcdefefef"),
        (b"\x06abcdefgh\xE2\x00\x08", b"abcdefghabcde"),
        (
            b"\x06abcdefgh\xE0\x01\x00\x08",
            b"abcdefghabcdefghabcdefghabc",
        ),
        (
            b"\x06abcdefgh\xE0\x00\x00\x14\x00\x08",
            b"abcdefghabcdefghabcdefghabcd",
        ),
        (
            b"\x06abcdefgh\xE0\x00\x00\x00\x00\x08\x01xyz",
            b"abcdefghxyz",
        ),
    ];
    for (stream, body) in cases {
        assert_eq!(unpack(&file(stream, body)), Ok(body.to_vec()), "{stream:?}");
    }
}

#[test]
fn long_literal_counts_are_read_in_the_games_byte_order() {
    let short = patterned(260);
    let mut stream = vec![0x00, 0x04, 0x01];
    stream.extend(&short);
    assert_eq!(unpack(&file(&stream, &short)), Ok(short));

    let long = patterned(65_539);
    let mut stream = vec![0x00, 0x03, 0x00, 0x01, 0x00];
    stream.extend(&long);
    assert_eq!(unpack(&file(&stream, &long)), Ok(long));

    let widest = patterned(70_000);
    assert_eq!(unpack(&file(&stored(&widest), &widest)), Ok(widest));
}

#[test]
fn a_far_match_reaches_past_sixteen_kibibytes() {
    let literals = patterned(20_000);
    let mut stream = vec![0x00, 0x20, 0x4E];
    stream.extend(&literals);
    stream.extend([0xF1, 0x0C, 0x88]);
    let from = 20_000_usize.saturating_sub(16_384 + 0x388);
    let mut body = literals.clone();
    body.extend(literals.iter().skip(from).take(4));
    assert_eq!(unpack(&file(&stream, &body)), Ok(body));
}

#[test]
fn the_checksum_starts_its_register_at_zero() {
    assert_eq!(checksum(b""), 0xFFFF_FFFF);
    assert_eq!(checksum(b"abcdabcd"), 0xD183_BC62);
    assert_eq!(checksum(b"Musette"), 0x1635_03B3);
}

#[test]
fn a_file_that_is_not_this_archive_is_refused() {
    let good = file(b"\x02abcd\x00\x04", b"abcdabcd");
    assert_eq!(unpack(b"ZWF"), Err(WadError::NotAnArchive));
    assert_eq!(unpack(b"<workout_file>"), Err(WadError::NotAnArchive));
    assert_eq!(unpack(b"ZWF!"), Err(WadError::Truncated));
    assert_eq!(
        unpack(&file_with(b"\x02abcd\x00\x04", b"abcdabcd", 10)),
        Err(WadError::UnknownVersion(10))
    );
    let cut: Vec<u8> = good
        .iter()
        .copied()
        .take(good.len().saturating_sub(1))
        .collect();
    assert_eq!(unpack(&cut), Err(WadError::Truncated));
    let mut huge = good.clone();
    if let Some(size) = huge.get_mut(0xF8..0xFC) {
        size.copy_from_slice(&le(MAX_UNPACKED_BYTES.saturating_add(1)));
    }
    assert_eq!(unpack(&huge), Err(WadError::TooBig));
}

#[test]
fn a_damaged_stream_is_refused_and_never_outgrows_the_header() {
    assert_eq!(
        unpack(&file(b"\x02abcd\x00\x04", b"abcdabcdx")),
        Err(WadError::WrongSize)
    );
    assert_eq!(
        unpack(&file(b"\x02abcd\x00\x04", b"abcd")),
        Err(WadError::BadStream)
    );
    for stream in [
        &b"\x02abcd\x00\x05"[..],
        b"\x02abcd\x00\x00",
        b"\x02abcd\xC0",
        b"\x09abcd",
        b"",
    ] {
        assert_eq!(
            unpack(&file(stream, b"abcdabcd")),
            Err(WadError::BadStream),
            "{stream:?}"
        );
    }
    let mut wrong = file(b"\x02abcd\x00\x04", b"abcdabcd");
    if let Some(byte) = wrong.get_mut(0xF0) {
        *byte ^= 1;
    }
    assert_eq!(unpack(&wrong), Err(WadError::WrongChecksum));
}

#[test]
fn entries_come_in_file_order_with_their_names_and_data() {
    let body = body_of(&[
        (b"Workouts/Made Up/one.xml", b"<workout_file />"),
        (b"Workouts/Made Up/two.xml", b""),
        (b"TrainingPlans/three.xml", &[7; 200]),
    ]);
    let found: Vec<Entry<'_>> = entries(&body).collect();
    assert_eq!(
        found,
        [
            Entry {
                name: "Workouts/Made Up/one.xml",
                data: b"<workout_file />",
            },
            Entry {
                name: "Workouts/Made Up/two.xml",
                data: b"",
            },
            Entry {
                name: "TrainingPlans/three.xml",
                data: &[7; 200],
            },
        ]
    );
    assert_eq!(unpack(&file(&stored(&body), &body)), Ok(body));
}

#[test]
fn a_name_that_fills_its_field_is_read_whole() {
    let long = [b'n'; MAX_NAME_BYTES];
    let body = body_of(&[(&long, b"x")]);
    assert_eq!(
        names(&body),
        [std::str::from_utf8(&long).unwrap_or_default()]
    );
}

#[test]
fn a_damaged_body_yields_the_entries_before_the_damage() {
    assert_eq!(names(&[]), Vec::<&str>::new());
    assert_eq!(names(&[0; TABLE_BYTES]), Vec::<&str>::new());

    let whole = body_of(&[(b"a.xml", b"one"), (b"b.xml", b"two")]);
    let cut: Vec<u8> = whole
        .iter()
        .copied()
        .take(whole.len().saturating_sub(0x80))
        .collect();
    assert_eq!(names(&cut), ["a.xml"]);

    let mut looped = whole.clone();
    let second = TABLE_BYTES.saturating_add(0x100);
    if let Some(link) = looped.get_mut(second.saturating_add(0x78)..second.saturating_add(0x80)) {
        link.copy_from_slice(
            &u64::try_from(TABLE_BYTES.saturating_add(HEADER_BYTES))
                .unwrap_or(0)
                .to_le_bytes(),
        );
    }
    assert_eq!(names(&looped), ["a.xml", "b.xml"]);
}
