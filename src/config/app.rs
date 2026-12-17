//! Application identity: public URL and encryption key.
//!
//! Production configures the service through legacy `APP__*` variables in
//! Bitwarden Secrets Manager, with no `APP_URL` and no `APP_KEY`. `TrustHosts`
//! rejects any host that is not `APP_URL` (we also trust `*`), and a missing
//! key would make session/cookie middleware fail, so both are derived from the
//! existing configuration: `APP_URL` falls back to `APP__URLS__SITE_URL`, and
//! `APP_KEY` is derived from `JWT_SECRET` (an existing server secret) with an
//! HKDF info string distinct from any other use.

use laravel::config::app::App;
use laravel::config::{self, Env};

const APP_KEY_INFO: &[u8] = b"scraper-app-key-v1";

fn derive_app_key(secret: &str) -> Option<String> {
    use base64::Engine as _;
    use sha2::{Digest, Sha256};

    if secret.is_empty() {
        return None;
    }

    let mut hasher = Sha256::new();
    hasher.update(APP_KEY_INFO);
    hasher.update(b":");
    hasher.update(secret.as_bytes());
    let key = hasher.finalize();

    Some(format!(
        "base64:{}",
        base64::engine::general_purpose::STANDARD.encode(key)
    ))
}

#[config::section]
fn app(env: &Env) -> App {
    let mut app = App::from_env(env);

    if env.get::<String>("APP_URL").is_none()
        && let Some(url) = env
            .get::<String>("APP__URLS__SITE_URL")
            .filter(|value| !value.trim().is_empty())
    {
        app.url = url.trim().trim_end_matches('/').to_owned();
    }

    if app.key.is_none()
        && let Some(secret) = env.get::<String>("JWT_SECRET")
        && let Some(key) = derive_app_key(&secret)
    {
        app.key = Some(key);
    }

    app
}
