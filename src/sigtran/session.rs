use crate::config::Config;
use crate::error::RastiError;
use crate::sigtran::m3ua::{M3uaManager, M3uaSccpIndication};
use crate::sigtran::sccp::{
    self, SccpHeader, SccpReassembler, SCCP_CC, SCCP_CR, SCCP_DT1, SCCP_RLC, SCCP_RLSD,
};
use bytes::Bytes;
use dashmap::DashMap;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{mpsc, oneshot};
use tokio_util::sync::CancellationToken;
use tracing::{debug, info, instrument, warn};

/// Parameters required to initiate an outbound connection-oriented Locate session.
pub struct OutboundSessionParams {
    pub link_id: u32,
    pub peer_dpc: u32,
    pub routing_context: u32,
    pub calling_ssn: u8,
    pub called_ssn: u8,
    pub initial_payload: Bytes,
    pub scenario_events: HashMap<String, Value>,
    pub timeout: Duration,
}

/// Outcome returned from a completed or failed SessionActor back to the HTTP caller.
#[derive(Debug)]
pub struct SessionOutcome {
    pub local_slr: u32,
    pub remote_slr: u32,
    pub received_pdus: Vec<String>,
}

/// Central SCCP connection-oriented router and active session registry.
#[derive(Clone)]
pub struct SccpEngine {
    cfg: Arc<Config>,
    m3ua: M3uaManager,
    sessions: Arc<DashMap<u32, mpsc::Sender<SccpHeader>>>,
}

impl SccpEngine {
    pub fn new(cfg: Arc<Config>, m3ua: M3uaManager) -> Self {
        Self {
            cfg,
            m3ua,
            sessions: Arc::new(DashMap::new()),
        }
    }

    /// Starts the inbound SCCP dispatcher loop consuming indications from M3UA.
    pub fn start(
        &self,
        mut sccp_rx: mpsc::Receiver<M3uaSccpIndication>,
        cancel: CancellationToken,
    ) {
        let engine = self.clone();
        tokio::spawn(async move {
            loop {
                tokio::select! {
                    _ = cancel.cancelled() => break,
                    maybe_ind = sccp_rx.recv() => {
                        let Some(ind) = maybe_ind else { break };
                        engine.dispatch_indication(ind).await;
                    }
                }
            }
        });
    }

    /// Starts a new outbound connection-oriented session and awaits its completion or timeout.
    pub async fn run_outbound_session(
        &self,
        params: OutboundSessionParams,
    ) -> Result<SessionOutcome, RastiError> {
        let local_slr = sccp::next_slr();
        let (event_tx, event_rx) = mpsc::channel::<SccpHeader>(64);
        let (result_tx, result_rx) = oneshot::channel::<Result<SessionOutcome, RastiError>>();

        self.sessions.insert(local_slr, event_tx);

        let cdpa = sccp::encode_address(params.peer_dpc, params.called_ssn);
        let cgpa = sccp::encode_address(self.cfg.m3ua.local_as.opc, params.calling_ssn);
        let cr_frame = sccp::build_cr(local_slr, &cdpa, &cgpa, &params.initial_payload);

        let sent = self
            .m3ua
            .transmit_sccp(
                params.link_id,
                params.peer_dpc,
                params.routing_context,
                &cr_frame,
            )
            .await;

        if !sent {
            self.sessions.remove(&local_slr);
            return Err(RastiError::LinkUnavailable(format!(
                "M3UA Link {} is not ACTIVE",
                params.link_id
            )));
        }

        let engine = self.clone();
        tokio::spawn(async move {
            let outcome = engine
                .execute_session_actor(local_slr, params, event_rx)
                .await;
            engine.sessions.remove(&local_slr);
            let _ = result_tx.send(outcome);
        });

        result_rx
            .await
            .map_err(|_| RastiError::Internal("Session actor terminated unexpectedly".into()))?
    }

    async fn dispatch_indication(&self, ind: M3uaSccpIndication) {
        let Some(header) = sccp::decode(ind.sccp_payload) else {
            warn!(link_id = ind.link_id, "Dropped malformed SCCP frame");
            return;
        };

        if header.msg_type == SCCP_CR {
            // Peer-initiated connection: respond with CC and register inbound session
            let local_slr = sccp::next_slr();
            let cc = sccp::build_cc(header.slr, local_slr);
            let rc = self.resolve_rc(ind.link_id);
            self.m3ua
                .transmit_sccp(ind.link_id, ind.peer_opc, rc, &cc)
                .await;
            info!(
                link_id = ind.link_id,
                local_slr = format!("0x{:06x}", local_slr),
                remote_slr = format!("0x{:06x}", header.slr),
                ssn = header.called_ssn,
                "Accepted inbound SCCP CR"
            );
            return;
        }

        // Lookup active session by DLR (or byte-swapped DLR for peer compatibility)
        let target_tx = self
            .sessions
            .get(&header.dlr)
            .or_else(|| self.sessions.get(&sccp::swap_24bit(header.dlr)))
            .map(|entry| entry.clone());

        if let Some(tx) = target_tx {
            if tx.send(header).await.is_err() {
                warn!("Session actor mailbox closed before delivering SCCP message");
            }
        } else if header.msg_type == SCCP_RLSD {
            // Bounce RLC for unknown/already-expired RLSD to keep peer clean
            let rc = self.resolve_rc(ind.link_id);
            let rlc = sccp::build_rlc(header.slr, header.dlr);
            self.m3ua
                .transmit_sccp(ind.link_id, ind.peer_opc, rc, &rlc)
                .await;
        } else {
            debug!(
                msg_type = header.msg_type,
                dlr = format!("0x{:06x}", header.dlr),
                "Dropped SCCP message for unknown or expired DLR"
            );
        }
    }

        #[instrument(name = "session", skip_all, fields(slr = format!("0x{:06x}", local_slr), link_id = params.link_id))]
    async fn execute_session_actor(
        &self,
        local_slr: u32,
        params: OutboundSessionParams,
        mut event_rx: mpsc::Receiver<SccpHeader>,
    ) -> Result<SessionOutcome, RastiError> {
        let deadline = tokio::time::Instant::now() + params.timeout;
        let mut remote_slr: Option<u32> = None;
        let mut reassembler = SccpReassembler::default();
        let mut received_pdus: Vec<String> = Vec::new();
        let mut step_index: usize = 0;

        info!("[ >>> SS7  ] SCCP CR sent; awaiting CC and positioning exchange...");

        loop {
            tokio::select! {
                _ = tokio::time::sleep_until(deadline) => {
                    warn!(timeout_sec = params.timeout.as_secs(), "[ >>> SS7  ] Watchdog timer expired; sending SCCP RLSD");
                    if let Some(r_slr) = remote_slr {
                        let rlsd = sccp::build_rlsd(r_slr, local_slr);
                        self.m3ua
                            .transmit_sccp(params.link_id, params.peer_dpc, params.routing_context, &rlsd)
                            .await;
                    }
                    return Err(RastiError::Timeout(params.timeout.as_secs()));
                }

                maybe_msg = event_rx.recv() => {
                    let Some(msg) = maybe_msg else {
                        return Err(RastiError::Internal("SCCP event channel closed".into()));
                    };

                    match msg.msg_type {
                        SCCP_CC => {
                            remote_slr = Some(msg.slr);
                            info!(remote_slr = format!("0x{:06x}", msg.slr), "[ <<< SS7  ] SCCP CC received; session connected");
                        }

                        SCCP_DT1 => {
                            let Some(assembled) = reassembler.push(params.called_ssn, &msg.payload, msg.more_data) else {
                                debug!(frag_len = msg.payload.len(), "[ <<< SS7  ] Buffered SCCP DT1 segment");
                                continue;
                            };

                            let hex_pdu = hex::encode(&assembled);
                            info!(bytes = assembled.len(), step = step_index, "[ <<< SS7  ] Reassembled DT1 application PDU");
                            received_pdus.push(hex_pdu);

                            let is_bsc = params.called_ssn == sccp::SSN_BSSAP_LE_SMLC
                                || params.called_ssn == sccp::SSN_BSSAP_LE_BSC;

                            if is_bsc {
                                if let Some(ack_bytes) = crate::sigtran::bsc::try_build_auto_ack(&params.scenario_events, &assembled) {
                                    if let Some(r_slr) = remote_slr {
                                        for seg in sccp::build_dt1_segments(r_slr, &ack_bytes) {
                                            self.m3ua
                                                .transmit_sccp(params.link_id, params.peer_dpc, params.routing_context, &seg)
                                                .await;
                                        }
                                        info!("[ >>> SS7  ] Auto-replied RRLP Assistance Data Ack");
                                    }
                                    continue;
                                }
                            }

                            let is_final = if is_bsc {
                                crate::sigtran::bsc::is_bsc_final_outcome(&assembled)
                            } else {
                                is_rnc_pcap_final_outcome(params.called_ssn, &assembled)
                            };

                            if !is_final {
                                match resolve_next_step(&params.scenario_events, step_index, is_bsc, &assembled) {
                                    Ok(StepAction::Transmit(reply_bytes)) => {
                                        debug!(
                                            pdu_hex = %hex::encode(&reply_bytes),
                                            bytes = reply_bytes.len(),
                                            step = step_index + 1,
                                            "[ >>> SS7  ] Encoded scripted response PDU"
                                        );

                                        step_index += 1;
                                        if let Some(r_slr) = remote_slr {
                                            for seg in sccp::build_dt1_segments(r_slr, &reply_bytes) {
                                                self.m3ua
                                                    .transmit_sccp(params.link_id, params.peer_dpc, params.routing_context, &seg)
                                                    .await;
                                            }
                                            info!(bytes = reply_bytes.len(), step = step_index, "[ >>> SS7  ] Transmitted scripted response DT1");
                                        }
                                        continue;
                                    }
                                    Ok(StepAction::SilentDrop) => {
                                        step_index += 1;
                                        warn!(step = step_index, "[ <<< SS7  ] Simulating timeout: intentionally dropping response (holding session open)");
                                        continue;
                                    }
                                    Ok(StepAction::AbortRlsd) => {
                                        warn!(step = step_index + 1, "[ >>> SS7  ] Simulating mid-session abort: sending SCCP RLSD");
                                        // Falls through to RLSD teardown below
                                    }
                                    Ok(StepAction::Exhausted) => {
                                        warn!(step = step_index, "[ >>> SS7  ] Scripted steps exhausted: initiating failover SCCP RLSD");
                                        // Falls through to RLSD teardown below
                                    }
                                    Err(e) => {
                                        warn!(step = step_index, error = %e, "[ >>> SS7  ] Failed encoding scripted response: initiating failover SCCP RLSD");
                                        // Falls through to RLSD teardown below
                                    }
                                }
                            }

                            if let Some(r_slr) = remote_slr {
                                let rlsd = sccp::build_rlsd(r_slr, local_slr);
                                self.m3ua
                                    .transmit_sccp(params.link_id, params.peer_dpc, params.routing_context, &rlsd)
                                    .await;
                                info!("[ >>> SS7  ] Sent proactive SCCP RLSD");
                            }
                            return Ok(SessionOutcome {
                                local_slr,
                                remote_slr: remote_slr.unwrap_or(0),
                                received_pdus,
                            });
                        }

                        SCCP_RLSD => {
                            info!("[ <<< SS7  ] Peer sent SCCP RLSD; replying RLC");
                            let r_slr = remote_slr.unwrap_or(msg.slr);
                            let rlc = sccp::build_rlc(r_slr, local_slr);
                            self.m3ua
                                .transmit_sccp(params.link_id, params.peer_dpc, params.routing_context, &rlc)
                                .await;
                            info!("[ >>> SS7  ] Sent SCCP RLC; session closed");

                            return Ok(SessionOutcome {
                                local_slr,
                                remote_slr: r_slr,
                                received_pdus,
                            });
                        }

                        SCCP_RLC => {
                            info!("[ <<< SS7  ] SCCP RLC received; session teardown complete");
                            return Ok(SessionOutcome {
                                local_slr,
                                remote_slr: remote_slr.unwrap_or(msg.slr),
                                received_pdus,
                            });
                        }

                        _ => {}
                    }
                }
            }
        }
    }

    fn resolve_rc(&self, link_id: u32) -> u32 {
        self.cfg
            .m3ua
            .remote_as
            .iter()
            .find(|ras| ras.link_ids.contains(&link_id))
            .map(|ras| ras.routing_context)
            .unwrap_or(0)
    }
}

/// Resolves sequential raw hex responses from scenario arrays for RNC and BSC.
fn resolve_next_raw_response(events: &HashMap<String, Value>, step_index: usize) -> Option<Vec<u8>> {
    let candidate_keys = ["position_activation", "connection_oriented"];

    for key in candidate_keys {
        if let Some(arr) = events.get(key).and_then(|v| v.as_array()) {
            if let Some(hex_str) = arr
                .get(step_index)
                .and_then(|item| item.get("pdu"))
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                return hex::decode(hex_str).ok();
            }
        }
    }

    None
}

fn is_rnc_pcap_final_outcome(ssn: u8, payload: &[u8]) -> bool {
    if ssn != sccp::SSN_PCAP && ssn != sccp::SSN_PCAP_ALT {
        return false;
    }
    if payload.len() < 2 {
        return false;
    }
    let pdu_type = payload[0];
    let proc_code = payload[1];
    // 0x20 = SuccessfulOutcome, 0x40 = UnsuccessfulOutcome, 0x09 = PositionInitiation
    matches!(pdu_type, 0x20 | 0x40) && proc_code == 0x09
}

enum StepAction {
    Transmit(Vec<u8>),
    SilentDrop, // simulate_timeout: true -> simulate no response
    AbortRlsd,  // simulate_abort: true   -> directly send RLSD
    Exhausted,  // simuation data empty   -> failover send RLSD
}

fn resolve_next_step(
    events: &HashMap<String, Value>,
    step_index: usize,
    is_bsc: bool,
    inbound_pdu: &[u8],
) -> Result<StepAction, String> {
    let key = if is_bsc {
        "connection_oriented"
    } else {
        "position_activation"
    };

    let Some(arr) = events.get(key).and_then(|v| v.as_array()) else {
        return Ok(StepAction::Exhausted);
    };

    let Some(item) = arr.get(step_index) else {
        return Ok(StepAction::Exhausted);
    };

    // 1. Check negative case
    if item
        .get("simulate_timeout")
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
    {
        return Ok(StepAction::SilentDrop);
    }

    if item
        .get("simulate_abort")
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
    {
        return Ok(StepAction::AbortRlsd);
    }

    // 2. Mode Raw Hex PDU injection
    if let Some(hex_str) = item
        .get("pdu")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let mut bytes = hex::decode(hex_str).map_err(|e| format!("Invalid hex in '{key}[{step_index}]': {e}"))?;
        if is_bsc {
            crate::sigtran::bsc::mirror_rrlp_ref_num(inbound_pdu, &mut bytes);
        } else if inbound_pdu.len() >= 5 && bytes.len() >= 5 {
            bytes[3..5].copy_from_slice(&inbound_pdu[3..5]);
        }
        return Ok(StepAction::Transmit(bytes));
    }

    // 3. Mode JSON-to-APER Encoder
    if !is_bsc {
        let long_tid = if inbound_pdu.len() >= 5 {
            u16::from_be_bytes([inbound_pdu[3], inbound_pdu[4]]) & 0x7FFF
        } else {
            0
        };
        let bytes = crate::codec::pcap::encode_position_activation_response(item, long_tid)?;
        return Ok(StepAction::Transmit(bytes));
    }

    Ok(StepAction::Exhausted)
}
