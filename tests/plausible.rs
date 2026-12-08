use laravel_rust_plausible::{PlausibleSettings, script};

#[test]
fn renders_the_per_site_snippet_from_any_script_id_form() {
    for id in [
        "pa-AbC1",
        "pa-AbC1.js",
        "https://plausible.io/js/pa-AbC1.js",
    ] {
        let html = script(
            &PlausibleSettings {
                script_id: Some(id.into()),
                domains: Some("example.com".into()),
                host_analytics: "https://stats.example.com/".into(),
            },
            Some("n"),
        );
        assert!(
            html.starts_with(
                r#"<script nonce="n" async src="https://stats.example.com/js/pa-AbC1.js"></script>"#
            ),
            "{id}: {html}"
        );
        assert!(html.contains("plausible.init()"));
    }
}

#[test]
fn falls_back_to_the_data_domain_snippet() {
    let html = script(
        &PlausibleSettings {
            domains: Some("example.com".into()),
            ..PlausibleSettings::default()
        },
        None,
    );
    assert_eq!(
        html,
        r#"<script defer data-domain="example.com" src="https://plausible.io/js/script.js"></script>"#
    );
    assert_eq!(script(&PlausibleSettings::default(), None), "");
}
