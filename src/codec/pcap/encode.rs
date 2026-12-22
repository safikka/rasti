//! APER encoders for outgoing 3GPP TS 25.453 PCAP request and response PDUs.

use super::pcap_asn::pcap_common_data_types::{Criticality, TransactionID};
use super::pcap_asn::pcap_ies::{
    AddMeasurementInfo, AnonymousCellIdMeasuredResultsInfoIEExtensions,
    AnonymousCellIdMeasuredResultsInfoIEExtensionsCriticality, CellIdMeasuredResultsInfo,
    CellIdMeasuredResultsInfoIEExtensions, CellIdMeasuredResultsInfoList,
    CellIdMeasuredResultsSets, ClientType, GeographicalCoordinates,
    GeographicalCoordinatesLatitudeSign, NetworkAssistedGPSSuport, PositioningPriority,
    RequestType, RequestTypeAccuracyCode, RequestTypeEvent, RequestTypeReportArea, ResponseTime,
    RoundTripTime, RoundTripTimeInfoWithType1, UEPositioningCapability,
    UERxTxTimeDifferenceType1, UTRANAccessPointPositionAltitude, VerticalAccuracyCode, CPICHRSCP,
    UCID, Cause, CauseRadioNetwork, CauseTransport, CauseProtocol, CauseMisc,
};
use super::pcap_asn::pcap_pdu_contents::{
    AnonymousPositionActivationResponseProtocolIEs,
    AnonymousPositionActivationResponseProtocolIEsCriticality,
    AnonymousPositionInitiationRequestProtocolExtensions,
    AnonymousPositionInitiationRequestProtocolExtensionsCriticality,
    AnonymousPositionInitiationRequestProtocolIEs,
    AnonymousPositionInitiationRequestProtocolIEsCriticality, 
    AnonymousPositionActivationFailureProtocolIEs,
    AnonymousPositionActivationFailureProtocolIEsCriticality,
    PositionActivationResponse,
    PositionActivationResponseProtocolIEs, 
    PositionInitiationRequest,
    PositionInitiationRequestProtocolIEs,
    PositionInitiationRequestProtocolExtensions, 
    PositionActivationFailure,
    PositionActivationFailureProtocolIEs,
};
use super::types::{
    PcapMessageEnvelope, 
    PcapPdu, 
    IE_ID_ADD_MEASUREMENT_INFO,
    IE_ID_CELL_ID_MEASURED_RESULTS_SETS, 
    IE_ID_CLIENT_TYPE, 
    IE_ID_IMEI, 
    IE_ID_IMSI,
    IE_ID_POSITIONING_PRIORITY, 
    IE_ID_REQUEST_TYPE, 
    IE_ID_RESPONSE_TIME,
    IE_ID_ROUND_TRIP_TIME_INFO_WITH_TYPE1, 
    IE_ID_UE_POSITIONING_CAPABILITY,
    IE_ID_UTRAN_CELL_IDENTIFIER, 
    IE_ID_VERTICAL_ACCURACY_CODE,
    IE_ID_CAUSE, 
    PROC_POSITION_ACTIVATION,
    PROC_POSITION_INITIATION,
};
use rasn::prelude::*;
use serde_json::Value;

/// Encodes a structured JSON `position_initiation_request` event into APER-encoded PCAP PDU bytes.
///
/// Maps mandatory (`RequestType`, `UC-ID`) and optional Information Elements, along with TBCD-encoded
/// `IMSI` and `IMEI` protocol extensions, into an `InitiatingMessage` envelope (procedure code 9).
pub fn encode_position_initiation_request(
    event_json: &Value,
    long_tid: u16,
) -> Result<Vec<u8>, String> {
    let param = event_json
        .get("param")
        .ok_or_else(|| "Missing 'param' object in position_initiation_request".to_string())?;

    let mut ies: Vec<AnonymousPositionInitiationRequestProtocolIEs> = Vec::new();

    // 1. Mandatory IE: RequestType
    let req_type_obj = param
        .get("request_type")
        .ok_or_else(|| "Missing 'request_type' in position_initiation_request.param".to_string())?;

    let event_enum = match req_type_obj.get("event").and_then(|v| v.as_i64()).unwrap_or(1) {
        0 => RequestTypeEvent::stop_change_of_service_area,
        2 => RequestTypeEvent::change_of_service_area,
        3 => RequestTypeEvent::stop_direct,
        4 => RequestTypeEvent::periodic,
        5 => RequestTypeEvent::stop_periodic,
        _ => RequestTypeEvent::direct,
    };

    let report_area = match req_type_obj
        .get("report_area")
        .and_then(|v| v.as_i64())
        .unwrap_or(1)
    {
        0 => RequestTypeReportArea::service_area,
        _ => RequestTypeReportArea::geographical_area,
    };

    let horiz_acc = req_type_obj
        .get("horizontal_accuracy_code")
        .and_then(|v| v.as_u64())
        .map(|v| RequestTypeAccuracyCode(v.min(127) as u8));

    let req_type_ie = RequestType::new(event_enum, report_area, horiz_acc, None);
    ies.push(AnonymousPositionInitiationRequestProtocolIEs::new(
        IE_ID_REQUEST_TYPE,
        AnonymousPositionInitiationRequestProtocolIEsCriticality::reject,
        Any::new(
            rasn::aper::encode(&req_type_ie)
                .map_err(|e| format!("Failed encoding RequestType IE: {e}"))?,
        ),
    ));

    // 2. Mandatory IE: UC-ID / utran_cell_identifier
    let cell_obj = param.get("utran_cell_identifier").ok_or_else(|| {
        "Missing 'utran_cell_identifier' in position_initiation_request.param".to_string()
    })?;
    let rnc_id = cell_obj
        .get("rnc_id")
        .and_then(|v| v.as_u64())
        .unwrap_or(0)
        .min(4095) as u16;
    let c_id = cell_obj
        .get("c_id")
        .and_then(|v| v.as_u64())
        .unwrap_or(0)
        .min(65535) as u16;

    let ucid_ie = UCID::new(rnc_id, c_id, None);
    ies.push(AnonymousPositionInitiationRequestProtocolIEs::new(
        IE_ID_UTRAN_CELL_IDENTIFIER,
        AnonymousPositionInitiationRequestProtocolIEsCriticality::reject,
        Any::new(
            rasn::aper::encode(&ucid_ie)
                .map_err(|e| format!("Failed encoding UCID IE: {e}"))?,
        ),
    ));

    // 3. Optional IE: UE-PositioningCapability
    if let Some(cap_obj) = param.get("ue_positioning_capability") {
        let gps_supp = match cap_obj
            .get("network_assisted_gps_support")
            .and_then(|v| v.as_i64())
            .unwrap_or(3)
        {
            0 => NetworkAssistedGPSSuport::network_based,
            1 => NetworkAssistedGPSSuport::ue_based,
            2 => NetworkAssistedGPSSuport::both,
            _ => NetworkAssistedGPSSuport::none,
        };

        let cap_ie = UEPositioningCapability::new(
            cap_obj
                .get("standalone_location_methods_supported")
                .and_then(|v| v.as_bool())
                .unwrap_or(true),
            cap_obj
                .get("ue_based_otdoa_supported")
                .and_then(|v| v.as_bool())
                .unwrap_or(false),
            gps_supp,
            cap_obj
                .get("support_gps_timing_of_cell_frame")
                .and_then(|v| v.as_bool())
                .unwrap_or(false),
            cap_obj
                .get("support_for_ipdl")
                .and_then(|v| v.as_bool())
                .unwrap_or(false),
            cap_obj
                .get("support_for_rxtx_time_diff")
                .and_then(|v| v.as_bool())
                .unwrap_or(false),
            cap_obj
                .get("support_for_ue_agps_in_cell_pch")
                .and_then(|v| v.as_bool())
                .unwrap_or(false),
            cap_obj
                .get("support_for_sfnsfn_time_diff")
                .and_then(|v| v.as_bool())
                .unwrap_or(false),
            None,
        );

        ies.push(AnonymousPositionInitiationRequestProtocolIEs::new(
            IE_ID_UE_POSITIONING_CAPABILITY,
            AnonymousPositionInitiationRequestProtocolIEsCriticality::reject,
            Any::new(
                rasn::aper::encode(&cap_ie)
                    .map_err(|e| format!("Failed encoding UEPositioningCapability IE: {e}"))?,
            ),
        ));
    }

    // 4. Optional IE: VerticalAccuracyCode
    if let Some(v_acc) = param.get("vertical_accuracy_code").and_then(|v| v.as_u64()) {
        let vac_ie = VerticalAccuracyCode(v_acc.min(127) as u8);
        ies.push(AnonymousPositionInitiationRequestProtocolIEs::new(
            IE_ID_VERTICAL_ACCURACY_CODE,
            AnonymousPositionInitiationRequestProtocolIEsCriticality::ignore,
            Any::new(
                rasn::aper::encode(&vac_ie)
                    .map_err(|e| format!("Failed encoding VerticalAccuracyCode IE: {e}"))?,
            ),
        ));
    }

    // 5. Optional IE: ResponseTime
    if let Some(rt_val) = param.get("response_time").and_then(|v| v.as_i64()) {
        let rt_enum = match rt_val {
            1 => ResponseTime::delay_tolerant,
            _ => ResponseTime::low_delay,
        };
        ies.push(AnonymousPositionInitiationRequestProtocolIEs::new(
            IE_ID_RESPONSE_TIME,
            AnonymousPositionInitiationRequestProtocolIEsCriticality::ignore,
            Any::new(
                rasn::aper::encode(&rt_enum)
                    .map_err(|e| format!("Failed encoding ResponseTime IE: {e}"))?,
            ),
        ));
    }

    // 6. Optional IE: PositioningPriority
    if let Some(prio_val) = param.get("positioning_priority").and_then(|v| v.as_i64()) {
        let prio_enum = match prio_val {
            0 => PositioningPriority::high_priority,
            _ => PositioningPriority::normal_priority,
        };
        ies.push(AnonymousPositionInitiationRequestProtocolIEs::new(
            IE_ID_POSITIONING_PRIORITY,
            AnonymousPositionInitiationRequestProtocolIEsCriticality::ignore,
            Any::new(
                rasn::aper::encode(&prio_enum)
                    .map_err(|e| format!("Failed encoding PositioningPriority IE: {e}"))?,
            ),
        ));
    }

    // 7. Optional IE: ClientType
    if let Some(ct_val) = param.get("client_type").and_then(|v| v.as_i64()) {
        let ct_enum = match ct_val {
            0 => ClientType::emergency_services,
            2 => ClientType::plmn_operator_services,
            3 => ClientType::lawful_intercept_services,
            4 => ClientType::plmn_operator_broadcast_services,
            5 => ClientType::plmn_operator_oam,
            _ => ClientType::value_added_services,
        };
        ies.push(AnonymousPositionInitiationRequestProtocolIEs::new(
            IE_ID_CLIENT_TYPE,
            AnonymousPositionInitiationRequestProtocolIEsCriticality::ignore,
            Any::new(
                rasn::aper::encode(&ct_enum)
                    .map_err(|e| format!("Failed encoding ClientType IE: {e}"))?,
            ),
        ));
    }

    // 8. Optional ProtocolExtensions: IMSI & IMEI TBCD-encoded OctetStrings
    let mut ext_list: Vec<AnonymousPositionInitiationRequestProtocolExtensions> = Vec::new();
    if let Some(ext_obj) = event_json.get("protocol_extensions") {
        if let Some(imsi_str) = ext_obj.get("imsi").and_then(|v| v.as_str()) {
            let tbcd = OctetString::from(encode_tbcd(imsi_str));
            if let Ok(encoded) = rasn::aper::encode(&tbcd) {
                ext_list.push(AnonymousPositionInitiationRequestProtocolExtensions::new(
                    IE_ID_IMSI,
                    AnonymousPositionInitiationRequestProtocolExtensionsCriticality::ignore,
                    Any::new(encoded),
                ));
            }
        }
        if let Some(imei_str) = ext_obj.get("imei").and_then(|v| v.as_str()) {
            let tbcd = OctetString::from(encode_tbcd(imei_str));
            if let Ok(encoded) = rasn::aper::encode(&tbcd) {
                ext_list.push(AnonymousPositionInitiationRequestProtocolExtensions::new(
                    IE_ID_IMEI,
                    AnonymousPositionInitiationRequestProtocolExtensionsCriticality::ignore,
                    Any::new(encoded),
                ));
            }
        }
    }

    let extensions = if ext_list.is_empty() {
        None
    } else {
        Some(PositionInitiationRequestProtocolExtensions(ext_list))
    };

    let body = PositionInitiationRequest::new(PositionInitiationRequestProtocolIEs(ies), extensions);
    let body_bytes = rasn::aper::encode(&body)
        .map_err(|e| format!("Failed encoding PositionInitiationRequest body: {e}"))?;

    let pdu = PcapPdu::InitiatingMessage(PcapMessageEnvelope {
        procedure_code: PROC_POSITION_INITIATION,
        criticality: Criticality::reject,
        transaction_id: TransactionID::longTID(long_tid & 0x7FFF),
        value: OctetString::from(body_bytes),
    });

    rasn::aper::encode(&pdu).map_err(|e| format!("Failed encoding top-level PCAP PDU: {e}"))
}

/// Encodes a structured JSON `position_activation` element into APER-encoded `PositionActivationResponse` bytes.
///
/// Builds the `CellIdMeasuredResultsSets` IE containing UTRAN cell identifiers, WGS84 access point
/// coordinates scaled to 3GPP TS 23.032 GAD integers, and optional RTT / CPICH RSCP measurement extensions.
pub fn encode_position_activation_response(
    step_json: &Value,
    long_tid: u16,
) -> Result<Vec<u8>, String> {
    let msg_type = step_json
        .get("type_of_msg")
        .and_then(|v| v.as_i64())
        .unwrap_or(1);

    if msg_type == 2
        || step_json
            .get("param")
            .and_then(|p| p.get("id_cause").or_else(|| p.get("cause")))
            .is_some()
    {
        return encode_position_activation_failure(step_json, long_tid);
    }

    let param = step_json
        .get("param")
        .ok_or_else(|| "Missing 'param' object in position_activation element".to_string())?;

    let mut ies: Vec<AnonymousPositionActivationResponseProtocolIEs> = Vec::new();

    if let Some(sets_arr) = param
        .get("cell_id_measured_results_sets")
        .and_then(|v| v.as_array())
    {
        let mut outer_sets: Vec<CellIdMeasuredResultsInfoList> = Vec::new();

        for set_val in sets_arr {
            let Some(info_arr) = set_val.as_array() else {
                continue;
            };
            let mut info_list: Vec<CellIdMeasuredResultsInfo> = Vec::new();

            for item in info_arr {
                let uc_obj = item
                    .get("uc_id")
                    .ok_or_else(|| "Missing 'uc_id' in cell_id_measured_results_sets".to_string())?;
                let rnc_id = uc_obj
                    .get("rnc_id")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0)
                    .min(4095) as u16;
                let c_id = uc_obj
                    .get("c_id")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0)
                    .min(65535) as u16;
                let ucid = UCID::new(rnc_id, c_id, None);

                let ap_obj = item
                    .get("utran_access_point_position_altitude")
                    .ok_or_else(|| {
                        "Missing 'utran_access_point_position_altitude' in measured results"
                            .to_string()
                    })?;
                let gc_obj = ap_obj
                    .get("geographical_coordinates")
                    .ok_or_else(|| "Missing 'geographical_coordinates'".to_string())?;

                let lat_sign = match gc_obj
                    .get("latitude_sign")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0)
                {
                    1 => GeographicalCoordinatesLatitudeSign::south,
                    _ => GeographicalCoordinatesLatitudeSign::north,
                };
                let lat_deg = gc_obj
                    .get("latitude")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0)
                    .abs();
                let lon_deg = gc_obj
                    .get("longitude")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0);

                let raw_lat = ((lat_deg * 8_388_608.0 / 90.0).round() as u32).min(8_388_607);
                let raw_lon = ((lon_deg * 16_777_216.0 / 360.0).round() as i32)
                    .clamp(-8_388_608, 8_388_607);

                let coords = GeographicalCoordinates::new(lat_sign, raw_lat, raw_lon, None);
                let ap_pos = UTRANAccessPointPositionAltitude::new(coords, None, None);

                let mut item_exts: Vec<AnonymousCellIdMeasuredResultsInfoIEExtensions> = Vec::new();
                if let Some(ext_obj) = item.get("extensions") {
                    if let Some(rtt_obj) = ext_obj.get("round_trip_time_info_with_type1") {
                        let rxtx = rtt_obj
                            .get("ue_rxtx_time_difference_type1")
                            .and_then(|v| v.as_u64())
                            .unwrap_or(0)
                            .min(4095) as u16;
                        let rtt = rtt_obj
                            .get("round_trip_time")
                            .and_then(|v| v.as_u64())
                            .unwrap_or(0)
                            .min(32766) as u16;

                        let rtt_ie = RoundTripTimeInfoWithType1::new(
                            UERxTxTimeDifferenceType1(rxtx),
                            RoundTripTime(rtt),
                            None,
                            None,
                        );
                        if let Ok(encoded) = rasn::aper::encode(&rtt_ie) {
                            item_exts.push(AnonymousCellIdMeasuredResultsInfoIEExtensions::new(
                                IE_ID_ROUND_TRIP_TIME_INFO_WITH_TYPE1,
                                AnonymousCellIdMeasuredResultsInfoIEExtensionsCriticality::ignore,
                                Any::new(encoded),
                            ));
                        }
                    }

                    if let Some(add_obj) = ext_obj.get("add_measurement_info") {
                        let rscp = add_obj
                            .get("cpich_rscp")
                            .and_then(|v| v.as_i64())
                            .map(|v| CPICHRSCP(v.clamp(-120, -25) as i8));
                        let add_ie = AddMeasurementInfo::new(rscp, None, None);
                        if let Ok(encoded) = rasn::aper::encode(&add_ie) {
                            item_exts.push(AnonymousCellIdMeasuredResultsInfoIEExtensions::new(
                                IE_ID_ADD_MEASUREMENT_INFO,
                                AnonymousCellIdMeasuredResultsInfoIEExtensionsCriticality::ignore,
                                Any::new(encoded),
                            ));
                        }
                    }
                }

                let exts_opt = if item_exts.is_empty() {
                    None
                } else {
                    Some(CellIdMeasuredResultsInfoIEExtensions(item_exts))
                };

                info_list.push(CellIdMeasuredResultsInfo::new(
                    ucid, ap_pos, None, None, None, None, None, exts_opt,
                ));
            }

            if !info_list.is_empty() {
                outer_sets.push(CellIdMeasuredResultsInfoList(info_list));
            }
        }

        if !outer_sets.is_empty() {
            let sets_ie = CellIdMeasuredResultsSets(outer_sets);
            ies.push(AnonymousPositionActivationResponseProtocolIEs::new(
                IE_ID_CELL_ID_MEASURED_RESULTS_SETS,
                AnonymousPositionActivationResponseProtocolIEsCriticality::reject,
                Any::new(
                    rasn::aper::encode(&sets_ie).map_err(|e| {
                        format!("Failed encoding CellIdMeasuredResultsSets IE: {e}")
                    })?,
                ),
            ));
        }
    }

    let body = PositionActivationResponse::new(PositionActivationResponseProtocolIEs(ies), None);
    let body_bytes = rasn::aper::encode(&body)
        .map_err(|e| format!("Failed encoding PositionActivationResponse body: {e}"))?;

    let pdu = PcapPdu::SuccessfulOutcome(PcapMessageEnvelope {
        procedure_code: PROC_POSITION_ACTIVATION,
        criticality: Criticality::reject,
        transaction_id: TransactionID::longTID(long_tid & 0x7FFF),
        value: OctetString::from(body_bytes),
    });

    rasn::aper::encode(&pdu)
        .map_err(|e| format!("Failed encoding top-level PositionActivationResponse PDU: {e}"))
}

fn encode_position_activation_failure(
    step_json: &Value,
    long_tid: u16,
) -> Result<Vec<u8>, String> {
    let param = step_json.get("param").ok_or_else(|| {
        "Missing 'param' object in position_activation failure element".to_string()
    })?;

    let cause_obj = param
        .get("id_cause")
        .or_else(|| param.get("cause"))
        .ok_or_else(|| "Missing 'id_cause' in PositionActivationFailure param".to_string())?;

    let cause_type = cause_obj
        .get("cause_type")
        .and_then(|v| v.as_i64())
        .unwrap_or(3);
    let val = cause_obj
        .get("value")
        .and_then(|v| v.as_i64())
        .unwrap_or(0);

    let cause = match cause_type {
        0 => Cause::radioNetwork(match val {
            0 => CauseRadioNetwork::invalid_reference_information,
            1 => CauseRadioNetwork::information_temporarily_not_available,
            2 => CauseRadioNetwork::information_provision_not_supported_for_the_object,
            3 => CauseRadioNetwork::position_calculation_error_invalid_GPS_measured_results,
            4 => CauseRadioNetwork::position_calculation_error_invalid_CellID_measured_results,
            _ => CauseRadioNetwork::invalid_reference_information,
        }),
        1 => Cause::transport(match val {
            0 => CauseTransport::transport_resource_unavailable,
            _ => CauseTransport::unspecified,
        }),
        2 => Cause::protocol(match val {
            0 => CauseProtocol::transfer_syntax_error,
            1 => CauseProtocol::abstract_syntax_error_reject,
            2 => CauseProtocol::abstract_syntax_error_ignore_and_notify,
            3 => CauseProtocol::message_not_compatible_with_receiver_state,
            4 => CauseProtocol::semantic_error,
            6 => CauseProtocol::abstract_syntax_error_falsely_constructed_message,
            _ => CauseProtocol::unspecified,
        }),
        _ => Cause::misc(match val {
            0 => CauseMisc::processing_overload,
            1 => CauseMisc::hardware_failure,
            2 => CauseMisc::o_and_m_intervention,
            _ => CauseMisc::unspecified,
        }),
    };

    let cause_bytes = rasn::aper::encode(&cause)
        .map_err(|e| format!("Failed encoding PCAP Cause IE: {e}"))?;

    let ies = vec![AnonymousPositionActivationFailureProtocolIEs::new(
        IE_ID_CAUSE,
        AnonymousPositionActivationFailureProtocolIEsCriticality::ignore,
        Any::new(cause_bytes),
    )];

    let body = PositionActivationFailure::new(PositionActivationFailureProtocolIEs(ies), None);
    let body_bytes = rasn::aper::encode(&body)
        .map_err(|e| format!("Failed encoding PositionActivationFailure body: {e}"))?;

    let pdu = PcapPdu::UnsuccessfulOutcome(PcapMessageEnvelope {
        procedure_code: PROC_POSITION_ACTIVATION,
        criticality: Criticality::reject,
        transaction_id: TransactionID::longTID(long_tid & 0x7FFF),
        value: OctetString::from(body_bytes),
    });

    rasn::aper::encode(&pdu)
        .map_err(|e| format!("Failed encoding top-level PositionActivationFailure PDU: {e}"))
}

/// Encodes an ASCII digit string (such as an IMSI or IMEI) into 3GPP Telephony Binary Coded Decimal (TBCD) octets.
///
/// Packs pairs of decimal digits in swapped nibble order (low nibble first), padding odd-length
/// strings with `0xF` in the high nibble of the final octet.
fn encode_tbcd(digits: &str) -> Vec<u8> {
    let clean: Vec<u8> = digits
        .bytes()
        .filter(|b| b.is_ascii_digit())
        .map(|b| b - b'0')
        .collect();

    let mut out = Vec::with_capacity((clean.len() + 1) / 2);
    for chunk in clean.chunks(2) {
        let low = chunk[0];
        let high = if chunk.len() > 1 { chunk[1] } else { 0x0F };
        out.push((high << 4) | low);
    }
    out
}

