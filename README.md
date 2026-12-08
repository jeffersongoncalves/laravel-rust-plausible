![Laravel Rust Plausible](banners/laravel-rust-plausible.png)

# Laravel Rust Plausible

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-plausible?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-plausible/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-plausible/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-plausible/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-plausible?style=flat-square)](LICENSE.md)

[Plausible Analytics script](https://plausible.io) for [Laravel for Rust](https://laravel.com/rust), with its settings stored in the database: change them without a deploy.

Rust port of [jeffersongoncalves/laravel-plausible](https://github.com/jeffersongoncalves/laravel-plausible). The settings live in the same `settings` rows (group `plausible`), through [laravel-rust-settings](https://github.com/jeffersongoncalves/laravel-rust-settings), so a PHP app and a Rust app can share them.

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
jeffersongoncalves-laravel-rust-plausible = "0.1"
jeffersongoncalves-laravel-rust-settings = "0.1"
```

Register the settings provider (it creates the `settings` table):

```rust
providers.add(laravel_rust_settings::SettingsServiceProvider);
```

## Usage

```rust
use laravel_rust_plausible::PlausibleSettings;

laravel_rust_settings::save(&PlausibleSettings {
    script_id: Some("pa-AbC123".into()),
    ..PlausibleSettings::default()
})
.await?;

// in your layout's <head>
let plausible = laravel_rust_plausible::render().await?;
```

`render` adds the request's CSP nonce (`laravel::view::csp_nonce()`, set by [laravel-rust-security-headers](https://github.com/jeffersongoncalves/laravel-rust-security-headers)). `script(&settings, nonce)` renders from given settings.

## Settings

| Setting | Default | Meaning |
|---|---|---|
| `script_id` | `None` | Per-site script id from Plausible's current snippet (`pa-XXXX`, `pa-XXXX.js` or the full URL). Wins over `domains`. |
| `domains` | `None` | `data-domain` for the legacy snippet. Empty (and no `script_id`) renders nothing. |
| `host_analytics` | `https://plausible.io` | Plausible host, for self-hosted instances. |

Missing rows read as the defaults above (the PHP settings migration's values).

## Errors

`render` fails when the settings can't be read.

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
