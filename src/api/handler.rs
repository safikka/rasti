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
use tracing::{debug, error, info, warn};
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
            if let Some(last_hex) = outcome.received_pdus.last() {
                if let Ok(raw_bytes) = hex::decode(last_hex) {
                    if req_type == "bscSubscriberLocation" {
                        match crate::codec::bssmap_le::decode_perform_location_response(&raw_bytes) {
                            Ok(crate::codec::bssmap_le::BssmapFinalOutcome::Success {
                                estimate,
                                position_data,
                            }) => {
                                info!(
                                    %request_uuid,
                                    lat = estimate.degrees_of_latitude,
                                    lon = estimate.degrees_of_longitude,
                                    shape = estimate.type_of_shape,
                                    "[ >>> HTTP ] Returning decoded BSC position estimate"
                                );
                                return (
                                    StatusCode::OK,
                                    Json(StrictOrderedResponse::success_with_estimate(
                                        req.uuid,
                                        request_uuid,
                                        req_type,
                                        estimate,
                                        position_data,
                                    )),
                                );
                            }
                            Ok(crate::codec::bssmap_le::BssmapFinalOutcome::Failure {
                                description,
                                ..
                            }) => {
                                warn!(%request_uuid, %description, "[ >>> HTTP ] Returning BSC failure response");
                                return (
                                    StatusCode::OK,
                                    Json(StrictOrderedResponse::failure(
                                        req.uuid,
                                        request_uuid,
                                        req_type,
                                        0,
                                        1,
                                        description,
                                    )),
                                );
                            }
                            Err(e) => {
                                warn!(%request_uuid, error = %e, "Failed decoding BSSMAP-LE final PDU; returning zeroed estimate");
                            }
                        }
                    } else if raw_bytes.starts_with(&[0x40]) {
                        let desc = crate::codec::pcap::decode_position_initiation_failure(&raw_bytes)
                            .unwrap_or_else(|_| {
                                "SAS node rejected the position initiation request (PCAP 0x40 Unsuccessful Outcome)".to_string()
                            });
                        warn!(%request_uuid, %desc, "[ >>> HTTP ] Returning RNC protocol failure response");
                        return (
                            StatusCode::OK,
                            Json(StrictOrderedResponse::failure(
                                req.uuid,
                                request_uuid,
                                req_type,
                                0,
                                1,
                                desc,
                            )),
                        );
                    } else {
                        match crate::codec::pcap::decode_position_initiation_response(&raw_bytes) {
                            Ok(decoded) => {
                                info!(
                                    %request_uuid,
                                    lat = decoded.estimate.degrees_of_latitude,
                                    lon = decoded.estimate.degrees_of_longitude,
                                    shape = decoded.estimate.type_of_shape,
                                    "[ >>> HTTP ] Returning decoded RNC position estimate"
                                );
                                return (
                                    StatusCode::OK,
                                    Json(StrictOrderedResponse::success_with_estimate(
                                        req.uuid,
                                        request_uuid,
                                        req_type,
                                        decoded.estimate,
                                        decoded.position_data,
                                    )),
                                );
                            }
                            Err(e) => {
                                warn!(%request_uuid, error = %e, "Failed decoding final PCAP PDU; returning zeroed estimate");
                            }
                        }
                    }
                }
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
            let network_error =
                if matches!(err, RastiError::Timeout(_) | RastiError::LinkUnavailable(_)) {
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

    let initial_bytes: Vec<u8> = if let Some(raw_hex) = init_event
        .get("pdu")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let mut raw_bytes = hex::decode(raw_hex)
            .map_err(|e| RastiError::InvalidRequest(format!("Invalid hex in 'pdu': {e}")))?;

        if !is_bsc {
            if raw_bytes.len() < 5 {
                return Err(RastiError::InvalidRequest(
                    "RNC PCAP raw PDU too short to patch 2-byte LongTID".into(),
                ));
            }
            let tid = GLOBAL_TID.fetch_add(1, Ordering::Relaxed) & 0x7FFF;
            raw_bytes[3..5].copy_from_slice(&tid.to_be_bytes());
        }
        raw_bytes
    } else if !is_bsc {
        let tid = GLOBAL_TID.fetch_add(1, Ordering::Relaxed) & 0x7FFF;
        crate::codec::pcap::encode_position_initiation_request(init_event, tid)
            .map_err(|e| RastiError::InvalidRequest(format!("PCAP APER encode failed: {e}")))?
    } else {
        return Err(RastiError::InvalidRequest(format!(
            "Raw 'pdu' hex string missing in event '{}' (BSC encoder not yet enabled)",
            event_key
        )));
    };

    debug!(
        pdu_hex = %hex::encode(&initial_bytes),
        bytes = initial_bytes.len(),
        "[ >>> SS7  ] Encoded initial request PDU"
    );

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
            initial_payload: Bytes::from(initial_bytes),
            scenario_events: events,
            timeout: Duration::from_secs(timeout_sec),
        })
        .await
}
