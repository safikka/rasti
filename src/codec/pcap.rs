use crate::api::dto::{PositionDataOutput, UePositionEstimateOutput};
use crate::codec::pcap_asn::pcap_common_data_types::{Criticality, TransactionID};
use crate::codec::pcap_asn::pcap_ies::{
    AddMeasurementInfo, AnonymousCellIdMeasuredResultsInfoIEExtensions,
    AnonymousCellIdMeasuredResultsInfoIEExtensionsCriticality, Cause, ClientType,
    CellIdMeasuredResultsInfo, CellIdMeasuredResultsInfoIEExtensions,
    CellIdMeasuredResultsInfoList, CellIdMeasuredResultsSets, ClientType as _,
    GAAltitudeAndDirectionDirectionOfAltitude, GeographicalCoordinates,
    GeographicalCoordinatesLatitudeSign, NetworkAssistedGPSSuport, PositionData,
    PositioningPriority, RequestType, RequestTypeAccuracyCode, RequestTypeEvent,
    RequestTypeReportArea, ResponseTime, RoundTripTime, RoundTripTimeInfoWithType1,
    UEPositionEstimate, UEPositioningCapability, UERxTxTimeDifferenceType1,
    UTRANAccessPointPositionAltitude, VerticalAccuracyCode, CPICHRSCP, UCID,
};
use crate::codec::pcap_asn::pcap_pdu_contents::{
    AnonymousPositionActivationResponseProtocolIEs,
    AnonymousPositionActivationResponseProtocolIEsCriticality,
    AnonymousPositionInitiationRequestProtocolExtensions,
    AnonymousPositionInitiationRequestProtocolExtensionsCriticality,
    AnonymousPositionInitiationRequestProtocolIEs,
    AnonymousPositionInitiationRequestProtocolIEsCriticality, PositionActivationResponse,
    PositionActivationResponseProtocolIEs, PositionInitiationFailure,
    PositionInitiationRequest, PositionInitiationRequestProtocolExtensions,
    PositionInitiationRequestProtocolIEs, PositionInitiationResponse,
};
use rasn::prelude::*;
use serde_json::{json, Value};

/// Top-level 3GPP TS 25.453 PCAP-PDU (extensible CHOICE in APER).
#[derive(AsnType, Debug, Clone, Decode, Encode)]
#[rasn(choice, automatic_tags)]
#[non_exhaustive]
pub enum PcapPdu {
    #[rasn(tag(0))]
    InitiatingMessage(PcapMessageEnvelope),
    #[rasn(tag(1))]
    SuccessfulOutcome(PcapMessageEnvelope),
    #[rasn(tag(2))]
    UnsuccessfulOutcome(PcapMessageEnvelope),
    #[rasn(tag(3))]
    Outcome(PcapMessageEnvelope),
}

/// PCAP message envelope using TransactionID CHOICE and OpenType OctetString value.
#[derive(AsnType, Debug, Clone, Decode, Encode)]
#[rasn(automatic_tags)]
pub struct PcapMessageEnvelope {
    #[rasn(value("0..=255"))]
    pub procedure_code: u8,
    pub criticality: Criticality,
    pub transaction_id: TransactionID,
    pub value: OctetString,
}

// 3GPP TS 25.453 Procedure & IE Identifiers
pub const PROC_POSITION_INITIATION: u8 = 9;
pub const PROC_POSITION_ACTIVATION: u8 = 10;

// ID Cause
const IE_ID_CAUSE: u16 = 1;

// Position Initiation Request
const IE_ID_UE_POSITION_ESTIMATE: u16 = 18;
const IE_ID_VERTICAL_ACCURACY_CODE: u16 = 25;
const IE_ID_REQUEST_TYPE: u16 = 28;
const IE_ID_UE_POSITIONING_CAPABILITY: u16 = 29;
const IE_ID_UTRAN_CELL_IDENTIFIER: u16 = 30;
const IE_ID_RESPONSE_TIME: u16 = 31;
const IE_ID_POSITIONING_PRIORITY: u16 = 32;
const IE_ID_CLIENT_TYPE: u16 = 33;
const IE_ID_POSITION_DATA: u16 = 40;
const IE_ID_IMSI: u16 = 128;
const IE_ID_IMEI: u16 = 129;

// Position Activation Response
const IE_ID_CELL_ID_MEASURED_RESULTS_SETS: u16 = 20;
const IE_ID_ROUND_TRIP_TIME_INFO_WITH_TYPE1: u16 = 64;
const IE_ID_ADD_MEASUREMENT_INFO: u16 = 67;

pub struct DecodedPositionInitiation {
    pub estimate: UePositionEstimateOutput,
    pub position_data: PositionDataOutput,
}

/// Decodes a raw APER PCAP PositionInitiationResponse PDU using generated `pcap_asn` types.
pub fn decode_position_initiation_response(
    raw_pdu: &[u8],
) -> Result<DecodedPositionInitiation, String> {
    let pdu: PcapPdu = rasn::aper::decode(raw_pdu)
        .map_err(|e| format!("Failed decoding PCAP APER envelope: {e}"))?;

    let env = match pdu {
        PcapPdu::SuccessfulOutcome(env) if env.procedure_code == PROC_POSITION_INITIATION => env,
        _ => {
            return Err(
                "Expected PCAP SuccessfulOutcome for procedureCode 9 (PositionInitiation)".into(),
            )
        }
    };

    let body: PositionInitiationResponse = rasn::aper::decode(env.value.as_ref())
        .map_err(|e| format!("Failed decoding PositionInitiationResponse IEs: {e}"))?;

    let mut estimate = UePositionEstimateOutput {
        gad_polygon: json!({}),
        ..Default::default()
    };
    let mut position_data = PositionDataOutput::default();

    for ie in body.protocol_ies.0 {
        match ie.id {
            IE_ID_UE_POSITION_ESTIMATE => {
                let shape: UEPositionEstimate = rasn::aper::decode(ie.value.as_bytes())
                    .map_err(|e| format!("Failed decoding UE-PositionEstimate IE: {e}"))?;
                estimate = map_estimate_to_output(&shape);
            }
            IE_ID_POSITION_DATA => {
                if let Ok(pdata) = rasn::aper::decode::<PositionData>(ie.value.as_bytes()) {
                    let raw = pdata.positioning_data_discriminator.0.as_raw_slice();
                    if !raw.is_empty() {
                        position_data.positioning_method_and_usage = raw[0] as i32;
                    }
                } else {
                    let bytes = ie.value.as_bytes();
                    if bytes.len() >= 2 {
                        position_data.positioning_method_and_usage = bytes[1] as i32;
                    }
                }
            }
            _ => {}
        }
    }

    Ok(DecodedPositionInitiation {
        estimate,
        position_data,
    })
}

/// Decodes a raw APER PCAP PositionInitiationFailure (0x40 0x09) PDU to extract the SAS Cause IE.
pub fn decode_position_initiation_failure(raw_pdu: &[u8]) -> Result<String, String> {
    let pdu: PcapPdu = rasn::aper::decode(raw_pdu)
        .map_err(|e| format!("Failed decoding PCAP failure envelope: {e}"))?;

    let env = match pdu {
        PcapPdu::UnsuccessfulOutcome(env) if env.procedure_code == PROC_POSITION_INITIATION => env,
        _ => return Err("Expected PCAP UnsuccessfulOutcome for procedureCode 9".into()),
    };

    let body: PositionInitiationFailure = rasn::aper::decode(env.value.as_ref())
        .map_err(|e| format!("Failed decoding PositionInitiationFailure IEs: {e}"))?;

    for ie in body.protocol_ies.0 {
        if ie.id == IE_ID_CAUSE {
            if let Ok(cause) = rasn::aper::decode::<Cause>(ie.value.as_bytes()) {
                return Ok(format!("SAS rejected PositionInitiation: {:?}", cause));
            }
        }
    }

    Ok("SAS rejected PositionInitiation (PCAP 0x40 UnsuccessfulOutcome)".into())
}

/// Encodes a structured JSON `position_initiation_request` event into APER PCAP bytes.
pub fn encode_position_initiation_request(
    event_json: &Value,
    long_tid: u16,
) -> Result<Vec<u8>, String> {
    let param = event_json
        .get("param")
        .ok_or_else(|| "Missing 'param' object in position_initiation_request".to_string())?;

    let mut ies: Vec<AnonymousPositionInitiationRequestProtocolIEs> = Vec::new();

    // 1. Mandatory IE: RequestType (ID 16)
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

    // 2. Mandatory IE: UC-ID / utran_cell_identifier (ID 25)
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

    // 3. Optional IE: UE-PositioningCapability (ID 21)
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

    // 4. Optional IE: VerticalAccuracyCode (ID 27)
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

    // 5. Optional IE: ResponseTime (ID 17)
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

    // 6. Optional IE: PositioningPriority (ID 13)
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

    // 7. Optional IE: ClientType (ID 3)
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

    // 8. Optional ProtocolExtensions: IMSI (ID 46) & IMEI (ID 47) TBCD-encoded OctetStrings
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

/// Encodes a structured JSON `position_activation[i]` element into APER PCAP PositionActivationResponse bytes.
pub fn encode_position_activation_response(
    step_json: &Value,
    long_tid: u16,
) -> Result<Vec<u8>, String> {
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

                // Optional IE Extensions: RoundTripTimeInfoWithType1 & AddMeasurementInfo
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

    let body =
        PositionActivationResponse::new(PositionActivationResponseProtocolIEs(ies), None);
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

/// Encodes an ASCII digit string (IMSI/IMEI) into 3GPP TBCD octet format.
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

fn convert_coords(coords: &GeographicalCoordinates) -> (f64, f64) {
    let mut lat = (coords.latitude as f64) * 90.0 / 8_388_608.0; // 2^23
    if coords.latitude_sign == GeographicalCoordinatesLatitudeSign::south {
        lat = -lat;
    }
    let lon = (coords.longitude as f64) * 360.0 / 16_777_216.0; // 2^24

    let lat_rounded = (lat * 1_000_000.0).round() / 1_000_000.0;
    let lon_rounded = (lon * 1_000_000.0).round() / 1_000_000.0;
    (lat_rounded, lon_rounded)
}

fn map_estimate_to_output(shape: &UEPositionEstimate) -> UePositionEstimateOutput {
    let mut out = UePositionEstimateOutput {
        gad_polygon: json!({}),
        ..Default::default()
    };

    match shape {
        UEPositionEstimate::point(p) => {
            let (lat, lon) = convert_coords(&p.geographical_coordinates);
            out.type_of_shape = 0;
            out.degrees_of_latitude = lat;
            out.degrees_of_longitude = lon;
        }
        UEPositionEstimate::pointWithUnCertainty(p) => {
            let (lat, lon) = convert_coords(&p.geographical_coordinates);
            out.type_of_shape = 1;
            out.degrees_of_latitude = lat;
            out.degrees_of_longitude = lon;
            out.uncertainty_code = p.uncertainty_code as i32;
        }
        UEPositionEstimate::polygon(points) => {
            out.type_of_shape = 5;
            let pts: Vec<_> = points
                .0
                .iter()
                .map(|pt| {
                    let (lat, lon) = convert_coords(&pt.geographical_coordinates);
                    json!({
                        "degreesOfLatitude": lat,
                        "degreesOfLongitude": lon
                    })
                })
                .collect();

            if let Some(first) = points.0.first() {
                let (lat, lon) = convert_coords(&first.geographical_coordinates);
                out.degrees_of_latitude = lat;
                out.degrees_of_longitude = lon;
            }
            out.gad_polygon = json!({ "points": pts });
        }
        UEPositionEstimate::pointWithUncertaintyEllipse(p) => {
            let (lat, lon) = convert_coords(&p.geographical_coordinates);
            out.type_of_shape = 3;
            out.degrees_of_latitude = lat;
            out.degrees_of_longitude = lon;
            out.uncertainty_semi_major = p.uncertainty_ellipse.uncertainty_semi_major as i32;
            out.uncertainty_semi_minor = p.uncertainty_ellipse.uncertainty_semi_minor as i32;
            out.orientation_of_major_axis =
                p.uncertainty_ellipse.orientation_of_major_axis as i32;
            out.confidence = p.confidence as i32;
        }
        UEPositionEstimate::pointWithAltitude(p) => {
            let (lat, lon) = convert_coords(&p.geographical_coordinates);
            let mut alt = p.altitude_and_direction.altitude as i32;
            if p.altitude_and_direction.direction_of_altitude
                == GAAltitudeAndDirectionDirectionOfAltitude::depth
            {
                alt = -alt;
            }
            out.type_of_shape = 8;
            out.degrees_of_latitude = lat;
            out.degrees_of_longitude = lon;
            out.altitude = alt;
        }
                UEPositionEstimate::pointWithAltitudeAndUncertaintyEllipsoid(p) => {
            let (lat, lon) = convert_coords(&p.geographical_coordinates);
            let mut alt = p.altitude_and_direction.altitude as i32;
            if p.altitude_and_direction.direction_of_altitude
                == GAAltitudeAndDirectionDirectionOfAltitude::depth
            {
                alt = -alt;
            }
            out.type_of_shape = 9;
            out.degrees_of_latitude = lat;
            out.degrees_of_longitude = lon;
            out.altitude = alt;
            out.uncertainty_semi_major = p.uncertainty_ellipse.uncertainty_semi_major as i32;
            out.uncertainty_semi_minor = p.uncertainty_ellipse.uncertainty_semi_minor as i32;
            out.orientation_of_major_axis =
                p.uncertainty_ellipse.orientation_of_major_axis as i32;
            out.uncertainty_altitude = p.uncertainty_altitude as i32;
            out.confidence = p.confidence as i32;
        }
        UEPositionEstimate::ellipsoidArc(p) => {
            let (lat, lon) = convert_coords(&p.geographical_coordinates);
            out.type_of_shape = 10;
            out.degrees_of_latitude = lat;
            out.degrees_of_longitude = lon;
            out.inner_radius = p.inner_radius as i32;
            out.uncertainty_radius = p.uncertainty_radius as i32;
            out.offset_angle = p.offset_angle as i32;
            out.included_angle = p.included_angle as i32;
            out.confidence = p.confidence as i32;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decode_point_with_uncertainty_from_pcap_asn() {
        let hex_pdu = "200920000017000002001200091020e21780983f1a4400284003401260";
        let bytes = hex::decode(hex_pdu).expect("valid hex");
        let decoded = decode_position_initiation_response(&bytes).expect("valid PCAP APER PDU");

        assert_eq!(decoded.estimate.type_of_shape, 1);
        assert_eq!(decoded.estimate.degrees_of_latitude, 0.620974);
        assert_eq!(decoded.estimate.degrees_of_longitude, 34.096627);
        assert_eq!(decoded.estimate.uncertainty_code, 34);
    }

    #[test]
    fn test_decode_polygon_from_pcap_asn() {
        let hex_pdu = "2009200004470000020012003927026764809671dd0a681f809727710a69338097dd810a6aa0809893fa0a693780994aad0a6898809a00d40a6829809ab6cd0a67c1809b6cb500284003401260";
        let bytes = hex::decode(hex_pdu).expect("valid hex");
        let decoded = decode_position_initiation_response(&bytes).expect("valid PCAP Polygon PDU");

        assert_eq!(decoded.estimate.type_of_shape, 5);
        assert_eq!(
            decoded.estimate.gad_polygon["points"]
                .as_array()
                .unwrap()
                .len(),
            8
        );
    }

    #[test]
    fn test_encode_position_initiation_request_from_json() {
        let sample = json!({
            "transaction_id": 52,
            "procedure_code": 9,
            "type_of_msg": 0,
            "param": {
                "request_type": { "event": 1, "report_area": 1, "horizontal_accuracy_code": 7 },
                "utran_cell_identifier": { "rnc_id": 4, "c_id": 21138 },
                "ue_positioning_capability": {
                    "standalone_location_methods_supported": true,
                    "ue_based_otdoa_supported": false,
                    "network_assisted_gps_support": 0,
                    "support_gps_timing_of_cell_frame": false,
                    "support_for_ipdl": false,
                    "support_for_rxtx_time_diff": false,
                    "support_for_ue_agps_in_cell_pch": true,
                    "support_for_sfnsfn_time_diff": false
                },
                "vertical_accuracy_code": 5,
                "response_time": 0,
                "positioning_priority": 1,
                "client_type": 1
            },
            "protocol_extensions": {
                "imsi": "510101234567895",
                "imei": "860293041234567"
            }
        });

        let encoded = encode_position_initiation_request(&sample, 0x0034)
            .expect("encode PositionInitiationRequest");
        assert!(encoded.starts_with(&[0x00, 0x09]));
    }
}
