mod api;
mod codec;
mod config;
mod error;
mod sigtran;
mod storage;
mod transport;

use api::handler::{handle_locate_trigger, AppState};
use axum::routing::post;
use axum::Router;
use config::Config;
use sigtran::m3ua::{M3uaManager, M3uaSccpIndication};
use sigtran::session::SccpEngine;
use std::env;
use std::fs;
use std::path::Path;
use std::process;
use std::sync::Arc;
use storage::mongo::MongoRepo;
use tokio::net::TcpListener;
use tokio::signal;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;
use tracing::{error, info};
use tracing_subscriber::{fmt, layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};
use transport::sctp::{SctpManager, TransportEvent};

#[tokio::main]
async fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <path_to_config.toml>", args[0]);
        process::exit(1);
    }

    let cfg = match Config::load(&args[1]) {
        Ok(c) => Arc::new(c),
        Err(e) => {
            eprintln!("[BOOTSTRAP_ERROR] {}", e);
            process::exit(1);
        }
    };

    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,rasti=debug"));

    let _file_guard = if !cfg.log.path.trim().is_empty() {
        let log_path = Path::new(cfg.log.path.trim());
        let log_dir = log_path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        let file_name = log_path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("rasti.log");

        if let Err(e) = fs::create_dir_all(log_dir) {
            eprintln!(
                "[BOOTSTRAP_ERROR] Failed creating log directory '{}': {}",
                log_dir.display(),
                e
            );
            process::exit(1);
        }

        let file_appender = tracing_appender::rolling::never(log_dir, file_name);
        let (non_blocking_file, guard) = tracing_appender::non_blocking(file_appender);

        tracing_subscriber::registry()
            .with(env_filter)
            .with(fmt::layer().with_writer(std::io::stdout))
            .with(fmt::layer().with_ansi(false).with_writer(non_blocking_file))
            .init();

        Some(guard)
    } else {
        tracing_subscriber::registry()
            .with(env_filter)
            .with(fmt::layer().with_writer(std::io::stdout))
            .init();

        None
    };

    info!(
        node = %cfg.node_name,
        log_path = %cfg.log.path,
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
