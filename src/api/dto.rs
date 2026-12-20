use serde::{Deserialize, Serialize};
use serde_json::Value;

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

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocateResponse {
    pub version: String,
    pub uuid: String,
    pub request_uuid: String,
    #[serde(rename = "type")]
    pub req_type: String,
    pub param: ResponseParam,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResponseParam {
    pub ismsc_did: i64,
    pub user_error: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ue_position_estimate: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_detail: Option<String>,
}

fn default_version() -> String {
    "1.0".to_string()
}
