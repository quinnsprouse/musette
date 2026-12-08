use std::fmt::Display;

pub fn event(area: &str, message: impl Display) {
    eprintln!("spur: {area}: {message}");
}
