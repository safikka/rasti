//! 3GPP TS 49.031 (BSSMAP-LE) message types, IE identifiers, and outcome DTOs.

use crate::api::dto::{PositionDataOutput, UePositionEstimateOutput};
use serde_json::Value;

// 3GPP TS 49.031 BSSMAP-LE Message Types
pub const MSG_CONN_ORIENTED_INFO: u8 = 0x2a;
pub const MSG_PERFORM_LOC_REQ: u8 = 0x2b;
pub const MSG_PERFORM_LOC_RSP: u8 = 0x2d;
pub const MSG_PERFORM_LOC_ABORT: u8 = 0x2e;

// 3GPP TS 49.031 BSSMAP-LE Information Element Identifiers (IEI)
pub(crate) const BSSMAP_IEI_IMSI: u8 = 0x00;
pub(crate) const BSSMAP_IEI_CELL_IDENTIFIER: u8 = 0x05;
pub(crate) const BSSMAP_IEI_CLASSMARK_INFO_3: u8 = 0x13;
pub(crate) const BSSMAP_IEI_CHOSEN_CHANNEL: u8 = 0x21;
pub(crate) const BSSMAP_IEI_LCS_QOS: u8 = 0x3e;
pub(crate) const BSSMAP_IEI_LCS_PRIORITY: u8 = 0x43;
pub(crate) const BSSMAP_IEI_LOCATION_TYPE: u8 = 0x44;
pub(crate) const BSSMAP_IEI_LOCATION_ESTIMATE: u8 = 0x45;
pub(crate) const BSSMAP_IEI_POSITIONING_DATA: u8 = 0x46;
pub(crate) const BSSMAP_IEI_LCS_CAUSE: u8 = 0x47;
pub(crate) const BSSMAP_IEI_LCS_CLIENT_TYPE: u8 = 0x48;
pub(crate) const BSSMAP_IEI_APDU: u8 = 0x49;
pub(crate) const BSSMAP_IEI_IMEI: u8 = 0x80;

/// Represents the terminal outcome of a BSSMAP-LE location procedure (`0x2D` or `0x2E`).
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
