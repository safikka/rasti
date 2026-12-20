use crate::api::dto::{LocateRequest, LocateResponse, ResponseParam};
use crate::config::Config;
use crate::error::RastiError;
use crate::sigtran::sccp::{SSN_BSSAP_LE_BSC, SSN_BSSAP_LE_SMLC, SSN_PCAP};
use crate::sigtran::session::{OutboundSessionParams, SccpEngine};
use crate::storage::mongo::MongoRepo;
use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use bytes::Bytes;
use serde_json::json;
use std::sync::atomic::{AtomicU16, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tracing::{error, info};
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
) -> (StatusCode, Json<LocateResponse>) {
    let request_uuid = Uuid::new_v4().to_string();
    let version = if req.version.is_empty() {
        "1.0".to_string()
    } else {
        req.version.clone()
    };
    let req_type = if req.req_type.trim().is_empty() {
        state.cfg.http_server.default_route_type.clone()
    } else {
        req.req_type.trim().to_string()
    };
    let ismsc_did = req.param.ismsc_did.unwrap_or(0);

    let Some(sim_id) = req.param.simulation_id else {
        return build_error_response(
            StatusCode::BAD_REQUEST,
            version,
            req.uuid,
            request_uuid,
            req_type,
            ismsc_did,
            &RastiError::InvalidRequest("Missing mandatory field: simulationId".into()),
        );
    };

    if req.param.ismsc_did.is_none() {
        return build_error_response(
            StatusCode::BAD_REQUEST,
            version,
            req.uuid,
            request_uuid,
            req_type,
            0,
            &RastiError::InvalidRequest("Missing mandatory field: ismscDid".into()),
        );
    }

    info!(
        %request_uuid,
        route_type = %req_type,
        simulation_id = sim_id,
        "Inbound HTTP locate trigger"
    );

    match execute_locate_pipeline(&state, &req_type, sim_id).await {
        Ok(outcome) => {
            let payload = LocateResponse {
                version,
                uuid: req.uuid,
                request_uuid,
                req_type,
                param: ResponseParam {
                    ismsc_did,
                    user_error: 0,
                    ue_position_estimate: Some(json!({
                        "localSlr": format!("0x{:06x}", outcome.local_slr),
                        "remoteSlr": format!("0x{:06x}", outcome.remote_slr),
                        "receivedPdus": outcome.received_pdus,
                    })),
                    error_detail: None,
                },
            };
            (StatusCode::OK, Json(payload))
        }
        Err(err) => {
            let status = match &err {
                RastiError::InvalidRequest(_) => StatusCode::BAD_REQUEST,
                RastiError::Timeout(_) => StatusCode::GATEWAY_TIMEOUT,
                RastiError::LinkUnavailable(_) => StatusCode::SERVICE_UNAVAILABLE,
                _ => StatusCode::INTERNAL_SERVER_ERROR,
            };
            error!(%request_uuid, error = %err, "Locate pipeline failed");
            build_error_response(
                status,
                version,
                req.uuid,
                request_uuid,
                req_type,
                ismsc_did,
                &err,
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

fn build_error_response(
    status: StatusCode,
    version: String,
    uuid: String,
    request_uuid: String,
    req_type: String,
    ismsc_did: i64,
    err: &RastiError,
) -> (StatusCode, Json<LocateResponse>) {
    let payload = LocateResponse {
        version,
        uuid,
        request_uuid,
        req_type,
        param: ResponseParam {
            ismsc_did,
            user_error: err.telemetry_code(),
            ue_position_estimate: None,
            error_detail: Some(err.to_string()),
        },
    };
    (status, Json(payload))
}
