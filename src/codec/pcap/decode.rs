//! APER decoders for incoming 3GPP TS 25.453 PCAP response and failure PDUs.

use super::pcap_asn::pcap_ies::{
    Cause, GAAltitudeAndDirectionDirectionOfAltitude, GeographicalCoordinates,
    GeographicalCoordinatesLatitudeSign, PositionData, UEPositionEstimate,
};
use super::pcap_asn::pcap_pdu_contents::{PositionInitiationFailure, PositionInitiationResponse};
use super::types::{
    DecodedPositionInitiation, PcapPdu, IE_ID_CAUSE, IE_ID_POSITION_DATA,
    IE_ID_UE_POSITION_ESTIMATE, PROC_POSITION_INITIATION,
};
use crate::api::dto::{PositionDataOutput, UePositionEstimateOutput};
use serde_json::json;

/// Decodes a raw APER-encoded `PositionInitiationResponse` PDU into structured location DTOs.
///
/// Extracts the `UE-PositionEstimate` (GAD shape) and `PositionData` Information Elements
/// from the `SuccessfulOutcome` envelope for procedure code 9.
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
                    // Fallback to raw octet inspection if strict ASN.1 decoding fails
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

/// Decodes a raw APER-encoded `PositionInitiationFailure` (`0x40 0x09`) PDU to extract the SAS `Cause` IE.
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

/// Converts 3GPP TS 23.032 integer-encoded GAD coordinates into signed WGS84 decimal degrees.
///
/// Latitude scales from `0..2^23` (`90.0°`), and longitude scales from `-2^23..2^23-1` (`360.0°`),
/// rounded to 6 decimal places.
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

/// Maps a 3GPP TS 23.032 Geographical Area Description (GAD) shape into [`UePositionEstimateOutput`].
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
