//! Core 3GPP TS 25.453 PCAP framing types, procedure codes, and Information Element (IE) identifiers.

use super::pcap_asn::pcap_common_data_types::{Criticality, TransactionID};
use crate::api::dto::{PositionDataOutput, UePositionEstimateOutput};
use rasn::prelude::*;

/// Top-level 3GPP TS 25.453 PCAP-PDU (extensible `CHOICE` encoded in APER).
///
/// Wraps elementary procedures into initiating, successful, unsuccessful, or general outcome envelopes.
#[derive(AsnType, Debug, Clone, Decode, Encode)]
#[rasn(choice, automatic_tags)]
#[non_exhaustive]
pub enum PcapPdu {
    /// Initiating message sent to start a PCAP elementary procedure.
    #[rasn(tag(0))]
    InitiatingMessage(PcapMessageEnvelope),
    /// Positive response indicating the elementary procedure succeeded.
    #[rasn(tag(1))]
    SuccessfulOutcome(PcapMessageEnvelope),
    /// Negative response indicating the elementary procedure failed.
    #[rasn(tag(2))]
    UnsuccessfulOutcome(PcapMessageEnvelope),
    /// Outcome message for procedures without a strict success/failure distinction.
    #[rasn(tag(3))]
    Outcome(PcapMessageEnvelope),
}

/// Common PCAP message envelope containing routing metadata and an APER-encoded `OpenType` payload.
#[derive(AsnType, Debug, Clone, Decode, Encode)]
#[rasn(automatic_tags)]
pub struct PcapMessageEnvelope {
    /// Elementary procedure identifier defined by 3GPP TS 25.453 (range `0..=255`).
    #[rasn(value("0..=255"))]
    pub procedure_code: u8,
    /// Action to take if the receiving node does not comprehend the message.
    pub criticality: Criticality,
    /// Unique identifier used to correlate request and response transactions.
    pub transaction_id: TransactionID,
    /// APER-encoded procedure-specific protocol IE sequence (`OpenType`).
    pub value: OctetString,
}

// ---------------------------------------------------------------------------
// 3GPP TS 25.453 Elementary Procedure Codes
// ---------------------------------------------------------------------------

/// Procedure code for Position Initiation (Section 9.3.1).
pub const PROC_POSITION_INITIATION: u8 = 9;

/// Procedure code for Position Activation (Section 9.3.2).
pub const PROC_POSITION_ACTIVATION: u8 = 10;

// ---------------------------------------------------------------------------
// 3GPP TS 25.453 Protocol Information Element (IE) Identifiers
// ---------------------------------------------------------------------------

// General IEs
pub(crate) const IE_ID_CAUSE: u16 = 1;

// Position Initiation IEs
pub(crate) const IE_ID_UE_POSITION_ESTIMATE: u16 = 18;
pub(crate) const IE_ID_VERTICAL_ACCURACY_CODE: u16 = 25;
pub(crate) const IE_ID_REQUEST_TYPE: u16 = 28;
pub(crate) const IE_ID_UE_POSITIONING_CAPABILITY: u16 = 29;
pub(crate) const IE_ID_UTRAN_CELL_IDENTIFIER: u16 = 30;
pub(crate) const IE_ID_RESPONSE_TIME: u16 = 31;
pub(crate) const IE_ID_POSITIONING_PRIORITY: u16 = 32;
pub(crate) const IE_ID_CLIENT_TYPE: u16 = 33;
pub(crate) const IE_ID_POSITION_DATA: u16 = 40;
pub(crate) const IE_ID_IMSI: u16 = 128;
pub(crate) const IE_ID_IMEI: u16 = 129;

// Position Activation Response IEs
pub(crate) const IE_ID_CELL_ID_MEASURED_RESULTS_SETS: u16 = 20;
pub(crate) const IE_ID_ROUND_TRIP_TIME_INFO_WITH_TYPE1: u16 = 64;
pub(crate) const IE_ID_ADD_MEASUREMENT_INFO: u16 = 67;

/// Decoded payload extracted from a `PositionInitiationResponse` PDU.
pub struct DecodedPositionInitiation {
    /// Geographic shape and coordinates representing the estimated UE position.
    pub estimate: UePositionEstimateOutput,
    /// Metadata describing the positioning method used and its outcome.
    pub position_data: PositionDataOutput,
}
