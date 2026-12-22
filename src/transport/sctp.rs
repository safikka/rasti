use crate::config::{LinkMode, SctpConfig as AppSctpConfig, SctpLinkConfig};
use async_sctp::{SctpAssociation, SctpConfig, SctpListener};
use bytes::Bytes;
use dashmap::DashMap;
use std::net::{IpAddr, SocketAddr};
use std::os::fd::RawFd;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;
use tracing::{debug, error, info, warn};

/// M3UA Payload Protocol Identifier (RFC 4666)
pub const PPID_M3UA: u32 = 3;

/// Inbound events emitted from the SCTP transport layer up to M3UA.
#[derive(Debug)]
pub enum TransportEvent {
    LinkUp {
        link_id: u32,
    },
    LinkDown {
        link_id: u32,
    },
    Packet {
        link_id: u32,
        ppid: u32,
        stream_id: u16,
        payload: Bytes,
    },
}

/// Outbound frame queued for transmission over a specific SCTP link.
#[derive(Debug)]
pub struct OutboundPacket {
    pub ppid: u32,
    pub stream_id: u16,
    pub data: Bytes,
}

/// Manages active SCTP associations and provides non-blocking send routing by Link ID.
#[derive(Clone)]
pub struct SctpManager {
    writers: Arc<DashMap<u32, mpsc::Sender<OutboundPacket>>>,
    inbound_tx: mpsc::Sender<TransportEvent>,
    queue_capacity: usize,
}

impl SctpManager {
    pub fn new(inbound_tx: mpsc::Sender<TransportEvent>, queue_capacity: usize) -> Self {
        Self {
            writers: Arc::new(DashMap::new()),
            inbound_tx,
            queue_capacity: queue_capacity.max(256),
        }
    }

    /// Spawns background tasks for all configured SCTP links (Client or Server mode).
    pub fn start_links(&self, cfg: &AppSctpConfig, cancel: CancellationToken) {
        let hb_ms = cfg.heartbeat_ms;
        for link in &cfg.links {
            let link_cfg = link.clone();
            let manager = self.clone();
            let token = cancel.clone();

            tokio::spawn(async move {
                match link_cfg.mode {
                    LinkMode::Client => manager.run_client_link(link_cfg, hb_ms, token).await,
                    LinkMode::Server => manager.run_server_link(link_cfg, hb_ms, token).await,
                }
            });
        }
    }

    /// Queues an outbound payload onto the specified SCTP link.
    pub async fn send(&self, link_id: u32, ppid: u32, stream_id: u16, data: Bytes) -> bool {
        let Some(tx) = self.writers.get(&link_id).map(|entry| entry.clone()) else {
            warn!(link_id, "Drop outbound packet: SCTP link not connected");
            return false;
        };

        if let Err(e) = tx
            .send(OutboundPacket {
                ppid,
                stream_id,
                data,
            })
            .await
        {
            warn!(link_id, error = %e, "Failed to enqueue packet to SCTP writer");
            return false;
        }
        true
    }

    async fn run_client_link(
        &self,
        link: SctpLinkConfig,
        hb_ms: u32,
        cancel: CancellationToken,
    ) {
        let local_addrs = resolve_socket_addrs(&link.local_ips, link.local_port);
        let remote_addrs = resolve_socket_addrs(&link.remote_ips, link.remote_port);

        if remote_addrs.is_empty() {
            error!(link_id = link.link_id, "No valid remote IPs resolved; stopping client link");
            return;
        }

        let sctp_opts = SctpConfig::new().nodelay(true).streams(16, 16);

        loop {
            if cancel.is_cancelled() {
                break;
            }

            info!(
                link_id = link.link_id,
                ?local_addrs,
                ?remote_addrs,
                "Dialing SCTP association..."
            );

            let connect_fut = SctpAssociation::connect_from(&local_addrs, &remote_addrs, &sctp_opts);

            tokio::select! {
                _ = cancel.cancelled() => break,
                res = connect_fut => {
                    match res {
                        Ok(assoc) => {
                            configure_heartbeat(assoc.as_raw_fd(), hb_ms);
                            info!(
                                link_id = link.link_id,
                                peers = ?assoc.peer_addrs().unwrap_or_default(),
                                "SCTP client association established"
                            );
                            self.handle_active_association(link.link_id, assoc, cancel.clone()).await;
                            warn!(link_id = link.link_id, "SCTP client association closed; reconnecting in 2s...");
                        }
                        Err(e) => {
                            warn!(link_id = link.link_id, error = %e, "SCTP dial failed; retrying in 5s...");
                            tokio::select! {
                                _ = cancel.cancelled() => break,
                                _ = tokio::time::sleep(Duration::from_secs(5)) => continue,
                            }
                        }
                    }
                }
            }

            tokio::select! {
                _ = cancel.cancelled() => break,
                _ = tokio::time::sleep(Duration::from_secs(2)) => {}
            }
        }
    }

    async fn run_server_link(
        &self,
        link: SctpLinkConfig,
        hb_ms: u32,
        cancel: CancellationToken,
    ) {
        let local_addrs = resolve_socket_addrs(&link.local_ips, link.local_port);
        if local_addrs.is_empty() {
            error!(link_id = link.link_id, "No valid local IPs resolved; stopping server link");
            return;
        }

        let sctp_opts = SctpConfig::new().nodelay(true).streams(16, 16);
        let listener = match SctpListener::bind_multi_with(&local_addrs, &sctp_opts) {
            Ok(ln) => ln,
            Err(e) => {
                error!(link_id = link.link_id, error = %e, "Failed to bind SCTP listener");
                return;
            }
        };

        info!(link_id = link.link_id, ?local_addrs, "SCTP server listening");

        loop {
            tokio::select! {
                _ = cancel.cancelled() => break,
                res = listener.accept() => {
                    match res {
                        Ok((assoc, peer_addr)) => {
                            configure_heartbeat(assoc.as_raw_fd(), hb_ms);
                            info!(link_id = link.link_id, %peer_addr, "Accepted incoming SCTP association");
                            let manager = self.clone();
                            let link_id = link.link_id;
                            let token = cancel.clone();
                            tokio::spawn(async move {
                                manager.handle_active_association(link_id, assoc, token).await;
                            });
                        }
                        Err(e) => {
                            warn!(link_id = link.link_id, error = %e, "SCTP accept error");
                        }
                    }
                }
            }
        }
    }

    /// Runs dedicated Reader and Writer tasks for an active SCTP association.
    async fn handle_active_association(
        &self,
        link_id: u32,
        assoc: SctpAssociation,
        cancel: CancellationToken,
    ) {
        let assoc = Arc::new(assoc);
        let (out_tx, mut out_rx) = mpsc::channel::<OutboundPacket>(self.queue_capacity);

        // Register writer channel and notify M3UA that the link is up
        self.writers.insert(link_id, out_tx);
        let _ = self.inbound_tx.send(TransportEvent::LinkUp { link_id }).await;

        let writer_assoc = Arc::clone(&assoc);
        let writer_cancel = cancel.clone();
        let writer_task = tokio::spawn(async move {
            loop {
                tokio::select! {
                    _ = writer_cancel.cancelled() => break,
                    maybe_pkt = out_rx.recv() => {
                        let Some(pkt) = maybe_pkt else { break };
                        if let Err(e) = writer_assoc.send(&pkt.data, pkt.stream_id, pkt.ppid).await {
                            warn!(link_id, error = %e, "SCTP send failed");
                            break;
                        }
                    }
                }
            }
        });

        // Reader loop runs on current task until peer disconnects, error occurs, or shutdown triggers
        loop {
            tokio::select! {
                _ = cancel.cancelled() => {
                    let _ = assoc.shutdown().await;
                    break;
                }
                recv_res = assoc.recv() => {
                    match recv_res {
                        Ok((data, info)) => {
                            let evt = TransportEvent::Packet {
                                link_id,
                                ppid: info.ppid,
                                stream_id: info.stream,
                                payload: Bytes::from(data),
                            };
                            if self.inbound_tx.send(evt).await.is_err() {
                                break;
                            }
                        }
                        Err(e) => {
                            debug!(link_id, error = %e, "SCTP recv loop terminated");
                            break;
                        }
                    }
                }
            }
        }

        // Cleanup writer channel and notify upper layer
        self.writers.remove(&link_id);
        writer_task.abort();
        let _ = self.inbound_tx.send(TransportEvent::LinkDown { link_id }).await;
    }
}

fn resolve_socket_addrs(ips: &[String], port: u16) -> Vec<SocketAddr> {
    ips.iter()
        .filter_map(|ip_str| match ip_str.parse::<IpAddr>() {
            Ok(ip) => Some(SocketAddr::new(ip, port)),
            Err(e) => {
                warn!(ip = %ip_str, error = %e, "Invalid IP address in SCTP config");
                None
            }
        })
        .collect()
}

/// Applies Linux lksctp heartbeat interval (SCTP_PEER_ADDR_PARAMS) onto the raw socket FD.
fn configure_heartbeat(fd: RawFd, hb_ms: u32) {
    if hb_ms == 0 {
        return;
    }

    #[repr(C, packed)]
    struct SctpPaddrParams {
        spp_assoc_id: i32,
        spp_address: libc::sockaddr_storage,
        spp_hbinterval: u32,
        spp_pathmaxrxt: u16,
        spp_pathmtu: u32,
        spp_sackdelay: u32,
        spp_flags: u32,
        spp_ipv6_flowlabel: u32,
        spp_dscp: u8,
    }

    const IPPROTO_SCTP: libc::c_int = 132;
    const SCTP_PEER_ADDR_PARAMS: libc::c_int = 9;
    const SPP_HB_ENABLE: u32 = 1 << 0;

    let mut params: SctpPaddrParams = unsafe { std::mem::zeroed() };
    // Linux kernel requires valid address family (AF_INET wildcard 0.0.0.0:0)
    params.spp_address.ss_family = libc::AF_INET as libc::sa_family_t;
    params.spp_hbinterval = hb_ms;
    params.spp_flags = SPP_HB_ENABLE;

    let ret = unsafe {
        libc::setsockopt(
            fd,
            IPPROTO_SCTP,
            SCTP_PEER_ADDR_PARAMS,
            &params as *const _ as *const libc::c_void,
            std::mem::size_of::<SctpPaddrParams>() as libc::socklen_t,
        )
    };

    if ret != 0 {
        warn!(
            hb_ms,
            errno = std::io::Error::last_os_error().raw_os_error(),
            "Failed to apply SCTP heartbeat interval"
        );
    }
}

