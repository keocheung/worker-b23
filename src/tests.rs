use super::*;

#[test]
fn normalize_path_rejects_empty_values() {
    assert_eq!(normalize_path(""), None);
    assert_eq!(normalize_path("/"), None);
    assert_eq!(normalize_path("///"), None);
}

#[test]
fn normalize_path_trims_outer_slashes() {
    assert_eq!(normalize_path("/abc"), Some("abc".to_string()));
    assert_eq!(normalize_path("abc/"), Some("abc".to_string()));
    assert_eq!(normalize_path("//foo/bar//"), Some("foo/bar".to_string()));
}

#[test]
fn build_upstream_url_uses_expected_target() {
    assert_eq!(
        build_upstream_url("BV1xx411c7mD"),
        "https://b23.tv/BV1xx411c7mD"
    );
}

#[test]
fn sanitize_location_keeps_only_allowed_query_params() {
    let base = Url::parse("https://example.com/abc").expect("base url should parse");
    let cleaned = sanitize_location_from_base(
        &base,
        "https://www.bilibili.com/video/BV1xx411c7mD?p=2&t=5&foo=bar",
    )
    .expect("location should sanitize");

    assert_eq!(
        cleaned,
        "https://www.bilibili.com/video/BV1xx411c7mD?p=2&t=5"
    );
}

#[test]
fn sanitize_location_converts_start_progress_to_t() {
    let base = Url::parse("https://example.com/abc").expect("base url should parse");
    let cleaned = sanitize_location_from_base(
        &base,
        "https://www.bilibili.com/video/BV1xx411c7mD?start_progress=12345",
    )
    .expect("location should sanitize");

    assert_eq!(
        cleaned,
        "https://www.bilibili.com/video/BV1xx411c7mD?t=12.345"
    );
}

#[test]
fn sanitize_location_adds_start_progress_t_alongside_existing_t() {
    let base = Url::parse("https://example.com/abc").expect("base url should parse");
    let cleaned = sanitize_location_from_base(
        &base,
        "https://www.bilibili.com/video/BV1xx411c7mD?t=7&start_progress=12345",
    )
    .expect("location should sanitize");

    assert_eq!(
        cleaned,
        "https://www.bilibili.com/video/BV1xx411c7mD?t=7&t=12.345"
    );
}

#[test]
fn sanitize_location_rejects_non_bilibili_hosts() {
    let base = Url::parse("https://example.com/abc").expect("base url should parse");
    let err = sanitize_location_from_base(&base, "https://evil.example/video/BV1xx411c7mD")
        .expect_err("host should be rejected");

    assert!(matches!(err, SanitizeError::ForbiddenRedirectHost));
}

#[test]
fn sanitize_location_supports_relative_locations() {
    let base = Url::parse("https://example.com/abc").expect("base url should parse");
    let cleaned =
        sanitize_location_from_base(&base, "https://m.bilibili.com/video/BV1xx411c7mD?p=3&x=1")
            .expect("location should sanitize");

    assert_eq!(cleaned, "https://m.bilibili.com/video/BV1xx411c7mD?p=3");
}

#[test]
fn sanitize_location_rejects_invalid_urls() {
    let base = Url::parse("https://example.com/abc").expect("base url should parse");
    let err = sanitize_location_from_base(&base, "http://[::1")
        .expect_err("invalid location should be rejected");

    assert!(matches!(err, SanitizeError::InvalidLocationUrl));
}

#[test]
fn sanitize_location_keeps_short_start_progress_out() {
    let base = Url::parse("https://example.com/abc").expect("base url should parse");
    let cleaned = sanitize_location_from_base(
        &base,
        "https://www.bilibili.com/video/BV1xx411c7mD?start_progress=123",
    )
    .expect("location should sanitize");

    assert_eq!(cleaned, "https://www.bilibili.com/video/BV1xx411c7mD");
}
