use spur_platform::update::{Refusal, exit_refusal};
#[test]
fn curl_failures() {
    for (code, status, expected) in [
        (6, 0, Refusal::Offline),
        (28, 0, Refusal::TimedOut),
        (63, 0, Refusal::TooLarge),
        (22, 503, Refusal::Unavailable),
        (22, 429, Refusal::Unavailable),
        (22, 403, Refusal::Refused),
        (60, 0, Refusal::Refused),
        (56, 404, Refusal::Refused),
        (56, 503, Refusal::Unavailable),
        (56, 200, Refusal::Interrupted),
        (18, 200, Refusal::Interrupted),
    ] {
        assert_eq!(exit_refusal(code, status), expected);
    }
}

#[test]
fn invalid_and_cancelled_requests_never_start_curl() {
    use spur_platform::update::{get, open};
    assert_eq!(get("http://example.com", &|| false), Err(Refusal::Refused));
    assert_eq!(
        get("https://example.com", &|| true),
        Err(Refusal::Interrupted)
    );
    assert_eq!(open("file:///tmp/update"), Err(Refusal::Refused));
}
