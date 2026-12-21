use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocateRequest {
    #[serde(default = "default_version")]
    pub version: String,
    #[serde(default)]
    pub uuid: String,
    #[serde(rename = "type", default)]
    pub req_type: String,
    pub param: RequestParam,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RequestParam {
    pub simulation_id: Option<i64>,
    pub ismsc_did: Option<i64>,
    #[serde(default)]
    pub horizontal_accuracy_code: Option<u8>,
    #[serde(default)]
    pub vertical_accuracy_code: Option<u8>,
    #[serde(default)]
    pub positioning_priority: Option<u8>,
    #[serde(default)]
    pub response_time: Option<u8>,
    #[serde(default)]
    pub client_type: Option<u8>,
    #[serde(default)]
    pub imei: Option<String>,
    #[serde(default)]
    pub imsi: Option<String>,
}

/// Exact field ordering matching Go's StrictOrderedResponse.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StrictOrderedResponse {
    pub version: String,
    pub uuid: String,
    pub request_uuid: String,
    #[serde(rename = "type")]
    pub req_type: String,
    #[serde(rename = "async")]
    pub is_async: bool,
    pub param: ParamBlockOutput,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ParamBlockOutput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ue_position_estimate: Option<UePositionEstimateOutput>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position_data: Option<PositionDataOutput>,
    pub lcs_cause: Value,
    pub user_error: i32,
    pub provider_error: i32,
    pub network_error: i32,
    pub delivery_error: i32,
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UePositionEstimateOutput {
    pub type_of_shape: i32,
    pub degrees_of_latitude: f64,
    pub degrees_of_longitude: f64,
    pub altitude: i32,
    pub inner_radius: i32,
    pub uncertainty_code: i32,
    pub uncertainty_semi_major: i32,
    pub uncertainty_semi_minor: i32,
    pub uncertainty_altitude: i32,
    pub uncertainty_radius: i32,
    pub orientation_of_major_axis: i32,
    pub offset_angle: i32,
    pub included_angle: i32,
    pub confidence: i32,
    pub gad_polygon: Value,
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PositionDataOutput {
    pub positioning_method_and_usage: i32,
}

impl StrictOrderedResponse {
    pub fn success(client_uuid: String, request_uuid: String, req_type: String) -> Self {
        Self {
            version: "1.1".to_string(),
            uuid: client_uuid,
            request_uuid,
            req_type,
            is_async: false,
            param: ParamBlockOutput {
                ue_position_estimate: Some(UePositionEstimateOutput {
                    gad_polygon: json!({}),
                    ..Default::default()
                }),
                position_data: Some(PositionDataOutput {
                    positioning_method_and_usage: 0,
                }),
                lcs_cause: json!({}),
                user_error: 0,
                provider_error: 0,
                network_error: 0,
                delivery_error: 0,
            },
        }
    }

    pub fn failure(
        client_uuid: String,
        request_uuid: String,
        req_type: String,
        user_error: i32,
        network_error: i32,
        detail: String,
    ) -> Self {
        Self {
            version: "1.1".to_string(),
            uuid: client_uuid,
            request_uuid,
            req_type,
            is_async: false,
            param: ParamBlockOutput {
                ue_position_estimate: None,
                position_data: None,
                lcs_cause: json!({ "description": detail }),
                user_error,
                provider_error: 0,
                network_error,
                delivery_error: 0,
            },
        }
    }

    pub fn success_with_estimate(
        client_uuid: String,
        request_uuid: String,
        req_type: String,
        estimate: UePositionEstimateOutput,
        position_data: PositionDataOutput,
    ) -> Self {
        Self {
            version: "1.1".to_string(),
            uuid: client_uuid,
            request_uuid,
            req_type,
            is_async: false,
            param: ParamBlockOutput {
                ue_position_estimate: Some(estimate),
                position_data: Some(position_data),
                lcs_cause: json!({}),
                user_error: 0,
                provider_error: 0,
                network_error: 0,
                delivery_error: 0,
            },
        }
    }
}


fn default_version() -> String {
    "1.0".to_string()
}

