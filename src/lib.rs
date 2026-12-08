//! Plausible Analytics script for Laravel for Rust, configured from the database.
//!
//! [`PlausibleSettings`] is stored with
//! [laravel-rust-settings](https://github.com/jeffersongoncalves/laravel-rust-settings) in the
//! same `plausible` group as the PHP package. [`render`] returns the HTML for your layout.

#[allow(unused_imports)]
use laravel_rust_settings::Settings;
use serde::{Deserialize, Serialize};

/// HTML-escape text for content and quoted attributes.
#[allow(dead_code)]
fn e(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#039;")
}

/// A JSON value safe inside a `<script>` (Laravel's `Js::from` / `@json` with the HEX flags).
#[allow(dead_code)]
fn js(value: impl Serialize) -> String {
    serde_json::to_string(&value)
        .unwrap_or_default()
        .replace('<', "\\u003C")
        .replace('>', "\\u003E")
        .replace('&', "\\u0026")
        .replace('\'', "\\u0027")
}

#[allow(dead_code)]
fn nonce_attribute(nonce: Option<&str>) -> String {
    nonce.map_or_else(String::new, |nonce| format!(" nonce=\"{}\"", e(nonce)))
}

/// The `plausible` settings group.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlausibleSettings {
    /// `data-domain` for the legacy snippet (comma-separated).
    pub domains: Option<String>,
    pub host_analytics: String,
    /// Per-site script id from Plausible's current snippet (`pa-XXXX`, `pa-XXXX.js` or the full
    /// script URL). When set, the new snippet is rendered instead of the legacy one.
    pub script_id: Option<String>,
}

impl Default for PlausibleSettings {
    fn default() -> Self {
        Self {
            domains: None,
            host_analytics: "https://plausible.io".into(),
            script_id: None,
        }
    }
}

impl Settings for PlausibleSettings {
    const GROUP: &'static str = "plausible";
}

/// The Plausible snippet: the per-site one with a script ID, else the `data-domain` one, else `""`.
#[must_use]
pub fn script(settings: &PlausibleSettings, nonce: Option<&str>) -> String {
    let host = e(settings.host_analytics.trim_end_matches('/'));
    let nonce = nonce_attribute(nonce);
    let script_id = settings
        .script_id
        .as_deref()
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .map(|id| {
            let base = id.rsplit(['/', '\\']).next().unwrap_or(id);
            base.strip_suffix(".js").unwrap_or(base)
        });
    if let Some(id) = script_id {
        return format!(
            r#"<script{nonce} async src="{host}/js/{}.js"></script>
<script{nonce}>
    window.plausible=window.plausible||function(){{(plausible.q=plausible.q||[]).push(arguments)}},plausible.init=plausible.init||function(i){{plausible.o=i||{{}}}};
    plausible.init()
</script>"#,
            e(id)
        );
    }
    match settings
        .domains
        .as_deref()
        .filter(|domains| !domains.is_empty())
    {
        Some(domains) => format!(
            r#"<script{nonce} defer data-domain="{}" src="{host}/js/script.js"></script>"#,
            e(domains)
        ),
        None => String::new(),
    }
}

/// [`script`] with the stored settings and the request's CSP nonce
/// (`laravel::view::csp_nonce`, set by e.g. laravel-rust-security-headers).
///
/// # Errors
///
/// When the settings can't be read.
pub async fn render() -> laravel::Result<String> {
    let settings = laravel_rust_settings::get::<PlausibleSettings>().await?;
    Ok(script(&settings, laravel::view::csp_nonce().as_deref()))
}
