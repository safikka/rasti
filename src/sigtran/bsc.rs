use serde_json::Value;
use std::collections::HashMap;

pub const MSG_CONN_ORIENTED_INFO: u8 = 0x2a;
pub const MSG_PERFORM_LOC_RSP: u8 = 0x2d;
pub const MSG_PERFORM_LOC_ABORT: u8 = 0x2e;
const BSSLAP_MS_POSITION_CMD: u8 = 0x0f;
const DEFAULT_RRLP_ASSISTANCE_ACK_HEX: &str = "000c2a490008011019001b000106";

/// Checks if the inbound BSSMAP-LE frame is a final Perform Location Response (0x2D) or Abort (0x2E).
pub fn is_bsc_final_outcome(payload: &[u8]) -> bool {
    payload.len() >= 3 && matches!(payload[2], MSG_PERFORM_LOC_RSP | MSG_PERFORM_LOC_ABORT)
}

/// Checks if the inbound frame is a BSSMAP-LE Connection Oriented Info (0x2A) carrying RRLP Assistance Data
/// and auto-ack is enabled in the MongoDB scenario. Returns the patched Ack bytes if triggered.
pub fn try_build_auto_ack(
    events: &HashMap<String, Value>,
    payload: &[u8],
) -> Option<Vec<u8>> {
    let auto_ack = events
        .get("auto_ack_rrlp_assistance_data")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);

    if !auto_ack || payload.len() < 3 || payload[2] != MSG_CONN_ORIENTED_INFO {
        return None;
    }

    let apdu = extract_bsslap_apdu(payload)?;
    if !is_bsslap_rrlp_assistance_data(apdu) {
        return None;
    }

    let mut ack_bytes = hex::decode(DEFAULT_RRLP_ASSISTANCE_ACK_HEX).ok()?;
    if let Some(ref_num) = extract_bsslap_rrlp_ref_num(apdu) {
        patch_bssmap_rrlp_ref_num(&mut ack_bytes, ref_num);
    }
    Some(ack_bytes)
}

/// Extracts the 3-bit RRLP reference number from an inbound BSSMAP-LE 0x2A frame and patches it into the outbound response.
pub fn mirror_rrlp_ref_num(inbound_bssmap: &[u8], outbound_bssmap: &mut [u8]) {
    if inbound_bssmap.len() < 3 || inbound_bssmap[2] != MSG_CONN_ORIENTED_INFO {
        return;
    }
    if let Some(apdu) = extract_bsslap_apdu(inbound_bssmap) {
        if let Some(ref_num) = extract_bsslap_rrlp_ref_num(apdu) {
            patch_bssmap_rrlp_ref_num(outbound_bssmap, ref_num);
        }
    }
}

fn extract_bsslap_apdu(data: &[u8]) -> Option<&[u8]> {
    let mut offset = 3usize;
    while offset < data.len() {
        let tag = data[offset];
        match tag {
            0x49 => {
                if offset + 3 > data.len() {
                    return None;
                }
                let len = u16::from_be_bytes([data[offset + 1], data[offset + 2]]) as usize;
                let start = offset + 3;
                let end = start + len;
                if end <= data.len() {
                    return Some(&data[start..end]);
                }
                return None;
            }
            0x4f => offset += 3,
            _ => {
                if offset + 1 >= data.len() {
                    break;
                }
                let ie_len = data[offset + 1] as usize;
                offset += 2 + ie_len;
            }
        }
    }
    None
}

fn is_bsslap_rrlp_assistance_data(apdu: &[u8]) -> bool {
    if apdu.len() < 2 || (apdu[1] != 0x0f && apdu[1] != 0x10) {
        return false;
    }

    let mut offset = 2usize;
    while offset < apdu.len() {
        let tag = apdu[offset];
        if tag == 0x19 {
            if offset + 5 >= apdu.len() {
                return false;
            }
            let rrlp_first_byte = apdu[offset + 5];
            let is_not_extended = (rrlp_first_byte & 0x80) == 0;
            let component_choice = (rrlp_first_byte >> 1) & 0x07;
            return is_not_extended && component_choice == 2;
        }
        if offset + 1 >= apdu.len() {
            break;
        }
        let ie_len = apdu[offset + 1] as usize;
        offset += 2 + ie_len;
    }
    false
}

fn extract_bsslap_rrlp_ref_num(apdu: &[u8]) -> Option<u8> {
    if apdu.len() < 4 || apdu[0] != 0x01 || apdu[1] != BSSLAP_MS_POSITION_CMD {
        return None;
    }

    let payload = &apdu[2..];
    let mut offset = 0usize;
    while offset < payload.len() {
        let tag = payload[offset];
        match tag {
            0x19 => offset += 2,
            0x1b | 0x1e => {
                let val_start = offset + 3;
                if val_start < payload.len() {
                    return Some((payload[val_start] >> 5) & 0x07);
                }
                return None;
            }
            _ => {
                if offset + 1 >= payload.len() {
                    break;
                }
                offset += 2 + (payload[offset + 1] as usize);
            }
        }
    }
    None
}

fn patch_bssmap_rrlp_ref_num(out: &mut [u8], ref_num: u8) {
    let mut offset = 3usize;
    while offset + 3 <= out.len() {
        let tag = out[offset];
        if tag == 0x49 {
            let apdu_len = u16::from_be_bytes([out[offset + 1], out[offset + 2]]) as usize;
            let apdu_start = offset + 3;
            let apdu_end = (apdu_start + apdu_len).min(out.len());

            if apdu_start + 2 < apdu_end
                && out[apdu_start] == 0x01
                && out[apdu_start + 1] == BSSLAP_MS_POSITION_CMD
            {
                let mut sub_offset = apdu_start + 2;
                while sub_offset < apdu_end {
                    let sub_tag = out[sub_offset];
                    match sub_tag {
                        0x19 => sub_offset += 2,
                        0x1b | 0x1e => {
                            let rrlp_byte_idx = sub_offset + 3;
                            if rrlp_byte_idx < apdu_end {
                                out[rrlp_byte_idx] =
                                    (out[rrlp_byte_idx] & 0x1F) | ((ref_num & 0x07) << 5);
                            }
                            return;
                        }
                        _ => {
                            if sub_offset + 1 >= apdu_end {
                                break;
                            }
                            sub_offset += 2 + (out[sub_offset + 1] as usize);
                        }
                    }
                }
            }
            break;
        } else if tag == 0x4f {
            offset += 3;
        } else {
            if offset + 1 >= out.len() {
                break;
            }
            let ie_len = out[offset + 1] as usize;
            offset += 2 + ie_len;
        }
    }
}
