use crate::api::dto::{PositionDataOutput, UePositionEstimateOutput};
use serde_json::{json, Value};

pub const MSG_CONN_ORIENTED_INFO: u8 = 0x2a;
pub const MSG_PERFORM_LOC_REQ: u8 = 0x2b;
pub const MSG_PERFORM_LOC_RSP: u8 = 0x2d;
pub const MSG_PERFORM_LOC_ABORT: u8 = 0x2e;

// BSSMAP-LE Information Element Identifiers (3GPP TS 49.031)
const BSSMAP_IEI_IMSI: u8 = 0x00;
const BSSMAP_IEI_CELL_IDENTIFIER: u8 = 0x05;
const BSSMAP_IEI_CLASSMARK_INFO_3: u8 = 0x13;
const BSSMAP_IEI_CHOSEN_CHANNEL: u8 = 0x21;
const BSSMAP_IEI_LCS_QOS: u8 = 0x3e;
const BSSMAP_IEI_LCS_PRIORITY: u8 = 0x43;
const BSSMAP_IEI_LOCATION_TYPE: u8 = 0x44;
const BSSMAP_IEI_LOCATION_ESTIMATE: u8 = 0x45;
const BSSMAP_IEI_POSITIONING_DATA: u8 = 0x46;
const BSSMAP_IEI_LCS_CAUSE: u8 = 0x47;
const BSSMAP_IEI_LCS_CLIENT_TYPE: u8 = 0x48;
const BSSMAP_IEI_APDU: u8 = 0x49;
const BSSMAP_IEI_IMEI: u8 = 0x80;

// BSSLAP Information Element Identifiers (3GPP TS 48.071)
const BSSLAP_IEI_TIMING_ADVANCE: u8 = 0x01;
const BSSLAP_IEI_MEASUREMENT_REPORT: u8 = 0x14;
const BSSLAP_IEI_CELL_IDENTITY_LIST: u8 = 0x1c;

pub enum BssmapFinalOutcome {
    Success {
        estimate: UePositionEstimateOutput,
        position_data: PositionDataOutput,
    },
    Failure {
        lcs_cause: Value,
        description: String,
    },
}

/// Decodes a BSSMAP-LE Perform Location Response (0x2D) or Abort (0x2E) frame (3GPP TS 49.031 Table 9.2).
pub fn decode_bssmap_final_pdu(payload: &[u8]) -> Result<BssmapFinalOutcome, String> {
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

/// Encodes a structured JSON `perform_location_request` into BSSMAP-LE 0x2B bytes.
pub fn encode_perform_location_request(event_json: &Value) -> Result<Vec<u8>, String> {
    let param = event_json
        .get("param")
        .and_then(|v| v.as_object())
        .or_else(|| event_json.as_object())
        .ok_or_else(|| "Invalid JSON object in perform_location_request".to_string())?;

    let mut body: Vec<u8> = Vec::with_capacity(128);
    body.push(MSG_PERFORM_LOC_REQ);

    // 1. Mandatory IE: Location Type (Tag: 0x44)
    let loc_type = param
        .get("location_type")
        .and_then(|v| v.as_object())
        .ok_or_else(|| "Mandatory IE 'location_type' is missing or null".to_string())?;
    let loc_info = loc_type
        .get("location_information")
        .and_then(|v| v.as_i64())
        .ok_or_else(|| "Missing mandatory 'location_information' inside location_type".to_string())?
        as u8;

    if loc_info == 0 {
        // 3GPP TS 49.031: When location_information == 0, Positioning Method MUST be omitted
        body.extend_from_slice(&[BSSMAP_IEI_LOCATION_TYPE, 0x01, loc_info]);
    } else {
        let pos_meth = loc_type
            .get("positioning_method")
            .and_then(|v| v.as_i64())
            .ok_or_else(|| {
                "Missing 'positioning_method' which is mandatory when location_information != 0"
                    .to_string()
            })? as u8;

        let ganss_opt = if pos_meth == 4 || pos_meth == 5 {
            loc_type
                .get("ganss_location_type")
                .and_then(|v| v.as_i64())
                .map(|v| v as u8)
        } else {
            None
        };

        body.push(BSSMAP_IEI_LOCATION_TYPE);
        body.push(if ganss_opt.is_some() { 3 } else { 2 });
        body.push(loc_info);
        body.push(pos_meth);
        if let Some(ganss_type) = ganss_opt {
            body.push(ganss_type);
        }
    }

    // 2. Mandatory IE: Cell Identifier (Tag: 0x05)
    let cell_obj = param
        .get("cell_identifier")
        .ok_or_else(|| "Mandatory IE 'cell_identifier' is missing or null".to_string())?;
    let cell_val = encode_cell_identifier_value(cell_obj)?;
    body.push(BSSMAP_IEI_CELL_IDENTIFIER);
    body.push(cell_val.len() as u8);
    body.extend_from_slice(&cell_val);

    // 3. Optional IE: Classmark Information Type 3 (Tag: 0x13)
    if let Some(cm3) = param.get("classmark_info_3").filter(|v| !v.is_null()) {
        if let Some(hex_str) = cm3.as_str() {
            let mut cm_bytes = hex::decode(hex_str.trim())
                .map_err(|e| format!("Invalid hex in classmark_info_3: {e}"))?;
            if cm_bytes.len() >= 2 && cm_bytes[0] == BSSMAP_IEI_CLASSMARK_INFO_3 {
                cm_bytes = cm_bytes[2..].to_vec();
            }
            if !cm_bytes.is_empty() {
                body.push(BSSMAP_IEI_CLASSMARK_INFO_3);
                body.push(cm_bytes.len() as u8);
                body.extend_from_slice(&cm_bytes);
            }
        } else if let Some(cm3_obj) = cm3.as_object() {
            let cm_bytes = encode_classmark_3_value(cm3_obj);
            body.push(BSSMAP_IEI_CLASSMARK_INFO_3);
            body.push(cm_bytes.len() as u8);
            body.extend_from_slice(&cm_bytes);
        }
    }

    // 4. Optional IE: LCS Client Type (Tag: 0x48)
    if let Some(ct) = param.get("lcs_client_type").and_then(|v| v.as_i64()) {
        body.extend_from_slice(&[BSSMAP_IEI_LCS_CLIENT_TYPE, 0x01, ct as u8]);
    }

    // 5. Optional IE: Chosen Channel (Tag: 0x21)
    if let Some(cc) = param.get("chosen_channel").and_then(|v| v.as_i64()) {
        body.extend_from_slice(&[BSSMAP_IEI_CHOSEN_CHANNEL, 0x01, cc as u8]);
    }

    // 6. Optional IE: LCS Priority (Tag: 0x43)
    if let Some(prio) = param.get("lcs_priority").and_then(|v| v.as_i64()) {
        body.extend_from_slice(&[BSSMAP_IEI_LCS_PRIORITY, 0x01, prio as u8]);
    }

    // 7. Optional IE: LCS QoS (Tag: 0x3E) - exact layout matching C++
    if let Some(qos) = param.get("lcs_qos").and_then(|v| v.as_object()) {
        body.push(BSSMAP_IEI_LCS_QOS);
        let vert = qos
            .get("vertical_accuracy_code")
            .or_else(|| qos.get("vertical_accuracy"))
            .and_then(|v| v.as_i64());
        body.push(if vert.is_some() { 4 } else { 3 });
        body.push(
            qos.get("horizontal_accuracy")
                .and_then(|v| v.as_i64())
                .unwrap_or(0) as u8,
        );
        if let Some(v) = vert {
            body.push(v as u8);
        }
        body.push(
            qos.get("response_time")
                .and_then(|v| v.as_i64())
                .unwrap_or(0) as u8,
        );
        body.push(0x00);
    }

    // 8. Optional IE: BSSLAP APDU Container (ta_layer_3, Tag: 0x49)
    if let Some(ta_obj) = param.get("ta_layer_3").and_then(|v| v.as_object()) {
        let bsslap_stream = encode_ta_layer3_stream(ta_obj, 0x0d)?;
        let stream_len = (bsslap_stream.len() + 1) as u16;
        body.push(BSSMAP_IEI_APDU);
        body.extend_from_slice(&stream_len.to_be_bytes());
        body.push(0x01); // ProtocolID BSSLAP
        body.extend_from_slice(&bsslap_stream);
    }

    // 9. Optional IE: IMSI (Tag: 0x00)
    if let Some(imsi_str) = param.get("imsi").and_then(|v| v.as_str()) {
        let imsi_bcd = encode_mobile_identity_bcd(imsi_str, 0x01);
        body.push(BSSMAP_IEI_IMSI);
        body.push(imsi_bcd.len() as u8);
        body.extend_from_slice(&imsi_bcd);
    }

    // 10. Optional IE: IMEI (Tag: 0x80)
    if let Some(imei_str) = param.get("imei").and_then(|v| v.as_str()) {
        let imei_bcd = encode_mobile_identity_bcd(imei_str, 0x02);
        body.push(BSSMAP_IEI_IMEI);
        body.push(imei_bcd.len() as u8);
        body.extend_from_slice(&imei_bcd);
    }

    // Prepend 2-byte BSSMAP-LE header: [0x00, body_len]
    let mut frame = Vec::with_capacity(2 + body.len());
    frame.push(0x00);
    frame.push(body.len() as u8);
    frame.extend_from_slice(&body);
    Ok(frame)
}

/// Encodes a structured JSON `connection_oriented[i]` element into BSSMAP-LE 0x2A + IE 0x49 BSSLAP frame.
pub fn encode_connection_oriented_bsslap(step_json: &Value) -> Result<Vec<u8>, String> {
    let param = step_json.get("param").unwrap_or(step_json);
    let ta_obj = param
        .get("ta_layer_3")
        .or_else(|| param.get("ta_response"))
        .or_else(|| param.get("bsslap"))
        .unwrap_or(param)
        .as_object()
        .ok_or_else(|| "Expected JSON object for BSSLAP connection_oriented step".to_string())?;

    let bsslap_stream = encode_ta_layer3_stream(ta_obj, 0x02)?; // Default 0x02 = BSSLAP TA Response
    let stream_len = (bsslap_stream.len() + 1) as u16;

    let mut body = Vec::with_capacity(5 + bsslap_stream.len());
    body.push(MSG_CONN_ORIENTED_INFO);
    body.push(BSSMAP_IEI_APDU);
    body.extend_from_slice(&stream_len.to_be_bytes());
    body.push(0x01); // ProtocolID BSSLAP
    body.extend_from_slice(&bsslap_stream);

    let mut frame = Vec::with_capacity(2 + body.len());
    frame.push(0x00);
    frame.push(body.len() as u8);
    frame.extend_from_slice(&body);
    Ok(frame)
}

/// Encodes BSSLAP TA Layer 3 / TA Response inner stream
fn encode_ta_layer3_stream(
    ta_obj: &serde_json::Map<String, Value>,
    default_msg_type: u8,
) -> Result<Vec<u8>, String> {
    let msg_type = ta_obj
        .get("message_type")
        .and_then(|v| v.as_i64())
        .map(|v| v as u8)
        .unwrap_or(default_msg_type);

    let ta_val = ta_obj
        .get("timing_advance")
        .and_then(|v| v.as_i64())
        .ok_or_else(|| "TA Layer3: Mandatory IE 'timing_advance' is missing".to_string())?
        as u8;

    let mut stream = Vec::with_capacity(48);
    stream.push(msg_type);
    stream.push(BSSLAP_IEI_TIMING_ADVANCE);
    stream.push(ta_val);

    // 3. Measurement Report (Object or Hex String Fallback)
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

    // 4. Cell Identity List (Array of Objects or Hex String Fallback)
    if let Some(cid_list) = ta_obj.get("cell_identity_list").filter(|v| !v.is_null()) {
        if let Some(arr) = cid_list.as_array() {
            let mut list_bytes = Vec::new();
            for cell in arr {
                list_bytes.extend_from_slice(&encode_cell_identifier_value(cell)?);
            }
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

fn pack_mcc_mnc_to_bcd(mcc: &str, mnc: &str, out: &mut Vec<u8>) -> Result<(), String> {
    let d_mcc: Vec<u8> = mcc.bytes().filter(|b| b.is_ascii_digit()).map(|b| b - b'0').collect();
    let d_mnc: Vec<u8> = mnc.bytes().filter(|b| b.is_ascii_digit()).map(|b| b - b'0').collect();

    if d_mcc.len() != 3 || (d_mnc.len() != 2 && d_mnc.len() != 3) {
        return Err(
            "Malformed cell identifier network digits: MCC must be 3, MNC must be 2 or 3 digits."
                .into(),
        );
    }

    let octet_4 = d_mcc[1].wrapping_shl(4) | d_mcc[0];
    let mnc_dig3 = if d_mnc.len() == 3 { d_mnc[2] } else { 0x0F };
    let octet_5 = mnc_dig3.wrapping_shl(4) | d_mcc[2];
    let octet_6 = d_mnc[1].wrapping_shl(4) | d_mnc[0];

    out.push(octet_4);
    out.push(octet_5);
    out.push(octet_6);
    Ok(())
}

/// Bit-exact encode_cell_identifier_ie supporting all 9 3GPP discriminators.
fn encode_cell_identifier_value(cell_val: &Value) -> Result<Vec<u8>, String> {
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

fn encode_plmn_bcd(mcc: &str, mnc: &str) -> [u8; 3] {
    let d_mcc: Vec<u8> = mcc
        .bytes()
        .filter(|b| b.is_ascii_digit())
        .map(|b| b - b'0')
        .collect();
    let d_mnc: Vec<u8> = mnc
        .bytes()
        .filter(|b| b.is_ascii_digit())
        .map(|b| b - b'0')
        .collect();

    let mcc1 = *d_mcc.first().unwrap_or(&0);
    let mcc2 = *d_mcc.get(1).unwrap_or(&0);
    let mcc3 = *d_mcc.get(2).unwrap_or(&0);

    let mnc1 = *d_mnc.first().unwrap_or(&0);
    let mnc2 = *d_mnc.get(1).unwrap_or(&0);
    let mnc3 = *d_mnc.get(2).unwrap_or(&0x0F);

    [
        mcc2.wrapping_shl(4) | mcc1,
        mnc3.wrapping_shl(4) | mcc3,
        mnc2.wrapping_shl(4) | mnc1,
    ]
}

fn encode_mobile_identity_bcd(digits: &str, identity_type: u8) -> Vec<u8> {
    let clean: Vec<u8> = digits
        .bytes()
        .filter(|b| b.is_ascii_digit())
        .map(|b| b - b'0')
        .collect();

    if clean.is_empty() {
        return vec![identity_type & 0x07];
    }

    let is_odd: u8 = if (clean.len() % 2) != 0 { 1 } else { 0 };
    let first_digit = clean[0];
    let mut out = Vec::with_capacity(1 + clean.len() / 2);
    out.push(first_digit.wrapping_shl(4) | is_odd.wrapping_shl(3) | (identity_type & 0x07));

    let mut i = 1usize;
    while i < clean.len() {
        let low = clean[i];
        let high = if i + 1 < clean.len() {
            clean[i + 1]
        } else {
            0x0F
        };
        out.push(high.wrapping_shl(4) | low);
        i += 2;
    }
    out
}

struct BitstreamWriter {
    payload: Vec<u8>,
    cur_byte: u8,
    bit_count: u8,
}

impl BitstreamWriter {
    fn new() -> Self {
        Self {
            payload: Vec::with_capacity(8),
            cur_byte: 0,
            bit_count: 0,
        }
    }

    fn write_bits(&mut self, val: u8, num_bits: u8) {
        for i in (0..num_bits).rev() {
            let bit = (val >> i) & 1;
            self.cur_byte = (self.cur_byte << 1) | bit;
            self.bit_count += 1;
            if self.bit_count == 8 {
                self.payload.push(self.cur_byte);
                self.cur_byte = 0;
                self.bit_count = 0;
            }
        }
    }

    fn flush(&mut self) {
        if self.bit_count > 0 {
            self.cur_byte <<= 8 - self.bit_count;
            self.payload.push(self.cur_byte);
            self.cur_byte = 0;
            self.bit_count = 0;
        }
    }
}

/// Encode Classmark 3 BSSMAP-LE
fn encode_classmark_3_value(cm3_obj: &serde_json::Map<String, Value>) -> Vec<u8> {
    let mut writer = BitstreamWriter::new();

    // 1. spare bit (1 bit)
    writer.write_bits(0, 1);

    // 2. Multiband supported (3 bits)
    let multiband = cm3_obj
        .get("multiband_supported")
        .and_then(|v| v.as_str())
        .unwrap_or("101");
    let mb_val = u8::from_str_radix(multiband.trim(), 2).unwrap_or(5);
    writer.write_bits(mb_val, 3);

    // 3. A5 bits (4 bits)
    if let Some(a5) = cm3_obj.get("a5_bits").and_then(|v| v.as_object()) {
        writer.write_bits(a5.get("a5_7").and_then(|v| v.as_i64()).unwrap_or(0) as u8, 1);
        writer.write_bits(a5.get("a5_6").and_then(|v| v.as_i64()).unwrap_or(0) as u8, 1);
        writer.write_bits(a5.get("a5_5").and_then(|v| v.as_i64()).unwrap_or(0) as u8, 1);
        writer.write_bits(a5.get("a5_4").and_then(|v| v.as_i64()).unwrap_or(0) as u8, 1);
    } else {
        writer.write_bits(0, 4);
    }

    // Conditional radio capabilities based on multiband string
    match multiband.trim() {
        "101" | "110" => {
            writer.write_bits(
                cm3_obj
                    .get("associated_radio_capability_2")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0) as u8,
                4,
            );
            writer.write_bits(
                cm3_obj
                    .get("associated_radio_capability_1")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0) as u8,
                4,
            );
        }
        "001" | "010" | "100" => {
            writer.write_bits(0, 4);
            writer.write_bits(
                cm3_obj
                    .get("associated_radio_capability_1")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0) as u8,
                4,
            );
        }
        _ => {}
    }

    // 4. R Support Group
    if let Some(r_obj) = cm3_obj.get("r_support").and_then(|v| v.as_object()) {
        writer.write_bits(1, 1);
        writer.write_bits(
            r_obj
                .get("r_gsm_band_associated_radio_capability")
                .and_then(|v| v.as_i64())
                .unwrap_or(0) as u8,
            3,
        );
    } else {
        writer.write_bits(0, 1);
    }

    // 5. HSCSD Multi Slot Capability Group
    if let Some(hscsd) = cm3_obj
        .get("hscsd_multi_slot_capability")
        .and_then(|v| v.as_object())
    {
        writer.write_bits(1, 1);
        writer.write_bits(
            hscsd
                .get("hscsd_multi_slot_class")
                .and_then(|v| v.as_i64())
                .unwrap_or(0) as u8,
            5,
        );
    } else {
        writer.write_bits(0, 1);
    }

    // 6. UCS2 treatment & Extended Measurement
    writer.write_bits(
        cm3_obj
            .get("ucs2_treatment")
            .and_then(|v| v.as_i64())
            .unwrap_or(0) as u8,
        1,
    );
    writer.write_bits(
        cm3_obj
            .get("extended_measurement_capability")
            .and_then(|v| v.as_i64())
            .unwrap_or(0) as u8,
        1,
    );

    // 7. MS Measurement Capability Group
    if let Some(meas) = cm3_obj
        .get("ms_measurement_capability")
        .and_then(|v| v.as_object())
    {
        writer.write_bits(1, 1);
        writer.write_bits(
            meas.get("sms_value").and_then(|v| v.as_i64()).unwrap_or(0) as u8,
            4,
        );
        writer.write_bits(
            meas.get("sm_value").and_then(|v| v.as_i64()).unwrap_or(0) as u8,
            4,
        );
    } else {
        writer.write_bits(0, 1);
    }

    // 8. MS Positioning Method Capability Group
    if let Some(pos) = cm3_obj
        .get("ms_positioning_method_capability")
        .and_then(|v| v.as_object())
    {
        writer.write_bits(1, 1);
        let mut pos_method: u8 = 0;
        if pos.get("ms_assisted_e_otd").and_then(|v| v.as_bool()).unwrap_or(false) {
            pos_method |= 1 << 4;
        }
        if pos.get("ms_based_e_otd").and_then(|v| v.as_bool()).unwrap_or(false) {
            pos_method |= 1 << 3;
        }
        if pos.get("ms_assisted_gps").and_then(|v| v.as_bool()).unwrap_or(false) {
            pos_method |= 1 << 2;
        }
        if pos.get("ms_based_gps").and_then(|v| v.as_bool()).unwrap_or(false) {
            pos_method |= 1 << 1;
        }
        if pos.get("ms_conventional_gps").and_then(|v| v.as_bool()).unwrap_or(false) {
            pos_method |= 1 << 0;
        }
        writer.write_bits(pos_method, 5);
    } else {
        writer.write_bits(0, 1);
    }

    writer.flush();
    writer.payload
}

fn encode_gsm_measurement_report(mr: &serde_json::Map<String, Value>) -> [u8; 16] {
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

fn decode_ts23032_gad(bytes: &[u8]) -> Result<UePositionEstimateOutput, String> {
    if bytes.is_empty() {
        return Err("Empty Location Estimate (0x46) IE".into());
    }

    let shape_type = (bytes[0] >> 4) & 0x0F;
    let mut out = UePositionEstimateOutput {
        type_of_shape: shape_type as i32,
        gad_polygon: json!({}),
        ..Default::default()
    };

    match shape_type {
        0 => {
            let (lat, lon) = parse_gad_lat_lon(&bytes[1..])?;
            out.degrees_of_latitude = lat;
            out.degrees_of_longitude = lon;
        }
        1 => {
            if bytes.len() < 8 {
                return Err("Truncated GAD Ellipsoid Point with Uncertainty Circle".into());
            }
            let (lat, lon) = parse_gad_lat_lon(&bytes[1..7])?;
            out.degrees_of_latitude = lat;
            out.degrees_of_longitude = lon;
            out.uncertainty_code = (bytes[7] & 0x7F) as i32;
        }
        3 => {
            if bytes.len() < 11 {
                return Err("Truncated GAD Ellipsoid Point with Uncertainty Ellipse".into());
            }
            let (lat, lon) = parse_gad_lat_lon(&bytes[1..7])?;
            out.degrees_of_latitude = lat;
            out.degrees_of_longitude = lon;
            out.uncertainty_semi_major = (bytes[7] & 0x7F) as i32;
            out.uncertainty_semi_minor = (bytes[8] & 0x7F) as i32;
            out.orientation_of_major_axis = bytes[9] as i32;
            out.confidence = (bytes[10] & 0x7F) as i32;
        }
        5 => {
            let num_points = (bytes[0] & 0x0F) as usize;
            let mut pts = Vec::with_capacity(num_points);
            let mut off = 1usize;
            for _ in 0..num_points {
                if off + 6 > bytes.len() {
                    break;
                }
                let (lat, lon) = parse_gad_lat_lon(&bytes[off..off + 6])?;
                pts.push(json!({
                    "degreesOfLatitude": lat,
                    "degreesOfLongitude": lon
                }));
                off += 6;
            }
            if let Some(first) = pts.first() {
                out.degrees_of_latitude = first["degreesOfLatitude"].as_f64().unwrap_or(0.0);
                out.degrees_of_longitude = first["degreesOfLongitude"].as_f64().unwrap_or(0.0);
            }
            out.gad_polygon = json!({ "points": pts });
        }
        8 => {
            if bytes.len() < 9 {
                return Err("Truncated GAD Ellipsoid Point with Altitude".into());
            }
            let (lat, lon) = parse_gad_lat_lon(&bytes[1..7])?;
            let is_depth = (bytes[7] & 0x80) != 0;
            let raw_alt = (((bytes[7] & 0x7F) as u16) << 8) | (bytes[8] as u16);
            out.degrees_of_latitude = lat;
            out.degrees_of_longitude = lon;
            out.altitude = if is_depth {
                -(raw_alt as i32)
            } else {
                raw_alt as i32
            };
        }
        9 => {
            if bytes.len() < 14 {
                return Err("Truncated GAD Ellipsoid Point with Altitude & Uncertainty".into());
            }
            let (lat, lon) = parse_gad_lat_lon(&bytes[1..7])?;
            let is_depth = (bytes[7] & 0x80) != 0;
            let raw_alt = (((bytes[7] & 0x7F) as u16) << 8) | (bytes[8] as u16);
            out.degrees_of_latitude = lat;
            out.degrees_of_longitude = lon;
            out.altitude = if is_depth {
                -(raw_alt as i32)
            } else {
                raw_alt as i32
            };
            out.uncertainty_semi_major = (bytes[9] & 0x7F) as i32;
            out.uncertainty_semi_minor = (bytes[10] & 0x7F) as i32;
            out.orientation_of_major_axis = bytes[11] as i32;
            out.uncertainty_altitude = (bytes[12] & 0x7F) as i32;
            out.confidence = (bytes[13] & 0x7F) as i32;
        }
        10 => {
            if bytes.len() < 13 {
                return Err("Truncated GAD Ellipsoid Arc".into());
            }
            let (lat, lon) = parse_gad_lat_lon(&bytes[1..7])?;
            out.degrees_of_latitude = lat;
            out.degrees_of_longitude = lon;
            out.inner_radius = u16::from_be_bytes([bytes[7], bytes[8]]) as i32;
            out.uncertainty_radius = (bytes[9] & 0x7F) as i32;
            out.offset_angle = bytes[10] as i32;
            out.included_angle = bytes[11] as i32;
            out.confidence = (bytes[12] & 0x7F) as i32;
        }
        _ => {}
    }

    Ok(out)
}

fn parse_gad_lat_lon(octets: &[u8]) -> Result<(f64, f64), String> {
    if octets.len() < 6 {
        return Err("GAD lat/lon slice shorter than 6 octets".into());
    }

    let is_south = (octets[0] & 0x80) != 0;
    let raw_lat = (((octets[0] & 0x7F) as u32) << 16) | ((octets[1] as u32) << 8) | (octets[2] as u32);
    let raw_lon = ((octets[3] as i8 as i32) << 16) | ((octets[4] as i32) << 8) | (octets[5] as i32);

    let mut lat = (raw_lat as f64) * 90.0 / 8_388_608.0;
    if is_south {
        lat = -lat;
    }
    let lon = (raw_lon as f64) * 360.0 / 16_777_216.0;

    let lat_rounded = (lat * 1_000_000.0).round() / 1_000_000.0;
    let lon_rounded = (lon * 1_000_000.0).round() / 1_000_000.0;
    Ok((lat_rounded, lon_rounded))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encode_nokalva_perform_location_request_with_ta_layer3() {
        let sample = json!({
            "param": {
                "location_type": { "location_information": 0 },
                "cell_identifier": { "cell_id_discriminator": 1, "lac": 4102, "ci": 21138 },
                "classmark_info_3": {
                    "multiband_supported": "101",
                    "a5_bits": { "a5_7": 0, "a5_6": 1, "a5_5": 1, "a5_4": 0 },
                    "associated_radio_capability_2": 4,
                    "associated_radio_capability_1": 8,
                    "r_support": { "r_gsm_band_associated_radio_capability": 3 },
                    "hscsd_multi_slot_capability": { "hscsd_multi_slot_class": 12 },
                    "ucs2_treatment": 1,
                    "extended_measurement_capability": 0,
                    "ms_measurement_capability": { "sms_value": 2, "sm_value": 4 },
                    "ms_positioning_method_capability": {
                        "ms_assisted_e_otd": false,
                        "ms_based_e_otd": false,
                        "ms_assisted_gps": true,
                        "ms_based_gps": true,
                        "ms_conventional_gps": true
                    }
                },
                "lcs_client_type": 1,
                "chosen_channel": null,
                "lcs_priority": 1,
                "lcs_qos": { "horizontal_accuracy": 7, "vertical_accuracy_code": 5, "response_time": 0 },
                "ta_layer_3": {
                    "message_type": 13,
                    "timing_advance": 4,
                    "measurement_report": {
                        "ba_used": 1,
                        "dtx_used": 0,
                        "rxlev_full_serving_cell": 45,
                        "3g_ba_used": 0,
                        "meas_valid": 1,
                        "rxlev_sub_serving_cell": 42,
                        "si23_ba_used": 0,
                        "rxqual_full_serving_cell": 0,
                        "rxqual_sub_serving_cell": 0,
                        "neighbor_cells": [
                            { "rxlev_ncell": 30, "bcch_freq_ncell": 12, "bsic_ncell": 41 },
                            { "rxlev_ncell": 28, "bcch_freq_ncell": 15, "bsic_ncell": 10 }
                        ]
                    },
                    "cell_identity_list": [
                        { "cell_id_discriminator": 0, "mcc": "510", "mnc": "10", "lac": 4102, "ci": 21138 }
                    ]
                },
                "imsi": "510101234567890",
                "imei": "860293041234567"
            }
        });

        let encoded =
            encode_perform_location_request(&sample).expect("encode PerformLocationRequest");
        assert_eq!(encoded[0], 0x00);
        assert_eq!(encoded[2], 0x2b);
    }

    #[test]
    fn test_decode_real_bssmap_perform_location_response() {
        let hex_pdu = "2d4508108068d11cd85d1a46020003";
        let bytes = hex::decode(hex_pdu).expect("valid hex");
        let outcome = decode_bssmap_final_pdu(&bytes).expect("valid Perform Location Response");

        match outcome {
            BssmapFinalOutcome::Success {
                estimate,
                position_data,
            } => {
                assert_eq!(estimate.type_of_shape, 1);
                assert_eq!(estimate.degrees_of_latitude, -0.287887);
                assert_eq!(estimate.degrees_of_longitude, 40.563519);
                assert_eq!(estimate.uncertainty_code, 26);
                assert_eq!(position_data.positioning_method_and_usage, 3);
            }
            BssmapFinalOutcome::Failure { description, .. } => {
                panic!("Expected Success, got Failure: {description}");
            }
        }
    }

}

