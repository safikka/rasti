//! BSSLAP-specific Information Element encoders (GSM Measurement Report & Cell Identity List).

use super::super::helper::encode_cell_identifier_value;
use serde_json::Value;

/// Encodes a BSSLAP Cell Identity List IE value from a JSON array of cell objects.
pub(crate) fn encode_cell_identity_list(cells: &[Value]) -> Result<Vec<u8>, String> {
    let mut list_bytes = Vec::new();
    for cell in cells {
        list_bytes.extend_from_slice(&encode_cell_identifier_value(cell)?);
    }
    Ok(list_bytes)
}

/// Bit-packs a 16-octet 3GPP TS 44.018 GSM Measurement Results payload including up to 6 neighbor cells.
pub(crate) fn encode_gsm_measurement_report(mr: &serde_json::Map<String, Value>) -> [u8; 16] {
    let mut out = [0u8; 16];
    let ba_used = (mr.get("ba_used").and_then(|v| v.as_u64()).unwrap_or(0) as u8) & 0x01;
    let dtx_used = (mr.get("dtx_used").and_then(|v| v.as_u64()).unwrap_or(0) as u8) & 0x01;
    let rxlev_full =
        (mr.get("rxlev_full_serving_cell").and_then(|v| v.as_u64()).unwrap_or(0) as u8) & 0x3F;
    out[0] = (ba_used << 7) | (dtx_used << 6) | rxlev_full;

    let ba_3g = (mr.get("3g_ba_used").and_then(|v| v.as_u64()).unwrap_or(0) as u8) & 0x01;
    let meas_valid = (mr.get("meas_valid").and_then(|v| v.as_u64()).unwrap_or(0) as u8) & 0x01;
    let rxlev_sub =
        (mr.get("rxlev_sub_serving_cell").and_then(|v| v.as_u64()).unwrap_or(0) as u8) & 0x3F;
    out[1] = (ba_3g << 7) | (meas_valid << 6) | rxlev_sub;

    let si23 = (mr.get("si23_ba_used").and_then(|v| v.as_u64()).unwrap_or(0) as u8) & 0x01;
    let rxqual_full =
        (mr.get("rxqual_full_serving_cell").and_then(|v| v.as_u64()).unwrap_or(0) as u8) & 0x07;
    let rxqual_sub =
        (mr.get("rxqual_sub_serving_cell").and_then(|v| v.as_u64()).unwrap_or(0) as u8) & 0x07;

    let ncells = mr
        .get("neighbor_cells")
        .and_then(|v| v.as_array())
        .map(|a| a.as_slice())
        .unwrap_or(&[]);
    let no_ncell = (ncells.len().min(6) as u8) & 0x07;

    out[2] = (si23 << 7) | (rxqual_full << 4) | (rxqual_sub << 1) | ((no_ncell >> 2) & 0x01);
    out[3] = (no_ncell & 0x03) << 6;

    let mut bit_pos = 26usize;
    for nc in ncells.iter().take(6) {
        let rx = (nc.get("rxlev_ncell").and_then(|v| v.as_u64()).unwrap_or(0) as u32) & 0x3F;
        let bcch = (nc.get("bcch_freq_ncell").and_then(|v| v.as_u64()).unwrap_or(0) as u32) & 0x1F;
        let bsic = (nc.get("bsic_ncell").and_then(|v| v.as_u64()).unwrap_or(0) as u32) & 0x3F;
        let packed17 = (rx << 11) | (bcch << 6) | bsic;

        for b in 0..17 {
            let bit = ((packed17 >> (16 - b)) & 1) as u8;
            let idx = bit_pos + b;
            if idx / 8 < 16 && bit == 1 {
                out[idx / 8] |= 1 << (7 - (idx % 8));
            }
        }
        bit_pos += 17;
    }

    out
}
