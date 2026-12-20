use std::{
    env,
    error::Error,
    io::{self, Write as _},
};

use api::{AppState, Config, admin_sql, router};
use store::Database;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = env::args().skip(1).collect();
    match arguments.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        [] => serve().await,
        ["admin-sql", username] => print_admin_sql(username),
        _ => Err("usage: api [admin-sql <username>]   (admin-sql reads the password from standard input)".into()),
    }
}

async fn serve() -> Result<(), Box<dyn Error>> {
    tracing_subscriber::fmt().with_ansi(false).init();
    let config = Config::from_env()?;
    let state = AppState::new(Database::connect_lazy(&config.database_url)?)?;
    let listener = TcpListener::bind(config.bind).await?;
    tracing::info!(address = %config.bind, "listening");
    axum::serve(listener, router(state)).with_graceful_shutdown(shutdown()).await?;
    Ok(())
}

/// Completes when the program is asked to stop: Ctrl+C, or SIGTERM from a container host.
async fn shutdown() {
    let stopped = tokio::select! {
        result = tokio::signal::ctrl_c() => result,
        result = terminate() => result,
    };
    if let Err(error) = stopped {
        tracing::error!(%error, "cannot listen for the stop signal");
        std::future::pending::<()>().await;
    }
}

#[cfg(unix)]
async fn terminate() -> io::Result<()> {
    use tokio::signal::unix::{SignalKind, signal};

    signal(SignalKind::terminate())?.recv().await;
    Ok(())
}

#[cfg(not(unix))]
async fn terminate() -> io::Result<()> {
    std::future::pending().await
}

/// The password comes from standard input so it does not show up in the process list.
fn print_admin_sql(username: &str) -> Result<(), Box<dyn Error>> {
    let mut password = String::new();
    io::stdin().read_line(&mut password)?;
    let sql = admin_sql::build(username, password.trim_end_matches(['\r', '\n']))?;
    io::stdout().write_all(sql.as_bytes())?;
    Ok(())
}
