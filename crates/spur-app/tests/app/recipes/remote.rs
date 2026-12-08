use super::{act, click, has_text, open, press, selected, shown};
use crate::support::{State, each_frame, wait_until};
use rune::{Key, Runtime, Tx, Waker};
use spur::recipes::remote::{
    self, ATTEMPTS, FIRST_BACKOFF, Failure, Fake, Load, MAX_RESPONSE, Refusal, Reply,
    State as Remote,
};
use std::{sync::Arc, time::Duration};

const TOO_LARGE: &str =
    "The server sent more than 256 KB, so the list wasn't loaded. Try again later.";

fn load(rt: &Runtime<State>) -> Option<Load> {
    rt.playground_state::<Remote>().map(|s| s.load.clone())
}

fn landed(rt: &mut Runtime<State>) -> Option<Load> {
    // why: still Loading after the wait, which the caller's assertion reports as never landing.
    wait_until(|| {
        rt.frame(0.02);
        load(rt) != Some(Load::Loading)
    });
    load(rt)
}

fn trigger(rt: &mut Runtime<State>, key: char) -> Option<Load> {
    rt.playground_trigger(key);
    landed(rt)
}

fn articles(rt: &Runtime<State>) -> usize {
    let shown = rt.elements().into_iter().filter(|element| !element.exiting);
    let keys = shown.filter_map(|element| element.key);
    keys.filter(|key| key.starts_with("article-")).count()
}

fn ready(load: Option<&Load>) -> bool {
    matches!(load, Some(Load::Ready(articles)) if !articles.is_empty())
}

fn waker() -> Waker {
    Arc::new(|| {})
}

fn settled(s: &mut Remote) -> bool {
    assert!(s.is_busy(), "a request is in flight");
    wait_until(|| remote::poll(s, &mut Tx::default())) && !s.is_busy()
}

#[test]
fn the_remote_list_loads_through_the_transport() {
    let mut rt = open("Recipes/Remote");
    assert!(ready(landed(&mut rt).as_ref()));
    assert_eq!(articles(&rt), 6);
    assert!(shown(&rt, "article-1"));
    // why: a frame polls before it runs queued input, so the frame that runs Reload shows its request before any answer can land.
    assert!(rt.accessibility_action("reload", accesskit::Action::Click, None));
    rt.frame(0.0);
    assert!(has_text(&rt, "Loading articles…"), "Reload asks again");
    assert_eq!(articles(&rt), 0);
    each_frame(&mut rt, 3, |rt| {
        assert!(
            !has_text(rt, "No articles yet"),
            "a reload never shows the list empty"
        );
    });
    assert!(ready(landed(&mut rt).as_ref()));
    assert_eq!(articles(&rt), 6, "and shows the answer");
}

#[test]
fn the_articles_select_by_pointer_and_move_by_key() {
    let mut rt = open("Recipes/Remote");
    landed(&mut rt);
    assert_eq!(selected(&rt, "article-"), None);
    click(&mut rt, "article-2");
    assert_eq!(selected(&rt, "article-").as_deref(), Some("article-2"));
    press(&mut rt, Key::Down);
    assert_eq!(selected(&rt, "article-").as_deref(), Some("article-3"));
    press(&mut rt, Key::End);
    assert_eq!(selected(&rt, "article-").as_deref(), Some("article-6"));
    press(&mut rt, Key::Escape);
    assert_eq!(selected(&rt, "article-"), None);
    click(&mut rt, "article-4");
    act(&mut rt, "reload");
    assert!(ready(landed(&mut rt).as_ref()));
    assert_eq!(
        selected(&rt, "article-").as_deref(),
        Some("article-4"),
        "a reload keeps the selected article"
    );
}

#[test]
fn a_failed_load_says_why_and_try_again_recovers() {
    let mut rt = open("Recipes/Remote");
    landed(&mut rt);
    let failed = trigger(&mut rt, 'f');
    assert_eq!(failed, Some(Load::Failed(Failure::Unavailable(503))));
    assert!(has_text(&rt, "Couldn't load articles"));
    let why = "The server is having trouble (error 503). Try again in a moment.";
    assert!(has_text(&rt, why));
    assert!(!shown(&rt, "article-1"), "a failure shows no stale rows");
    assert!(!shown(&rt, "reload"), "Try again is the one way back");
    act(&mut rt, "try-again");
    assert!(ready(landed(&mut rt).as_ref()), "Try again recovers");
    assert!(shown(&rt, "article-1"));
}

#[test]
fn offline_has_its_own_title_and_message() {
    let mut rt = open("Recipes/Remote");
    landed(&mut rt);
    assert_eq!(trigger(&mut rt, 'o'), Some(Load::Failed(Failure::Offline)));
    assert!(has_text(&rt, "You're offline"));
    assert!(has_text(&rt, "Connect to the internet, then try again."));
    act(&mut rt, "try-again");
    assert!(ready(landed(&mut rt).as_ref()));
}

#[test]
fn an_oversized_answer_is_a_failure() {
    let mut rt = open("Recipes/Remote");
    landed(&mut rt);
    let oversized = trigger(&mut rt, 'b');
    assert_eq!(oversized, Some(Load::Failed(Failure::TooLarge)));
    assert!(has_text(&rt, TOO_LARGE));
    assert!(ready(trigger(&mut rt, 's').as_ref()));
}

#[test]
fn a_request_shows_loading_until_its_answer_lands() {
    let mut s = Remote::new(Arc::new(Fake::answering()), waker());
    assert_eq!(s.load, Load::Loading);
    assert!(settled(&mut s));
    assert!(ready(Some(&s.load)));
}

#[test]
fn a_newer_request_supersedes_an_older_one() {
    let mut s = Remote::new(
        Arc::new(Fake::new([Reply::Fail(Refusal::Offline)])),
        waker(),
    );
    let newer = Arc::new(Fake::answering());
    s.transport = newer.clone();
    remote::load(&mut s);
    assert!(settled(&mut s), "the newer answer lands");
    assert!(ready(Some(&s.load)), "the older, offline answer is dropped");
    assert_eq!(newer.calls(), 1);
    assert!(!remote::poll(&mut s, &mut Tx::default()), "it lands once");
}

#[test]
fn retries_back_off_through_the_transport_until_attempts_run_out() {
    let fake = Fake::failing();
    let answer = remote::fetch(&fake, &|| false);
    assert_eq!(answer, Some(Err(Failure::Unavailable(503))));
    assert_eq!(fake.calls(), ATTEMPTS as usize);
    assert_eq!(fake.waited(), FIRST_BACKOFF + FIRST_BACKOFF * 2);
}

#[test]
fn a_retry_can_recover_and_a_refusal_is_not_retried() {
    let flaky = Fake::new([Reply::Fail(Refusal::TimedOut)]);
    assert!(matches!(remote::fetch(&flaky, &|| false), Some(Ok(_))));
    assert_eq!((flaky.calls(), flaky.waited()), (2, FIRST_BACKOFF));
    let refused = Fake::new([Reply::Fail(Refusal::Refused(403))]);
    let answer = remote::fetch(&refused, &|| false);
    assert_eq!(answer, Some(Err(Failure::Refused(403))));
    assert_eq!((refused.calls(), refused.waited()), (1, Duration::ZERO));
}

#[test]
fn a_superseded_request_stops_before_its_next_attempt() {
    let fake = Fake::new([Reply::Fail(Refusal::TimedOut); 3]);
    let answer = remote::fetch(&fake, &|| fake.calls() >= 1);
    assert_eq!(answer, None, "a cancelled request lands nothing");
    assert_eq!(fake.calls(), 1);
}

#[test]
fn the_response_bound_is_read_from_the_transport() {
    let fake = Fake::new([Reply::Oversized]);
    assert_eq!(
        remote::fetch(&fake, &|| false),
        Some(Err(Failure::TooLarge))
    );
    assert_eq!(fake.calls(), 1, "an oversized answer is not retried");
    assert_eq!(
        fake.served(),
        MAX_RESPONSE + 1,
        "reading stops one byte past the bound"
    );
    assert_eq!(Failure::TooLarge.message(), TOO_LARGE);
}
