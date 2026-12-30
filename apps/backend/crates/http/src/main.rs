//! Starts the ViLearnest API server.

use std::{
    net::{Ipv4Addr, SocketAddr},
    time::Duration,
};

use backend_http::{
    container::{Container, StartError},
    router::router,
    settings::Settings,
};
use tokio::{
    net::TcpListener,
    signal::unix::{SignalKind, signal},
    sync::oneshot,
};
use tracing_subscriber::EnvFilter;

/// Hosts kill a server about ten seconds after asking it to stop.
const LONGEST_SHUTDOWN: Duration = Duration::from_secs(8);

#[tokio::main]
async fn main() -> Result<(), StartError> {
    tracing_subscriber::fmt()
        .json()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let settings = Settings::from_env().map_err(|error| error.to_string())?;
    let container = Container::build(&settings)?;
    let mut terminate = signal(SignalKind::terminate())?;
    let listener = TcpListener::bind((Ipv4Addr::UNSPECIFIED, settings.port)).await?;
    tracing::info!(port = settings.port, "API is listening");

    let (stop, stopped) = oneshot::channel::<()>();
    let app = router(container).into_make_service_with_connect_info::<SocketAddr>();
    let server = axum::serve(listener, app).with_graceful_shutdown(async move {
        tokio::select! {
            _ = terminate.recv() => {}
            _ = tokio::signal::ctrl_c() => {}
        }
        drop(stop);
    });
    tokio::select! {
        result = server => result?,
        () = give_up(stopped) => tracing::warn!("some requests did not finish in time"),
    }
    Ok(())
}

/// Ends some time after the server was asked to stop.
async fn give_up(stopped: oneshot::Receiver<()>) {
    if stopped.await.is_err() {
        tokio::time::sleep(LONGEST_SHUTDOWN).await;
    }
}
