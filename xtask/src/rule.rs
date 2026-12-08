use crate::layout::{Area, Place};
use std::fmt;

pub struct Rule {
    pub id: &'static str,
    pub rejects: fn() -> String,
    pub scope: Scope,
    pub message: fn() -> String,
    pub example: &'static [&'static str],
    pub shows: &'static [&'static str],
    pub reason: Option<&'static str>,
}

pub struct Scope {
    pub within: &'static [Area],
    pub except: &'static [Except],
}

pub struct Except {
    pub area: Area,
    pub because: &'static str,
}

impl Scope {
    pub fn covers(&self, place: &Place<'_>) -> bool {
        self.within.iter().any(|area| area.covers(place))
            && !self.except.iter().any(|except| except.area.covers(place))
    }

    pub fn describe(&self) -> String {
        let within: Vec<String> = self.within.iter().map(Area::describe).collect();
        let mut text = and_list(&within);
        let except: Vec<String> = self
            .except
            .iter()
            .map(|except| format!("{}, {}", except.area.describe(), except.because))
            .collect();
        if !except.is_empty() {
            text = format!("{text} except {}", except.join("; and "));
        }
        text
    }
}

pub struct Family {
    pub name: &'static str,
    pub rules: &'static [&'static Rule],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Code {
    Plain,
    View,
    Handler,
}

#[derive(Clone)]
pub struct Context<'a> {
    pub place: &'a Place<'a>,
    pub function: Option<String>,
    pub code: Code,
    pub rows: bool,
    pub constant: bool,
}

impl<'a> Context<'a> {
    pub fn file(place: &'a Place<'a>) -> Context<'a> {
        Context {
            place,
            function: None,
            code: Code::Plain,
            rows: false,
            constant: false,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Rejection {
    pub rule: &'static Rule,
    pub path: String,
    pub line: Option<usize>,
    pub text: String,
}

impl fmt::Debug for Rule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.id)
    }
}

impl fmt::Display for Rejection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.path)?;
        if let Some(line) = self.line {
            write!(f, ":{line}")?;
        }
        write!(f, ": [{}] ", self.rule.id)?;
        if !self.text.is_empty() {
            write!(f, "{}: ", self.text)?;
        }
        f.write_str(&(self.rule.message)())
    }
}

#[derive(Default)]
pub(crate) struct Found(pub(crate) Vec<Rejection>);

impl Found {
    pub(crate) fn add(
        &mut self,
        rule: &'static Rule,
        place: &Place<'_>,
        line: Option<usize>,
        text: String,
    ) {
        if rule.scope.covers(place) {
            self.0.push(Rejection {
                rule,
                path: place.path.into(),
                line,
                text,
            });
        }
    }

    pub(crate) fn at(&mut self, rule: &'static Rule, cx: &Context<'_>, span: proc_macro2::Span) {
        self.add(rule, cx.place, Some(span.start().line), String::new());
    }
}

fn joined(items: &[String], word: &str) -> String {
    match items {
        [] => String::new(),
        [only] => only.clone(),
        [first @ .., last] => format!("{} {word} {last}", first.join(", ")),
    }
}

pub(crate) fn and_list(items: &[String]) -> String {
    joined(items, "and")
}

fn quoted(names: &[&str], end: &str) -> Vec<String> {
    names.iter().map(|name| format!("`{name}{end}`")).collect()
}

pub(crate) fn code_list(names: &[&str]) -> String {
    joined(&quoted(names, ""), "and")
}

pub(crate) fn code_either(names: &[&str]) -> String {
    joined(&quoted(names, ""), "or")
}

pub(crate) fn words(names: &[&str], word: &str) -> String {
    let names: Vec<String> = names.iter().map(ToString::to_string).collect();
    joined(&names, word)
}

pub(crate) fn macro_list(names: &[&str]) -> String {
    joined(&quoted(names, "!"), "and")
}
