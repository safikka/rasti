use crate::api::dto::{LocateRequest, StrictOrderedResponse};
use crate::config::Config;
use crate::error::RastiError;
use crate::sigtran::sccp::{SSN_BSSAP_LE_BSC, SSN_BSSAP_LE_SMLC, SSN_PCAP};
use crate::sigtran::session::{OutboundSessionParams, SccpEngine};
use crate::storage::mongo::MongoRepo;
use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use bytes::Bytes;
use std::sync::atomic::{AtomicU16, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tracing::{error, info, warn};
use uuid::Uuid;

static GLOBAL_TID: AtomicU16 = AtomicU16::new(1);

#[derive(Clone)]
pub struct AppState {
    pub cfg: Arc<Config>,
    pub mongo: MongoRepo,
    pub sccp: SccpEngine,
}

pub async fn handle_locate_trigger(
    State(state): State<AppState>,
    Json(req): Json<LocateRequest>,
) -> (StatusCode, Json<StrictOrderedResponse>) {
    let request_uuid = Uuid::new_v4().to_string();
    let req_type = if req.req_type.trim().is_empty() {
        state.cfg.http_server.default_route_type.clone()
    } else {
        req.req_type.trim().to_string()
    };

    let Some(sim_id) = req.param.simulation_id else {
        let err = RastiError::InvalidRequest("Missing mandatory field: simulationId".into());
        return (
            StatusCode::BAD_REQUEST,
            Json(StrictOrderedResponse::failure(
                req.uuid,
                request_uuid,
                req_type,
                err.telemetry_code(),
                0,
                err.to_string(),
            )),
        );
    };

    if req.param.ismsc_did.is_none() {
        let err = RastiError::InvalidRequest("Missing mandatory field: ismscDid".into());
        return (
            StatusCode::BAD_REQUEST,
            Json(StrictOrderedResponse::failure(
                req.uuid,
                request_uuid,
                req_type,
                err.telemetry_code(),
                0,
                err.to_string(),
            )),
        );
    }

    info!(
        %request_uuid,
        route_type = %req_type,
        simulation_id = sim_id,
        "[ <<< HTTP ] Inbound locate trigger"
    );

    match execute_locate_pipeline(&state, &req_type, sim_id).await {
        Ok(outcome) => {
            let is_protocol_failure = outcome
                .received_pdus
                .last()
                .map(|hex| {
                    if req_type == "bscSubscriberLocation" {
                        hex.len() >= 6 && &hex[4..6] == "2e"
                    } else {
                        hex.starts_with("40")
                    }
                })
                .unwrap_or(false);

            if is_protocol_failure {
                let desc = if req_type == "bscSubscriberLocation" {
                    "SMLC node rejected or aborted the perform location request (BSSMAP-LE 0x2E)"
                } else {
                    "SAS node rejected the position initiation request (PCAP 0x40 Unsuccessful Outcome)"
                };
                warn!(%request_uuid, %desc, "[ >>> HTTP ] Returning protocol failure response");
                return (
                    StatusCode::OK,
                    Json(StrictOrderedResponse::failure(
                        req.uuid,
                        request_uuid,
                        req_type,
                        0,
                        1,
                        desc.into(),
                    )),
                );
            }

            info!(%request_uuid, "[ >>> HTTP ] Returning locate success response");
            (
                StatusCode::OK,
                Json(StrictOrderedResponse::success(
                    req.uuid,
                    request_uuid,
                    req_type,
                )),
            )
        }
        Err(err) => {
            let status = match &err {
                RastiError::InvalidRequest(_) => StatusCode::BAD_REQUEST,
                RastiError::Timeout(_) => StatusCode::GATEWAY_TIMEOUT,
                RastiError::LinkUnavailable(_) => StatusCode::SERVICE_UNAVAILABLE,
                _ => StatusCode::INTERNAL_SERVER_ERROR,
            };
            let network_error = if matches!(err, RastiError::Timeout(_) | RastiError::LinkUnavailable(_)) {
                1
            } else {
                0
            };
            error!(%request_uuid, error = %err, "[ >>> HTTP ] Returning error response");
            (
                status,
                Json(StrictOrderedResponse::failure(
                    req.uuid,
                    request_uuid,
                    req_type,
                    err.telemetry_code(),
                    network_error,
                    err.to_string(),
                )),
            )
        }
    }
}

async fn execute_locate_pipeline(
    state: &AppState,
    req_type: &str,
    sim_id: i64,
) -> Result<crate::sigtran::session::SessionOutcome, RastiError> {
    let route = state.cfg.resolve_route(req_type)?;
    let collection = state.cfg.resolve_collection(req_type)?;
    let events = state
        .mongo
        .get_events_by_simulation_id(collection, sim_id)
        .await?;

    let is_bsc = req_type == "bscSubscriberLocation";
    let (event_key, calling_ssn, called_ssn) = if is_bsc {
        ("perform_location_request", SSN_BSSAP_LE_BSC, SSN_BSSAP_LE_SMLC)
    } else {
        ("position_initiation_request", SSN_PCAP, SSN_PCAP)
    };

    let init_event = events.get(event_key).ok_or_else(|| {
        RastiError::InvalidRequest(format!(
            "Event '{}' missing in MongoDB document for SimulationID {}",
            event_key, sim_id
        ))
    })?;

    let raw_hex = init_event
        .get("pdu")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            RastiError::InvalidRequest(format!(
                "Raw 'pdu' hex string missing in event '{}' (Phase 1 MVP requires raw PDU)",
                event_key
            ))
        })?;

    let mut raw_bytes = hex::decode(raw_hex)
        .map_err(|e| RastiError::InvalidRequest(format!("Invalid hex in 'pdu': {e}")))?;

    // Patch 2-byte LongTID at offset [3..5] for RNC PCAP initiation frames
    if !is_bsc {
        if raw_bytes.len() < 5 {
            return Err(RastiError::InvalidRequest(
                "RNC PCAP raw PDU too short to patch 2-byte LongTID".into(),
            ));
        }
        let tid = GLOBAL_TID.fetch_add(1, Ordering::Relaxed);
        raw_bytes[3..5].copy_from_slice(&tid.to_be_bytes());
    }

    let timeout_sec = state
        .cfg
        .http_server
        .http_timeout_sec
        .min(state.cfg.session_timeout_sec);

    state
        .sccp
        .run_outbound_session(OutboundSessionParams {
            link_id: route.link_id,
            peer_dpc: route.dpc,
            routing_context: route.routing_context,
            calling_ssn,
            called_ssn,
            initial_payload: Bytes::from(raw_bytes),
            scenario_events: events,
            timeout: Duration::from_secs(timeout_sec),
        })
        .await
}
