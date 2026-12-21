//! Binary encoders for outgoing 3GPP TS 49.031 BSSMAP-LE PDUs.

use super::helper::{
    encode_cell_identifier_value, encode_classmark_3_value, encode_mobile_identity_bcd,
};
use super::bsslap::encode_ta_layer3_stream;
use super::types::{
    BSSMAP_IEI_APDU, BSSMAP_IEI_CELL_IDENTIFIER, BSSMAP_IEI_CHOSEN_CHANNEL,
    BSSMAP_IEI_CLASSMARK_INFO_3, BSSMAP_IEI_IMEI, BSSMAP_IEI_IMSI, BSSMAP_IEI_LCS_CLIENT_TYPE,
    BSSMAP_IEI_LCS_PRIORITY, BSSMAP_IEI_LCS_QOS, BSSMAP_IEI_LOCATION_TYPE, MSG_CONN_ORIENTED_INFO,
    MSG_PERFORM_LOC_REQ,
};
use serde_json::Value;

/// Encodes a structured JSON `perform_location_request` into a framed BSSMAP-LE `0x2B` PDU.
///
/// Prepends the 2-byte `[0x00, body_len]` BSSMAP-LE distribution header and packs mandatory
/// (`Location Type`, `Cell Identifier`) and optional Information Elements.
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

    // 7. Optional IE: LCS QoS (Tag: 0x3E)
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

/// Encodes a structured JSON `connection_oriented` step into a BSSMAP-LE `0x2A` + IE `0x49` BSSLAP frame.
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
