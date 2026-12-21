mod api;
mod config;
mod error;
mod sigtran;
mod storage;
mod transport;
mod codec;

use api::handler::{handle_locate_trigger, AppState};
use axum::routing::post;
use axum::Router;
use config::Config;
use sigtran::m3ua::{M3uaManager, M3uaSccpIndication};
use sigtran::session::SccpEngine;
use std::env;
use std::process;
use std::sync::Arc;
use storage::mongo::MongoRepo;
use tokio::net::TcpListener;
use tokio::signal;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;
use tracing::{error, info};
use transport::sctp::{SctpManager, TransportEvent};

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <path_to_config.toml>", args[0]);
        process::exit(1);
    }

    let cfg = match Config::load(&args[1]) {
        Ok(c) => Arc::new(c),
        Err(e) => {
            error!("[BOOTSTRAP_ERROR] {}", e);
            process::exit(1);
        }
    };

    info!(
        node = %cfg.node_name,
        opc = cfg.m3ua.local_as.opc,
        links = cfg.sctp.links.len(),
        "Starting RASTI simulator engine..."
    );

    let mongo = match MongoRepo::connect(&cfg.mongo).await {
        Ok(repo) => repo,
        Err(e) => {
            error!("[BOOTSTRAP_ERROR] {}", e);
            process::exit(1);
        }
    };

    let cancel = CancellationToken::new();

    let (transport_tx, transport_rx) = mpsc::channel::<TransportEvent>(cfg.queue_size);
    let (sccp_tx, sccp_rx) = mpsc::channel::<M3uaSccpIndication>(cfg.queue_size);

    let sctp_mgr = SctpManager::new(transport_tx, cfg.queue_size);
    sctp_mgr.start_links(&cfg.sctp, cancel.clone());

    let m3ua_mgr = M3uaManager::new(Arc::clone(&cfg), sctp_mgr, sccp_tx);
    m3ua_mgr.start(transport_rx, cancel.clone());

    let sccp_engine = SccpEngine::new(Arc::clone(&cfg), m3ua_mgr);
    sccp_engine.start(sccp_rx, cancel.clone());

    let app_state = AppState {
        cfg: Arc::clone(&cfg),
        mongo,
        sccp: sccp_engine,
    };

    let router = Router::new()
        .route(&cfg.http_server.http_endpoint, post(handle_locate_trigger))
        .with_state(app_state);

    let listener = match TcpListener::bind(&cfg.http_server.http_uri).await {
        Ok(ln) => ln,
        Err(e) => {
            error!(addr = %cfg.http_server.http_uri, error = %e, "Failed to bind HTTP server");
            process::exit(1);
        }
    };

    info!(
        addr = %cfg.http_server.http_uri,
        endpoint = %cfg.http_server.http_endpoint,
        "RASTI HTTP gateway online"
    );

    let http_cancel = cancel.clone();
    axum::serve(listener, router)
        .with_graceful_shutdown(async move {
            wait_for_shutdown_signal().await;
            info!("Shutdown signal received; draining HTTP and SIGTRAN tasks...");
            http_cancel.cancel();
        })
        .await
        .unwrap_or_else(|e| error!(error = %e, "HTTP server exited with error"));

    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    info!("RASTI offline.");
}

async fn wait_for_shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("Failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("Failed to install SIGTERM handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}
