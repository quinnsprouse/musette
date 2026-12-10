mod blocks;
mod number;
mod values;

pub use number::{MAX_NUMBER_CHARS, MAX_WHOLE_NUMBER_CHARS};
pub use values::{MAX_CADENCE_RPM, MAX_REPEATS, MIN_BLOCK_MS};

use roxmltree::{Document, Node, ParsingOptions};
use spur_core::workout::{MAX_WORKOUT_NAME_CHARS, NumbersOnlyReason, Plan, Workout, WorkoutError};
use std::sync::Arc;

// why: the largest real workout file seen is about 30 KB and 700 nodes; these leave room for long custom workouts and stop a hostile file early.
pub const MAX_TEXT_BYTES: usize = 524_288;
pub const MAX_XML_NODES: u32 = 20_000;
pub const MAX_AUTHOR_CHARS: usize = 120;
pub const MAX_DESCRIPTION_CHARS: usize = 4_000;
pub const MAX_ID_CHARS: usize = 64;
pub const MAX_ELEMENT_NAME_CHARS: usize = 40;

const ROOT: &str = "workout_file";
const BLOCK_LIST: &str = "workout";
// why: custom workouts say "bike"; the workouts packed with Zwift 1.126 say either, 54 of its 1,866 cycling ones "ride".
const CYCLING: [&str; 2] = ["bike", "ride"];
const BY_TIME: &str = "time";
const BY_DISTANCE: &str = "distance";

// why: names in Zwift's program for workouts that follow a world, a route or forced navigation. Any of them, as an element or attribute and whatever its value, makes the file numbers only. Unverified on a real file.
const ROUTE_MARKERS: [&str; 4] = [
    "routeHash",
    "EnableForceFollowRoute",
    "dynamicEvents",
    "worldId",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Field {
    Name,
    Author,
    Description,
    Id,
    FtpOverride,
}

// why: `block` counts the block elements in the file from 0, before intervals are flattened, so the message can point into the file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReadError {
    TooBig,
    Empty,
    NotXml,
    NotAWorkout,
    NotCycling,
    UnknownDurationType,
    NoBlocks,
    TooManyBlocks,
    FieldTooLong(Field),
    UnknownBlock {
        block: usize,
        element: Arc<str>,
    },
    Missing {
        block: usize,
        attribute: &'static str,
    },
    BadNumber {
        block: usize,
        attribute: &'static str,
    },
    Unsupported {
        block: usize,
        attribute: &'static str,
    },
    PowerOutOfRange {
        block: usize,
    },
    CadenceOutOfRange {
        block: usize,
    },
    UnclearTarget {
        block: usize,
    },
    TooManyRepeats {
        block: usize,
    },
    TooShort {
        block: usize,
    },
    TooLong {
        block: usize,
    },
    Rejected(WorkoutError),
}

impl ReadError {
    fn unknown_block(block: usize, element: &str) -> ReadError {
        let element: String = element.chars().take(MAX_ELEMENT_NAME_CHARS).collect();
        ReadError::UnknownBlock {
            block,
            element: Arc::from(element),
        }
    }
}

// why: Zwift's log names a workout by a hash; which of these it is stays unknown until a test ride, so all three are carried as written.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct WorkoutIds {
    pub legacy_id_hash: Option<Arc<str>>,
    pub unique_id: Option<Arc<str>>,
    pub override_hash: Option<Arc<str>>,
}

// why: `ftp_override` is carried as written; what Zwift does with it is unknown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkoutFile {
    pub plan: Plan,
    pub name: Arc<str>,
    pub author: Option<Arc<str>>,
    pub description: Option<Arc<str>>,
    pub ids: WorkoutIds,
    pub ftp_override: Option<Arc<str>>,
}

fn parse(text: &str) -> Result<Document<'_>, ReadError> {
    if text.len() > MAX_TEXT_BYTES {
        return Err(ReadError::TooBig);
    }
    if text.trim().is_empty() {
        return Err(ReadError::Empty);
    }
    let options = ParsingOptions {
        nodes_limit: MAX_XML_NODES,
        ..ParsingOptions::default()
    };
    match Document::parse_with_options(text, options) {
        Ok(document) => Ok(document),
        Err(roxmltree::Error::NodesLimitReached) => Err(ReadError::TooBig),
        Err(_) => Err(ReadError::NotXml),
    }
}

// why: the name of a cycling workout file, before any of its blocks is read.
fn named(root: Node<'_, '_>) -> Result<Arc<str>, ReadError> {
    if !root.tag_name().name().eq_ignore_ascii_case(ROOT) {
        return Err(ReadError::NotAWorkout);
    }
    let cycling = |sport: &str| CYCLING.iter().any(|name| sport.eq_ignore_ascii_case(name));
    if field(root, "sportType").is_some_and(|sport| !cycling(sport)) {
        return Err(ReadError::NotCycling);
    }
    let name: Arc<str> = Arc::from(field(root, "name").unwrap_or_default());
    if name.chars().count() > MAX_WORKOUT_NAME_CHARS {
        return Err(ReadError::FieldTooLong(Field::Name));
    }
    Ok(name)
}

// why: what a cycling workout file calls itself and the number Zwift's log gives it, for a file whose blocks `decode` refuses. One of Zwift's own workouts can then still be told from the rest and shown by name.
pub fn label(text: &str) -> Option<(Arc<str>, Option<Arc<str>>)> {
    let document = parse(text).ok()?;
    let root = document.root_element();
    let name = named(root).ok()?;
    let id = bounded(root, "legacyIdHash", MAX_ID_CHARS, Field::Id).ok()?;
    Some((name, id))
}

pub fn decode(text: &str) -> Result<WorkoutFile, ReadError> {
    let document = parse(text)?;
    let root = document.root_element();
    let name = named(root)?;
    Ok(WorkoutFile {
        author: bounded(root, "author", MAX_AUTHOR_CHARS, Field::Author)?,
        description: bounded(
            root,
            "description",
            MAX_DESCRIPTION_CHARS,
            Field::Description,
        )?,
        ids: WorkoutIds {
            legacy_id_hash: bounded(root, "legacyIdHash", MAX_ID_CHARS, Field::Id)?,
            unique_id: bounded(root, "uniqueId", MAX_ID_CHARS, Field::Id)?,
            override_hash: bounded(root, "overrideHash", MAX_ID_CHARS, Field::Id)?,
        },
        ftp_override: bounded(root, "ftpOverride", MAX_ID_CHARS, Field::FtpOverride)?,
        plan: plan(root, &name)?,
        name,
    })
}

fn plan(root: Node<'_, '_>, name: &Arc<str>) -> Result<Plan, ReadError> {
    let numbers_only = |reason| {
        Ok(Plan::NumbersOnly {
            name: Arc::clone(name),
            reason,
        })
    };
    if root.descendants().any(is_route_marker) {
        return numbers_only(NumbersOnlyReason::RouteBased);
    }
    match field(root, "durationType") {
        None => {}
        Some(kind) if kind.eq_ignore_ascii_case(BY_TIME) => {}
        Some(kind) if kind.eq_ignore_ascii_case(BY_DISTANCE) => {
            return numbers_only(NumbersOnlyReason::DistanceBlock);
        }
        Some(_) => return Err(ReadError::UnknownDurationType),
    }
    let mut lists = children(root, BLOCK_LIST);
    let list = lists.next().ok_or(ReadError::NoBlocks)?;
    if lists.next().is_some() {
        return Err(ReadError::NotAWorkout);
    }
    let elements = list
        .children()
        .filter(|node| node.is_element() && !blocks::is_text_event(*node));
    if elements.clone().any(blocks::by_distance) {
        return numbers_only(NumbersOnlyReason::DistanceBlock);
    }
    let blocks = blocks::read(elements)?;
    let workout = Workout::new(name, blocks).map_err(ReadError::Rejected)?;
    Ok(Plan::Timed(Arc::new(workout)))
}

fn is_route_marker(node: Node<'_, '_>) -> bool {
    let marker = |name: &str| {
        ROUTE_MARKERS
            .iter()
            .any(|marker| marker.eq_ignore_ascii_case(name))
    };
    node.is_element()
        && (marker(node.tag_name().name())
            || node.attributes().any(|attribute| marker(attribute.name())))
}

fn children<'a, 'input: 'a>(
    root: Node<'a, 'input>,
    name: &'a str,
) -> impl Iterator<Item = Node<'a, 'input>> + Clone + 'a {
    root.children()
        .filter(move |node| node.is_element() && node.tag_name().name().eq_ignore_ascii_case(name))
}

fn field<'a>(root: Node<'a, '_>, name: &'a str) -> Option<&'a str> {
    children(root, name)
        .next()
        .and_then(|node| node.text())
        .map(str::trim)
        .filter(|text| !text.is_empty())
}

fn bounded(
    root: Node<'_, '_>,
    name: &str,
    limit: usize,
    kind: Field,
) -> Result<Option<Arc<str>>, ReadError> {
    match field(root, name) {
        Some(text) if text.chars().count() > limit => Err(ReadError::FieldTooLong(kind)),
        text => Ok(text.map(Arc::from)),
    }
}
