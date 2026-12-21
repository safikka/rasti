use crate::config::{Config, LinkMode};
use crate::transport::sctp::{SctpManager, TransportEvent, PPID_M3UA};
use bytes::{BufMut, Bytes, BytesMut};
use dashmap::DashMap;
use std::sync::Arc;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;
use tracing::{debug, info, warn};

// M3UA Message Classes (RFC 4666)
pub const CLASS_MGMT: u8 = 0x00;
pub const CLASS_TRANSFER: u8 = 0x01;
pub const CLASS_SSNM: u8 = 0x02;
pub const CLASS_ASPSM: u8 = 0x03;
pub const CLASS_ASPTM: u8 = 0x04;

// M3UA Message Types
pub const TYPE_MGMT_NOTIFY: u8 = 0x00;
pub const TYPE_DATA: u8 = 0x01;
pub const TYPE_DUNA: u8 = 0x01;
pub const TYPE_DAVA: u8 = 0x02;
pub const TYPE_ASPUP: u8 = 0x01;
pub const TYPE_ASPUP_ACK: u8 = 0x04;
pub const TYPE_BEAT: u8 = 0x05;
pub const TYPE_BEAT_ACK: u8 = 0x06;
pub const TYPE_ASPAC: u8 = 0x01;
pub const TYPE_ASPIA: u8 = 0x02;
pub const TYPE_ASPAC_ACK: u8 = 0x03;
pub const TYPE_ASPIA_ACK: u8 = 0x04;

// M3UA Parameter Tags
pub const TAG_RC: u16 = 0x0006;
pub const TAG_TRAFFIC_MODE: u16 = 0x000b;
pub const TAG_AFFECTED_PC: u16 = 0x0012;
pub const TAG_PROTOCOL_DATA: u16 = 0x0210;

// Service Indicators
pub const SI_SCCP: u8 = 3;
pub const SI_BICC: u8 = 13;

// Traffic Mode: Loadshare = 2
const TRAFFIC_MODE_LOADSHARE: u32 = 2;

/// Parsed M3UA Protocol Data Unit using zero-copy Bytes slicing.
#[derive(Debug)]
pub struct M3uaPdu {
    pub version: u8,
    pub class: u8,
    pub msg_type: u8,
    pub length: u32,
    pub rc: Option<u32>,
    pub traffic_mode: Option<u32>,
    pub affected_pc: Option<u32>,
    pub opc: u32,
    pub dpc: u32,
    pub si: u8,
    pub ni: u8,
    pub sccp_payload: Bytes,
    pub raw: Bytes,
}

/// Decodes a raw M3UA frame enforcing 4-byte TLV padding alignment (RFC 4666).
pub fn decode(data: Bytes) -> Option<M3uaPdu> {
    if data.len() < 8 {
        return None;
    }

    let version = data[0];
    let class = data[2];
    let msg_type = data[3];
    let length = u32::from_be_bytes([data[4], data[5], data[6], data[7]]);

    let mut pdu = M3uaPdu {
        version,
        class,
        msg_type,
        length,
        rc: None,
        traffic_mode: None,
        affected_pc: None,
        opc: 0,
        dpc: 0,
        si: 0,
        ni: 0,
        sccp_payload: Bytes::new(),
        raw: data.clone(),
    };

    let mut offset = 8usize;
    let total_len = data.len();

    while offset + 4 <= total_len {
        let tag = u16::from_be_bytes([data[offset], data[offset + 1]]);
        let param_len = u16::from_be_bytes([data[offset + 2], data[offset + 3]]) as usize;

        if param_len < 4 || offset + param_len > total_len {
            break;
        }

        let val = &data[offset + 4..offset + param_len];
        match tag {
            TAG_RC if val.len() >= 4 => {
                pdu.rc = Some(u32::from_be_bytes([val[0], val[1], val[2], val[3]]));
            }
            TAG_TRAFFIC_MODE if val.len() >= 4 => {
                pdu.traffic_mode = Some(u32::from_be_bytes([val[0], val[1], val[2], val[3]]));
            }
            TAG_AFFECTED_PC if val.len() >= 4 => {
                let pc = ((val[1] as u32) << 16) | ((val[2] as u32) << 8) | (val[3] as u32);
                pdu.affected_pc = Some(pc);
            }
            TAG_PROTOCOL_DATA if val.len() >= 12 => {
                pdu.opc = u32::from_be_bytes([val[0], val[1], val[2], val[3]]);
                pdu.dpc = u32::from_be_bytes([val[4], val[5], val[6], val[7]]);
                pdu.si = val[8];
                pdu.ni = val[9];
                pdu.sccp_payload = data.slice(offset + 16..offset + param_len);
            }
            _ => {}
        }

        // Advance offset to next 4-byte aligned boundary
        offset += (param_len + 3) & !3;
    }

    Some(pdu)
}

/// Encodes an M3UA DATA (Transfer) message wrapping an SCCP payload.
pub fn encode_data_msg(opc: u32, dpc: u32, rc: u32, ni: u8, si: u8, sccp_data: &[u8]) -> Bytes {
    let pdata_val_len = 12 + sccp_data.len();
    let pdata_param_len = 4 + pdata_val_len;
    let padding = (4 - (pdata_val_len % 4)) % 4;
    let total_len = 8 + 8 + pdata_param_len + padding;

    let mut buf = BytesMut::with_capacity(total_len);

    // Common M3UA Header (8 bytes)
    buf.put_u8(1); // Version 1
    buf.put_u8(0); // Reserved
    buf.put_u8(CLASS_TRANSFER);
    buf.put_u8(TYPE_DATA);
    buf.put_u32(total_len as u32);

    // Parameter 1: Routing Context (8 bytes)
    buf.put_u16(TAG_RC);
    buf.put_u16(8);
    buf.put_u32(rc);

    // Parameter 2: Protocol Data
    buf.put_u16(TAG_PROTOCOL_DATA);
    buf.put_u16(pdata_param_len as u16);
    buf.put_u32(opc);
    buf.put_u32(dpc);
    buf.put_u8(si);
    buf.put_u8(ni);
    buf.put_u8(0); // MP
    buf.put_u8(1); // SLS
    buf.put_slice(sccp_data);

    // Zero-pad to 4-byte boundary
    for _ in 0..padding {
        buf.put_u8(0);
    }

    buf.freeze()
}

pub fn build_aspup() -> Bytes {
    Bytes::from_static(&[0x01, 0x00, CLASS_ASPSM, TYPE_ASPUP, 0x00, 0x00, 0x00, 0x08])
}

pub fn build_aspac(rc: u32, traffic_mode: u32) -> Bytes {
    let mut buf = BytesMut::with_capacity(24);
    buf.put_u8(0x01);
    buf.put_u8(0x00);
    buf.put_u8(CLASS_ASPTM);
    buf.put_u8(TYPE_ASPAC);
    buf.put_u32(24);

    buf.put_u16(TAG_TRAFFIC_MODE);
    buf.put_u16(8);
    buf.put_u32(traffic_mode);

    buf.put_u16(TAG_RC);
    buf.put_u16(8);
    buf.put_u32(rc);
    buf.freeze()
}

pub fn build_generic_ack(class: u8, msg_type: u8) -> Bytes {
    Bytes::from(vec![0x01, 0x00, class, msg_type, 0x00, 0x00, 0x00, 0x08])
}

pub fn build_full_management_ack(class: u8, msg_type: u8, rc: u32, traffic_mode: u32) -> Bytes {
    let mut buf = BytesMut::with_capacity(24);
    buf.put_u8(0x01);
    buf.put_u8(0x00);
    buf.put_u8(class);
    buf.put_u8(msg_type);
    buf.put_u32(24);

    buf.put_u16(TAG_TRAFFIC_MODE);
    buf.put_u16(8);
    buf.put_u32(traffic_mode);

    buf.put_u16(TAG_RC);
    buf.put_u16(8);
    buf.put_u32(rc);
    buf.freeze()
}

/// Inbound SCCP payload forwarded from M3UA up to the SCCP router.
#[derive(Debug)]
pub struct M3uaSccpIndication {
    pub link_id: u32,
    pub peer_opc: u32,
    pub sccp_payload: Bytes,
}

/// Manages M3UA ASP states per SCTP link and routes SCCP traffic.
#[derive(Clone)]
pub struct M3uaManager {
    cfg: Arc<Config>,
    sctp: SctpManager,
    active_links: Arc<DashMap<u32, bool>>,
    sccp_tx: mpsc::Sender<M3uaSccpIndication>,
}

impl M3uaManager {
    pub fn new(
        cfg: Arc<Config>,
        sctp: SctpManager,
        sccp_tx: mpsc::Sender<M3uaSccpIndication>,
    ) -> Self {
        Self {
            cfg,
            sctp,
            active_links: Arc::new(DashMap::new()),
            sccp_tx,
        }
    }

    /// Spawns the M3UA event processing loop consuming events from SCTP.
    pub fn start(
        &self,
        mut transport_rx: mpsc::Receiver<TransportEvent>,
        cancel: CancellationToken,
    ) {
        let mgr = self.clone();
        tokio::spawn(async move {
            loop {
                tokio::select! {
                    _ = cancel.cancelled() => break,
                    maybe_evt = transport_rx.recv() => {
                        let Some(evt) = maybe_evt else { break };
                        mgr.handle_transport_event(evt).await;
                    }
                }
            }
        });
    }

    /// Encapsulates an SCCP frame inside M3UA DATA and transmits it over the specified link.
    pub async fn transmit_sccp(&self, link_id: u32, dpc: u32, rc: u32, sccp_data: &[u8]) -> bool {
        let is_active = self.active_links.get(&link_id).map(|v| *v).unwrap_or(false);
        if !is_active {
            warn!(link_id, dpc, "Drop outbound SCCP: M3UA link is not ACTIVE");
            return false;
        }

        let frame = encode_data_msg(
            self.cfg.m3ua.local_as.opc,
            dpc,
            rc,
            self.cfg.m3ua.local_as.ni,
            SI_SCCP,
            sccp_data,
        );

        self.sctp.send(link_id, PPID_M3UA, 0, frame).await
    }

    async fn handle_transport_event(&self, evt: TransportEvent) {
        match evt {
            TransportEvent::LinkUp { link_id } => {
                self.active_links.insert(link_id, false);
                if self.is_client_link(link_id) {
                    info!(link_id, "[ >>> SS7  ] SCTP LinkUp: Initiating M3UA ASPUP handshake...");
                    self.sctp.send(link_id, PPID_M3UA, 0, build_aspup()).await;
                }
            }
            TransportEvent::LinkDown { link_id } => {
                self.active_links.insert(link_id, false);
                warn!(link_id, "[ <<< SS7  ] SCTP LinkDown: Marked M3UA link INACTIVE");
            }
            TransportEvent::Packet {
                link_id,
                ppid,
                payload,
                ..
            } => {
                if ppid != PPID_M3UA {
                    return;
                }
                let Some(pdu) = decode(payload) else {
                    warn!(link_id, "[ <<< SS7  ] Dropped malformed M3UA packet");
                    return;
                };

                debug!(
                    link_id,
                    class = pdu.class,
                    msg_type = pdu.msg_type,
                    len = pdu.length,
                    rc = ?pdu.rc,
                    "[ <<< SS7  ] RECV M3UA"
                );

                if pdu.class == CLASS_TRANSFER && pdu.si == SI_BICC {
                    return;
                }

                if self.handle_management(link_id, &pdu).await {
                    return;
                }

                if pdu.class == CLASS_TRANSFER {
                    if pdu.si != SI_SCCP || pdu.dpc != self.cfg.m3ua.local_as.opc {
                        warn!(
                            link_id,
                            si = pdu.si,
                            dpc = pdu.dpc,
                            expected_dpc = self.cfg.m3ua.local_as.opc,
                            "[ <<< SS7  ] DROP M3UA DATA: SI/DPC mismatch"
                        );
                        return;
                    }

                    let indication = M3uaSccpIndication {
                        link_id,
                        peer_opc: pdu.opc,
                        sccp_payload: pdu.sccp_payload,
                    };
                    if let Err(e) = self.sccp_tx.send(indication).await {
                        warn!(link_id, error = %e, "Failed forwarding SCCP indication");
                    }
                }
            }
        }
    }

    async fn handle_management(&self, link_id: u32, pdu: &M3uaPdu) -> bool {
        let rc = self.resolve_rc_for_link(link_id);

        match pdu.class {
            CLASS_SSNM => match pdu.msg_type {
                TYPE_DUNA => {
                    warn!(link_id, affected_pc = ?pdu.affected_pc, "[ <<< SS7  ] M3UA SSNM: Rx DUNA");
                    if let Some(pc) = pdu.affected_pc {
                        if self.matches_link_dpc(link_id, pc) {
                            self.active_links.insert(link_id, false);
                        }
                    }
                    true
                }
                TYPE_DAVA => {
                    info!(link_id, affected_pc = ?pdu.affected_pc, "[ <<< SS7  ] M3UA SSNM: Rx DAVA");
                    self.active_links.insert(link_id, true);
                    true
                }
                _ => false,
            },

            CLASS_ASPSM => match pdu.msg_type {
                TYPE_ASPUP => {
                    info!(link_id, "[ <<< SS7  ] M3UA: Rx ASPUP -> [ >>> SS7  ] Replying ASPUP_ACK");
                    let ack = build_generic_ack(CLASS_ASPSM, TYPE_ASPUP_ACK);
                    self.sctp.send(link_id, PPID_M3UA, 0, ack).await;
                    true
                }
                TYPE_ASPUP_ACK => {
                    info!(link_id, "[ <<< SS7  ] M3UA: Rx ASPUP_ACK -> [ >>> SS7  ] Sending ASPAC...");
                    let aspac = build_aspac(rc, TRAFFIC_MODE_LOADSHARE);
                    self.sctp.send(link_id, PPID_M3UA, 0, aspac).await;
                    true
                }
                TYPE_BEAT => {
                    let ack = build_generic_ack(CLASS_ASPSM, TYPE_BEAT_ACK);
                    self.sctp.send(link_id, PPID_M3UA, 0, ack).await;
                    true
                }
                _ => false,
            },

            CLASS_ASPTM => match pdu.msg_type {
                TYPE_ASPAC => {
                    info!(link_id, "[ <<< SS7  ] M3UA: Rx ASPAC -> [ >>> SS7  ] Replying ASPAC_ACK");
                    let resp_rc = pdu.rc.unwrap_or(rc);
                    let resp_tm = pdu.traffic_mode.unwrap_or(TRAFFIC_MODE_LOADSHARE);
                    let ack = build_full_management_ack(CLASS_ASPTM, TYPE_ASPAC_ACK, resp_rc, resp_tm);
                    self.sctp.send(link_id, PPID_M3UA, 0, ack).await;
                    self.active_links.insert(link_id, true);
                    true
                }
                TYPE_ASPAC_ACK => {
                    info!(link_id, "[ <<< SS7  ] M3UA: ASP ACTIVE Confirmed!");
                    self.active_links.insert(link_id, true);
                    true
                }
                TYPE_ASPIA => {
                    warn!(link_id, "[ <<< SS7  ] M3UA: Peer sent ASPIA -> Link INACTIVE");
                    self.active_links.insert(link_id, false);
                    let ack = build_generic_ack(CLASS_ASPTM, TYPE_ASPIA_ACK);
                    self.sctp.send(link_id, PPID_M3UA, 0, ack).await;
                    true
                }
                _ => false,
            },

            CLASS_MGMT => {
                if pdu.msg_type == TYPE_MGMT_NOTIFY && pdu.raw.len() >= 12 {
                    let status_info = u16::from_be_bytes([pdu.raw[10], pdu.raw[11]]);
                    info!(link_id, status_info, rc = ?pdu.rc, "[ <<< SS7  ] M3UA NOTIFY");
                    if status_info == 8 {
                        warn!(link_id, "[ >>> SS7  ] Peer notified 'Insufficient ASPs'; sending ASPAC...");
                        let aspac = build_aspac(rc, TRAFFIC_MODE_LOADSHARE);
                        self.sctp.send(link_id, PPID_M3UA, 0, aspac).await;
                    }
                }
                true
            }

            _ => false,
        }
    }

    fn is_client_link(&self, link_id: u32) -> bool {
        self.cfg
            .sctp
            .links
            .iter()
            .find(|l| l.link_id == link_id)
            .map(|l| l.mode == LinkMode::Client)
            .unwrap_or(true)
    }

    fn resolve_rc_for_link(&self, link_id: u32) -> u32 {
        self.cfg
            .m3ua
            .remote_as
            .iter()
            .find(|ras| ras.link_ids.contains(&link_id))
            .map(|ras| ras.routing_context)
            .unwrap_or(0)
    }

    fn matches_link_dpc(&self, link_id: u32, pc: u32) -> bool {
        self.cfg
            .m3ua
            .remote_as
            .iter()
            .any(|ras| ras.link_ids.contains(&link_id) && ras.dpc == pc)
    }
}
