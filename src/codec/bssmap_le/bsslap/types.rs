//! 3GPP TS 48.071 BSSLAP message types and Information Element Identifiers (IEI).

// BSSLAP Message Types (3GPP TS 48.071 Section 9.1)
pub const BSSLAP_MSG_TA_REQUEST: u8 = 0x01;
pub const BSSLAP_MSG_TA_RESPONSE: u8 = 0x02;
pub const BSSLAP_MSG_REJECT: u8 = 0x0a;
pub const BSSLAP_MSG_RESET: u8 = 0x0b;
pub const BSSLAP_MSG_ABORT: u8 = 0x0c;
pub const BSSLAP_MSG_TA_LAYER3: u8 = 0x0d;
pub const BSSLAP_MSG_MS_POS_CMD: u8 = 0x0f;
pub const BSSLAP_MSG_MS_POS_RSP: u8 = 0x10;

// BSSLAP Information Element Identifiers (3GPP TS 48.071 Section 9.2)
pub(crate) const BSSLAP_IEI_TIMING_ADVANCE: u8 = 0x01;
pub(crate) const BSSLAP_IEI_MEASUREMENT_REPORT: u8 = 0x14;
pub(crate) const BSSLAP_IEI_CELL_IDENTITY_LIST: u8 = 0x1c;
pub(crate) const BSSLAP_IEI_CELL_IDENTITY: u8 = 0x09;

