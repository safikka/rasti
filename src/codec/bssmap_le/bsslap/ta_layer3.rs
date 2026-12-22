//! 3GPP TS 48.071 BSSLAP Timing Advance (TA) Layer 3 (`0x0D`) & TA Response (`0x02`) encoder.

use super::helper::{encode_cell_identity_list, encode_gsm_measurement_report};
use super::types::{
    BSSLAP_IEI_CELL_IDENTITY_LIST, BSSLAP_IEI_MEASUREMENT_REPORT, BSSLAP_IEI_TIMING_ADVANCE, BSSLAP_IEI_CELL_IDENTITY
};
use serde_json::Value;

/// Encodes an inner BSSLAP TA Layer 3 (`0x0D`) or TA Response (`0x02`) stream.
pub(crate) fn encode_ta_layer3_stream(
    ta_obj: &serde_json::Map<String, Value>,
    default_msg_type: u8,
) -> Result<Vec<u8>, String> {
    let msg_type = ta_obj
        .get("bsslap_msg_type")
        .or_else(|| ta_obj.get("message_type"))
        .and_then(|v| v.as_i64())
        .map(|v| v as u8)
        .unwrap_or(default_msg_type);

    let ta_val = ta_obj
        .get("timing_advance")
        .and_then(|v| v.as_i64())
        .ok_or_else(|| "BSSLAP: Mandatory IE 'timing_advance' is missing".to_string())?
        as u8;

    let mut stream = Vec::with_capacity(64);
    stream.push(msg_type);

    // Optional IE 0x09: Serving Cell Identity (mandatory in BSSLAP TA Response 0x02)
    if let Some(sci) = ta_obj.get("serving_cell_identity").and_then(|v| v.as_object()) {
        let ci = sci.get("ci").and_then(|v| v.as_u64()).unwrap_or(0) as u16;
        stream.push(BSSLAP_IEI_CELL_IDENTITY);
        stream.extend_from_slice(&ci.to_be_bytes());
    }

    // Mandatory IE 0x01: Timing Advance
    stream.push(BSSLAP_IEI_TIMING_ADVANCE);
    stream.push(ta_val);

    if let Some(meas) = ta_obj.get("measurement_report").filter(|v| !v.is_null()) {
        if let Some(mr_obj) = meas.as_object() {
            let mr_bytes = encode_gsm_measurement_report(mr_obj);
            stream.push(BSSLAP_IEI_MEASUREMENT_REPORT);
            stream.push(mr_bytes.len() as u8);
            stream.extend_from_slice(&mr_bytes);
        } else if let Some(hex_str) = meas.as_str() {
            let raw = hex::decode(hex_str.trim())
                .map_err(|e| format!("Invalid hex in measurement_report: {e}"))?;
            stream.push(BSSLAP_IEI_MEASUREMENT_REPORT);
            stream.push(raw.len() as u8);
            stream.extend_from_slice(&raw);
        }
    }

    if let Some(cid_list) = ta_obj.get("cell_identity_list").filter(|v| !v.is_null()) {
        if let Some(arr) = cid_list.as_array() {
            let list_bytes = encode_cell_identity_list(arr)?;
            if !list_bytes.is_empty() {
                stream.push(BSSLAP_IEI_CELL_IDENTITY_LIST);
                stream.push(list_bytes.len() as u8);
                stream.extend_from_slice(&list_bytes);
            }
        } else if let Some(hex_str) = cid_list.as_str() {
            let raw = hex::decode(hex_str.trim())
                .map_err(|e| format!("Invalid hex in cell_identity_list: {e}"))?;
            stream.push(BSSLAP_IEI_CELL_IDENTITY_LIST);
            stream.push(raw.len() as u8);
            stream.extend_from_slice(&raw);
        }
    }

    Ok(stream)
}
