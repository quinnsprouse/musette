use super::Refusal;

// why: syn's Ident parser rejects every keyword reserved before edition 2024, which reserved gen.
const EDITION_2024_KEYWORDS: [&str; 1] = ["gen"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Names {
    pub snake: String,
    pub kebab: String,
    pub camel: String,
    pub title: String,
}

fn capitalized(word: &str) -> String {
    let mut characters = word.chars();
    characters.next().map_or_else(String::new, |first| {
        first.to_ascii_uppercase().to_string() + characters.as_str()
    })
}

impl Names {
    pub fn parse(name: &str) -> Result<Names, Refusal> {
        let snake_case = name.starts_with(|c: char| c.is_ascii_lowercase())
            && name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
        if !snake_case {
            return Err(Refusal::Name(
                "use lower snake case (a letter, then a-z, 0-9 or _), like reports or team_members."
                    .into(),
            ));
        }
        if name.contains("__") || name.ends_with('_') {
            return Err(Refusal::Name(
                "use single underscores between words, like team_members, so the module passes Rust's snake case lint.".into(),
            ));
        }
        if syn::parse_str::<syn::Ident>(name).is_err() || EDITION_2024_KEYWORDS.contains(&name) {
            return Err(Refusal::Keyword(
                "this is a Rust keyword and cannot name a module.".into(),
            ));
        }
        let words: Vec<String> = name.split('_').map(capitalized).collect();
        Ok(Names {
            snake: name.into(),
            kebab: name.replace('_', "-"),
            camel: words.concat(),
            title: words.join(" "),
        })
    }
}
