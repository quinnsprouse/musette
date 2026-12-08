// why: build.rs writes one static per SVG in assets/icons, its view box read from the file Rune draws.
include!(concat!(env!("OUT_DIR"), "/icons.rs"));
