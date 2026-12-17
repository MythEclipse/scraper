//! Server binding.
//!
//! The framework's `Server` section reads `SERVER_PORT` and defaults to 8000.
//! Production still configures the service through the legacy flat `APP__*`
//! environment variables from Bitwarden Secrets Manager, where the port lives
//! in `APP__SERVER_PORT` (4091). Precedence: `SERVER_PORT`, then
//! `APP__SERVER_PORT`, then `PORT`, then the framework default.
//!
//! `SERVER_HOST` defaults to the framework's `127.0.0.1`, which is what the
//! reverse proxy in front of this service connects to.

use laravel::config::server::Server;
use laravel::config::{self, Env};

fn env_port(env: &Env) -> Option<u16> {
    env.get::<String>("SERVER_PORT")
        .or_else(|| env.get::<String>("APP__SERVER_PORT"))
        .or_else(|| env.get::<String>("PORT"))
        .and_then(|value| value.trim().parse::<u16>().ok())
        .filter(|port| *port > 0)
}

#[config::section]
fn server(env: &Env) -> Server {
    let mut server = Server::from_env(env);

    if let Some(port) = env_port(env) {
        server.port = port;
    }

    server
}
