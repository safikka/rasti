//! 3GPP TS 49.031 / TS 48.008 Cell Identifier IE value encoder.

use super::bcd::pack_mcc_mnc_to_bcd;
use serde_json::Value;

/// Encodes a 3GPP Cell Identifier value supporting all 9 discriminator layouts (`0x00`..`0x0C`).
pub(crate) fn encode_cell_identifier_value(cell_val: &Value) -> Result<Vec<u8>, String> {
    let cell_obj = cell_val
        .as_object()
        .ok_or_else(|| "Cell identifier must be a JSON object".to_string())?;

    let discriminator = cell_obj
        .get("cell_id_discriminator")
        .and_then(|v| v.as_i64())
        .ok_or_else(|| "Missing mandatory 'cell_id_discriminator' property key".to_string())?
        as u8;

    let mut payload = Vec::with_capacity(10);

    match discriminator {
        // 0x00 (CGI) or 0x0B (SAI)
        0x00 | 0x0B => {
            payload.push(discriminator);
            let mcc = cell_obj.get("mcc").and_then(|v| v.as_str()).unwrap_or("");
            let mnc = cell_obj.get("mnc").and_then(|v| v.as_str()).unwrap_or("");
            pack_mcc_mnc_to_bcd(mcc, mnc, &mut payload)?;
            let lac = cell_obj.get("lac").and_then(|v| v.as_i64()).unwrap_or(0) as u16;
            let ci = cell_obj.get("ci").and_then(|v| v.as_i64()).unwrap_or(0) as u16;
            payload.extend_from_slice(&lac.to_be_bytes());
            payload.extend_from_slice(&ci.to_be_bytes());
        }
        // 0x01 (LAC + CI)
        0x01 => {
            payload.push(0x01);
            let lac = cell_obj.get("lac").and_then(|v| v.as_i64()).unwrap_or(0) as u16;
            let ci = cell_obj.get("ci").and_then(|v| v.as_i64()).unwrap_or(0) as u16;
            payload.extend_from_slice(&lac.to_be_bytes());
            payload.extend_from_slice(&ci.to_be_bytes());
        }
        // 0x02 (CI Only)
        0x02 => {
            payload.push(0x02);
            let ci = cell_obj.get("ci").and_then(|v| v.as_i64()).unwrap_or(0) as u16;
            payload.extend_from_slice(&ci.to_be_bytes());
        }
        // 0x03 (None / No Cell)
        0x03 => {
            payload.push(0x03);
        }
        // 0x08 (Intersystem Handover CGI: MCC+MNC+LAC+RNC)
        0x08 => {
            payload.push(0x08);
            let mcc = cell_obj.get("mcc").and_then(|v| v.as_str()).unwrap_or("");
            let mnc = cell_obj.get("mnc").and_then(|v| v.as_str()).unwrap_or("");
            pack_mcc_mnc_to_bcd(mcc, mnc, &mut payload)?;
            let lac = cell_obj.get("lac").and_then(|v| v.as_i64()).unwrap_or(0) as u16;
            let rnc_id = cell_obj.get("rnc_id").and_then(|v| v.as_i64()).unwrap_or(0) as u16;
            payload.extend_from_slice(&lac.to_be_bytes());
            payload.extend_from_slice(&rnc_id.to_be_bytes());
        }
        // 0x09 (Intersystem Handover RNC Only)
        0x09 => {
            payload.push(0x09);
            let rnc_id = cell_obj.get("rnc_id").and_then(|v| v.as_i64()).unwrap_or(0) as u16;
            payload.extend_from_slice(&rnc_id.to_be_bytes());
        }
        // 0x0A (LAC + RNC)
        0x0A => {
            payload.push(0x0A);
            let lac = cell_obj.get("lac").and_then(|v| v.as_i64()).unwrap_or(0) as u16;
            let rnc_id = cell_obj.get("rnc_id").and_then(|v| v.as_i64()).unwrap_or(0) as u16;
            payload.extend_from_slice(&lac.to_be_bytes());
            payload.extend_from_slice(&rnc_id.to_be_bytes());
        }
        // 0x0C (UTRAN Cell Load: MCC+MNC+LAC+RNC+CI)
        0x0C => {
            payload.push(0x0C);
            let mcc = cell_obj.get("mcc").and_then(|v| v.as_str()).unwrap_or("");
            let mnc = cell_obj.get("mnc").and_then(|v| v.as_str()).unwrap_or("");
            pack_mcc_mnc_to_bcd(mcc, mnc, &mut payload)?;
            let lac = cell_obj.get("lac").and_then(|v| v.as_i64()).unwrap_or(0) as u16;
            let rnc_id = cell_obj.get("rnc_id").and_then(|v| v.as_i64()).unwrap_or(0) as u16;
            let ci = cell_obj.get("ci").and_then(|v| v.as_i64()).unwrap_or(0) as u16;
            payload.extend_from_slice(&lac.to_be_bytes());
            payload.extend_from_slice(&rnc_id.to_be_bytes());
            payload.extend_from_slice(&ci.to_be_bytes());
        }
        _ => {
            return Err(format!(
                "Requested 3GPP Cell Identifier discriminator layout is unsupported: {}",
                discriminator
            ));
        }
    }

    Ok(payload)
}
