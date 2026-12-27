//! Entry point.

mod auto_update;

use anirel::cli::Cli;
use anirel::config::{self, Config};
use anirel::sys;
use clap::Parser;

fn main() {
    let cli = Cli::parse();

    let user = cli
        .user
        .clone()
        .or_else(config::last_user)
        .unwrap_or_default();

    let is_update = matches!(cli.command, Some(anirel::cli::Command::Update { .. }));

    if user.is_empty() && !is_update {
        eprintln!(
            "anirel needs a MyAnimeList username.\n\n  \
             anirel --user YOUR_NAME\n  \
             or set ANIREL_USER=YOUR_NAME"
        );
        std::process::exit(2);
    }
    if !user.is_empty() {
        config::remember_user(&user);
    }

    let mut config = Config::new(user);
    if cli.refresh {
        config.library_ttl = std::time::Duration::from_secs(0);
        config.media_ttl = std::time::Duration::from_secs(0);
    }

    let runtime = match tokio::runtime::Runtime::new() {
        Ok(runtime) => runtime,
        Err(error) => {
            eprintln!("could not start the async runtime: {error}");
            std::process::exit(1);
        }
    };

    let update_rx = if is_update || cli.json {
        None
    } else {
        auto_update::spawn_background_check()
    };

    let result = runtime.block_on(anirel::commands::dispatch(&cli, &config));
    let code = match result {
        Ok(code) => code,
        Err(error) => {
            eprintln!("error: {error}");
            1
        }
    };

    if !sys::stdout_is_tty() && cli.json {
        // JSON mode already printed a valid document on stdout.
    }
    auto_update::report_if_ready(update_rx);
    std::process::exit(code);
}
