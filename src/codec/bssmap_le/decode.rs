//! Binary decoders for incoming 3GPP TS 49.031 BSSMAP-LE response and abort PDUs.

use super::helper::decode_ts23032_gad;
use super::types::{
    BssmapFinalOutcome, BSSMAP_IEI_LCS_CAUSE, BSSMAP_IEI_LOCATION_ESTIMATE,
    BSSMAP_IEI_POSITIONING_DATA, MSG_PERFORM_LOC_ABORT, MSG_PERFORM_LOC_RSP,
};
use crate::api::dto::{PositionDataOutput, UePositionEstimateOutput};
use serde_json::json;

/// Decodes a BSSMAP-LE `Perform Location Response` (`0x2D`) or `Perform Location Abort` (`0x2E`) frame.
///
/// Accepts payloads starting either directly at the message type byte or prefixed with a 2-byte
/// `[0x00, length]` BSSMAP-LE header (3GPP TS 49.031 Table 9.2).
pub fn decode_perform_location_response(payload: &[u8]) -> Result<BssmapFinalOutcome, String> {
    if payload.is_empty() {
        return Err("Empty BSSMAP-LE PDU".into());
    }

    // Support both direct message-type start (0x2D/0x2E...) and 2-byte [0x00, len] BSSMAP-LE header
    let (msg_type, mut offset) = if payload[0] == 0x00 {
        if payload.len() < 3 {
            return Err("BSSMAP-LE PDU with header shorter than 3 bytes".into());
        }
        (payload[2], 3usize)
    } else {
        (payload[0], 1usize)
    };

    let mut estimate: Option<UePositionEstimateOutput> = None;
    let mut position_data = PositionDataOutput::default();
    let mut lcs_cause_val: Option<(u8, Option<u8>)> = None;

    while offset < payload.len() {
        let iei = payload[offset];
        if offset + 1 >= payload.len() {
            break;
        }
        let len = payload[offset + 1] as usize;
        let val_start = offset + 2;
        let val_end = val_start + len;

        if val_end > payload.len() {
            return Err(format!(
                "Truncated BSSMAP-LE IE 0x{:02x}: expected {} bytes, got {}",
                iei,
                len,
                payload.len() - val_start
            ));
        }

        let val = &payload[val_start..val_end];

        match iei {
            BSSMAP_IEI_LOCATION_ESTIMATE => {
                estimate = Some(decode_ts23032_gad(val)?);
            }
            BSSMAP_IEI_POSITIONING_DATA => {
                if val.len() >= 2 {
                    position_data.positioning_method_and_usage = val[1] as i32;
                } else if !val.is_empty() {
                    position_data.positioning_method_and_usage = val[0] as i32;
                }
            }
            BSSMAP_IEI_LCS_CAUSE => {
                if !val.is_empty() {
                    let cause = val[0];
                    let diag = val.get(1).copied();
                    lcs_cause_val = Some((cause, diag));
                }
            }
            _ => {}
        }

        offset = val_end;
    }

    if msg_type == MSG_PERFORM_LOC_ABORT {
        let (cause, diag) = lcs_cause_val.unwrap_or((0, None));
        let mut cause_obj = json!({ "cause_value": cause });
        if let Some(d) = diag {
            cause_obj["diagnostic_value"] = json!(d);
        }
        return Ok(BssmapFinalOutcome::Failure {
            lcs_cause: cause_obj,
            description: format!("SMLC aborted Perform Location Request (0x2E, cause={})", cause),
        });
    }

    if msg_type != MSG_PERFORM_LOC_RSP {
        return Err(format!(
            "Unexpected BSSMAP-LE final message type: 0x{:02x}",
            msg_type
        ));
    }

    if let (Some((cause, diag)), None) = (lcs_cause_val, &estimate) {
        let mut cause_obj = json!({ "cause_value": cause });
        if let Some(d) = diag {
            cause_obj["diagnostic_value"] = json!(d);
        }
        return Ok(BssmapFinalOutcome::Failure {
            lcs_cause: cause_obj,
            description: format!("SMLC returned LCS Cause {} in Perform Location Response", cause),
        });
    }

    Ok(BssmapFinalOutcome::Success {
        estimate: estimate.unwrap_or_else(|| UePositionEstimateOutput {
            gad_polygon: json!({}),
            ..Default::default()
        }),
        position_data,
    })
}