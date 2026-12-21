//! 3GPP TS 25.453 Position Calculation Application Part (PCAP) APER codec.
//!
//! Provides high-level encoding and decoding utilities built on top of `rasn-compiler`
//! generated ASN.1 definitions in [`pcap_asn`].

#[allow(dead_code, non_camel_case_types, non_snake_case, clippy::all)]
pub mod pcap_asn;

mod decode;
mod encode;
pub mod types;

// Re-export public codec functions and framing types for ergonomic external imports.
pub use decode::{decode_position_initiation_failure, decode_position_initiation_response};
pub use encode::{encode_position_activation_response, encode_position_initiation_request};
pub use types::{
    DecodedPositionInitiation, PcapMessageEnvelope, PcapPdu, PROC_POSITION_ACTIVATION,
    PROC_POSITION_INITIATION,
};
