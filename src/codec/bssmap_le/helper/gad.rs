//! 3GPP TS 23.032 Geographical Area Description (GAD) binary shape parser.

use crate::api::dto::UePositionEstimateOutput;
use serde_json::json;

/// Decodes a binary 3GPP TS 23.032 Geographical Area Description (GAD) shape into [`UePositionEstimateOutput`].
pub(crate) fn decode_ts23032_gad(bytes: &[u8]) -> Result<UePositionEstimateOutput, String> {
    if bytes.is_empty() {
        return Err("Empty Location Estimate (0x45) IE".into());
    }

    let shape_type = (bytes[0] >> 4) & 0x0F;
    let mut out = UePositionEstimateOutput {
        type_of_shape: shape_type as i32,
        gad_polygon: json!({}),
        ..Default::default()
    };

    match shape_type {
        0 => {
            if bytes.len() < 7 {
                return Err("Truncated GAD Ellipsoid Point".into());
            }
            let (lat, lon) = parse_gad_lat_lon(&bytes[1..7])?;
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

/// Parses 6 octets of 3GPP TS 23.032 latitude and longitude into signed WGS84 decimal degrees.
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
