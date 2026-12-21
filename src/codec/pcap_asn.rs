#[allow(
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused,
    clippy::too_many_arguments
)]
pub mod pcap_common_data_types {
    extern crate alloc;
    use core::borrow::Borrow;
    use rasn::prelude::*;
    use std::sync::LazyLock;
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Common Data Types"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum Criticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum Presence {
        optional = 0,
        conditional = 1,
        mandatory = 2,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags, identifier = "PrivateIE-ID")]
    pub enum PrivateIEID {
        #[rasn(value("0..=65535"))]
        local(u16),
        global(ObjectIdentifier),
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=255"))]
    pub struct ProcedureCode(pub u8);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "ProtocolIE-ID", value("0..=65535"))]
    pub struct ProtocolIEID(pub u16);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum TransactionID {
        #[rasn(value("0..=127"))]
        shortTID(u8),
        #[rasn(value("0..=32767"))]
        longTID(u16),
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum TriggeringMessage {
        #[rasn(identifier = "initiating-message")]
        initiating_message = 0,
        #[rasn(identifier = "successful-outcome")]
        successful_outcome = 1,
        #[rasn(identifier = "unsuccessful-outcome")]
        unsuccessful_outcome = 2,
        outcome = 3,
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Extension constants"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    pub static MAX_PRIVATE_IES: LazyLock<Integer> = LazyLock::new(|| Integer::from(65535i128));
    pub static MAX_PROTOCOL_EXTENSIONS: LazyLock<Integer> =
        LazyLock::new(|| Integer::from(65535i128));
    pub static MAX_PROTOCOL_IES: LazyLock<Integer> = LazyLock::new(|| Integer::from(65535i128));
}
#[allow(
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused,
    clippy::too_many_arguments
)]
pub mod pcap_constants {
    extern crate alloc;
    use super::pcap_common_data_types::{ProcedureCode, ProtocolIEID};
    use core::borrow::Borrow;
    use rasn::prelude::*;
    use std::sync::LazyLock;
    pub const ID_ABORT: ProcedureCode = ProcedureCode(11);
    pub const ID_ACCURACY_FULFILMENT_INDICATOR: ProtocolIEID = ProtocolIEID(23);
    pub const ID_ADD_MEASUREMENT_INFO: ProtocolIEID = ProtocolIEID(67);
    pub const ID_ADD_POS_MEASURED_RESULTS: ProtocolIEID = ProtocolIEID(141);
    pub const ID_ADD_POS_SUPPORT: ProtocolIEID = ProtocolIEID(142);
    pub const ID_ADDITIONAL_POSITIONING_DATA_SET: ProtocolIEID = ProtocolIEID(139);
    pub const ID_ADDITIONAL_POSITIONING_METHOD: ProtocolIEID = ProtocolIEID(140);
    pub const ID_ADDITIONAL_GPSASSIST_DATA_REQUIRED: ProtocolIEID = ProtocolIEID(78);
    pub const ID_ADDITIONAL_GANSS_ASSIST_DATA_REQUIRED: ProtocolIEID = ProtocolIEID(79);
    pub const ID_AMOUNT_OF_REPORTING: ProtocolIEID = ProtocolIEID(59);
    pub const ID_AZIMUTH_AND_ELEVATION_LSB: ProtocolIEID = ProtocolIEID(119);
    pub const ID_BDS_IONOSPHERIC_GRID_MODEL: ProtocolIEID = ProtocolIEID(131);
    pub const ID_BDSIONOSPHERIC_GRID_MODEL: ProtocolIEID = ProtocolIEID(133);
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " IEs"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    pub const ID_CAUSE: ProtocolIEID = ProtocolIEID(1);
    pub const ID_CELL_IDPOSITIONING: ProtocolIEID = ProtocolIEID(66);
    pub const ID_CELL_ID_IRATMEASURED_RESULTS_SETS: ProtocolIEID = ProtocolIEID(125);
    pub const ID_CELL_ID_MEASURED_RESULTS_SETS: ProtocolIEID = ProtocolIEID(20);
    pub const ID_CLIENT_TYPE: ProtocolIEID = ProtocolIEID(33);
    pub const ID_CONFIDENCE: ProtocolIEID = ProtocolIEID(135);
    pub const ID_CRITICALITY_DIAGNOSTICS: ProtocolIEID = ProtocolIEID(2);
    pub const ID_DBDS_CORRECTION_INFORMATION: ProtocolIEID = ProtocolIEID(132);
    pub const ID_DBDSCORRECTION: ProtocolIEID = ProtocolIEID(134);
    pub const ID_DGNSS_VALIDITY_PERIOD: ProtocolIEID = ProtocolIEID(118);
    pub const ID_ENVIRONMENT_CHARACTERISATION: ProtocolIEID = ProtocolIEID(39);
    pub const ID_ERROR_INDICATION: ProcedureCode = ProcedureCode(6);
    pub const ID_EXTENDED_RNC_ID: ProtocolIEID = ProtocolIEID(68);
    pub const ID_EXTENDED_ROUND_TRIP_TIME: ProtocolIEID = ProtocolIEID(56);
    pub const ID_EXTRA_DOPPLER_INFO_EXTENSION: ProtocolIEID = ProtocolIEID(136);
    pub const ID_GANSS_ADD_ADCHOICES: ProtocolIEID = ProtocolIEID(116);
    pub const ID_GANSS_ADD_IONO_MODEL_REQ: ProtocolIEID = ProtocolIEID(86);
    pub const ID_GANSS_ADDITIONAL_IONOSPHERIC_MODEL: ProtocolIEID = ProtocolIEID(88);
    pub const ID_GANSS_ADDITIONAL_NAVIGATION_MODELS: ProtocolIEID = ProtocolIEID(91);
    pub const ID_GANSS_ADDITIONAL_TIME_MODELS: ProtocolIEID = ProtocolIEID(90);
    pub const ID_GANSS_ADDITIONAL_UTC_MODELS: ProtocolIEID = ProtocolIEID(92);
    pub const ID_GANSS_ALMANAC_MODEL_CHOICE: ProtocolIEID = ProtocolIEID(108);
    pub const ID_GANSS_AUXILIARY_INFORMATION: ProtocolIEID = ProtocolIEID(93);
    pub const ID_GANSS_COMMON_ASSISTANCE_DATA: ProtocolIEID = ProtocolIEID(69);
    pub const ID_GANSS_CONFIDENCE: ProtocolIEID = ProtocolIEID(137);
    pub const ID_GANSS_DAY_CYCLE: ProtocolIEID = ProtocolIEID(122);
    pub const ID_GANSS_EARTH_ORIENTATION_PARAMETERS: ProtocolIEID = ProtocolIEID(89);
    pub const ID_GANSS_EARTH_ORIENT_PARA_REQ: ProtocolIEID = ProtocolIEID(87);
    pub const ID_GANSS_EXTRA_DOPPLER_EXTENSION: ProtocolIEID = ProtocolIEID(138);
    pub const ID_GANSS_GENERIC_ASSISTANCE_DATA_LIST: ProtocolIEID = ProtocolIEID(70);
    pub const ID_GANSS_MEASURED_RESULTS_LIST: ProtocolIEID = ProtocolIEID(71);
    pub const ID_GANSS_POSITIONING_DATA_SET: ProtocolIEID = ProtocolIEID(74);
    pub const ID_GANSS_REFERENCE_TIME_ONLY: ProtocolIEID = ProtocolIEID(115);
    pub const ID_GANSS_SBAS_ID: ProtocolIEID = ProtocolIEID(94);
    pub const ID_GANSS_SBAS_IDS: ProtocolIEID = ProtocolIEID(95);
    pub const ID_GANSS_SIGNAL_IDS: ProtocolIEID = ProtocolIEID(96);
    pub const ID_GANSS_UTRAN_TRU: ProtocolIEID = ProtocolIEID(72);
    pub const ID_GANSS_ALM_ECEF_SBASALMANAC: ProtocolIEID = ProtocolIEID(113);
    pub const ID_GANSS_ALM_KEPLERIAN_BDSALMANAC: ProtocolIEID = ProtocolIEID(130);
    pub const ID_GANSS_ALM_KEPLERIAN_GLONASS: ProtocolIEID = ProtocolIEID(112);
    pub const ID_GANSS_ALM_KEPLERIAN_MIDI_ALMANAC: ProtocolIEID = ProtocolIEID(111);
    pub const ID_GANSS_ALM_KEPLERIAN_NAVALMANAC: ProtocolIEID = ProtocolIEID(109);
    pub const ID_GANSS_ALM_KEPLERIAN_REDUCED_ALMANAC: ProtocolIEID = ProtocolIEID(110);
    pub const ID_GANSSMULTI_FREQ_MEAS_REQUESTED: ProtocolIEID = ProtocolIEID(102);
    pub const ID_GANSSPOSITIONING: ProtocolIEID = ProtocolIEID(73);
    pub const ID_GANSSCARRIER_PHASE_REQUESTED: ProtocolIEID = ProtocolIEID(101);
    pub const ID_GNSS_POSITIONING_METHOD: ProtocolIEID = ProtocolIEID(75);
    pub const ID_GPS_MEASURED_RESULTS_LIST: ProtocolIEID = ProtocolIEID(10);
    pub const ID_GPS_REFERENCE_LOCATION: ProtocolIEID = ProtocolIEID(50);
    pub const ID_GPS_UTRAN_TRU: ProtocolIEID = ProtocolIEID(3);
    pub const ID_GPS_WEEK_CYCLE: ProtocolIEID = ProtocolIEID(121);
    pub const ID_GPSPOSITIONING: ProtocolIEID = ProtocolIEID(36);
    pub const ID_GPSREFERENCE_TIME_UNCERTAINTY: ProtocolIEID = ProtocolIEID(85);
    pub const ID_HORIZONTAL_ACCURACY_CODE: ProtocolIEID = ProtocolIEID(24);
    pub const ID_IMEI: ProtocolIEID = ProtocolIEID(129);
    pub const ID_IMSI: ProtocolIEID = ProtocolIEID(128);
    pub const ID_INCLUDE_VELOCITY: ProtocolIEID = ProtocolIEID(41);
    pub const ID_INFORMATION_EXCHANGE_FAILURE: ProcedureCode = ProcedureCode(5);
    pub const ID_INFORMATION_EXCHANGE_ID: ProtocolIEID = ProtocolIEID(4);
    pub const ID_INFORMATION_EXCHANGE_INITIATION: ProcedureCode = ProcedureCode(2);
    pub const ID_INFORMATION_EXCHANGE_OBJECT_TYPE_INF_EX_RPRT: ProtocolIEID = ProtocolIEID(5);
    pub const ID_INFORMATION_EXCHANGE_OBJECT_TYPE_INF_EX_RQST: ProtocolIEID = ProtocolIEID(6);
    pub const ID_INFORMATION_EXCHANGE_OBJECT_TYPE_INF_EX_RSP: ProtocolIEID = ProtocolIEID(7);
    pub const ID_INFORMATION_EXCHANGE_TERMINATION: ProcedureCode = ProcedureCode(4);
    pub const ID_INFORMATION_REPORT_CHARACTERISTICS: ProtocolIEID = ProtocolIEID(8);
    pub const ID_INFORMATION_REPORTING: ProcedureCode = ProcedureCode(3);
    pub const ID_INFORMATION_TYPE: ProtocolIEID = ProtocolIEID(9);
    pub const ID_MEAS_INSTRUCTIONS_USED: ProtocolIEID = ProtocolIEID(60);
    pub const ID_MEASUREMENT_VALIDITY: ProtocolIEID = ProtocolIEID(63);
    pub const ID_METHOD_TYPE: ProtocolIEID = ProtocolIEID(11);
    pub const ID_NETWORK_ASSISTED_GANSSSUPORT: ProtocolIEID = ProtocolIEID(76);
    pub const ID_OTDOA_ADD_MEASURED_RESULTS_INFO: ProtocolIEID = ProtocolIEID(49);
    pub const ID_OTDOA_MEASURED_RESULTS_SETS: ProtocolIEID = ProtocolIEID(51);
    pub const ID_OTDOA_MEASUREMENT_GROUP: ProtocolIEID = ProtocolIEID(22);
    pub const ID_OTDOA_REFERENCE_CELL_INFO: ProtocolIEID = ProtocolIEID(117);
    pub const ID_OTDOAASSISTANCE_DATA: ProtocolIEID = ProtocolIEID(37);
    pub const ID_PERIODIC_LOCATION_INFO: ProtocolIEID = ProtocolIEID(58);
    pub const ID_PERIODIC_POS_CALC_INFO: ProtocolIEID = ProtocolIEID(57);
    pub const ID_PERIODIC_TERMINATION_CAUSE: ProtocolIEID = ProtocolIEID(62);
    pub const ID_POSITION_ACTIVATION: ProcedureCode = ProcedureCode(10);
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Elementary Procedures"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    pub const ID_POSITION_CALCULATION: ProcedureCode = ProcedureCode(1);
    pub const ID_POSITION_DATA: ProtocolIEID = ProtocolIEID(40);
    pub const ID_POSITION_DATA_UEBASED: ProtocolIEID = ProtocolIEID(98);
    pub const ID_POSITION_INITIATION: ProcedureCode = ProcedureCode(9);
    pub const ID_POSITION_PARAMETER_MODIFICATION: ProcedureCode = ProcedureCode(8);
    pub const ID_POSITION_PERIODIC_REPORT: ProcedureCode = ProcedureCode(12);
    pub const ID_POSITION_PERIODIC_RESULT: ProcedureCode = ProcedureCode(13);
    pub const ID_POSITION_PERIODIC_TERMINATION: ProcedureCode = ProcedureCode(14);
    pub const ID_POSITIONING_RESPONSE_TIME: ProtocolIEID = ProtocolIEID(38);
    pub const ID_POSITIONING_METHOD: ProtocolIEID = ProtocolIEID(34);
    pub const ID_POSITIONING_PRIORITY: ProtocolIEID = ProtocolIEID(32);
    pub const ID_RRCSTATE_CHANGE: ProtocolIEID = ProtocolIEID(61);
    pub const ID_REF_POSITION_INF_RPRT: ProtocolIEID = ProtocolIEID(14);
    pub const ID_REF_POSITION_INF_EX_RQST: ProtocolIEID = ProtocolIEID(12);
    pub const ID_REF_POSITION_INF_EX_RSP: ProtocolIEID = ProtocolIEID(13);
    pub const ID_REQUEST_TYPE: ProtocolIEID = ProtocolIEID(28);
    pub const ID_REQUESTED_DATA_VALUE: ProtocolIEID = ProtocolIEID(15);
    pub const ID_REQUESTED_DATA_VALUE_INFORMATION: ProtocolIEID = ProtocolIEID(16);
    pub const ID_RESPONSE_TIME: ProtocolIEID = ProtocolIEID(31);
    pub const ID_TUTRANGANSSMEASUREMENT_VALUE_INFO: ProtocolIEID = ProtocolIEID(77);
    pub const ID_TRANSACTION_ID: ProtocolIEID = ProtocolIEID(17);
    pub const ID_UC_ID_INF_EX_RQST: ProtocolIEID = ProtocolIEID(44);
    pub const ID_UC_ID: ProtocolIEID = ProtocolIEID(30);
    pub const ID_UE_POSITION_ESTIMATE: ProtocolIEID = ProtocolIEID(18);
    pub const ID_UE_POSITION_ESTIMATE_INFO: ProtocolIEID = ProtocolIEID(45);
    pub const ID_UE_POSITIONING_CAPABILITY: ProtocolIEID = ProtocolIEID(29);
    pub const ID_UTDOA_GROUP: ProtocolIEID = ProtocolIEID(26);
    pub const ID_UTDOAPOSITIONING: ProtocolIEID = ProtocolIEID(35);
    pub const ID_UTRAN_GANSSREFERENCE_TIME_RESULT: ProtocolIEID = ProtocolIEID(114);
    pub const ID_UTRAN_GPS_DRIFT_RATE: ProtocolIEID = ProtocolIEID(48);
    pub const ID_UTRAN_GPSREFERENCE_TIME: ProtocolIEID = ProtocolIEID(46);
    pub const ID_UTRAN_GPSREFERENCE_TIME_RESULT: ProtocolIEID = ProtocolIEID(47);
    pub const ID_VELOCITY_ESTIMATE: ProtocolIEID = ProtocolIEID(42);
    pub const ID_VERTICAL_ACCURACY_CODE: ProtocolIEID = ProtocolIEID(25);
    pub const ID_ADDITIONAL_MEASUREMENT_INFOR_LCR: ProtocolIEID = ProtocolIEID(82);
    pub const ID_ANGLE_OF_ARRIVAL_LCR: ProtocolIEID = ProtocolIEID(80);
    pub const ID_COMPLETE_ALMANAC_PROVIDED: ProtocolIEID = ProtocolIEID(120);
    pub const ID_EXTENDED_TIMING_ADVANCE_LCR: ProtocolIEID = ProtocolIEID(81);
    pub const ID_GANSS_DELTA_T: ProtocolIEID = ProtocolIEID(123);
    pub const ID_GANSS_ADD_NAVIGATION_MODEL_REQ: ProtocolIEID = ProtocolIEID(105);
    pub const ID_GANSS_ADD_UTCMODEL_REQ: ProtocolIEID = ProtocolIEID(106);
    pub const ID_GANSS_AUX_INFO_REQ: ProtocolIEID = ProtocolIEID(107);
    pub const ID_GANSS_CODE_PHASE_AMBIGUITY_EXT: ProtocolIEID = ProtocolIEID(99);
    pub const ID_GANSS_INTEGER_CODE_PHASE_EXT: ProtocolIEID = ProtocolIEID(100);
    pub const ID_GANSS_REQ_ADD_IONOSPHERIC_MODEL: ProtocolIEID = ProtocolIEID(103);
    pub const ID_GANSS_REQ_EARTH_ORIENT_PARA: ProtocolIEID = ProtocolIEID(104);
    pub const ID_PRIVATE_MESSAGE: ProcedureCode = ProcedureCode(7);
    pub const ID_REQUESTED_CELL_IDGERANMEASUREMENTS: ProtocolIEID = ProtocolIEID(124);
    pub const ID_ROUND_TRIP_TIME_INFO_WITH_TYPE1: ProtocolIEID = ProtocolIEID(64);
    pub const ID_RX_TIMING_DEVIATION384EXT_INFO: ProtocolIEID = ProtocolIEID(55);
    pub const ID_RX_TIMING_DEVIATION768_INFO: ProtocolIEID = ProtocolIEID(43);
    pub const ID_RX_TIMING_DEVIATION_LCR: ProtocolIEID = ProtocolIEID(84);
    pub const ID_SUPPORT_GANSSNON_NATIVE_ADCHOICES: ProtocolIEID = ProtocolIEID(97);
    pub const ID_TIMING_ADVANCE_LCR_R7: ProtocolIEID = ProtocolIEID(83);
    pub static MAX_ADD_POS: LazyLock<Integer> = LazyLock::new(|| Integer::from(8i128));
    pub static MAX_BTS: LazyLock<Integer> = LazyLock::new(|| Integer::from(32i128));
    pub static MAX_BEACONS: LazyLock<Integer> = LazyLock::new(|| Integer::from(64i128));
    pub static MAX_CCTR_CH: LazyLock<Integer> = LazyLock::new(|| Integer::from(8i128));
    pub static MAX_CELL_MEAS: LazyLock<Integer> = LazyLock::new(|| Integer::from(32i128));
    pub static MAX_GANSS: LazyLock<Integer> = LazyLock::new(|| Integer::from(8i128));
    pub static MAX_GANSS_1: LazyLock<Integer> = LazyLock::new(|| Integer::from(7i128));
    pub static MAX_GANSSCLOCK_MOD: LazyLock<Integer> = LazyLock::new(|| Integer::from(4i128));
    pub static MAX_GANSSSAT: LazyLock<Integer> = LazyLock::new(|| Integer::from(64i128));
    pub static MAX_GANSSSAT_ALMANAC: LazyLock<Integer> = LazyLock::new(|| Integer::from(36i128));
    pub static MAX_GANSSSET: LazyLock<Integer> = LazyLock::new(|| Integer::from(9i128));
    pub static MAX_ION_GRID_INFO: LazyLock<Integer> = LazyLock::new(|| Integer::from(320i128));
    pub static MAX_NO_OF_MEASUREMENTS: LazyLock<Integer> = LazyLock::new(|| Integer::from(16i128));
    pub static MAX_NR_OF_EDPCCH_PO_QUANTSTEPS: LazyLock<Integer> =
        LazyLock::new(|| Integer::from(8i128));
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Lists"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    pub static MAX_NR_OF_ERRORS: LazyLock<Integer> = LazyLock::new(|| Integer::from(256i128));
    pub static MAX_NR_OF_EXP_INFO: LazyLock<Integer> = LazyLock::new(|| Integer::from(32i128));
    pub static MAX_NR_OF_IRATMEASUREMENTS: LazyLock<Integer> =
        LazyLock::new(|| Integer::from(16i128));
    pub static MAX_NR_OF_LEVELS: LazyLock<Integer> = LazyLock::new(|| Integer::from(256i128));
    pub static MAX_NR_OF_MEAS_NCELL: LazyLock<Integer> = LazyLock::new(|| Integer::from(32i128));
    pub static MAX_NR_OF_MEASUREMENTS: LazyLock<Integer> = LazyLock::new(|| Integer::from(16i128));
    pub static MAX_NR_OF_POINTS: LazyLock<Integer> = LazyLock::new(|| Integer::from(15i128));
    #[doc = " FFS"]
    pub static MAX_NR_OF_REF_ETFCI_PO_QUANTSTEPS: LazyLock<Integer> =
        LazyLock::new(|| Integer::from(8i128));
    #[doc = " FFS"]
    pub static MAX_NR_OF_REF_ETFCIS: LazyLock<Integer> = LazyLock::new(|| Integer::from(8i128));
    pub static MAX_NR_OF_SETS: LazyLock<Integer> = LazyLock::new(|| Integer::from(3i128));
    pub static MAX_NR_OF_TFS: LazyLock<Integer> = LazyLock::new(|| Integer::from(32i128));
    pub static MAX_PRACH: LazyLock<Integer> = LazyLock::new(|| Integer::from(16i128));
    pub static MAX_RATE_MATCHING: LazyLock<Integer> = LazyLock::new(|| Integer::from(256i128));
    pub static MAX_REPORTED_GERANCELLS: LazyLock<Integer> = LazyLock::new(|| Integer::from(6i128));
    pub static MAX_SAT: LazyLock<Integer> = LazyLock::new(|| Integer::from(16i128));
    pub static MAX_SAT_ALMANAC: LazyLock<Integer> = LazyLock::new(|| Integer::from(32i128));
    pub static MAX_SET: LazyLock<Integer> = LazyLock::new(|| Integer::from(9i128));
    pub static MAX_SGN_TYPE: LazyLock<Integer> = LazyLock::new(|| Integer::from(8i128));
    pub static MAX_TF: LazyLock<Integer> = LazyLock::new(|| Integer::from(32i128));
    pub static MAX_TFC: LazyLock<Integer> = LazyLock::new(|| Integer::from(1024i128));
    pub static MAX_TGPS: LazyLock<Integer> = LazyLock::new(|| Integer::from(6i128));
    pub static MAX_TS_1: LazyLock<Integer> = LazyLock::new(|| Integer::from(13i128));
    pub static MAX_TTI_COUNT: LazyLock<Integer> = LazyLock::new(|| Integer::from(4i128));
    pub static MAX_TR_CH: LazyLock<Integer> = LazyLock::new(|| Integer::from(32i128));
    pub static MAX_WLANS: LazyLock<Integer> = LazyLock::new(|| Integer::from(64i128));
}
#[allow(
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused,
    clippy::too_many_arguments
)]
pub mod pcap_containers {
    extern crate alloc;
    use super::pcap_common_data_types::{
        Criticality, Presence, PrivateIEID, ProtocolIEID, MAX_PRIVATE_IES, MAX_PROTOCOL_EXTENSIONS,
        MAX_PROTOCOL_IES,
    };
    use core::borrow::Borrow;
    use rasn::prelude::*;
    use std::sync::LazyLock;
}
#[allow(
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused,
    clippy::too_many_arguments
)]
pub mod pcap_ies {
    extern crate alloc;
    use super::pcap_common_data_types::Presence;
    use super::pcap_common_data_types::{
        Criticality, ProcedureCode, ProtocolIEID, TransactionID, TriggeringMessage,
    };
    use super::pcap_constants::{
        ID_ADDITIONAL_MEASUREMENT_INFOR_LCR, ID_ADDITIONAL_POSITIONING_DATA_SET,
        ID_ADDITIONAL_POSITIONING_METHOD, ID_ADD_MEASUREMENT_INFO, ID_ADD_POS_MEASURED_RESULTS,
        ID_ADD_POS_SUPPORT, ID_ANGLE_OF_ARRIVAL_LCR, ID_AZIMUTH_AND_ELEVATION_LSB,
        ID_BDSIONOSPHERIC_GRID_MODEL, ID_BDS_IONOSPHERIC_GRID_MODEL, ID_COMPLETE_ALMANAC_PROVIDED,
        ID_CONFIDENCE, ID_DBDSCORRECTION, ID_DBDS_CORRECTION_INFORMATION, ID_DGNSS_VALIDITY_PERIOD,
        ID_EXTENDED_RNC_ID, ID_EXTENDED_ROUND_TRIP_TIME, ID_EXTENDED_TIMING_ADVANCE_LCR,
        ID_EXTRA_DOPPLER_INFO_EXTENSION, ID_GANSSCARRIER_PHASE_REQUESTED,
        ID_GANSSMULTI_FREQ_MEAS_REQUESTED, ID_GANSS_ADDITIONAL_IONOSPHERIC_MODEL,
        ID_GANSS_ADDITIONAL_NAVIGATION_MODELS, ID_GANSS_ADDITIONAL_TIME_MODELS,
        ID_GANSS_ADDITIONAL_UTC_MODELS, ID_GANSS_ADD_ADCHOICES, ID_GANSS_ADD_IONO_MODEL_REQ,
        ID_GANSS_ADD_NAVIGATION_MODEL_REQ, ID_GANSS_ADD_UTCMODEL_REQ,
        ID_GANSS_ALMANAC_MODEL_CHOICE, ID_GANSS_ALM_ECEF_SBASALMANAC,
        ID_GANSS_ALM_KEPLERIAN_BDSALMANAC, ID_GANSS_ALM_KEPLERIAN_GLONASS,
        ID_GANSS_ALM_KEPLERIAN_MIDI_ALMANAC, ID_GANSS_ALM_KEPLERIAN_NAVALMANAC,
        ID_GANSS_ALM_KEPLERIAN_REDUCED_ALMANAC, ID_GANSS_AUXILIARY_INFORMATION,
        ID_GANSS_AUX_INFO_REQ, ID_GANSS_CODE_PHASE_AMBIGUITY_EXT, ID_GANSS_COMMON_ASSISTANCE_DATA,
        ID_GANSS_CONFIDENCE, ID_GANSS_DAY_CYCLE, ID_GANSS_DELTA_T,
        ID_GANSS_EARTH_ORIENTATION_PARAMETERS, ID_GANSS_EARTH_ORIENT_PARA_REQ,
        ID_GANSS_EXTRA_DOPPLER_EXTENSION, ID_GANSS_GENERIC_ASSISTANCE_DATA_LIST,
        ID_GANSS_INTEGER_CODE_PHASE_EXT, ID_GANSS_POSITIONING_DATA_SET,
        ID_GANSS_REFERENCE_TIME_ONLY, ID_GANSS_REQ_ADD_IONOSPHERIC_MODEL,
        ID_GANSS_REQ_EARTH_ORIENT_PARA, ID_GANSS_SBAS_ID, ID_GANSS_SBAS_IDS, ID_GANSS_SIGNAL_IDS,
        ID_GNSS_POSITIONING_METHOD, ID_GPSREFERENCE_TIME_UNCERTAINTY, ID_GPS_REFERENCE_LOCATION,
        ID_GPS_UTRAN_TRU, ID_GPS_WEEK_CYCLE, ID_MEASUREMENT_VALIDITY,
        ID_NETWORK_ASSISTED_GANSSSUPORT, ID_OTDOA_ADD_MEASURED_RESULTS_INFO,
        ID_POSITION_DATA_UEBASED, ID_REQUESTED_CELL_IDGERANMEASUREMENTS,
        ID_ROUND_TRIP_TIME_INFO_WITH_TYPE1, ID_RX_TIMING_DEVIATION384EXT_INFO,
        ID_RX_TIMING_DEVIATION768_INFO, ID_RX_TIMING_DEVIATION_LCR,
        ID_SUPPORT_GANSSNON_NATIVE_ADCHOICES, ID_TIMING_ADVANCE_LCR_R7,
        ID_TUTRANGANSSMEASUREMENT_VALUE_INFO, ID_UTRAN_GANSSREFERENCE_TIME_RESULT,
        ID_UTRAN_GPSREFERENCE_TIME, ID_UTRAN_GPSREFERENCE_TIME_RESULT, ID_UTRAN_GPS_DRIFT_RATE,
        MAX_ADD_POS, MAX_BEACONS, MAX_BTS, MAX_CCTR_CH, MAX_CELL_MEAS, MAX_GANSS,
        MAX_GANSSCLOCK_MOD, MAX_GANSSSAT, MAX_GANSSSAT_ALMANAC, MAX_GANSSSET, MAX_GANSS_1,
        MAX_ION_GRID_INFO, MAX_NO_OF_MEASUREMENTS, MAX_NR_OF_EDPCCH_PO_QUANTSTEPS,
        MAX_NR_OF_ERRORS, MAX_NR_OF_EXP_INFO, MAX_NR_OF_IRATMEASUREMENTS, MAX_NR_OF_LEVELS,
        MAX_NR_OF_MEASUREMENTS, MAX_NR_OF_MEAS_NCELL, MAX_NR_OF_POINTS, MAX_NR_OF_REF_ETFCIS,
        MAX_NR_OF_REF_ETFCI_PO_QUANTSTEPS, MAX_NR_OF_SETS, MAX_NR_OF_TFS, MAX_PRACH,
        MAX_RATE_MATCHING, MAX_REPORTED_GERANCELLS, MAX_SAT, MAX_SAT_ALMANAC, MAX_SET,
        MAX_SGN_TYPE, MAX_TF, MAX_TFC, MAX_TGPS, MAX_TR_CH, MAX_TS_1, MAX_TTI_COUNT, MAX_WLANS,
    };
    use super::pcap_containers::*;
    use core::borrow::Borrow;
    use rasn::prelude::*;
    use std::sync::LazyLock;
    #[doc = " According to CPICH_RSCP in TS 25.133 [13]"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "AOA-LCR", value("0..=719"))]
    pub struct AOALCR(pub u16);
    #[doc = " According to mapping in TS 25.123 [14]"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "AOA-LCR-Accuracy-Class")]
    #[non_exhaustive]
    pub enum AOALCRAccuracyClass {
        a = 0,
        b = 1,
        c = 2,
        d = 3,
        e = 4,
        f = 5,
        g = 6,
        h = 7,
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Accuracy Fulfilment Indicator"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum AccuracyFulfilmentIndicator {
        #[rasn(identifier = "requested-Accuracy-Fulfilled")]
        requested_Accuracy_Fulfilled = 0,
        #[rasn(identifier = "requested-Accuracy-Not-Fulfilled")]
        requested_Accuracy_Not_Fulfilled = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(delegate)]
    pub struct AcquisitionAssistance(pub ());
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousAcquisitionSatInfoIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousAcquisitionSatInfoIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousAcquisitionSatInfoIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousAcquisitionSatInfoIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousAcquisitionSatInfoIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct AcquisitionSatInfoIEExtensions(
        pub SequenceOf<AnonymousAcquisitionSatInfoIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AcquisitionSatInfo {
        #[rasn(value("0..=63"), identifier = "satID")]
        pub sat_id: u8,
        #[rasn(value("-2048..=2047"), identifier = "doppler0thOrder")]
        pub doppler0th_order: i16,
        #[rasn(identifier = "extraDopplerInfo")]
        pub extra_doppler_info: Option<ExtraDopplerInfo>,
        #[rasn(value("0..=1022"), identifier = "codePhase")]
        pub code_phase: u16,
        #[rasn(value("0..=19"), identifier = "integerCodePhase")]
        pub integer_code_phase: u8,
        #[rasn(value("0..=3"), identifier = "gps-BitNumber")]
        pub gps_bit_number: u8,
        #[rasn(identifier = "codePhaseSearchWindow")]
        pub code_phase_search_window: CodePhaseSearchWindow,
        #[rasn(identifier = "azimuthAndElevation")]
        pub azimuth_and_elevation: Option<AzimuthAndElevation>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<AcquisitionSatInfoIEExtensions>,
    }
    impl AcquisitionSatInfo {
        pub fn new(
            sat_id: u8,
            doppler0th_order: i16,
            extra_doppler_info: Option<ExtraDopplerInfo>,
            code_phase: u16,
            integer_code_phase: u8,
            gps_bit_number: u8,
            code_phase_search_window: CodePhaseSearchWindow,
            azimuth_and_elevation: Option<AzimuthAndElevation>,
            i_e_extensions: Option<AcquisitionSatInfoIEExtensions>,
        ) -> Self {
            Self {
                sat_id,
                doppler0th_order,
                extra_doppler_info,
                code_phase,
                integer_code_phase,
                gps_bit_number,
                code_phase_search_window,
                azimuth_and_elevation,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=16"))]
    pub struct AcquisitionSatInfoList(pub SequenceOf<AcquisitionSatInfo>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousActivePatternSequenceInformationIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousActivePatternSequenceInformationIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousActivePatternSequenceInformationIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousActivePatternSequenceInformationIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousActivePatternSequenceInformationIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct ActivePatternSequenceInformationIEExtensions(
        pub SequenceOf<AnonymousActivePatternSequenceInformationIEExtensions>,
    );
    #[doc = " Unit slot"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "Active-Pattern-Sequence-Information")]
    #[non_exhaustive]
    pub struct ActivePatternSequenceInformation {
        #[rasn(identifier = "cMConfigurationChangeCFN")]
        pub c_mconfiguration_change_cfn: CFN,
        #[rasn(identifier = "transmission-Gap-Pattern-Sequence-Status")]
        pub transmission_gap_pattern_sequence_status:
            Option<TransmissionGapPatternSequenceStatusList>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ActivePatternSequenceInformationIEExtensions>,
    }
    impl ActivePatternSequenceInformation {
        pub fn new(
            c_mconfiguration_change_cfn: CFN,
            transmission_gap_pattern_sequence_status: Option<
                TransmissionGapPatternSequenceStatusList,
            >,
            i_e_extensions: Option<ActivePatternSequenceInformationIEExtensions>,
        ) -> Self {
            Self {
                c_mconfiguration_change_cfn,
                transmission_gap_pattern_sequence_status,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousAddMeasurementInfoIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousAddMeasurementInfoIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousAddMeasurementInfoIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousAddMeasurementInfoIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousAddMeasurementInfoIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct AddMeasurementInfoIEExtensions(
        pub SequenceOf<AnonymousAddMeasurementInfoIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AddMeasurementInfo {
        #[rasn(identifier = "cpich-RSCP")]
        pub cpich_rscp: Option<CPICHRSCP>,
        #[rasn(identifier = "cpich-EcNo")]
        pub cpich_ec_no: Option<CPICHEcNo>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<AddMeasurementInfoIEExtensions>,
    }
    impl AddMeasurementInfo {
        pub fn new(
            cpich_rscp: Option<CPICHRSCP>,
            cpich_ec_no: Option<CPICHEcNo>,
            i_e_extensions: Option<AddMeasurementInfoIEExtensions>,
        ) -> Self {
            Self {
                cpich_rscp,
                cpich_ec_no,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousAddNavigationModelsGANSSIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousAddNavigationModelsGANSSIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousAddNavigationModelsGANSSIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousAddNavigationModelsGANSSIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousAddNavigationModelsGANSSIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct AddNavigationModelsGANSSIEExtensions(
        pub SequenceOf<AnonymousAddNavigationModelsGANSSIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AddNavigationModelsGANSS {
        #[rasn(value("0..=4095"), identifier = "ganssWeek")]
        pub ganss_week: u16,
        #[rasn(value("0..=167"), identifier = "ganssTOE")]
        pub ganss_toe: u8,
        #[rasn(value("0..=10"), identifier = "t-toe-limit")]
        pub t_toe_limit: u8,
        #[rasn(identifier = "addSatRelatedDataListGANSS")]
        pub add_sat_related_data_list_ganss: AddSatelliteRelatedDataListGANSS,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<AddNavigationModelsGANSSIEExtensions>,
    }
    impl AddNavigationModelsGANSS {
        pub fn new(
            ganss_week: u16,
            ganss_toe: u8,
            t_toe_limit: u8,
            add_sat_related_data_list_ganss: AddSatelliteRelatedDataListGANSS,
            i_e_extensions: Option<AddNavigationModelsGANSSIEExtensions>,
        ) -> Self {
            Self {
                ganss_week,
                ganss_toe,
                t_toe_limit,
                add_sat_related_data_list_ganss,
                i_e_extensions,
            }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Additional Positioning Measured Results"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=8"), identifier = "AddPos-MeasuredResults")]
    pub struct AddPosMeasuredResults(pub SequenceOf<AddPosMeasuredResultsElement>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousAddPosMeasuredResultsElementTypeBarometricPressureIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousAddPosMeasuredResultsElementTypeBarometricPressureIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality:
            AnonymousAddPosMeasuredResultsElementTypeBarometricPressureIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousAddPosMeasuredResultsElementTypeBarometricPressureIEExtensions {
        pub fn new(
            id: u16,
            criticality : AnonymousAddPosMeasuredResultsElementTypeBarometricPressureIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct AddPosMeasuredResultsElementTypeBarometricPressureIEExtensions(
        pub SequenceOf<AnonymousAddPosMeasuredResultsElementTypeBarometricPressureIEExtensions>,
    );
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AddPosMeasuredResultsElementTypeBarometricPressure {
        #[rasn(identifier = "uncompensatedBarometricPressure")]
        pub uncompensated_barometric_pressure: BaroMeasurement,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<AddPosMeasuredResultsElementTypeBarometricPressureIEExtensions>,
    }
    impl AddPosMeasuredResultsElementTypeBarometricPressure {
        pub fn new(
            uncompensated_barometric_pressure: BaroMeasurement,
            i_e_extensions: Option<AddPosMeasuredResultsElementTypeBarometricPressureIEExtensions>,
        ) -> Self {
            Self {
                uncompensated_barometric_pressure,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousAddPosMeasuredResultsElementTypeWlanIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousAddPosMeasuredResultsElementTypeWlanIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousAddPosMeasuredResultsElementTypeWlanIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousAddPosMeasuredResultsElementTypeWlanIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousAddPosMeasuredResultsElementTypeWlanIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct AddPosMeasuredResultsElementTypeWlanIEExtensions(
        pub SequenceOf<AnonymousAddPosMeasuredResultsElementTypeWlanIEExtensions>,
    );
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AddPosMeasuredResultsElementTypeWlan {
        #[rasn(identifier = "wlanMeasurementList")]
        pub wlan_measurement_list: WLANMeasurementList,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<AddPosMeasuredResultsElementTypeWlanIEExtensions>,
    }
    impl AddPosMeasuredResultsElementTypeWlan {
        pub fn new(
            wlan_measurement_list: WLANMeasurementList,
            i_e_extensions: Option<AddPosMeasuredResultsElementTypeWlanIEExtensions>,
        ) -> Self {
            Self {
                wlan_measurement_list,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousAddPosMeasuredResultsElementTypeBtIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousAddPosMeasuredResultsElementTypeBtIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousAddPosMeasuredResultsElementTypeBtIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousAddPosMeasuredResultsElementTypeBtIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousAddPosMeasuredResultsElementTypeBtIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct AddPosMeasuredResultsElementTypeBtIEExtensions(
        pub SequenceOf<AnonymousAddPosMeasuredResultsElementTypeBtIEExtensions>,
    );
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AddPosMeasuredResultsElementTypeBt {
        #[rasn(identifier = "btMeasurementList")]
        pub bt_measurement_list: BTMeasurementList,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<AddPosMeasuredResultsElementTypeBtIEExtensions>,
    }
    impl AddPosMeasuredResultsElementTypeBt {
        pub fn new(
            bt_measurement_list: BTMeasurementList,
            i_e_extensions: Option<AddPosMeasuredResultsElementTypeBtIEExtensions>,
        ) -> Self {
            Self {
                bt_measurement_list,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousAddPosMeasuredResultsElementTypeMbsIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousAddPosMeasuredResultsElementTypeMbsIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousAddPosMeasuredResultsElementTypeMbsIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousAddPosMeasuredResultsElementTypeMbsIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousAddPosMeasuredResultsElementTypeMbsIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct AddPosMeasuredResultsElementTypeMbsIEExtensions(
        pub SequenceOf<AnonymousAddPosMeasuredResultsElementTypeMbsIEExtensions>,
    );
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AddPosMeasuredResultsElementTypeMbs {
        #[rasn(identifier = "mbsMeasurementList")]
        pub mbs_measurement_list: MBSMeasurementList,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<AddPosMeasuredResultsElementTypeMbsIEExtensions>,
    }
    impl AddPosMeasuredResultsElementTypeMbs {
        pub fn new(
            mbs_measurement_list: MBSMeasurementList,
            i_e_extensions: Option<AddPosMeasuredResultsElementTypeMbsIEExtensions>,
        ) -> Self {
            Self {
                mbs_measurement_list,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    #[non_exhaustive]
    pub enum AddPosMeasuredResultsElementType {
        barometricPressure(AddPosMeasuredResultsElementTypeBarometricPressure),
        wlan(AddPosMeasuredResultsElementTypeWlan),
        bt(AddPosMeasuredResultsElementTypeBt),
        mbs(AddPosMeasuredResultsElementTypeMbs),
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "AddPos-MeasuredResults-Element")]
    #[non_exhaustive]
    pub struct AddPosMeasuredResultsElement {
        pub timestamp: Option<UtcTime>,
        #[rasn(identifier = "type")]
        pub r_type: AddPosMeasuredResultsElementType,
    }
    impl AddPosMeasuredResultsElement {
        pub fn new(timestamp: Option<UtcTime>, r_type: AddPosMeasuredResultsElementType) -> Self {
            Self { timestamp, r_type }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=8"))]
    pub struct AddPosSupport(pub SequenceOf<AddPosSupportElement>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum AddPosSupportElementAddPosID {
        barometricPressure = 0,
        wLAN = 1,
        bluetooth = 2,
        mBS = 3,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum AddPosSupportElementAddPosMode {
        standalone = 0,
        #[rasn(identifier = "ue-assisted")]
        ue_assisted = 1,
        both = 2,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "AddPosSupport-Element")]
    #[non_exhaustive]
    pub struct AddPosSupportElement {
        #[rasn(identifier = "addPosID")]
        pub add_pos_id: AddPosSupportElementAddPosID,
        #[rasn(identifier = "addPosMode")]
        pub add_pos_mode: AddPosSupportElementAddPosMode,
    }
    impl AddPosSupportElement {
        pub fn new(
            add_pos_id: AddPosSupportElementAddPosID,
            add_pos_mode: AddPosSupportElementAddPosMode,
        ) -> Self {
            Self {
                add_pos_id,
                add_pos_mode,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousAddSatelliteRelatedDataGANSSIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousAddSatelliteRelatedDataGANSSIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousAddSatelliteRelatedDataGANSSIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousAddSatelliteRelatedDataGANSSIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousAddSatelliteRelatedDataGANSSIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct AddSatelliteRelatedDataGANSSIEExtensions(
        pub SequenceOf<AnonymousAddSatelliteRelatedDataGANSSIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AddSatelliteRelatedDataGANSS {
        #[rasn(value("0..=63"), identifier = "satID")]
        pub sat_id: u8,
        #[rasn(size("10"))]
        pub iod: BitString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<AddSatelliteRelatedDataGANSSIEExtensions>,
    }
    impl AddSatelliteRelatedDataGANSS {
        pub fn new(
            sat_id: u8,
            iod: BitString,
            i_e_extensions: Option<AddSatelliteRelatedDataGANSSIEExtensions>,
        ) -> Self {
            Self {
                sat_id,
                iod,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("0..=64"))]
    pub struct AddSatelliteRelatedDataListGANSS(pub SequenceOf<AddSatelliteRelatedDataGANSS>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=8"), identifier = "Additional-PositioningDataSet")]
    pub struct AdditionalPositioningDataSet(pub SequenceOf<AdditionalPositioningMethodAndUsage>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "Additional-PositioningMethod")]
    pub struct AdditionalPositioningMethod(pub FixedBitString<8usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "Additional-PositioningMethodAndUsage")]
    pub struct AdditionalPositioningMethodAndUsage(pub FixedOctetString<1usize>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousAdditionalGPSAssistDataRequiredIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousAdditionalGPSAssistDataRequiredIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousAdditionalGPSAssistDataRequiredIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousAdditionalGPSAssistDataRequiredIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousAdditionalGPSAssistDataRequiredIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct AdditionalGPSAssistDataRequiredIEExtensions(
        pub SequenceOf<AnonymousAdditionalGPSAssistDataRequiredIEExtensions>,
    );
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Additional GPS Assistance Data Required"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AdditionalGPSAssistDataRequired {
        #[rasn(identifier = "almanacRequest")]
        pub almanac_request: bool,
        #[rasn(identifier = "utcModelRequest")]
        pub utc_model_request: bool,
        #[rasn(identifier = "ionosphericModelRequest")]
        pub ionospheric_model_request: bool,
        #[rasn(identifier = "navigationModelRequest")]
        pub navigation_model_request: bool,
        #[rasn(identifier = "dgpsCorrectionsRequest")]
        pub dgps_corrections_request: bool,
        #[rasn(identifier = "referenceLocationRequest")]
        pub reference_location_request: bool,
        #[rasn(identifier = "referenceTimeRequest")]
        pub reference_time_request: bool,
        #[rasn(identifier = "aquisitionAssistanceRequest")]
        pub aquisition_assistance_request: bool,
        #[rasn(identifier = "realTimeIntegrityRequest")]
        pub real_time_integrity_request: bool,
        #[rasn(identifier = "navModelAddDataRequest")]
        pub nav_model_add_data_request: Option<NavModelAdditionalData>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<AdditionalGPSAssistDataRequiredIEExtensions>,
    }
    impl AdditionalGPSAssistDataRequired {
        pub fn new(
            almanac_request: bool,
            utc_model_request: bool,
            ionospheric_model_request: bool,
            navigation_model_request: bool,
            dgps_corrections_request: bool,
            reference_location_request: bool,
            reference_time_request: bool,
            aquisition_assistance_request: bool,
            real_time_integrity_request: bool,
            nav_model_add_data_request: Option<NavModelAdditionalData>,
            i_e_extensions: Option<AdditionalGPSAssistDataRequiredIEExtensions>,
        ) -> Self {
            Self {
                almanac_request,
                utc_model_request,
                ionospheric_model_request,
                navigation_model_request,
                dgps_corrections_request,
                reference_location_request,
                reference_time_request,
                aquisition_assistance_request,
                real_time_integrity_request,
                nav_model_add_data_request,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousAdditionalGanssAssistDataRequiredIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousAdditionalGanssAssistDataRequiredIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousAdditionalGanssAssistDataRequiredIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousAdditionalGanssAssistDataRequiredIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousAdditionalGanssAssistDataRequiredIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct AdditionalGanssAssistDataRequiredIEExtensions(
        pub SequenceOf<AnonymousAdditionalGanssAssistDataRequiredIEExtensions>,
    );
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Additional GANSS Assistance Data Required"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AdditionalGanssAssistDataRequired {
        #[rasn(identifier = "ganssReferenceTime")]
        pub ganss_reference_time: bool,
        #[rasn(identifier = "ganssreferenceLocation")]
        pub ganssreference_location: bool,
        #[rasn(identifier = "ganssIonosphericModel")]
        pub ganss_ionospheric_model: bool,
        #[rasn(identifier = "ganssRequestedGenericAssistanceDataList")]
        pub ganss_requested_generic_assistance_data_list: GanssRequestedGenericAssistanceDataList,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<AdditionalGanssAssistDataRequiredIEExtensions>,
    }
    impl AdditionalGanssAssistDataRequired {
        pub fn new(
            ganss_reference_time: bool,
            ganssreference_location: bool,
            ganss_ionospheric_model: bool,
            ganss_requested_generic_assistance_data_list: GanssRequestedGenericAssistanceDataList,
            i_e_extensions: Option<AdditionalGanssAssistDataRequiredIEExtensions>,
        ) -> Self {
            Self {
                ganss_reference_time,
                ganssreference_location,
                ganss_ionospheric_model,
                ganss_requested_generic_assistance_data_list,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousAdditionalMeasurementInforLCRIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousAdditionalMeasurementInforLCRIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousAdditionalMeasurementInforLCRIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousAdditionalMeasurementInforLCRIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousAdditionalMeasurementInforLCRIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct AdditionalMeasurementInforLCRIEExtensions(
        pub SequenceOf<AnonymousAdditionalMeasurementInforLCRIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AdditionalMeasurementInforLCR {
        #[rasn(identifier = "timingAdvanceLCR-R7")]
        pub timing_advance_lcr_r7: TimingAdvanceLCRR7,
        #[rasn(identifier = "rxTimingDeviationLCR")]
        pub rx_timing_deviation_lcr: RxTimingDeviationLCR,
        #[rasn(identifier = "angleOfArrivalLCR")]
        pub angle_of_arrival_lcr: Option<AngleOfArrivalLCR>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<AdditionalMeasurementInforLCRIEExtensions>,
    }
    impl AdditionalMeasurementInforLCR {
        pub fn new(
            timing_advance_lcr_r7: TimingAdvanceLCRR7,
            rx_timing_deviation_lcr: RxTimingDeviationLCR,
            angle_of_arrival_lcr: Option<AngleOfArrivalLCR>,
            i_e_extensions: Option<AdditionalMeasurementInforLCRIEExtensions>,
        ) -> Self {
            Self {
                timing_advance_lcr_r7,
                rx_timing_deviation_lcr,
                angle_of_arrival_lcr,
                i_e_extensions,
            }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Additional Method Type"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum AdditionalMethodType {
        #[rasn(identifier = "ue-assisted")]
        ue_assisted = 0,
        #[rasn(identifier = "ue-based")]
        ue_based = 1,
        #[rasn(identifier = "ue-based-preferred-but-ue-assisted-allowed")]
        ue_based_preferred_but_ue_assisted_allowed = 2,
        #[rasn(identifier = "ue-assisted-preferred-but-ue-based-allowed")]
        ue_assisted_preferred_but_ue_based_allowed = 3,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(delegate)]
    pub struct AlmanacAndSatelliteHealth(pub ());
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousAlmanacAndSatelliteHealthSIBIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousAlmanacAndSatelliteHealthSIBIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousAlmanacAndSatelliteHealthSIBIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousAlmanacAndSatelliteHealthSIBIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousAlmanacAndSatelliteHealthSIBIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct AlmanacAndSatelliteHealthSIBIEExtensions(
        pub SequenceOf<AnonymousAlmanacAndSatelliteHealthSIBIEExtensions>,
    );
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Almanac and Satellite Health SIB"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AlmanacAndSatelliteHealthSIB {
        #[rasn(identifier = "gpsAlmanacAndSatelliteHealth")]
        pub gps_almanac_and_satellite_health: GPSAlmanacAndSatelliteHealth,
        #[rasn(size("1..=32"), identifier = "satMask")]
        pub sat_mask: BitString,
        #[rasn(size("8"), identifier = "lsbTOW")]
        pub lsb_tow: BitString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<AlmanacAndSatelliteHealthSIBIEExtensions>,
    }
    impl AlmanacAndSatelliteHealthSIB {
        pub fn new(
            gps_almanac_and_satellite_health: GPSAlmanacAndSatelliteHealth,
            sat_mask: BitString,
            lsb_tow: BitString,
            i_e_extensions: Option<AlmanacAndSatelliteHealthSIBIEExtensions>,
        ) -> Self {
            Self {
                gps_almanac_and_satellite_health,
                sat_mask,
                lsb_tow,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousAlmanacAndSatelliteHealthSIBInfoTypeIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousAlmanacAndSatelliteHealthSIBInfoTypeIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousAlmanacAndSatelliteHealthSIBInfoTypeIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousAlmanacAndSatelliteHealthSIBInfoTypeIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousAlmanacAndSatelliteHealthSIBInfoTypeIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct AlmanacAndSatelliteHealthSIBInfoTypeIEExtensions(
        pub SequenceOf<AnonymousAlmanacAndSatelliteHealthSIBInfoTypeIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "AlmanacAndSatelliteHealthSIB-InfoType")]
    #[non_exhaustive]
    pub struct AlmanacAndSatelliteHealthSIBInfoType {
        #[rasn(identifier = "transmissionTOWIndicator")]
        pub transmission_towindicator: TransmissionTOWIndicator,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<AlmanacAndSatelliteHealthSIBInfoTypeIEExtensions>,
    }
    impl AlmanacAndSatelliteHealthSIBInfoType {
        pub fn new(
            transmission_towindicator: TransmissionTOWIndicator,
            i_e_extensions: Option<AlmanacAndSatelliteHealthSIBInfoTypeIEExtensions>,
        ) -> Self {
            Self {
                transmission_towindicator,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousAlmanacSatInfoIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousAlmanacSatInfoIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousAlmanacSatInfoIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousAlmanacSatInfoIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousAlmanacSatInfoIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct AlmanacSatInfoIEExtensions(pub SequenceOf<AnonymousAlmanacSatInfoIEExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AlmanacSatInfo {
        #[rasn(size("2"), identifier = "dataID")]
        pub data_id: BitString,
        #[rasn(value("0..=63"), identifier = "satID")]
        pub sat_id: u8,
        #[rasn(size("16"))]
        pub e: BitString,
        #[rasn(size("8"), identifier = "t-oa")]
        pub t_oa: BitString,
        #[rasn(size("16"), identifier = "deltaI")]
        pub delta_i: BitString,
        #[rasn(size("16"), identifier = "omegaDot")]
        pub omega_dot: BitString,
        #[rasn(size("8"), identifier = "satHealth")]
        pub sat_health: BitString,
        #[rasn(size("24"), identifier = "a-Sqrt")]
        pub a_sqrt: BitString,
        #[rasn(size("24"))]
        pub omega0: BitString,
        #[rasn(size("24"))]
        pub m0: BitString,
        #[rasn(size("24"))]
        pub omega: BitString,
        #[rasn(size("11"))]
        pub af0: BitString,
        #[rasn(size("11"))]
        pub af1: BitString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<AlmanacSatInfoIEExtensions>,
    }
    impl AlmanacSatInfo {
        pub fn new(
            data_id: BitString,
            sat_id: u8,
            e: BitString,
            t_oa: BitString,
            delta_i: BitString,
            omega_dot: BitString,
            sat_health: BitString,
            a_sqrt: BitString,
            omega0: BitString,
            m0: BitString,
            omega: BitString,
            af0: BitString,
            af1: BitString,
            i_e_extensions: Option<AlmanacSatInfoIEExtensions>,
        ) -> Self {
            Self {
                data_id,
                sat_id,
                e,
                t_oa,
                delta_i,
                omega_dot,
                sat_health,
                a_sqrt,
                omega0,
                m0,
                omega,
                af0,
                af1,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=32"))]
    pub struct AlmanacSatInfoList(pub SequenceOf<AlmanacSatInfo>);
    #[doc = "******************************************"]
    #[doc = ""]
    #[doc = " Amount of Reporting"]
    #[doc = ""]
    #[doc = "******************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum AmountOfReporting {
        ra2 = 0,
        ra4 = 1,
        ra8 = 2,
        ra16 = 3,
        ra32 = 4,
        ra64 = 5,
        #[rasn(identifier = "ra-Infinity")]
        ra_Infinity = 6,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousAngleOfArrivalLCRIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousAngleOfArrivalLCRIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousAngleOfArrivalLCRIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousAngleOfArrivalLCRIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousAngleOfArrivalLCRIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct AngleOfArrivalLCRIEExtensions(
        pub SequenceOf<AnonymousAngleOfArrivalLCRIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AngleOfArrivalLCR {
        #[rasn(identifier = "aOA-LCR")]
        pub a_oa_lcr: AOALCR,
        #[rasn(identifier = "aOA-LCR-Accuracy-Class")]
        pub a_oa_lcr_accuracy_class: AOALCRAccuracyClass,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<AngleOfArrivalLCRIEExtensions>,
    }
    impl AngleOfArrivalLCR {
        pub fn new(
            a_oa_lcr: AOALCR,
            a_oa_lcr_accuracy_class: AOALCRAccuracyClass,
            i_e_extensions: Option<AngleOfArrivalLCRIEExtensions>,
        ) -> Self {
            Self {
                a_oa_lcr,
                a_oa_lcr_accuracy_class,
                i_e_extensions,
            }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " GANSS Elements"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"), identifier = "AuxInfoGANSS-ID1")]
    pub struct AuxInfoGANSSID1(pub SequenceOf<AuxInfoGANSSID1Element>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousAuxInfoGANSSID1ElementIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousAuxInfoGANSSID1ElementIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousAuxInfoGANSSID1ElementIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousAuxInfoGANSSID1ElementIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousAuxInfoGANSSID1ElementIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct AuxInfoGANSSID1ElementIeExtensions(
        pub SequenceOf<AnonymousAuxInfoGANSSID1ElementIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "AuxInfoGANSS-ID1-element")]
    #[non_exhaustive]
    pub struct AuxInfoGANSSID1Element {
        #[rasn(value("0..=63"), identifier = "svID")]
        pub sv_id: u8,
        #[rasn(size("8"), identifier = "signalsAvailable")]
        pub signals_available: BitString,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<AuxInfoGANSSID1ElementIeExtensions>,
    }
    impl AuxInfoGANSSID1Element {
        pub fn new(
            sv_id: u8,
            signals_available: BitString,
            ie_extensions: Option<AuxInfoGANSSID1ElementIeExtensions>,
        ) -> Self {
            Self {
                sv_id,
                signals_available,
                ie_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"), identifier = "AuxInfoGANSS-ID3")]
    pub struct AuxInfoGANSSID3(pub SequenceOf<AuxInfoGANSSID3Element>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousAuxInfoGANSSID3ElementIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousAuxInfoGANSSID3ElementIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousAuxInfoGANSSID3ElementIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousAuxInfoGANSSID3ElementIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousAuxInfoGANSSID3ElementIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct AuxInfoGANSSID3ElementIeExtensions(
        pub SequenceOf<AnonymousAuxInfoGANSSID3ElementIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "AuxInfoGANSS-ID3-element")]
    #[non_exhaustive]
    pub struct AuxInfoGANSSID3Element {
        #[rasn(value("0..=63"), identifier = "svID")]
        pub sv_id: u8,
        #[rasn(size("8"), identifier = "signalsAvailable")]
        pub signals_available: BitString,
        #[rasn(value("-7..=13"), identifier = "channelNumber")]
        pub channel_number: i8,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<AuxInfoGANSSID3ElementIeExtensions>,
    }
    impl AuxInfoGANSSID3Element {
        pub fn new(
            sv_id: u8,
            signals_available: BitString,
            channel_number: i8,
            ie_extensions: Option<AuxInfoGANSSID3ElementIeExtensions>,
        ) -> Self {
            Self {
                sv_id,
                signals_available,
                channel_number,
                ie_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct AvailableSignatures(pub FixedBitString<16usize>);
    #[doc = " 0: 40%; 1: 44%; ... 14: 96%; 15: 100%"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct AvailableSubChannelNumbers(pub FixedBitString<12usize>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousAzimuthAndElevationIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousAzimuthAndElevationIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousAzimuthAndElevationIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousAzimuthAndElevationIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousAzimuthAndElevationIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct AzimuthAndElevationIEExtensions(
        pub SequenceOf<AnonymousAzimuthAndElevationIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AzimuthAndElevation {
        #[rasn(value("0..=31"))]
        pub azimuth: u8,
        #[rasn(value("0..=7"))]
        pub elevation: u8,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<AzimuthAndElevationIEExtensions>,
    }
    impl AzimuthAndElevation {
        pub fn new(
            azimuth: u8,
            elevation: u8,
            i_e_extensions: Option<AzimuthAndElevationIEExtensions>,
        ) -> Self {
            Self {
                azimuth,
                elevation,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousAzimuthAndElevationLSBIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousAzimuthAndElevationLSBIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousAzimuthAndElevationLSBIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousAzimuthAndElevationLSBIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousAzimuthAndElevationLSBIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct AzimuthAndElevationLSBIEExtensions(
        pub SequenceOf<AnonymousAzimuthAndElevationLSBIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct AzimuthAndElevationLSB {
        #[rasn(value("0..=15"), identifier = "azimuthLSB")]
        pub azimuth_lsb: u8,
        #[rasn(value("0..=15"), identifier = "elevationLSB")]
        pub elevation_lsb: u8,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<AzimuthAndElevationLSBIEExtensions>,
    }
    impl AzimuthAndElevationLSB {
        pub fn new(
            azimuth_lsb: u8,
            elevation_lsb: u8,
            i_e_extensions: Option<AzimuthAndElevationLSBIEExtensions>,
        ) -> Self {
            Self {
                azimuth_lsb,
                elevation_lsb,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousAnonymousBDSIonosphericGridInformationIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousAnonymousBDSIonosphericGridInformationIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousAnonymousBDSIonosphericGridInformationIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousAnonymousBDSIonosphericGridInformationIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousAnonymousBDSIonosphericGridInformationIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct AnonymousBDSIonosphericGridInformationIeExtensions(
        pub SequenceOf<AnonymousAnonymousBDSIonosphericGridInformationIeExtensions>,
    );
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    #[non_exhaustive]
    pub struct AnonymousBDSIonosphericGridInformation {
        #[rasn(value("1..=320"), identifier = "iGP-number-BDS")]
        pub i_gp_number_bds: u16,
        #[rasn(size("9"), identifier = "vertical-Delay-BDS")]
        pub vertical_delay_bds: BitString,
        #[rasn(size("4"), identifier = "gIVEI-BDS")]
        pub g_ivei_bds: BitString,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<AnonymousBDSIonosphericGridInformationIeExtensions>,
    }
    impl AnonymousBDSIonosphericGridInformation {
        pub fn new(
            i_gp_number_bds: u16,
            vertical_delay_bds: BitString,
            g_ivei_bds: BitString,
            ie_extensions: Option<AnonymousBDSIonosphericGridInformationIeExtensions>,
        ) -> Self {
            Self {
                i_gp_number_bds,
                vertical_delay_bds,
                g_ivei_bds,
                ie_extensions,
            }
        }
    }
    #[doc = " by step of 30"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        delegate,
        size("1..=320"),
        identifier = "BDS-Ionospheric-Grid-Information"
    )]
    pub struct BDSIonosphericGridInformation(
        pub SequenceOf<AnonymousBDSIonosphericGridInformation>,
    );
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousBDSIonosphericGridModelIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousBDSIonosphericGridModelIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousBDSIonosphericGridModelIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousBDSIonosphericGridModelIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousBDSIonosphericGridModelIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct BDSIonosphericGridModelIeExtensions(
        pub SequenceOf<AnonymousBDSIonosphericGridModelIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "BDS-Ionospheric-Grid-Model")]
    #[non_exhaustive]
    pub struct BDSIonosphericGridModel {
        #[rasn(identifier = "bDS-Reference-Time")]
        pub b_ds_reference_time: BDSReferenceTime,
        #[rasn(identifier = "bDS-Ionospheric-Grid-Information")]
        pub b_ds_ionospheric_grid_information: BDSIonosphericGridInformation,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<BDSIonosphericGridModelIeExtensions>,
    }
    impl BDSIonosphericGridModel {
        pub fn new(
            b_ds_reference_time: BDSReferenceTime,
            b_ds_ionospheric_grid_information: BDSIonosphericGridInformation,
            ie_extensions: Option<BDSIonosphericGridModelIeExtensions>,
        ) -> Self {
            Self {
                b_ds_reference_time,
                b_ds_ionospheric_grid_information,
                ie_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "BDS-Ionospheric-Grid-Model-Request")]
    #[non_exhaustive]
    pub enum BDSIonosphericGridModelRequest {
        requested = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "BDS-Reference-Time", value("0..=3570"))]
    pub struct BDSReferenceTime(pub u16);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousBDSClockModelIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousBDSClockModelIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousBDSClockModelIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousBDSClockModelIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousBDSClockModelIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct BDSClockModelIeExtensions(pub SequenceOf<AnonymousBDSClockModelIeExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct BDSClockModel {
        #[rasn(size("17"), identifier = "toc-BDS")]
        pub toc_bds: BitString,
        #[rasn(size("24"), identifier = "a0-BDS")]
        pub a0_bds: BitString,
        #[rasn(size("22"), identifier = "a1-BDS")]
        pub a1_bds: BitString,
        #[rasn(size("11"), identifier = "a2-BDS")]
        pub a2_bds: BitString,
        #[rasn(size("10"), identifier = "tGD1-BDS")]
        pub t_gd1_bds: BitString,
        #[rasn(size("5"), identifier = "aODC-BDS")]
        pub a_odc_bds: BitString,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<BDSClockModelIeExtensions>,
    }
    impl BDSClockModel {
        pub fn new(
            toc_bds: BitString,
            a0_bds: BitString,
            a1_bds: BitString,
            a2_bds: BitString,
            t_gd1_bds: BitString,
            a_odc_bds: BitString,
            ie_extensions: Option<BDSClockModelIeExtensions>,
        ) -> Self {
            Self {
                toc_bds,
                a0_bds,
                a1_bds,
                a2_bds,
                t_gd1_bds,
                a_odc_bds,
                ie_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=32"))]
    pub struct BTMeasurementList(pub SequenceOf<BTMeasurementListElement>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousBTMeasurementListElementIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousBTMeasurementListElementIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousBTMeasurementListElementIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousBTMeasurementListElementIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousBTMeasurementListElementIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct BTMeasurementListElementIEExtensions(
        pub SequenceOf<AnonymousBTMeasurementListElementIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "BTMeasurementList-Element")]
    #[non_exhaustive]
    pub struct BTMeasurementListElement {
        #[rasn(size("6"), identifier = "btADDR")]
        pub bt_addr: OctetString,
        #[rasn(value("-127..=128"), identifier = "btRSSI")]
        pub bt_rssi: Option<i16>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<BTMeasurementListElementIEExtensions>,
    }
    impl BTMeasurementListElement {
        pub fn new(
            bt_addr: OctetString,
            bt_rssi: Option<i16>,
            i_e_extensions: Option<BTMeasurementListElementIEExtensions>,
        ) -> Self {
            Self {
                bt_addr,
                bt_rssi,
                i_e_extensions,
            }
        }
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "INTEGER", value("0..=63"))]
    pub struct AnonymousBadSatList(pub u8);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=16"))]
    pub struct BadSatList(pub SequenceOf<AnonymousBadSatList>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("30000..=115000"))]
    pub struct BaroMeasurement(pub u32);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousBurstModeParametersIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousBurstModeParametersIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousBurstModeParametersIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousBurstModeParametersIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousBurstModeParametersIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct BurstModeParametersIEExtensions(
        pub SequenceOf<AnonymousBurstModeParametersIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct BurstModeParameters {
        #[rasn(value("0..=15"), identifier = "burstStart")]
        pub burst_start: u8,
        #[rasn(value("10..=25"), identifier = "burstLength")]
        pub burst_length: u8,
        #[rasn(value("1..=16"), identifier = "burstFreq")]
        pub burst_freq: u8,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<BurstModeParametersIEExtensions>,
    }
    impl BurstModeParameters {
        pub fn new(
            burst_start: u8,
            burst_length: u8,
            burst_freq: u8,
            i_e_extensions: Option<BurstModeParametersIEExtensions>,
        ) -> Self {
            Self {
                burst_start,
                burst_length,
                burst_freq,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "C-RNTI")]
    pub struct CRNTI(pub FixedBitString<16usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=255"))]
    pub struct CFN(pub u8);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousCNAVclockModelIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousCNAVclockModelIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousCNAVclockModelIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousCNAVclockModelIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousCNAVclockModelIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct CNAVclockModelIeExtensions(pub SequenceOf<AnonymousCNAVclockModelIeExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct CNAVclockModel {
        #[rasn(size("11"), identifier = "cnavToc")]
        pub cnav_toc: BitString,
        #[rasn(size("11"), identifier = "cnavTop")]
        pub cnav_top: BitString,
        #[rasn(size("5"), identifier = "cnavURA0")]
        pub cnav_ura0: BitString,
        #[rasn(size("3"), identifier = "cnavURA1")]
        pub cnav_ura1: BitString,
        #[rasn(size("3"), identifier = "cnavURA2")]
        pub cnav_ura2: BitString,
        #[rasn(size("10"), identifier = "cnavAf2")]
        pub cnav_af2: BitString,
        #[rasn(size("20"), identifier = "cnavAf1")]
        pub cnav_af1: BitString,
        #[rasn(size("26"), identifier = "cnavAf0")]
        pub cnav_af0: BitString,
        #[rasn(size("13"), identifier = "cnavTgd")]
        pub cnav_tgd: BitString,
        #[rasn(size("13"), identifier = "cnavISCl1cp")]
        pub cnav_iscl1cp: Option<BitString>,
        #[rasn(size("13"), identifier = "cnavISCl1cd")]
        pub cnav_iscl1cd: Option<BitString>,
        #[rasn(size("13"), identifier = "cnavISCl1ca")]
        pub cnav_iscl1ca: Option<BitString>,
        #[rasn(size("13"), identifier = "cnavISCl2c")]
        pub cnav_iscl2c: Option<BitString>,
        #[rasn(size("13"), identifier = "cnavISCl5i5")]
        pub cnav_iscl5i5: Option<BitString>,
        #[rasn(size("13"), identifier = "cnavISCl5q5")]
        pub cnav_iscl5q5: Option<BitString>,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<CNAVclockModelIeExtensions>,
    }
    impl CNAVclockModel {
        pub fn new(
            cnav_toc: BitString,
            cnav_top: BitString,
            cnav_ura0: BitString,
            cnav_ura1: BitString,
            cnav_ura2: BitString,
            cnav_af2: BitString,
            cnav_af1: BitString,
            cnav_af0: BitString,
            cnav_tgd: BitString,
            cnav_iscl1cp: Option<BitString>,
            cnav_iscl1cd: Option<BitString>,
            cnav_iscl1ca: Option<BitString>,
            cnav_iscl2c: Option<BitString>,
            cnav_iscl5i5: Option<BitString>,
            cnav_iscl5q5: Option<BitString>,
            ie_extensions: Option<CNAVclockModelIeExtensions>,
        ) -> Self {
            Self {
                cnav_toc,
                cnav_top,
                cnav_ura0,
                cnav_ura1,
                cnav_ura2,
                cnav_af2,
                cnav_af1,
                cnav_af0,
                cnav_tgd,
                cnav_iscl1cp,
                cnav_iscl1cd,
                cnav_iscl1ca,
                cnav_iscl2c,
                cnav_iscl5i5,
                cnav_iscl5q5,
                ie_extensions,
            }
        }
    }
    #[doc = " Unit: dB; as defined in the Cell measured results IE of TS 25.331 [4]"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "CPICH-EcNo", value("0..=49"))]
    pub struct CPICHEcNo(pub u8);
    #[doc = " According to CPICH_Ec/No in TS 25.133 [13]"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "CPICH-RSCP", value("-5..=91"))]
    pub struct CPICHRSCP(pub i8);
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "INTEGER", value("0..=3"))]
    pub struct AnonymousCTFCCtfc2Bit(pub u8);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=1024"))]
    pub struct CTFCCtfc2Bit(pub SequenceOf<AnonymousCTFCCtfc2Bit>);
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "INTEGER", value("0..=15"))]
    pub struct AnonymousCTFCCtfc4Bit(pub u8);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=1024"))]
    pub struct CTFCCtfc4Bit(pub SequenceOf<AnonymousCTFCCtfc4Bit>);
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "INTEGER", value("0..=63"))]
    pub struct AnonymousCTFCCtfc6Bit(pub u8);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=1024"))]
    pub struct CTFCCtfc6Bit(pub SequenceOf<AnonymousCTFCCtfc6Bit>);
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "INTEGER", value("0..=255"))]
    pub struct AnonymousCTFCCtfc8Bit(pub u8);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=1024"))]
    pub struct CTFCCtfc8Bit(pub SequenceOf<AnonymousCTFCCtfc8Bit>);
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "INTEGER", value("0..=4095"))]
    pub struct AnonymousCTFCCtfc12Bit(pub u16);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=1024"))]
    pub struct CTFCCtfc12Bit(pub SequenceOf<AnonymousCTFCCtfc12Bit>);
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "INTEGER", value("0..=65535"))]
    pub struct AnonymousCTFCCtfc16Bit(pub u16);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=1024"))]
    pub struct CTFCCtfc16Bit(pub SequenceOf<AnonymousCTFCCtfc16Bit>);
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "INTEGER", value("0..=16777215"))]
    pub struct AnonymousCTFCCtfc24Bit(pub u32);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=1024"))]
    pub struct CTFCCtfc24Bit(pub SequenceOf<AnonymousCTFCCtfc24Bit>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    #[non_exhaustive]
    pub enum CTFC {
        ctfc2Bit(CTFCCtfc2Bit),
        ctfc4Bit(CTFCCtfc4Bit),
        ctfc6Bit(CTFCCtfc6Bit),
        ctfc8Bit(CTFCCtfc8Bit),
        ctfc12Bit(CTFCCtfc12Bit),
        ctfc16Bit(CTFCCtfc16Bit),
        ctfc24Bit(CTFCCtfc24Bit),
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Cause IE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    #[non_exhaustive]
    pub enum Cause {
        radioNetwork(CauseRadioNetwork),
        transport(CauseTransport),
        protocol(CauseProtocol),
        misc(CauseMisc),
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum CauseMisc {
        #[rasn(identifier = "processing-overload")]
        processing_overload = 0,
        #[rasn(identifier = "hardware-failure")]
        hardware_failure = 1,
        #[rasn(identifier = "o-and-m-intervention")]
        o_and_m_intervention = 2,
        unspecified = 3,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum CauseProtocol {
        #[rasn(identifier = "transfer-syntax-error")]
        transfer_syntax_error = 0,
        #[rasn(identifier = "abstract-syntax-error-reject")]
        abstract_syntax_error_reject = 1,
        #[rasn(identifier = "abstract-syntax-error-ignore-and-notify")]
        abstract_syntax_error_ignore_and_notify = 2,
        #[rasn(identifier = "message-not-compatible-with-receiver-state")]
        message_not_compatible_with_receiver_state = 3,
        #[rasn(identifier = "semantic-error")]
        semantic_error = 4,
        unspecified = 5,
        #[rasn(identifier = "abstract-syntax-error-falsely-constructed-message")]
        abstract_syntax_error_falsely_constructed_message = 6,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum CauseRadioNetwork {
        #[rasn(identifier = "invalid-reference-information")]
        invalid_reference_information = 0,
        #[rasn(identifier = "information-temporarily-not-available")]
        information_temporarily_not_available = 1,
        #[rasn(identifier = "information-provision-not-supported-for-the-object")]
        information_provision_not_supported_for_the_object = 2,
        #[rasn(identifier = "position-calculation-error-invalid-GPS-measured-results")]
        position_calculation_error_invalid_GPS_measured_results = 3,
        #[rasn(
            extension_addition,
            identifier = "position-calculation-error-invalid-CellID-measured-results"
        )]
        position_calculation_error_invalid_CellID_measured_results = 4,
        #[rasn(
            extension_addition,
            identifier = "position-calculation-error-invalid-OTDOA-measured-results"
        )]
        position_calculation_error_invalid_OTDOA_measured_results = 5,
        #[rasn(
            extension_addition,
            identifier = "position-calculation-error-AGPS-positioning-method-not-supported"
        )]
        position_calculation_error_AGPS_positioning_method_not_supported = 6,
        #[rasn(
            extension_addition,
            identifier = "position-calculation-error-CellID-positioning-method-not-supported"
        )]
        position_calculation_error_CellID_positioning_method_not_supported = 7,
        #[rasn(
            extension_addition,
            identifier = "position-calculation-error-OTDOA-positioning-method-not-supported"
        )]
        position_calculation_error_OTDOA_positioning_method_not_supported = 8,
        #[rasn(
            extension_addition,
            identifier = "initial-UE-position-estimate-missing"
        )]
        initial_UE_position_estimate_missing = 9,
        #[rasn(
            extension_addition,
            identifier = "position-caclulation-error-invalid-UTDOA-measured-results"
        )]
        position_caclulation_error_invalid_UTDOA_measured_results = 10,
        #[rasn(
            extension_addition,
            identifier = "position-calculation-error-UTDOA-positioning-method-not-supported"
        )]
        position_calculation_error_UTDOA_positioning_method_not_supported = 11,
        #[rasn(
            extension_addition,
            identifier = "position-calculation-error-UTDOA-not-supported-UTRAN-cell"
        )]
        position_calculation_error_UTDOA_not_supported_UTRAN_cell = 12,
        #[rasn(extension_addition, identifier = "positioning-method-not-supported")]
        positioning_method_not_supported = 13,
        #[rasn(extension_addition, identifier = "loss-of-contact-with-UE")]
        loss_of_contact_with_UE = 14,
        #[rasn(
            extension_addition,
            identifier = "sAS-unable-to-perform-UTDOA-positioning-within-response-time"
        )]
        sAS_unable_to_perform_UTDOA_positioning_within_response_time = 15,
        #[rasn(extension_addition, identifier = "location-measurement-failure")]
        location_measurement_failure = 16,
        #[rasn(
            extension_addition,
            identifier = "ue-positioning-error-Not-enough-OTDOA-cells"
        )]
        ue_positioning_error_Not_enough_OTDOA_cells = 17,
        #[rasn(
            extension_addition,
            identifier = "ue-positioning-error-Not-enough-GPS-Satellites"
        )]
        ue_positioning_error_Not_enough_GPS_Satellites = 18,
        #[rasn(
            extension_addition,
            identifier = "ue-positioning-error-Reference-Cell-not-serving-cell"
        )]
        ue_positioning_error_Reference_Cell_not_serving_cell = 19,
        #[rasn(
            extension_addition,
            identifier = "ue-positioning-error-Not-Accomplished-GPS-Timing-of-Cell-Frames"
        )]
        ue_positioning_error_Not_Accomplished_GPS_Timing_of_Cell_Frames = 20,
        #[rasn(
            extension_addition,
            identifier = "ue-positioning-error-Undefined-Error"
        )]
        ue_positioning_error_Undefined_Error = 21,
        #[rasn(
            extension_addition,
            identifier = "position-calculation-error-invalid-Galileo-measured-results"
        )]
        position_calculation_error_invalid_Galileo_measured_results = 22,
        #[rasn(
            extension_addition,
            identifier = "position-calculation-error-AGalileo-positioning-method-not-supported"
        )]
        position_calculation_error_AGalileo_positioning_method_not_supported = 23,
        #[rasn(
            extension_addition,
            identifier = "ue-positioning-error-Not-enough-Galileo-Satellites"
        )]
        ue_positioning_error_Not_enough_Galileo_Satellites = 24,
        #[rasn(
            extension_addition,
            identifier = "ue-positioning-error-Not-Accomplished-Galileo-Timing-of-Cell-Frames"
        )]
        ue_positioning_error_Not_Accomplished_Galileo_Timing_of_Cell_Frames = 25,
        #[rasn(
            extension_addition,
            identifier = "ue-positioning-error-Assistance-Data-missing"
        )]
        ue_positioning_error_Assistance_Data_missing = 26,
        #[rasn(
            extension_addition,
            identifier = "position-calculation-error-invalid-GLONASS-measured-results"
        )]
        position_calculation_error_invalid_GLONASS_measured_results = 27,
        #[rasn(
            extension_addition,
            identifier = "position-calculation-error-invalid-GANSS-measured-results"
        )]
        position_calculation_error_invalid_GANSS_measured_results = 28,
        #[rasn(
            extension_addition,
            identifier = "position-calculation-error-AGANSS-positioning-method-not-supported"
        )]
        position_calculation_error_AGANSS_positioning_method_not_supported = 29,
        #[rasn(
            extension_addition,
            identifier = "ue-positioning-error-Not-enough-GANSS-Satellites"
        )]
        ue_positioning_error_Not_enough_GANSS_Satellites = 30,
        #[rasn(
            extension_addition,
            identifier = "ue-positioning-error-Not-Accomplished-GANSS-Timing-of-Cell-Frames"
        )]
        ue_positioning_error_Not_Accomplished_GANSS_Timing_of_Cell_Frames = 31,
        #[rasn(
            extension_addition,
            identifier = "position-calculation-error-invalid-BDS-measured-results"
        )]
        position_calculation_error_invalid_BDS_measured_results = 32,
        #[rasn(
            extension_addition,
            identifier = "ue-Positioning-Error-Not-enough-BDS-Satellites"
        )]
        ue_Positioning_Error_Not_enough_BDS_Satellites = 33,
        #[rasn(
            extension_addition,
            identifier = "position-calculation-error-A-BDS-positioning-method-not-supported"
        )]
        position_calculation_error_A_BDS_positioning_method_not_supported = 34,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum CauseTransport {
        #[rasn(identifier = "transport-resource-unavailable")]
        transport_resource_unavailable = 0,
        unspecified = 1,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousCellTimingIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousCellTimingIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousCellTimingIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousCellTimingIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousCellTimingIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct CellTimingIEExtensions(pub SequenceOf<AnonymousCellTimingIEExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "Cell-Timing")]
    #[non_exhaustive]
    pub struct CellTiming {
        #[rasn(value("0..=4095"))]
        pub sfn: u16,
        #[rasn(identifier = "uC-ID")]
        pub u_c_id: UCID,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<CellTimingIEExtensions>,
    }
    impl CellTiming {
        pub fn new(sfn: u16, u_c_id: UCID, i_e_extensions: Option<CellTimingIEExtensions>) -> Self {
            Self {
                sfn,
                u_c_id,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousCellIDPositioningIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousCellIDPositioningIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousCellIDPositioningIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousCellIDPositioningIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousCellIDPositioningIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct CellIDPositioningIEExtensions(
        pub SequenceOf<AnonymousCellIDPositioningIEExtensions>,
    );
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Cell-ID Positioning (Position Activation Request Message)"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct CellIDPositioning {
        #[rasn(identifier = "requestedCellIDMeasurements")]
        pub requested_cell_idmeasurements: RequestedCellIDMeasurements,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<CellIDPositioningIEExtensions>,
    }
    impl CellIDPositioning {
        pub fn new(
            requested_cell_idmeasurements: RequestedCellIDMeasurements,
            i_e_extensions: Option<CellIDPositioningIEExtensions>,
        ) -> Self {
            Self {
                requested_cell_idmeasurements,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousCellIdIRATMeasuredResultsInfoListIEExtenstionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousCellIdIRATMeasuredResultsInfoListIEExtenstions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousCellIdIRATMeasuredResultsInfoListIEExtenstionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousCellIdIRATMeasuredResultsInfoListIEExtenstions {
        pub fn new(
            id: u16,
            criticality: AnonymousCellIdIRATMeasuredResultsInfoListIEExtenstionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct CellIdIRATMeasuredResultsInfoListIEExtenstions(
        pub SequenceOf<AnonymousCellIdIRATMeasuredResultsInfoListIEExtenstions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "CellId-IRATMeasuredResultsInfoList")]
    #[non_exhaustive]
    pub struct CellIdIRATMeasuredResultsInfoList {
        #[rasn(identifier = "gERAN-MeasuredResultsInfoList")]
        pub g_eran_measured_results_info_list: Option<GERANMeasuredResultsInfoList>,
        #[rasn(identifier = "iE-Extenstions")]
        pub i_e_extenstions: Option<CellIdIRATMeasuredResultsInfoListIEExtenstions>,
    }
    impl CellIdIRATMeasuredResultsInfoList {
        pub fn new(
            g_eran_measured_results_info_list: Option<GERANMeasuredResultsInfoList>,
            i_e_extenstions: Option<CellIdIRATMeasuredResultsInfoListIEExtenstions>,
        ) -> Self {
            Self {
                g_eran_measured_results_info_list,
                i_e_extenstions,
            }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Cell Id IRAT Measured Results Sets"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        delegate,
        size("1..=16"),
        identifier = "CellId-IRATMeasuredResultsSets"
    )]
    pub struct CellIdIRATMeasuredResultsSets(pub SequenceOf<CellIdIRATMeasuredResultsInfoList>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousCellIdMeasuredResultsInfoIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousCellIdMeasuredResultsInfoIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousCellIdMeasuredResultsInfoIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousCellIdMeasuredResultsInfoIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousCellIdMeasuredResultsInfoIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct CellIdMeasuredResultsInfoIEExtensions(
        pub SequenceOf<AnonymousCellIdMeasuredResultsInfoIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "CellId-MeasuredResultsInfo")]
    #[non_exhaustive]
    pub struct CellIdMeasuredResultsInfo {
        #[rasn(identifier = "uC-ID")]
        pub u_c_id: UCID,
        #[rasn(identifier = "uTRANAccessPointPositionAltitude")]
        pub u_tranaccess_point_position_altitude: UTRANAccessPointPositionAltitude,
        #[rasn(identifier = "ue-PositionEstimate")]
        pub ue_position_estimate: Option<UEPositionEstimate>,
        #[rasn(identifier = "roundTripTimeInfo")]
        pub round_trip_time_info: Option<RoundTripTimeInfo>,
        #[rasn(identifier = "rxTimingDeviationInfo")]
        pub rx_timing_deviation_info: Option<RxTimingDeviationInfo>,
        #[rasn(identifier = "rxTimingDeviationLCRInfo")]
        pub rx_timing_deviation_lcrinfo: Option<RxTimingDeviationLCRInfo>,
        pub pathloss: Option<Pathloss>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<CellIdMeasuredResultsInfoIEExtensions>,
    }
    impl CellIdMeasuredResultsInfo {
        pub fn new(
            u_c_id: UCID,
            u_tranaccess_point_position_altitude: UTRANAccessPointPositionAltitude,
            ue_position_estimate: Option<UEPositionEstimate>,
            round_trip_time_info: Option<RoundTripTimeInfo>,
            rx_timing_deviation_info: Option<RxTimingDeviationInfo>,
            rx_timing_deviation_lcrinfo: Option<RxTimingDeviationLCRInfo>,
            pathloss: Option<Pathloss>,
            i_e_extensions: Option<CellIdMeasuredResultsInfoIEExtensions>,
        ) -> Self {
            Self {
                u_c_id,
                u_tranaccess_point_position_altitude,
                ue_position_estimate,
                round_trip_time_info,
                rx_timing_deviation_info,
                rx_timing_deviation_lcrinfo,
                pathloss,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        delegate,
        size("1..=32"),
        identifier = "CellId-MeasuredResultsInfoList"
    )]
    pub struct CellIdMeasuredResultsInfoList(pub SequenceOf<CellIdMeasuredResultsInfo>);
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Cell Id Measured Results Sets"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=16"), identifier = "CellId-MeasuredResultsSets")]
    pub struct CellIdMeasuredResultsSets(pub SequenceOf<CellIdMeasuredResultsInfoList>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=127", extensible))]
    pub struct CellParameterID(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=38399"))]
    pub struct ChipOffset(pub u16);
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Client Type"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum ClientType {
        #[rasn(identifier = "emergency-services")]
        emergency_services = 0,
        #[rasn(identifier = "value-added-services")]
        value_added_services = 1,
        #[rasn(identifier = "plmn-operator-services")]
        plmn_operator_services = 2,
        #[rasn(identifier = "lawful-intercept-services")]
        lawful_intercept_services = 3,
        #[rasn(identifier = "plmn-operator-broadcast-services")]
        plmn_operator_broadcast_services = 4,
        #[rasn(identifier = "plmn-operator-oam")]
        plmn_operator_oam = 5,
        #[rasn(identifier = "plmn-operator-anonymous-statistics")]
        plmn_operator_anonymous_statistics = 6,
        #[rasn(identifier = "plmn-operator-target-ms-service-support")]
        plmn_operator_target_ms_service_support = 7,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum CodePhaseSearchWindow {
        w1023 = 0,
        w1 = 1,
        w2 = 2,
        w3 = 3,
        w4 = 4,
        w6 = 5,
        w8 = 6,
        w12 = 7,
        w16 = 8,
        w24 = 9,
        w32 = 10,
        w48 = 11,
        w64 = 12,
        w96 = 13,
        w128 = 14,
        w192 = 15,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(delegate)]
    pub struct CompleteAlmanacProvided(pub bool);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousCompressedModeAssistanceDataIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousCompressedModeAssistanceDataIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousCompressedModeAssistanceDataIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousCompressedModeAssistanceDataIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousCompressedModeAssistanceDataIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct CompressedModeAssistanceDataIEExtensions(
        pub SequenceOf<AnonymousCompressedModeAssistanceDataIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "Compressed-Mode-Assistance-Data")]
    #[non_exhaustive]
    pub struct CompressedModeAssistanceData {
        #[rasn(identifier = "dl-information")]
        pub dl_information: DLInformationFDD,
        #[rasn(identifier = "ul-information")]
        pub ul_information: ULInformationFDD,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<CompressedModeAssistanceDataIEExtensions>,
    }
    impl CompressedModeAssistanceData {
        pub fn new(
            dl_information: DLInformationFDD,
            ul_information: ULInformationFDD,
            i_e_extensions: Option<CompressedModeAssistanceDataIEExtensions>,
        ) -> Self {
            Self {
                dl_information,
                ul_information,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=100"))]
    pub struct Confidence(pub u8);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousCriticalityDiagnosticsIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousCriticalityDiagnosticsIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousCriticalityDiagnosticsIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousCriticalityDiagnosticsIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousCriticalityDiagnosticsIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct CriticalityDiagnosticsIEExtensions(
        pub SequenceOf<AnonymousCriticalityDiagnosticsIEExtensions>,
    );
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " CriticalityDiagnostics"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct CriticalityDiagnostics {
        #[rasn(identifier = "procedureCode")]
        pub procedure_code: Option<ProcedureCode>,
        #[rasn(identifier = "triggeringMessage")]
        pub triggering_message: Option<TriggeringMessage>,
        #[rasn(identifier = "procedureCriticality")]
        pub procedure_criticality: Option<Criticality>,
        #[rasn(identifier = "transactionID")]
        pub transaction_id: Option<TransactionID>,
        #[rasn(identifier = "iEsCriticalityDiagnostics")]
        pub i_es_criticality_diagnostics: Option<CriticalityDiagnosticsIEList>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<CriticalityDiagnosticsIEExtensions>,
    }
    impl CriticalityDiagnostics {
        pub fn new(
            procedure_code: Option<ProcedureCode>,
            triggering_message: Option<TriggeringMessage>,
            procedure_criticality: Option<Criticality>,
            transaction_id: Option<TransactionID>,
            i_es_criticality_diagnostics: Option<CriticalityDiagnosticsIEList>,
            i_e_extensions: Option<CriticalityDiagnosticsIEExtensions>,
        ) -> Self {
            Self {
                procedure_code,
                triggering_message,
                procedure_criticality,
                transaction_id,
                i_es_criticality_diagnostics,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousAnonymousCriticalityDiagnosticsIEListIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousAnonymousCriticalityDiagnosticsIEListIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousAnonymousCriticalityDiagnosticsIEListIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousAnonymousCriticalityDiagnosticsIEListIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousAnonymousCriticalityDiagnosticsIEListIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct AnonymousCriticalityDiagnosticsIEListIEExtensions(
        pub SequenceOf<AnonymousAnonymousCriticalityDiagnosticsIEListIEExtensions>,
    );
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    #[non_exhaustive]
    pub struct AnonymousCriticalityDiagnosticsIEList {
        #[rasn(identifier = "iECriticality")]
        pub i_ecriticality: Criticality,
        #[rasn(identifier = "iE-ID")]
        pub i_e_id: ProtocolIEID,
        #[rasn(identifier = "repetitionNumber")]
        pub repetition_number: Option<CriticalityDiagnosticsRepetition>,
        #[rasn(identifier = "messageStructure")]
        pub message_structure: Option<MessageStructure>,
        #[rasn(identifier = "typeOfError")]
        pub type_of_error: TypeOfError,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<AnonymousCriticalityDiagnosticsIEListIEExtensions>,
    }
    impl AnonymousCriticalityDiagnosticsIEList {
        pub fn new(
            i_ecriticality: Criticality,
            i_e_id: ProtocolIEID,
            repetition_number: Option<CriticalityDiagnosticsRepetition>,
            message_structure: Option<MessageStructure>,
            type_of_error: TypeOfError,
            i_e_extensions: Option<AnonymousCriticalityDiagnosticsIEListIEExtensions>,
        ) -> Self {
            Self {
                i_ecriticality,
                i_e_id,
                repetition_number,
                message_structure,
                type_of_error,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        delegate,
        size("1..=256"),
        identifier = "CriticalityDiagnostics-IE-List"
    )]
    pub struct CriticalityDiagnosticsIEList(pub SequenceOf<AnonymousCriticalityDiagnosticsIEList>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=255"))]
    pub struct CriticalityDiagnosticsRepetition(pub u8);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousDBDSCorrectionInformationIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousDBDSCorrectionInformationIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousDBDSCorrectionInformationIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousDBDSCorrectionInformationIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousDBDSCorrectionInformationIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct DBDSCorrectionInformationIeExtensions(
        pub SequenceOf<AnonymousDBDSCorrectionInformationIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "DBDS-Correction-Information")]
    #[non_exhaustive]
    pub struct DBDSCorrectionInformation {
        #[rasn(identifier = "bDS-Reference-Time")]
        pub b_ds_reference_time: BDSReferenceTime,
        #[rasn(identifier = "dBDS-Information")]
        pub d_bds_information: DBDSInformation,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<DBDSCorrectionInformationIeExtensions>,
    }
    impl DBDSCorrectionInformation {
        pub fn new(
            b_ds_reference_time: BDSReferenceTime,
            d_bds_information: DBDSInformation,
            ie_extensions: Option<DBDSCorrectionInformationIeExtensions>,
        ) -> Self {
            Self {
                b_ds_reference_time,
                d_bds_information,
                ie_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousDBDSCorrectionsIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousDBDSCorrectionsIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousDBDSCorrectionsIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousDBDSCorrectionsIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousDBDSCorrectionsIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct DBDSCorrectionsIEExtensions(pub SequenceOf<AnonymousDBDSCorrectionsIEExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "DBDS-Corrections")]
    #[non_exhaustive]
    pub struct DBDSCorrections {
        #[rasn(identifier = "transmissionGanssTimeIndicator")]
        pub transmission_ganss_time_indicator: Option<TransmissionGanssTimeIndicator>,
        #[rasn(size("8"), identifier = "dGANSS-Signal")]
        pub d_ganss_signal: BitString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<DBDSCorrectionsIEExtensions>,
    }
    impl DBDSCorrections {
        pub fn new(
            transmission_ganss_time_indicator: Option<TransmissionGanssTimeIndicator>,
            d_ganss_signal: BitString,
            i_e_extensions: Option<DBDSCorrectionsIEExtensions>,
        ) -> Self {
            Self {
                transmission_ganss_time_indicator,
                d_ganss_signal,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousAnonymousDBDSInformationIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousAnonymousDBDSInformationIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousAnonymousDBDSInformationIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousAnonymousDBDSInformationIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousAnonymousDBDSInformationIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct AnonymousDBDSInformationIeExtensions(
        pub SequenceOf<AnonymousAnonymousDBDSInformationIeExtensions>,
    );
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    #[non_exhaustive]
    pub struct AnonymousDBDSInformation {
        #[rasn(identifier = "dBDS-Signal-ID")]
        pub d_bds_signal_id: Option<GANSSID>,
        #[rasn(identifier = "dGANSS-Signal-Information")]
        pub d_ganss_signal_information: DGANSSSignalInformation,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<AnonymousDBDSInformationIeExtensions>,
    }
    impl AnonymousDBDSInformation {
        pub fn new(
            d_bds_signal_id: Option<GANSSID>,
            d_ganss_signal_information: DGANSSSignalInformation,
            ie_extensions: Option<AnonymousDBDSInformationIeExtensions>,
        ) -> Self {
            Self {
                d_bds_signal_id,
                d_ganss_signal_information,
                ie_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=8"), identifier = "DBDS-Information")]
    pub struct DBDSInformation(pub SequenceOf<AnonymousDBDSInformation>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousDBDSCorrectionIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousDBDSCorrectionIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousDBDSCorrectionIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousDBDSCorrectionIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousDBDSCorrectionIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct DBDSCorrectionIEExtensions(pub SequenceOf<AnonymousDBDSCorrectionIEExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct DBDSCorrection {
        #[rasn(size("8"), identifier = "dGANSSSignalBDS")]
        pub d_gansssignal_bds: BitString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<DBDSCorrectionIEExtensions>,
    }
    impl DBDSCorrection {
        pub fn new(
            d_gansssignal_bds: BitString,
            i_e_extensions: Option<DBDSCorrectionIEExtensions>,
        ) -> Self {
            Self {
                d_gansssignal_bds,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousDCHInformationIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousDCHInformationIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousDCHInformationIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousDCHInformationIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousDCHInformationIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct DCHInformationIEExtensions(pub SequenceOf<AnonymousDCHInformationIEExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "DCH-Information")]
    #[non_exhaustive]
    pub struct DCHInformation {
        #[rasn(identifier = "tFCS")]
        pub t_fcs: TFCS,
        #[rasn(identifier = "trChInfo")]
        pub tr_ch_info: TrChInfoList,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<DCHInformationIEExtensions>,
    }
    impl DCHInformation {
        pub fn new(
            t_fcs: TFCS,
            tr_ch_info: TrChInfoList,
            i_e_extensions: Option<DCHInformationIEExtensions>,
        ) -> Self {
            Self {
                t_fcs,
                tr_ch_info,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousDGANSSCorrectionsIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousDGANSSCorrectionsIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousDGANSSCorrectionsIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousDGANSSCorrectionsIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousDGANSSCorrectionsIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct DGANSSCorrectionsIeExtensions(
        pub SequenceOf<AnonymousDGANSSCorrectionsIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "DGANSS-Corrections")]
    #[non_exhaustive]
    pub struct DGANSSCorrections {
        #[rasn(value("0..=119"), identifier = "dGANSS-ReferenceTime")]
        pub d_ganss_reference_time: u8,
        #[rasn(identifier = "dGANSS-Information")]
        pub d_ganss_information: DGANSSInformation,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<DGANSSCorrectionsIeExtensions>,
    }
    impl DGANSSCorrections {
        pub fn new(
            d_ganss_reference_time: u8,
            d_ganss_information: DGANSSInformation,
            ie_extensions: Option<DGANSSCorrectionsIeExtensions>,
        ) -> Self {
            Self {
                d_ganss_reference_time,
                d_ganss_information,
                ie_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=8"), identifier = "DGANSS-Information")]
    pub struct DGANSSInformation(pub SequenceOf<DGANSSInformationItem>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousDGANSSInformationItemIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousDGANSSInformationItemIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousDGANSSInformationItemIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousDGANSSInformationItemIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousDGANSSInformationItemIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct DGANSSInformationItemIeExtensions(
        pub SequenceOf<AnonymousDGANSSInformationItemIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "DGANSS-InformationItem")]
    #[non_exhaustive]
    pub struct DGANSSInformationItem {
        #[rasn(identifier = "gANSS-SignalId")]
        pub g_anss_signal_id: Option<GANSSSignalID>,
        #[rasn(identifier = "gANSS-StatusHealth")]
        pub g_anss_status_health: GANSSStatusHealth,
        #[rasn(identifier = "dGANSS-SignalInformation")]
        pub d_ganss_signal_information: Option<DGANSSSignalInformation>,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<DGANSSInformationItemIeExtensions>,
    }
    impl DGANSSInformationItem {
        pub fn new(
            g_anss_signal_id: Option<GANSSSignalID>,
            g_anss_status_health: GANSSStatusHealth,
            d_ganss_signal_information: Option<DGANSSSignalInformation>,
            ie_extensions: Option<DGANSSInformationItemIeExtensions>,
        ) -> Self {
            Self {
                g_anss_signal_id,
                g_anss_status_health,
                d_ganss_signal_information,
                ie_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "DGANSS-Sig-Id-Req")]
    pub struct DGANSSSigIdReq(pub FixedBitString<8usize>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousAnonymousDGANSSSignalInformationIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousAnonymousDGANSSSignalInformationIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousAnonymousDGANSSSignalInformationIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousAnonymousDGANSSSignalInformationIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousAnonymousDGANSSSignalInformationIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct AnonymousDGANSSSignalInformationIeExtensions(
        pub SequenceOf<AnonymousAnonymousDGANSSSignalInformationIeExtensions>,
    );
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    #[non_exhaustive]
    pub struct AnonymousDGANSSSignalInformation {
        #[rasn(value("0..=63"), identifier = "sat-ID-BDS")]
        pub sat_id_bds: u8,
        #[rasn(value("0..=15"), identifier = "uDREI-BDS")]
        pub u_drei_bds: u8,
        #[rasn(value("0..=15"), identifier = "rURAI-BDS")]
        pub r_urai_bds: u8,
        #[rasn(size("13"), identifier = "delta-t-BDS")]
        pub delta_t_bds: BitString,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<AnonymousDGANSSSignalInformationIeExtensions>,
    }
    impl AnonymousDGANSSSignalInformation {
        pub fn new(
            sat_id_bds: u8,
            u_drei_bds: u8,
            r_urai_bds: u8,
            delta_t_bds: BitString,
            ie_extensions: Option<AnonymousDGANSSSignalInformationIeExtensions>,
        ) -> Self {
            Self {
                sat_id_bds,
                u_drei_bds,
                r_urai_bds,
                delta_t_bds,
                ie_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"), identifier = "DGANSS-SignalInformation")]
    pub struct DGANSSSignalInformation(pub SequenceOf<DGANSSSignalInformationItem>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousDGANSSSignalInformationItemIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousDGANSSSignalInformationItemIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousDGANSSSignalInformationItemIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousDGANSSSignalInformationItemIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousDGANSSSignalInformationItemIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct DGANSSSignalInformationItemIeExtensions(
        pub SequenceOf<AnonymousDGANSSSignalInformationItemIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "DGANSS-SignalInformationItem")]
    #[non_exhaustive]
    pub struct DGANSSSignalInformationItem {
        #[rasn(value("0..=63"), identifier = "satId")]
        pub sat_id: u8,
        #[rasn(size("10"), identifier = "gANSS-iod")]
        pub g_anss_iod: BitString,
        pub udre: UDRE,
        #[rasn(value("-2047..=2047"), identifier = "ganss-prc")]
        pub ganss_prc: i16,
        #[rasn(value("-127..=127"), identifier = "ganss-rrc")]
        pub ganss_rrc: i8,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<DGANSSSignalInformationItemIeExtensions>,
    }
    impl DGANSSSignalInformationItem {
        pub fn new(
            sat_id: u8,
            g_anss_iod: BitString,
            udre: UDRE,
            ganss_prc: i16,
            ganss_rrc: i8,
            ie_extensions: Option<DGANSSSignalInformationItemIeExtensions>,
        ) -> Self {
            Self {
                sat_id,
                g_anss_iod,
                udre,
                ganss_prc,
                ganss_rrc,
                ie_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousDGNSSValidityPeriodIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousDGNSSValidityPeriodIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousDGNSSValidityPeriodIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousDGNSSValidityPeriodIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousDGNSSValidityPeriodIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct DGNSSValidityPeriodIEExtensions(
        pub SequenceOf<AnonymousDGNSSValidityPeriodIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "DGNSS-ValidityPeriod")]
    #[non_exhaustive]
    pub struct DGNSSValidityPeriod {
        #[rasn(identifier = "udreGrowthRate")]
        pub udre_growth_rate: UDREGrowthRate,
        #[rasn(identifier = "udreValidityTime")]
        pub udre_validity_time: UDREValidityTime,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<DGNSSValidityPeriodIEExtensions>,
    }
    impl DGNSSValidityPeriod {
        pub fn new(
            udre_growth_rate: UDREGrowthRate,
            udre_validity_time: UDREValidityTime,
            i_e_extensions: Option<DGNSSValidityPeriodIEExtensions>,
        ) -> Self {
            Self {
                udre_growth_rate,
                udre_validity_time,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousDGPSCorrectionSatInfoIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousDGPSCorrectionSatInfoIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousDGPSCorrectionSatInfoIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousDGPSCorrectionSatInfoIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousDGPSCorrectionSatInfoIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct DGPSCorrectionSatInfoIEExtensions(
        pub SequenceOf<AnonymousDGPSCorrectionSatInfoIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "DGPS-CorrectionSatInfo")]
    #[non_exhaustive]
    pub struct DGPSCorrectionSatInfo {
        #[rasn(value("0..=63"), identifier = "satID")]
        pub sat_id: u8,
        #[rasn(value("0..=255"))]
        pub iode: u8,
        pub udre: UDRE,
        pub prc: PRC,
        pub rrc: RRC,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<DGPSCorrectionSatInfoIEExtensions>,
    }
    impl DGPSCorrectionSatInfo {
        pub fn new(
            sat_id: u8,
            iode: u8,
            udre: UDRE,
            prc: PRC,
            rrc: RRC,
            i_e_extensions: Option<DGPSCorrectionSatInfoIEExtensions>,
        ) -> Self {
            Self {
                sat_id,
                iode,
                udre,
                prc,
                rrc,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=16"), identifier = "DGPS-CorrectionSatInfoList")]
    pub struct DGPSCorrectionSatInfoList(pub SequenceOf<DGPSCorrectionSatInfo>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousDGPSCorrectionsIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousDGPSCorrectionsIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousDGPSCorrectionsIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousDGPSCorrectionsIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousDGPSCorrectionsIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct DGPSCorrectionsIEExtensions(pub SequenceOf<AnonymousDGPSCorrectionsIEExtensions>);
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " DGPSCorrections"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct DGPSCorrections {
        #[rasn(value("0..=604799"), identifier = "gps-TOW-sec")]
        pub gps_tow_sec: u32,
        #[rasn(identifier = "statusHealth")]
        pub status_health: DiffCorrectionStatus,
        #[rasn(identifier = "dgps-CorrectionSatInfoList")]
        pub dgps_correction_sat_info_list: Option<DGPSCorrectionSatInfoList>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<DGPSCorrectionsIEExtensions>,
    }
    impl DGPSCorrections {
        pub fn new(
            gps_tow_sec: u32,
            status_health: DiffCorrectionStatus,
            dgps_correction_sat_info_list: Option<DGPSCorrectionSatInfoList>,
            i_e_extensions: Option<DGPSCorrectionsIEExtensions>,
        ) -> Self {
            Self {
                gps_tow_sec,
                status_health,
                dgps_correction_sat_info_list,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousDLInformationFDDIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousDLInformationFDDIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousDLInformationFDDIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousDLInformationFDDIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousDLInformationFDDIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct DLInformationFDDIEExtensions(pub SequenceOf<AnonymousDLInformationFDDIEExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "DL-InformationFDD")]
    #[non_exhaustive]
    pub struct DLInformationFDD {
        #[rasn(identifier = "primaryScramblingCode")]
        pub primary_scrambling_code: PrimaryScramblingCode,
        #[rasn(identifier = "chipOffset")]
        pub chip_offset: ChipOffset,
        #[rasn(identifier = "frameOffset")]
        pub frame_offset: FrameOffset,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<DLInformationFDDIEExtensions>,
    }
    impl DLInformationFDD {
        pub fn new(
            primary_scrambling_code: PrimaryScramblingCode,
            chip_offset: ChipOffset,
            frame_offset: FrameOffset,
            i_e_extensions: Option<DLInformationFDDIEExtensions>,
        ) -> Self {
            Self {
                primary_scrambling_code,
                chip_offset,
                frame_offset,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousDeltaUT1IeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousDeltaUT1IeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousDeltaUT1IeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousDeltaUT1IeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousDeltaUT1IeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct DeltaUT1IeExtensions(pub SequenceOf<AnonymousDeltaUT1IeExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct DeltaUT1 {
        #[rasn(size("11"))]
        pub b1: BitString,
        #[rasn(size("10"))]
        pub b2: BitString,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<DeltaUT1IeExtensions>,
    }
    impl DeltaUT1 {
        pub fn new(
            b1: BitString,
            b2: BitString,
            ie_extensions: Option<DeltaUT1IeExtensions>,
        ) -> Self {
            Self {
                b1,
                b2,
                ie_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousDganssCorrectionsReqIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousDganssCorrectionsReqIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousDganssCorrectionsReqIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousDganssCorrectionsReqIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousDganssCorrectionsReqIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct DganssCorrectionsReqIEExtensions(
        pub SequenceOf<AnonymousDganssCorrectionsReqIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct DganssCorrectionsReq {
        #[rasn(identifier = "transmissionGanssTimeIndicator")]
        pub transmission_ganss_time_indicator: Option<TransmissionGanssTimeIndicator>,
        #[rasn(identifier = "dganss-sig-id-req")]
        pub dganss_sig_id_req: DGANSSSigIdReq,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<DganssCorrectionsReqIEExtensions>,
    }
    impl DganssCorrectionsReq {
        pub fn new(
            transmission_ganss_time_indicator: Option<TransmissionGanssTimeIndicator>,
            dganss_sig_id_req: DGANSSSigIdReq,
            i_e_extensions: Option<DganssCorrectionsReqIEExtensions>,
        ) -> Self {
            Self {
                transmission_ganss_time_indicator,
                dganss_sig_id_req,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(delegate)]
    pub struct DgpsCorrections(pub ());
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum DiffCorrectionStatus {
        #[rasn(identifier = "udre-1-0")]
        udre_1_0 = 0,
        #[rasn(identifier = "udre-0-75")]
        udre_0_75 = 1,
        #[rasn(identifier = "udre-0-5")]
        udre_0_5 = 2,
        #[rasn(identifier = "udre-0-3")]
        udre_0_3 = 3,
        #[rasn(identifier = "udre-0-2")]
        udre_0_2 = 4,
        #[rasn(identifier = "udre-0-1")]
        udre_0_1 = 5,
        noData = 6,
        invalidData = 7,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum DopplerUncertainty {
        #[rasn(identifier = "hz12-5")]
        hz12_5 = 0,
        hz25 = 1,
        hz50 = 2,
        hz100 = 3,
        hz200 = 4,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum DopplerUncertaintyExtension {
        hz300 = 0,
        hz400 = 1,
        hz500 = 2,
        hz600 = 3,
        noInformation = 4,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "E-DCH-TFCS-Index", value("1..=4", extensible))]
    pub struct EDCHTFCSIndex(pub Integer);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "E-DPCCH-PO", value("0..=8"))]
    pub struct EDPCCHPO(pub u8);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousEDPCHInformationIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousEDPCHInformationIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousEDPCHInformationIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousEDPCHInformationIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousEDPCHInformationIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct EDPCHInformationIEExtensions(pub SequenceOf<AnonymousEDPCHInformationIEExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "E-DPCH-Information")]
    #[non_exhaustive]
    pub struct EDPCHInformation {
        #[rasn(identifier = "maxSet-E-DPDCHs")]
        pub max_set_e_dpdchs: MaxSetEDPDCHs,
        #[rasn(identifier = "ul-PunctureLimit")]
        pub ul_puncture_limit: PuncturingLimit,
        #[rasn(identifier = "e-TFCS-Information")]
        pub e_tfcs_information: ETFCSInformation,
        #[rasn(identifier = "e-TTI")]
        pub e_tti: ETTI,
        #[rasn(identifier = "e-DPCCH-PO")]
        pub e_dpcch_po: Option<EDPCCHPO>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<EDPCHInformationIEExtensions>,
    }
    impl EDPCHInformation {
        pub fn new(
            max_set_e_dpdchs: MaxSetEDPDCHs,
            ul_puncture_limit: PuncturingLimit,
            e_tfcs_information: ETFCSInformation,
            e_tti: ETTI,
            e_dpcch_po: Option<EDPCCHPO>,
            i_e_extensions: Option<EDPCHInformationIEExtensions>,
        ) -> Self {
            Self {
                max_set_e_dpdchs,
                ul_puncture_limit,
                e_tfcs_information,
                e_tti,
                e_dpcch_po,
                i_e_extensions,
            }
        }
    }
    #[doc = " FFS according to mapping in TS 25.213 [17]"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "E-TFCI", value("0..=127"))]
    pub struct ETFCI(pub u8);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousETFCSInformationIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousETFCSInformationIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousETFCSInformationIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousETFCSInformationIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousETFCSInformationIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct ETFCSInformationIEExtensions(pub SequenceOf<AnonymousETFCSInformationIEExtensions>);
    #[doc = " Values related to TS 25.212 [16]"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "E-TFCS-Information")]
    #[non_exhaustive]
    pub struct ETFCSInformation {
        #[rasn(identifier = "e-DCH-TFCS-Index")]
        pub e_dch_tfcs_index: EDCHTFCSIndex,
        #[rasn(identifier = "reference-E-TFCI-Information")]
        pub reference_e_tfci_information: Option<ReferenceETFCIInformation>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ETFCSInformationIEExtensions>,
    }
    impl ETFCSInformation {
        pub fn new(
            e_dch_tfcs_index: EDCHTFCSIndex,
            reference_e_tfci_information: Option<ReferenceETFCIInformation>,
            i_e_extensions: Option<ETFCSInformationIEExtensions>,
        ) -> Self {
            Self {
                e_dch_tfcs_index,
                reference_e_tfci_information,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "E-TTI")]
    #[non_exhaustive]
    pub enum ETTI {
        #[rasn(identifier = "e-TTI-2ms")]
        e_TTI_2ms = 0,
        #[rasn(identifier = "e-TTI-10ms")]
        e_TTI_10ms = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum EnvironmentCharacterisation {
        heavyMultipathandNLOSconditions = 0,
        noOrLightMultipathAndUsuallyLOSconditions = 1,
        notDefinedOrMixedEnvironment = 2,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    #[non_exhaustive]
    pub enum ExplicitInformation {
        almanacAndSatelliteHealth(AlmanacAndSatelliteHealth),
        utcModel(UtcModel),
        ionosphericModel(IonosphericModel),
        navigationModel(NavigationModel),
        dgpsCorrections(DgpsCorrections),
        referenceTime(ReferenceTime),
        acquisitionAssistance(AcquisitionAssistance),
        realTimeIntegrity(RealTimeIntegrity),
        almanacAndSatelliteHealthSIB(AlmanacAndSatelliteHealthSIBInfoType),
        #[rasn(extension_addition)]
        referenceLocation(ReferenceLocation),
        #[rasn(extension_addition, identifier = "ganss-Common-DataReq")]
        ganss_Common_DataReq(GANSSCommonDataReq),
        #[rasn(extension_addition, identifier = "ganss-Generic-DataList")]
        ganss_Generic_DataList(GANSSGenericDataList),
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=32"))]
    pub struct ExplicitInformationList(pub SequenceOf<ExplicitInformation>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "Extended-RNC-ID", value("4096..=65535"))]
    pub struct ExtendedRNCID(pub u16);
    #[doc = " Actual value RoundTripTime = IE value * 0.0625 + 876"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("32767..=103041"))]
    pub struct ExtendedRoundTripTime(pub u32);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("2048..=8191"))]
    pub struct ExtendedTimingAdvanceLCR(pub u16);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum ExtensionGANSSAlmanacModelCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "Extension-GANSS-AlmanacModel")]
    pub struct ExtensionGANSSAlmanacModel {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: ExtensionGANSSAlmanacModelCriticality,
        pub value: Any,
    }
    impl ExtensionGANSSAlmanacModel {
        pub fn new(
            id: u16,
            criticality: ExtensionGANSSAlmanacModelCriticality,
            value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum ExtensionReferenceTimeChoiceCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "Extension-ReferenceTimeChoice")]
    pub struct ExtensionReferenceTimeChoice {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: ExtensionReferenceTimeChoiceCriticality,
        pub value: Any,
    }
    impl ExtensionReferenceTimeChoice {
        pub fn new(
            id: u16,
            criticality: ExtensionReferenceTimeChoiceCriticality,
            value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousExtraDopplerInfoIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousExtraDopplerInfoIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousExtraDopplerInfoIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousExtraDopplerInfoIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousExtraDopplerInfoIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct ExtraDopplerInfoIEExtensions(pub SequenceOf<AnonymousExtraDopplerInfoIEExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct ExtraDopplerInfo {
        #[rasn(value("-42..=21"), identifier = "doppler1stOrder")]
        pub doppler1st_order: i8,
        #[rasn(identifier = "dopplerUncertainty")]
        pub doppler_uncertainty: DopplerUncertainty,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ExtraDopplerInfoIEExtensions>,
    }
    impl ExtraDopplerInfo {
        pub fn new(
            doppler1st_order: i8,
            doppler_uncertainty: DopplerUncertainty,
            i_e_extensions: Option<ExtraDopplerInfoIEExtensions>,
        ) -> Self {
            Self {
                doppler1st_order,
                doppler_uncertainty,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousExtraDopplerInfoExtensionIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousExtraDopplerInfoExtensionIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousExtraDopplerInfoExtensionIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousExtraDopplerInfoExtensionIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousExtraDopplerInfoExtensionIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct ExtraDopplerInfoExtensionIEExtensions(
        pub SequenceOf<AnonymousExtraDopplerInfoExtensionIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct ExtraDopplerInfoExtension {
        #[rasn(value("-42..=21"), identifier = "doppler1stOrder")]
        pub doppler1st_order: i8,
        #[rasn(identifier = "dopplerUncertaintyExtension")]
        pub doppler_uncertainty_extension: DopplerUncertaintyExtension,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ExtraDopplerInfoExtensionIEExtensions>,
    }
    impl ExtraDopplerInfoExtension {
        pub fn new(
            doppler1st_order: i8,
            doppler_uncertainty_extension: DopplerUncertaintyExtension,
            i_e_extensions: Option<ExtraDopplerInfoExtensionIEExtensions>,
        ) -> Self {
            Self {
                doppler1st_order,
                doppler_uncertainty_extension,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=15"))]
    pub struct FineSFNSFN(pub u8);
    #[doc = " Unit Chip"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=255"))]
    pub struct FrameOffset(pub u8);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    #[non_exhaustive]
    pub enum FrequencyInfoModeSpecificInfo {
        fdd(FrequencyInfoFDD),
        tdd(FrequencyInfoTDD),
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousFrequencyInfoIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousFrequencyInfoIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousFrequencyInfoIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousFrequencyInfoIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousFrequencyInfoIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct FrequencyInfoIEExtensions(pub SequenceOf<AnonymousFrequencyInfoIEExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct FrequencyInfo {
        #[rasn(identifier = "modeSpecificInfo")]
        pub mode_specific_info: FrequencyInfoModeSpecificInfo,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<FrequencyInfoIEExtensions>,
    }
    impl FrequencyInfo {
        pub fn new(
            mode_specific_info: FrequencyInfoModeSpecificInfo,
            i_e_extensions: Option<FrequencyInfoIEExtensions>,
        ) -> Self {
            Self {
                mode_specific_info,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousFrequencyInfoFDDIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousFrequencyInfoFDDIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousFrequencyInfoFDDIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousFrequencyInfoFDDIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousFrequencyInfoFDDIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct FrequencyInfoFDDIEExtensions(pub SequenceOf<AnonymousFrequencyInfoFDDIEExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct FrequencyInfoFDD {
        #[rasn(identifier = "uarfcn-UL")]
        pub uarfcn_ul: Option<UARFCN>,
        #[rasn(identifier = "uarfcn-DL")]
        pub uarfcn_dl: UARFCN,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<FrequencyInfoFDDIEExtensions>,
    }
    impl FrequencyInfoFDD {
        pub fn new(
            uarfcn_ul: Option<UARFCN>,
            uarfcn_dl: UARFCN,
            i_e_extensions: Option<FrequencyInfoFDDIEExtensions>,
        ) -> Self {
            Self {
                uarfcn_ul,
                uarfcn_dl,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousFrequencyInfoTDDIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousFrequencyInfoTDDIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousFrequencyInfoTDDIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousFrequencyInfoTDDIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousFrequencyInfoTDDIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct FrequencyInfoTDDIEExtensions(pub SequenceOf<AnonymousFrequencyInfoTDDIEExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct FrequencyInfoTDD {
        pub uarfcn: UARFCN,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<FrequencyInfoTDDIEExtensions>,
    }
    impl FrequencyInfoTDD {
        pub fn new(uarfcn: UARFCN, i_e_extensions: Option<FrequencyInfoTDDIEExtensions>) -> Self {
            Self {
                uarfcn,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum GAAltitudeAndDirectionDirectionOfAltitude {
        height = 0,
        depth = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GA-AltitudeAndDirection")]
    #[non_exhaustive]
    pub struct GAAltitudeAndDirection {
        #[rasn(identifier = "directionOfAltitude")]
        pub direction_of_altitude: GAAltitudeAndDirectionDirectionOfAltitude,
        #[rasn(value("0..=32767"))]
        pub altitude: u16,
    }
    impl GAAltitudeAndDirection {
        pub fn new(
            direction_of_altitude: GAAltitudeAndDirectionDirectionOfAltitude,
            altitude: u16,
        ) -> Self {
            Self {
                direction_of_altitude,
                altitude,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGAEllipsoidArcIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGAEllipsoidArcIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGAEllipsoidArcIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGAEllipsoidArcIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGAEllipsoidArcIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GAEllipsoidArcIEExtensions(pub SequenceOf<AnonymousGAEllipsoidArcIEExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GA-EllipsoidArc")]
    #[non_exhaustive]
    pub struct GAEllipsoidArc {
        #[rasn(identifier = "geographicalCoordinates")]
        pub geographical_coordinates: GeographicalCoordinates,
        #[rasn(value("0..=65535"), identifier = "innerRadius")]
        pub inner_radius: u16,
        #[rasn(value("0..=127"), identifier = "uncertaintyRadius")]
        pub uncertainty_radius: u8,
        #[rasn(value("0..=179"), identifier = "offsetAngle")]
        pub offset_angle: u8,
        #[rasn(value("0..=179"), identifier = "includedAngle")]
        pub included_angle: u8,
        #[rasn(value("0..=100"))]
        pub confidence: u8,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<GAEllipsoidArcIEExtensions>,
    }
    impl GAEllipsoidArc {
        pub fn new(
            geographical_coordinates: GeographicalCoordinates,
            inner_radius: u16,
            uncertainty_radius: u8,
            offset_angle: u8,
            included_angle: u8,
            confidence: u8,
            i_e_extensions: Option<GAEllipsoidArcIEExtensions>,
        ) -> Self {
            Self {
                geographical_coordinates,
                inner_radius,
                uncertainty_radius,
                offset_angle,
                included_angle,
                confidence,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGAPointIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGAPointIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGAPointIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGAPointIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGAPointIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GAPointIEExtensions(pub SequenceOf<AnonymousGAPointIEExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GA-Point")]
    #[non_exhaustive]
    pub struct GAPoint {
        #[rasn(identifier = "geographicalCoordinates")]
        pub geographical_coordinates: GeographicalCoordinates,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<GAPointIEExtensions>,
    }
    impl GAPoint {
        pub fn new(
            geographical_coordinates: GeographicalCoordinates,
            i_e_extensions: Option<GAPointIEExtensions>,
        ) -> Self {
            Self {
                geographical_coordinates,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGAPointWithAltitudeIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGAPointWithAltitudeIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGAPointWithAltitudeIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGAPointWithAltitudeIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGAPointWithAltitudeIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GAPointWithAltitudeIEExtensions(
        pub SequenceOf<AnonymousGAPointWithAltitudeIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GA-PointWithAltitude")]
    #[non_exhaustive]
    pub struct GAPointWithAltitude {
        #[rasn(identifier = "geographicalCoordinates")]
        pub geographical_coordinates: GeographicalCoordinates,
        #[rasn(identifier = "altitudeAndDirection")]
        pub altitude_and_direction: GAAltitudeAndDirection,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<GAPointWithAltitudeIEExtensions>,
    }
    impl GAPointWithAltitude {
        pub fn new(
            geographical_coordinates: GeographicalCoordinates,
            altitude_and_direction: GAAltitudeAndDirection,
            i_e_extensions: Option<GAPointWithAltitudeIEExtensions>,
        ) -> Self {
            Self {
                geographical_coordinates,
                altitude_and_direction,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGAPointWithAltitudeAndUncertaintyEllipsoidIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGAPointWithAltitudeAndUncertaintyEllipsoidIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGAPointWithAltitudeAndUncertaintyEllipsoidIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGAPointWithAltitudeAndUncertaintyEllipsoidIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGAPointWithAltitudeAndUncertaintyEllipsoidIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GAPointWithAltitudeAndUncertaintyEllipsoidIEExtensions(
        pub SequenceOf<AnonymousGAPointWithAltitudeAndUncertaintyEllipsoidIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        automatic_tags,
        identifier = "GA-PointWithAltitudeAndUncertaintyEllipsoid"
    )]
    #[non_exhaustive]
    pub struct GAPointWithAltitudeAndUncertaintyEllipsoid {
        #[rasn(identifier = "geographicalCoordinates")]
        pub geographical_coordinates: GeographicalCoordinates,
        #[rasn(identifier = "altitudeAndDirection")]
        pub altitude_and_direction: GAAltitudeAndDirection,
        #[rasn(identifier = "uncertaintyEllipse")]
        pub uncertainty_ellipse: GAUncertaintyEllipse,
        #[rasn(value("0..=127"), identifier = "uncertaintyAltitude")]
        pub uncertainty_altitude: u8,
        #[rasn(value("0..=100"))]
        pub confidence: u8,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<GAPointWithAltitudeAndUncertaintyEllipsoidIEExtensions>,
    }
    impl GAPointWithAltitudeAndUncertaintyEllipsoid {
        pub fn new(
            geographical_coordinates: GeographicalCoordinates,
            altitude_and_direction: GAAltitudeAndDirection,
            uncertainty_ellipse: GAUncertaintyEllipse,
            uncertainty_altitude: u8,
            confidence: u8,
            i_e_extensions: Option<GAPointWithAltitudeAndUncertaintyEllipsoidIEExtensions>,
        ) -> Self {
            Self {
                geographical_coordinates,
                altitude_and_direction,
                uncertainty_ellipse,
                uncertainty_altitude,
                confidence,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGAPointWithUnCertaintyIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGAPointWithUnCertaintyIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGAPointWithUnCertaintyIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGAPointWithUnCertaintyIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGAPointWithUnCertaintyIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GAPointWithUnCertaintyIEExtensions(
        pub SequenceOf<AnonymousGAPointWithUnCertaintyIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GA-PointWithUnCertainty")]
    #[non_exhaustive]
    pub struct GAPointWithUnCertainty {
        #[rasn(identifier = "geographicalCoordinates")]
        pub geographical_coordinates: GeographicalCoordinates,
        #[rasn(value("0..=127"), identifier = "uncertaintyCode")]
        pub uncertainty_code: u8,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<GAPointWithUnCertaintyIEExtensions>,
    }
    impl GAPointWithUnCertainty {
        pub fn new(
            geographical_coordinates: GeographicalCoordinates,
            uncertainty_code: u8,
            i_e_extensions: Option<GAPointWithUnCertaintyIEExtensions>,
        ) -> Self {
            Self {
                geographical_coordinates,
                uncertainty_code,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGAPointWithUnCertaintyEllipseIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGAPointWithUnCertaintyEllipseIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGAPointWithUnCertaintyEllipseIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGAPointWithUnCertaintyEllipseIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGAPointWithUnCertaintyEllipseIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GAPointWithUnCertaintyEllipseIEExtensions(
        pub SequenceOf<AnonymousGAPointWithUnCertaintyEllipseIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GA-PointWithUnCertaintyEllipse")]
    #[non_exhaustive]
    pub struct GAPointWithUnCertaintyEllipse {
        #[rasn(identifier = "geographicalCoordinates")]
        pub geographical_coordinates: GeographicalCoordinates,
        #[rasn(identifier = "uncertaintyEllipse")]
        pub uncertainty_ellipse: GAUncertaintyEllipse,
        #[rasn(value("0..=100"))]
        pub confidence: u8,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<GAPointWithUnCertaintyEllipseIEExtensions>,
    }
    impl GAPointWithUnCertaintyEllipse {
        pub fn new(
            geographical_coordinates: GeographicalCoordinates,
            uncertainty_ellipse: GAUncertaintyEllipse,
            confidence: u8,
            i_e_extensions: Option<GAPointWithUnCertaintyEllipseIEExtensions>,
        ) -> Self {
            Self {
                geographical_coordinates,
                uncertainty_ellipse,
                confidence,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousAnonymousGAPolygonIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousAnonymousGAPolygonIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousAnonymousGAPolygonIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousAnonymousGAPolygonIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousAnonymousGAPolygonIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct AnonymousGAPolygonIEExtensions(
        pub SequenceOf<AnonymousAnonymousGAPolygonIEExtensions>,
    );
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    #[non_exhaustive]
    pub struct AnonymousGAPolygon {
        #[rasn(identifier = "geographicalCoordinates")]
        pub geographical_coordinates: GeographicalCoordinates,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<AnonymousGAPolygonIEExtensions>,
    }
    impl AnonymousGAPolygon {
        pub fn new(
            geographical_coordinates: GeographicalCoordinates,
            i_e_extensions: Option<AnonymousGAPolygonIEExtensions>,
        ) -> Self {
            Self {
                geographical_coordinates,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=15"), identifier = "GA-Polygon")]
    pub struct GAPolygon(pub SequenceOf<AnonymousGAPolygon>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GA-UncertaintyEllipse")]
    #[non_exhaustive]
    pub struct GAUncertaintyEllipse {
        #[rasn(value("0..=127"), identifier = "uncertaintySemi-major")]
        pub uncertainty_semi_major: u8,
        #[rasn(value("0..=127"), identifier = "uncertaintySemi-minor")]
        pub uncertainty_semi_minor: u8,
        #[rasn(value("0..=89"), identifier = "orientationOfMajorAxis")]
        pub orientation_of_major_axis: u8,
    }
    impl GAUncertaintyEllipse {
        pub fn new(
            uncertainty_semi_major: u8,
            uncertainty_semi_minor: u8,
            orientation_of_major_axis: u8,
        ) -> Self {
            Self {
                uncertainty_semi_major,
                uncertainty_semi_minor,
                orientation_of_major_axis,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSALMBDSKeplericansetIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSALMBDSKeplericansetIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSALMBDSKeplericansetIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSALMBDSKeplericansetIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSALMBDSKeplericansetIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSALMBDSKeplericansetIeExtensions(
        pub SequenceOf<AnonymousGANSSALMBDSKeplericansetIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-ALM-BDSKeplericanset")]
    #[non_exhaustive]
    pub struct GANSSALMBDSKeplericanset {
        #[rasn(identifier = "satellite-Information-BDS-KP-List")]
        pub satellite_information_bds_kp_list: SatelliteInformationBDSKPList,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GANSSALMBDSKeplericansetIeExtensions>,
    }
    impl GANSSALMBDSKeplericanset {
        pub fn new(
            satellite_information_bds_kp_list: SatelliteInformationBDSKPList,
            ie_extensions: Option<GANSSALMBDSKeplericansetIeExtensions>,
        ) -> Self {
            Self {
                satellite_information_bds_kp_list,
                ie_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSALMECEFsbasAlmanacSetIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSALMECEFsbasAlmanacSetIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSALMECEFsbasAlmanacSetIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSALMECEFsbasAlmanacSetIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSALMECEFsbasAlmanacSetIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSALMECEFsbasAlmanacSetIeExtensions(
        pub SequenceOf<AnonymousGANSSALMECEFsbasAlmanacSetIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-ALM-ECEFsbasAlmanacSet")]
    #[non_exhaustive]
    pub struct GANSSALMECEFsbasAlmanacSet {
        #[rasn(identifier = "sat-info-SBASecefList")]
        pub sat_info_sbasecef_list: GANSSSATInfoAlmanacSBASecefList,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GANSSALMECEFsbasAlmanacSetIeExtensions>,
    }
    impl GANSSALMECEFsbasAlmanacSet {
        pub fn new(
            sat_info_sbasecef_list: GANSSSATInfoAlmanacSBASecefList,
            ie_extensions: Option<GANSSALMECEFsbasAlmanacSetIeExtensions>,
        ) -> Self {
            Self {
                sat_info_sbasecef_list,
                ie_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSALMGlonassAlmanacSetIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSALMGlonassAlmanacSetIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSALMGlonassAlmanacSetIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSALMGlonassAlmanacSetIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSALMGlonassAlmanacSetIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSALMGlonassAlmanacSetIeExtensions(
        pub SequenceOf<AnonymousGANSSALMGlonassAlmanacSetIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-ALM-GlonassAlmanacSet")]
    #[non_exhaustive]
    pub struct GANSSALMGlonassAlmanacSet {
        #[rasn(identifier = "sat-info-GLOkpList")]
        pub sat_info_glokp_list: GANSSSATInfoAlmanacGLOkpList,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GANSSALMGlonassAlmanacSetIeExtensions>,
    }
    impl GANSSALMGlonassAlmanacSet {
        pub fn new(
            sat_info_glokp_list: GANSSSATInfoAlmanacGLOkpList,
            ie_extensions: Option<GANSSALMGlonassAlmanacSetIeExtensions>,
        ) -> Self {
            Self {
                sat_info_glokp_list,
                ie_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSALMMidiAlmanacSetIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSALMMidiAlmanacSetIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSALMMidiAlmanacSetIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSALMMidiAlmanacSetIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSALMMidiAlmanacSetIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSALMMidiAlmanacSetIeExtensions(
        pub SequenceOf<AnonymousGANSSALMMidiAlmanacSetIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-ALM-MidiAlmanacSet")]
    #[non_exhaustive]
    pub struct GANSSALMMidiAlmanacSet {
        #[rasn(value("0..=255"), identifier = "t-oa")]
        pub t_oa: u8,
        #[rasn(identifier = "sat-info-MIDIkpList")]
        pub sat_info_midikp_list: GANSSSATInfoAlmanacMIDIkpList,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GANSSALMMidiAlmanacSetIeExtensions>,
    }
    impl GANSSALMMidiAlmanacSet {
        pub fn new(
            t_oa: u8,
            sat_info_midikp_list: GANSSSATInfoAlmanacMIDIkpList,
            ie_extensions: Option<GANSSALMMidiAlmanacSetIeExtensions>,
        ) -> Self {
            Self {
                t_oa,
                sat_info_midikp_list,
                ie_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSALMNAVKeplerianSetIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSALMNAVKeplerianSetIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSALMNAVKeplerianSetIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSALMNAVKeplerianSetIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSALMNAVKeplerianSetIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSALMNAVKeplerianSetIeExtensions(
        pub SequenceOf<AnonymousGANSSALMNAVKeplerianSetIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-ALM-NAVKeplerianSet")]
    #[non_exhaustive]
    pub struct GANSSALMNAVKeplerianSet {
        #[rasn(value("0..=255"), identifier = "t-oa")]
        pub t_oa: u8,
        #[rasn(identifier = "sat-info-NAVkpList")]
        pub sat_info_navkp_list: GANSSSATInfoAlmanacNAVkpList,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GANSSALMNAVKeplerianSetIeExtensions>,
    }
    impl GANSSALMNAVKeplerianSet {
        pub fn new(
            t_oa: u8,
            sat_info_navkp_list: GANSSSATInfoAlmanacNAVkpList,
            ie_extensions: Option<GANSSALMNAVKeplerianSetIeExtensions>,
        ) -> Self {
            Self {
                t_oa,
                sat_info_navkp_list,
                ie_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSALMReducedKeplerianSetIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSALMReducedKeplerianSetIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSALMReducedKeplerianSetIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSALMReducedKeplerianSetIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSALMReducedKeplerianSetIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSALMReducedKeplerianSetIeExtensions(
        pub SequenceOf<AnonymousGANSSALMReducedKeplerianSetIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-ALM-ReducedKeplerianSet")]
    #[non_exhaustive]
    pub struct GANSSALMReducedKeplerianSet {
        #[rasn(value("0..=255"), identifier = "t-oa")]
        pub t_oa: u8,
        #[rasn(identifier = "sat-info-REDkpList")]
        pub sat_info_redkp_list: GANSSSATInfoAlmanacREDkpList,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GANSSALMReducedKeplerianSetIeExtensions>,
    }
    impl GANSSALMReducedKeplerianSet {
        pub fn new(
            t_oa: u8,
            sat_info_redkp_list: GANSSSATInfoAlmanacREDkpList,
            ie_extensions: Option<GANSSALMReducedKeplerianSetIeExtensions>,
        ) -> Self {
            Self {
                t_oa,
                sat_info_redkp_list,
                ie_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSAddADchoicesIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSAddADchoicesIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSAddADchoicesIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSAddADchoicesIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSAddADchoicesIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSAddADchoicesIEExtensions(
        pub SequenceOf<AnonymousGANSSAddADchoicesIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-AddADchoices")]
    #[non_exhaustive]
    pub struct GANSSAddADchoices {
        #[rasn(value("0..=7"), identifier = "orbitModelID")]
        pub orbit_model_id: Option<u8>,
        #[rasn(value("0..=7"), identifier = "clockModelID")]
        pub clock_model_id: Option<u8>,
        #[rasn(value("0..=7"), identifier = "utcModelID")]
        pub utc_model_id: Option<u8>,
        #[rasn(value("0..=7"), identifier = "almanacModelID")]
        pub almanac_model_id: Option<u8>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<GANSSAddADchoicesIEExtensions>,
    }
    impl GANSSAddADchoices {
        pub fn new(
            orbit_model_id: Option<u8>,
            clock_model_id: Option<u8>,
            utc_model_id: Option<u8>,
            almanac_model_id: Option<u8>,
            i_e_extensions: Option<GANSSAddADchoicesIEExtensions>,
        ) -> Self {
            Self {
                orbit_model_id,
                clock_model_id,
                utc_model_id,
                almanac_model_id,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags, identifier = "GANSS-AddClockModels")]
    #[non_exhaustive]
    pub enum GANSSAddClockModels {
        navClockModel(NAVclockModel),
        cnavClockModel(CNAVclockModel),
        glonassClockModel(GLONASSclockModel),
        sbasClockModel(SBASclockModel),
        #[rasn(extension_addition)]
        bDSClockModel(BDSClockModel),
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSAddIonoModelReqIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSAddIonoModelReqIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSAddIonoModelReqIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSAddIonoModelReqIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSAddIonoModelReqIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSAddIonoModelReqIEExtensions(
        pub SequenceOf<AnonymousGANSSAddIonoModelReqIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-AddIonoModelReq")]
    #[non_exhaustive]
    pub struct GANSSAddIonoModelReq {
        #[rasn(size("2"), identifier = "dataID")]
        pub data_id: BitString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<GANSSAddIonoModelReqIEExtensions>,
    }
    impl GANSSAddIonoModelReq {
        pub fn new(
            data_id: BitString,
            i_e_extensions: Option<GANSSAddIonoModelReqIEExtensions>,
        ) -> Self {
            Self {
                data_id,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(delegate, identifier = "GANSS-AddNavigationModel-Req")]
    pub struct GANSSAddNavigationModelReq(pub bool);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags, identifier = "GANSS-AddOrbitModels")]
    #[non_exhaustive]
    pub enum GANSSAddOrbitModels {
        navKeplerianSet(NavModelNAVKeplerianSet),
        cnavKeplerianSet(NavModelCNAVKeplerianSet),
        glonassECEF(NavModelGLONASSecef),
        sbasECEF(NavModelSBASecef),
        #[rasn(extension_addition)]
        bDSKeplerianSet(NavModelBDSKeplerianSet),
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(delegate, identifier = "GANSS-AddUTCModel-Req")]
    pub struct GANSSAddUTCModelReq(pub bool);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSAddUtcModelsReqIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSAddUtcModelsReqIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSAddUtcModelsReqIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSAddUtcModelsReqIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSAddUtcModelsReqIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSAddUtcModelsReqIEExtensions(
        pub SequenceOf<AnonymousGANSSAddUtcModelsReqIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-AddUtcModelsReq")]
    #[non_exhaustive]
    pub struct GANSSAddUtcModelsReq {
        #[rasn(identifier = "transmissionGanssTimeIndicator")]
        pub transmission_ganss_time_indicator: Option<TransmissionGanssTimeIndicator>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<GANSSAddUtcModelsReqIEExtensions>,
    }
    impl GANSSAddUtcModelsReq {
        pub fn new(
            transmission_ganss_time_indicator: Option<TransmissionGanssTimeIndicator>,
            i_e_extensions: Option<GANSSAddUtcModelsReqIEExtensions>,
        ) -> Self {
            Self {
                transmission_ganss_time_indicator,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSAdditionalIonosphericModelIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSAdditionalIonosphericModelIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSAdditionalIonosphericModelIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSAdditionalIonosphericModelIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSAdditionalIonosphericModelIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSAdditionalIonosphericModelIeExtensions(
        pub SequenceOf<AnonymousGANSSAdditionalIonosphericModelIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-Additional-Ionospheric-Model")]
    #[non_exhaustive]
    pub struct GANSSAdditionalIonosphericModel {
        #[rasn(size("2"), identifier = "dataID")]
        pub data_id: BitString,
        #[rasn(identifier = "alpha-beta-parameters")]
        pub alpha_beta_parameters: GPSIonosphericModel,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GANSSAdditionalIonosphericModelIeExtensions>,
    }
    impl GANSSAdditionalIonosphericModel {
        pub fn new(
            data_id: BitString,
            alpha_beta_parameters: GPSIonosphericModel,
            ie_extensions: Option<GANSSAdditionalIonosphericModelIeExtensions>,
        ) -> Self {
            Self {
                data_id,
                alpha_beta_parameters,
                ie_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum GANSSAdditionalNavigationModelsNonBroadcastIndication {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSAdditionalNavigationModelsIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSAdditionalNavigationModelsIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSAdditionalNavigationModelsIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSAdditionalNavigationModelsIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSAdditionalNavigationModelsIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSAdditionalNavigationModelsIeExtensions(
        pub SequenceOf<AnonymousGANSSAdditionalNavigationModelsIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-Additional-Navigation-Models")]
    #[non_exhaustive]
    pub struct GANSSAdditionalNavigationModels {
        #[rasn(identifier = "non-broadcastIndication")]
        pub non_broadcast_indication: Option<GANSSAdditionalNavigationModelsNonBroadcastIndication>,
        #[rasn(identifier = "ganssSatInfoNavList")]
        pub ganss_sat_info_nav_list: GanssSatInfoAddNavList,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GANSSAdditionalNavigationModelsIeExtensions>,
    }
    impl GANSSAdditionalNavigationModels {
        pub fn new(
            non_broadcast_indication: Option<GANSSAdditionalNavigationModelsNonBroadcastIndication>,
            ganss_sat_info_nav_list: GanssSatInfoAddNavList,
            ie_extensions: Option<GANSSAdditionalNavigationModelsIeExtensions>,
        ) -> Self {
            Self {
                non_broadcast_indication,
                ganss_sat_info_nav_list,
                ie_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=7"), identifier = "GANSS-Additional-Time-Models")]
    pub struct GANSSAdditionalTimeModels(pub SequenceOf<GANSSTimeModel>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags, identifier = "GANSS-Additional-UTC-Models")]
    #[non_exhaustive]
    pub enum GANSSAdditionalUTCModels {
        utcModel1(UTCmodelSet1),
        utcModel2(UTCmodelSet2),
        utcModel3(UTCmodelSet3),
        #[rasn(extension_addition)]
        utcModel4(UTCmodelSet4),
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSAlmanacAndSatelliteHealthIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSAlmanacAndSatelliteHealthIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSAlmanacAndSatelliteHealthIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSAlmanacAndSatelliteHealthIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSAlmanacAndSatelliteHealthIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSAlmanacAndSatelliteHealthIeExtensions(
        pub SequenceOf<AnonymousGANSSAlmanacAndSatelliteHealthIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-AlmanacAndSatelliteHealth")]
    #[non_exhaustive]
    pub struct GANSSAlmanacAndSatelliteHealth {
        #[rasn(value("0..=255"), identifier = "weekNumber")]
        pub week_number: u8,
        #[rasn(identifier = "gANSS-AlmanacModel")]
        pub g_anss_almanac_model: GANSSAlmanacModel,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GANSSAlmanacAndSatelliteHealthIeExtensions>,
    }
    impl GANSSAlmanacAndSatelliteHealth {
        pub fn new(
            week_number: u8,
            g_anss_almanac_model: GANSSAlmanacModel,
            ie_extensions: Option<GANSSAlmanacAndSatelliteHealthIeExtensions>,
        ) -> Self {
            Self {
                week_number,
                g_anss_almanac_model,
                ie_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags, identifier = "GANSS-AlmanacModel")]
    #[non_exhaustive]
    pub enum GANSSAlmanacModel {
        #[rasn(identifier = "gANSS-keplerianParameters")]
        gANSS_keplerianParameters(GANSSKeplerianParametersAlm),
        #[rasn(extension_addition, identifier = "extension-GANSS-AlmanacModel")]
        extension_GANSS_AlmanacModel(ExtensionGANSSAlmanacModel),
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(delegate, identifier = "GANSS-AuxInfo-req")]
    pub struct GANSSAuxInfoReq(pub bool);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSAuxInfoReqIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSAuxInfoReqIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSAuxInfoReqIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSAuxInfoReqIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSAuxInfoReqIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSAuxInfoReqIEExtensions(pub SequenceOf<AnonymousGANSSAuxInfoReqIEExtensions>);
    #[non_exhaustive]
    pub enum GANSSAuxiliaryInformation {
        ganssID1(AuxInfoGANSSID1),
        ganssID3(AuxInfoGANSSID3),
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSAzimuthAndElevationIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSAzimuthAndElevationIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSAzimuthAndElevationIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSAzimuthAndElevationIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSAzimuthAndElevationIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSAzimuthAndElevationIeExtensions(
        pub SequenceOf<AnonymousGANSSAzimuthAndElevationIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-AzimuthAndElevation")]
    #[non_exhaustive]
    pub struct GANSSAzimuthAndElevation {
        #[rasn(value("0..=31"))]
        pub azimuth: u8,
        #[rasn(value("0..=75"))]
        pub elevation: u8,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GANSSAzimuthAndElevationIeExtensions>,
    }
    impl GANSSAzimuthAndElevation {
        pub fn new(
            azimuth: u8,
            elevation: u8,
            ie_extensions: Option<GANSSAzimuthAndElevationIeExtensions>,
        ) -> Self {
            Self {
                azimuth,
                elevation,
                ie_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=4"), identifier = "GANSS-Clock-Model")]
    pub struct GANSSClockModel(pub SequenceOf<GANSSSatelliteClockModelItem>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSCommonAssistanceDataIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSCommonAssistanceDataIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSCommonAssistanceDataIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSCommonAssistanceDataIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSCommonAssistanceDataIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSCommonAssistanceDataIeExtensions(
        pub SequenceOf<AnonymousGANSSCommonAssistanceDataIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-CommonAssistanceData")]
    #[non_exhaustive]
    pub struct GANSSCommonAssistanceData {
        #[rasn(identifier = "ganss-Reference-Time")]
        pub ganss_reference_time: Option<GANSSReferenceTime>,
        #[rasn(identifier = "ganss-Ionospheric-Model")]
        pub ganss_ionospheric_model: Option<GANSSIonosphericModel>,
        #[rasn(identifier = "ganss-Reference-Location")]
        pub ganss_reference_location: Option<GANSSReferenceLocation>,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GANSSCommonAssistanceDataIeExtensions>,
    }
    impl GANSSCommonAssistanceData {
        pub fn new(
            ganss_reference_time: Option<GANSSReferenceTime>,
            ganss_ionospheric_model: Option<GANSSIonosphericModel>,
            ganss_reference_location: Option<GANSSReferenceLocation>,
            ie_extensions: Option<GANSSCommonAssistanceDataIeExtensions>,
        ) -> Self {
            Self {
                ganss_reference_time,
                ganss_ionospheric_model,
                ganss_reference_location,
                ie_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSDataBitAssistanceIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSDataBitAssistanceIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSDataBitAssistanceIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSDataBitAssistanceIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSDataBitAssistanceIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSDataBitAssistanceIeExtensions(
        pub SequenceOf<AnonymousGANSSDataBitAssistanceIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-Data-Bit-Assistance")]
    #[non_exhaustive]
    pub struct GANSSDataBitAssistance {
        #[rasn(value("0..=59", extensible), identifier = "ganssTod")]
        pub ganss_tod: Integer,
        #[rasn(identifier = "dataBitAssistancelist")]
        pub data_bit_assistancelist: GANSSDataBitAssistanceList,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GANSSDataBitAssistanceIeExtensions>,
    }
    impl GANSSDataBitAssistance {
        pub fn new(
            ganss_tod: Integer,
            data_bit_assistancelist: GANSSDataBitAssistanceList,
            ie_extensions: Option<GANSSDataBitAssistanceIeExtensions>,
        ) -> Self {
            Self {
                ganss_tod,
                data_bit_assistancelist,
                ie_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSDataBitAssistanceItemIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSDataBitAssistanceItemIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSDataBitAssistanceItemIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSDataBitAssistanceItemIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSDataBitAssistanceItemIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSDataBitAssistanceItemIeExtensions(
        pub SequenceOf<AnonymousGANSSDataBitAssistanceItemIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-DataBitAssistanceItem")]
    #[non_exhaustive]
    pub struct GANSSDataBitAssistanceItem {
        #[rasn(value("0..=63"), identifier = "satId")]
        pub sat_id: u8,
        #[rasn(identifier = "dataBitAssistanceSgnList")]
        pub data_bit_assistance_sgn_list: GANSSDataBitAssistanceSgnList,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GANSSDataBitAssistanceItemIeExtensions>,
    }
    impl GANSSDataBitAssistanceItem {
        pub fn new(
            sat_id: u8,
            data_bit_assistance_sgn_list: GANSSDataBitAssistanceSgnList,
            ie_extensions: Option<GANSSDataBitAssistanceItemIeExtensions>,
        ) -> Self {
            Self {
                sat_id,
                data_bit_assistance_sgn_list,
                ie_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"), identifier = "GANSS-DataBitAssistanceList")]
    pub struct GANSSDataBitAssistanceList(pub SequenceOf<GANSSDataBitAssistanceItem>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSDataBitAssistanceSgnItemIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSDataBitAssistanceSgnItemIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSDataBitAssistanceSgnItemIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSDataBitAssistanceSgnItemIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSDataBitAssistanceSgnItemIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSDataBitAssistanceSgnItemIeExtensions(
        pub SequenceOf<AnonymousGANSSDataBitAssistanceSgnItemIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-DataBitAssistanceSgnItem")]
    #[non_exhaustive]
    pub struct GANSSDataBitAssistanceSgnItem {
        #[rasn(identifier = "ganss-SignalId")]
        pub ganss_signal_id: GANSSSignalID,
        #[rasn(size("1..=1024"), identifier = "ganssDataBits")]
        pub ganss_data_bits: BitString,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GANSSDataBitAssistanceSgnItemIeExtensions>,
    }
    impl GANSSDataBitAssistanceSgnItem {
        pub fn new(
            ganss_signal_id: GANSSSignalID,
            ganss_data_bits: BitString,
            ie_extensions: Option<GANSSDataBitAssistanceSgnItemIeExtensions>,
        ) -> Self {
            Self {
                ganss_signal_id,
                ganss_data_bits,
                ie_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=8"), identifier = "GANSS-DataBitAssistanceSgnList")]
    pub struct GANSSDataBitAssistanceSgnList(pub SequenceOf<GANSSDataBitAssistanceSgnItem>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "GANSS-Day-Cycle", value("0..=7"))]
    pub struct GANSSDayCycle(pub u8);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "GANSS-Delta-T", value("-128..=127"))]
    pub struct GANSSDeltaT(pub i8);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSEarthOrientationParametersIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSEarthOrientationParametersIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSEarthOrientationParametersIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSEarthOrientationParametersIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSEarthOrientationParametersIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSEarthOrientationParametersIeExtensions(
        pub SequenceOf<AnonymousGANSSEarthOrientationParametersIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-Earth-Orientation-Parameters")]
    #[non_exhaustive]
    pub struct GANSSEarthOrientationParameters {
        #[rasn(size("16"))]
        pub teop: BitString,
        #[rasn(size("21"), identifier = "pmX")]
        pub pm_x: BitString,
        #[rasn(size("15"), identifier = "pmXdot")]
        pub pm_xdot: BitString,
        #[rasn(size("21"), identifier = "pmY")]
        pub pm_y: BitString,
        #[rasn(size("15"), identifier = "pmYdot")]
        pub pm_ydot: BitString,
        #[rasn(size("31"), identifier = "deltaUT1")]
        pub delta_ut1: BitString,
        #[rasn(size("19"), identifier = "deltaUT1dot")]
        pub delta_ut1dot: BitString,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GANSSEarthOrientationParametersIeExtensions>,
    }
    impl GANSSEarthOrientationParameters {
        pub fn new(
            teop: BitString,
            pm_x: BitString,
            pm_xdot: BitString,
            pm_y: BitString,
            pm_ydot: BitString,
            delta_ut1: BitString,
            delta_ut1dot: BitString,
            ie_extensions: Option<GANSSEarthOrientationParametersIeExtensions>,
        ) -> Self {
            Self {
                teop,
                pm_x,
                pm_xdot,
                pm_y,
                pm_ydot,
                delta_ut1,
                delta_ut1dot,
                ie_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum GANSSEarthOrientParaReqEopReq {
        requested = 0,
        #[rasn(identifier = "not-requested")]
        not_requested = 1,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSEarthOrientParaReqIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSEarthOrientParaReqIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSEarthOrientParaReqIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSEarthOrientParaReqIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSEarthOrientParaReqIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSEarthOrientParaReqIEExtensions(
        pub SequenceOf<AnonymousGANSSEarthOrientParaReqIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-EarthOrientParaReq")]
    #[non_exhaustive]
    pub struct GANSSEarthOrientParaReq {
        #[rasn(identifier = "eopReq")]
        pub eop_req: GANSSEarthOrientParaReqEopReq,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<GANSSEarthOrientParaReqIEExtensions>,
    }
    impl GANSSEarthOrientParaReq {
        pub fn new(
            eop_req: GANSSEarthOrientParaReqEopReq,
            i_e_extensions: Option<GANSSEarthOrientParaReqIEExtensions>,
        ) -> Self {
            Self {
                eop_req,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum GANSSExtraDopplerDopplerUncertainty {
        dH40 = 0,
        dH20 = 1,
        dH10 = 2,
        dH5 = 3,
        #[rasn(identifier = "dH2-5")]
        dH2_5 = 4,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSExtraDopplerIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSExtraDopplerIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSExtraDopplerIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSExtraDopplerIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSExtraDopplerIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSExtraDopplerIeExtensions(
        pub SequenceOf<AnonymousGANSSExtraDopplerIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-ExtraDoppler")]
    #[non_exhaustive]
    pub struct GANSSExtraDoppler {
        #[rasn(value("-42..=21"), identifier = "dopplerFirstOrder")]
        pub doppler_first_order: i8,
        #[rasn(identifier = "dopplerUncertainty")]
        pub doppler_uncertainty: GANSSExtraDopplerDopplerUncertainty,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GANSSExtraDopplerIeExtensions>,
    }
    impl GANSSExtraDoppler {
        pub fn new(
            doppler_first_order: i8,
            doppler_uncertainty: GANSSExtraDopplerDopplerUncertainty,
            ie_extensions: Option<GANSSExtraDopplerIeExtensions>,
        ) -> Self {
            Self {
                doppler_first_order,
                doppler_uncertainty,
                ie_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum GANSSExtraDopplerExtensionDopplerUncertaintyExtension {
        dH60 = 0,
        dH80 = 1,
        dH100 = 2,
        dH120 = 3,
        noInformation = 4,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSExtraDopplerExtensionIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSExtraDopplerExtensionIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSExtraDopplerExtensionIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSExtraDopplerExtensionIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSExtraDopplerExtensionIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSExtraDopplerExtensionIeExtensions(
        pub SequenceOf<AnonymousGANSSExtraDopplerExtensionIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-ExtraDopplerExtension")]
    #[non_exhaustive]
    pub struct GANSSExtraDopplerExtension {
        #[rasn(value("-42..=21"), identifier = "dopplerFirstOrder")]
        pub doppler_first_order: i8,
        #[rasn(identifier = "dopplerUncertaintyExtension")]
        pub doppler_uncertainty_extension: GANSSExtraDopplerExtensionDopplerUncertaintyExtension,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GANSSExtraDopplerExtensionIeExtensions>,
    }
    impl GANSSExtraDopplerExtension {
        pub fn new(
            doppler_first_order: i8,
            doppler_uncertainty_extension: GANSSExtraDopplerExtensionDopplerUncertaintyExtension,
            ie_extensions: Option<GANSSExtraDopplerExtensionIeExtensions>,
        ) -> Self {
            Self {
                doppler_first_order,
                doppler_uncertainty_extension,
                ie_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        delegate,
        size("1..=8"),
        identifier = "GANSS-GenericAssistanceDataList"
    )]
    pub struct GANSSGenericAssistanceDataList(pub SequenceOf<GANSSGenericAssistanceData>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousAnonymousGANSSGenericMeasurementInfoIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousAnonymousGANSSGenericMeasurementInfoIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousAnonymousGANSSGenericMeasurementInfoIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousAnonymousGANSSGenericMeasurementInfoIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousAnonymousGANSSGenericMeasurementInfoIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct AnonymousGANSSGenericMeasurementInfoIeExtensions(
        pub SequenceOf<AnonymousAnonymousGANSSGenericMeasurementInfoIeExtensions>,
    );
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    #[non_exhaustive]
    pub struct AnonymousGANSSGenericMeasurementInfo {
        #[rasn(identifier = "ganssId")]
        pub ganss_id: Option<GANSSID>,
        #[rasn(identifier = "ganssMeasurementSignalList")]
        pub ganss_measurement_signal_list: GANSSMeasurementSignalList,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<AnonymousGANSSGenericMeasurementInfoIeExtensions>,
    }
    impl AnonymousGANSSGenericMeasurementInfo {
        pub fn new(
            ganss_id: Option<GANSSID>,
            ganss_measurement_signal_list: GANSSMeasurementSignalList,
            ie_extensions: Option<AnonymousGANSSGenericMeasurementInfoIeExtensions>,
        ) -> Self {
            Self {
                ganss_id,
                ganss_measurement_signal_list,
                ie_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=8"), identifier = "GANSS-GenericMeasurementInfo")]
    pub struct GANSSGenericMeasurementInfo(pub SequenceOf<AnonymousGANSSGenericMeasurementInfo>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSIonosphereRegionalStormFlagsIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSIonosphereRegionalStormFlagsIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSIonosphereRegionalStormFlagsIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSIonosphereRegionalStormFlagsIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSIonosphereRegionalStormFlagsIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSIonosphereRegionalStormFlagsIeExtensions(
        pub SequenceOf<AnonymousGANSSIonosphereRegionalStormFlagsIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-IonosphereRegionalStormFlags")]
    #[non_exhaustive]
    pub struct GANSSIonosphereRegionalStormFlags {
        #[rasn(identifier = "storm-flag-one")]
        pub storm_flag_one: bool,
        #[rasn(identifier = "storm-flag-two")]
        pub storm_flag_two: bool,
        #[rasn(identifier = "storm-flag-three")]
        pub storm_flag_three: bool,
        #[rasn(identifier = "storm-flag-four")]
        pub storm_flag_four: bool,
        #[rasn(identifier = "storm-flag-five")]
        pub storm_flag_five: bool,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GANSSIonosphereRegionalStormFlagsIeExtensions>,
    }
    impl GANSSIonosphereRegionalStormFlags {
        pub fn new(
            storm_flag_one: bool,
            storm_flag_two: bool,
            storm_flag_three: bool,
            storm_flag_four: bool,
            storm_flag_five: bool,
            ie_extensions: Option<GANSSIonosphereRegionalStormFlagsIeExtensions>,
        ) -> Self {
            Self {
                storm_flag_one,
                storm_flag_two,
                storm_flag_three,
                storm_flag_four,
                storm_flag_five,
                ie_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSIonosphericModelIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSIonosphericModelIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSIonosphericModelIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSIonosphericModelIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSIonosphericModelIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSIonosphericModelIeExtensions(
        pub SequenceOf<AnonymousGANSSIonosphericModelIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-Ionospheric-Model")]
    #[non_exhaustive]
    pub struct GANSSIonosphericModel {
        #[rasn(size("11"), identifier = "alpha-zero-ionos")]
        pub alpha_zero_ionos: BitString,
        #[rasn(size("11"), identifier = "alpha-one-ionos")]
        pub alpha_one_ionos: BitString,
        #[rasn(size("14"), identifier = "alpha-two-ionos")]
        pub alpha_two_ionos: BitString,
        #[rasn(identifier = "gANSS-IonosphereRegionalStormFlags")]
        pub g_anss_ionosphere_regional_storm_flags: Option<GANSSIonosphereRegionalStormFlags>,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GANSSIonosphericModelIeExtensions>,
    }
    impl GANSSIonosphericModel {
        pub fn new(
            alpha_zero_ionos: BitString,
            alpha_one_ionos: BitString,
            alpha_two_ionos: BitString,
            g_anss_ionosphere_regional_storm_flags: Option<GANSSIonosphereRegionalStormFlags>,
            ie_extensions: Option<GANSSIonosphericModelIeExtensions>,
        ) -> Self {
            Self {
                alpha_zero_ionos,
                alpha_one_ionos,
                alpha_two_ionos,
                g_anss_ionosphere_regional_storm_flags,
                ie_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSKeplerianParametersAlmIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSKeplerianParametersAlmIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSKeplerianParametersAlmIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSKeplerianParametersAlmIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSKeplerianParametersAlmIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSKeplerianParametersAlmIeExtensions(
        pub SequenceOf<AnonymousGANSSKeplerianParametersAlmIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-KeplerianParametersAlm")]
    #[non_exhaustive]
    pub struct GANSSKeplerianParametersAlm {
        #[rasn(value("0..=1023"), identifier = "t-oa")]
        pub t_oa: u16,
        #[rasn(value("0..=15"), identifier = "iod-a")]
        pub iod_a: u8,
        #[rasn(identifier = "gANSS-SatelliteInformationKP")]
        pub g_anss_satellite_information_kp: GANSSSatelliteInformationKP,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GANSSKeplerianParametersAlmIeExtensions>,
    }
    impl GANSSKeplerianParametersAlm {
        pub fn new(
            t_oa: u16,
            iod_a: u8,
            g_anss_satellite_information_kp: GANSSSatelliteInformationKP,
            ie_extensions: Option<GANSSKeplerianParametersAlmIeExtensions>,
        ) -> Self {
            Self {
                t_oa,
                iod_a,
                g_anss_satellite_information_kp,
                ie_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSKeplerianParametersOrbIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSKeplerianParametersOrbIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSKeplerianParametersOrbIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSKeplerianParametersOrbIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSKeplerianParametersOrbIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSKeplerianParametersOrbIeExtensions(
        pub SequenceOf<AnonymousGANSSKeplerianParametersOrbIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-KeplerianParametersOrb")]
    #[non_exhaustive]
    pub struct GANSSKeplerianParametersOrb {
        #[rasn(size("14"), identifier = "toe-nav")]
        pub toe_nav: BitString,
        #[rasn(size("32"), identifier = "ganss-omega-nav")]
        pub ganss_omega_nav: BitString,
        #[rasn(size("16"), identifier = "delta-n-nav")]
        pub delta_n_nav: BitString,
        #[rasn(size("32"), identifier = "m-zero-nav")]
        pub m_zero_nav: BitString,
        #[rasn(size("24"), identifier = "omegadot-nav")]
        pub omegadot_nav: BitString,
        #[rasn(size("32"), identifier = "ganss-e-nav")]
        pub ganss_e_nav: BitString,
        #[rasn(size("14"), identifier = "idot-nav")]
        pub idot_nav: BitString,
        #[rasn(size("32"), identifier = "a-sqrt-nav")]
        pub a_sqrt_nav: BitString,
        #[rasn(size("32"), identifier = "i-zero-nav")]
        pub i_zero_nav: BitString,
        #[rasn(size("32"), identifier = "omega-zero-nav")]
        pub omega_zero_nav: BitString,
        #[rasn(size("16"), identifier = "c-rs-nav")]
        pub c_rs_nav: BitString,
        #[rasn(size("16"), identifier = "c-is-nav")]
        pub c_is_nav: BitString,
        #[rasn(size("16"), identifier = "c-us-nav")]
        pub c_us_nav: BitString,
        #[rasn(size("16"), identifier = "c-rc-nav")]
        pub c_rc_nav: BitString,
        #[rasn(size("16"), identifier = "c-ic-nav")]
        pub c_ic_nav: BitString,
        #[rasn(size("16"), identifier = "c-uc-nav")]
        pub c_uc_nav: BitString,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GANSSKeplerianParametersOrbIeExtensions>,
    }
    impl GANSSKeplerianParametersOrb {
        pub fn new(
            toe_nav: BitString,
            ganss_omega_nav: BitString,
            delta_n_nav: BitString,
            m_zero_nav: BitString,
            omegadot_nav: BitString,
            ganss_e_nav: BitString,
            idot_nav: BitString,
            a_sqrt_nav: BitString,
            i_zero_nav: BitString,
            omega_zero_nav: BitString,
            c_rs_nav: BitString,
            c_is_nav: BitString,
            c_us_nav: BitString,
            c_rc_nav: BitString,
            c_ic_nav: BitString,
            c_uc_nav: BitString,
            ie_extensions: Option<GANSSKeplerianParametersOrbIeExtensions>,
        ) -> Self {
            Self {
                toe_nav,
                ganss_omega_nav,
                delta_n_nav,
                m_zero_nav,
                omegadot_nav,
                ganss_e_nav,
                idot_nav,
                a_sqrt_nav,
                i_zero_nav,
                omega_zero_nav,
                c_rs_nav,
                c_is_nav,
                c_us_nav,
                c_rc_nav,
                c_ic_nav,
                c_uc_nav,
                ie_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    #[non_exhaustive]
    pub enum GANSSMeasuredResultsReferenceTime {
        utranReferenceTime(UTRANGANSSReferenceTimeUL),
        ganssReferenceTimeOnly(GANSSReferenceTimeOnly),
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSMeasuredResultsIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSMeasuredResultsIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSMeasuredResultsIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSMeasuredResultsIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSMeasuredResultsIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSMeasuredResultsIeExtensions(
        pub SequenceOf<AnonymousGANSSMeasuredResultsIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-MeasuredResults")]
    #[non_exhaustive]
    pub struct GANSSMeasuredResults {
        #[rasn(identifier = "referenceTime")]
        pub reference_time: GANSSMeasuredResultsReferenceTime,
        #[rasn(identifier = "ganssGenericMeasurementInfo")]
        pub ganss_generic_measurement_info: GANSSGenericMeasurementInfo,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GANSSMeasuredResultsIeExtensions>,
    }
    impl GANSSMeasuredResults {
        pub fn new(
            reference_time: GANSSMeasuredResultsReferenceTime,
            ganss_generic_measurement_info: GANSSGenericMeasurementInfo,
            ie_extensions: Option<GANSSMeasuredResultsIeExtensions>,
        ) -> Self {
            Self {
                reference_time,
                ganss_generic_measurement_info,
                ie_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=3"), identifier = "GANSS-MeasuredResultsList")]
    pub struct GANSSMeasuredResultsList(pub SequenceOf<GANSSMeasuredResults>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"), identifier = "GANSS-MeasurementParameters")]
    pub struct GANSSMeasurementParameters(pub SequenceOf<GANSSMeasurementParametersItem>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum GANSSMeasurementParametersItemMultipathIndicator {
        nM = 0,
        low = 1,
        medium = 2,
        high = 3,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSMeasurementParametersItemIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSMeasurementParametersItemIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSMeasurementParametersItemIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSMeasurementParametersItemIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSMeasurementParametersItemIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSMeasurementParametersItemIeExtensions(
        pub SequenceOf<AnonymousGANSSMeasurementParametersItemIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-MeasurementParametersItem")]
    #[non_exhaustive]
    pub struct GANSSMeasurementParametersItem {
        #[rasn(value("0..=63"), identifier = "satId")]
        pub sat_id: u8,
        #[rasn(value("0..=63"), identifier = "cToNzero")]
        pub c_to_nzero: u8,
        #[rasn(identifier = "multipathIndicator")]
        pub multipath_indicator: GANSSMeasurementParametersItemMultipathIndicator,
        #[rasn(size("2"), identifier = "carrierQualityIndication")]
        pub carrier_quality_indication: Option<BitString>,
        #[rasn(value("0..=2097151"), identifier = "ganssCodePhase")]
        pub ganss_code_phase: u32,
        #[rasn(value("0..=63"), identifier = "ganssIntegerCodePhase")]
        pub ganss_integer_code_phase: Option<u8>,
        #[rasn(value("0..=63"), identifier = "codePhaseRmsError")]
        pub code_phase_rms_error: u8,
        #[rasn(value("-32768..=32767"))]
        pub doppler: i16,
        #[rasn(value("0..=33554431"))]
        pub adr: Option<u32>,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GANSSMeasurementParametersItemIeExtensions>,
    }
    impl GANSSMeasurementParametersItem {
        pub fn new(
            sat_id: u8,
            c_to_nzero: u8,
            multipath_indicator: GANSSMeasurementParametersItemMultipathIndicator,
            carrier_quality_indication: Option<BitString>,
            ganss_code_phase: u32,
            ganss_integer_code_phase: Option<u8>,
            code_phase_rms_error: u8,
            doppler: i16,
            adr: Option<u32>,
            ie_extensions: Option<GANSSMeasurementParametersItemIeExtensions>,
        ) -> Self {
            Self {
                sat_id,
                c_to_nzero,
                multipath_indicator,
                carrier_quality_indication,
                ganss_code_phase,
                ganss_integer_code_phase,
                code_phase_rms_error,
                doppler,
                adr,
                ie_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum GANSSNavigationModelNonBroadcastIndication {
        #[rasn(identifier = "true")]
        R_true = 0,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSNavigationModelIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSNavigationModelIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSNavigationModelIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSNavigationModelIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSNavigationModelIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSNavigationModelIeExtensions(
        pub SequenceOf<AnonymousGANSSNavigationModelIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-Navigation-Model")]
    #[non_exhaustive]
    pub struct GANSSNavigationModel {
        #[rasn(identifier = "non-broadcastIndication")]
        pub non_broadcast_indication: Option<GANSSNavigationModelNonBroadcastIndication>,
        #[rasn(identifier = "ganssSatInfoNav")]
        pub ganss_sat_info_nav: GANSSSatInfoNav,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GANSSNavigationModelIeExtensions>,
    }
    impl GANSSNavigationModel {
        pub fn new(
            non_broadcast_indication: Option<GANSSNavigationModelNonBroadcastIndication>,
            ganss_sat_info_nav: GANSSSatInfoNav,
            ie_extensions: Option<GANSSNavigationModelIeExtensions>,
        ) -> Self {
            Self {
                non_broadcast_indication,
                ganss_sat_info_nav,
                ie_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags, identifier = "GANSS-Orbit-Model")]
    #[non_exhaustive]
    pub enum GANSSOrbitModel {
        #[rasn(identifier = "gANSS-keplerianParameters")]
        gANSS_keplerianParameters(GANSSKeplerianParametersOrb),
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=9"), identifier = "GANSS-PositioningDataSet")]
    pub struct GANSSPositioningDataSet(pub SequenceOf<GANSSPositioningMethodAndUsage>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSPositioningInstructionsIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSPositioningInstructionsIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSPositioningInstructionsIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSPositioningInstructionsIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSPositioningInstructionsIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSPositioningInstructionsIEExtensions(
        pub SequenceOf<AnonymousGANSSPositioningInstructionsIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-PositioningInstructions")]
    #[non_exhaustive]
    pub struct GANSSPositioningInstructions {
        #[rasn(identifier = "horizontalAccuracyCode")]
        pub horizontal_accuracy_code: Option<HorizontalAccuracyCode>,
        #[rasn(identifier = "verticalAccuracyCode")]
        pub vertical_accuracy_code: Option<VerticalAccuracyCode>,
        #[rasn(size("8"), identifier = "ganssTimingOfCellWanted")]
        pub ganss_timing_of_cell_wanted: BitString,
        #[rasn(size("8"), identifier = "additionalAssistanceDataRequest")]
        pub additional_assistance_data_request: BitString,
        #[rasn(identifier = "measurementValidity")]
        pub measurement_validity: Option<MeasurementValidity>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<GANSSPositioningInstructionsIEExtensions>,
    }
    impl GANSSPositioningInstructions {
        pub fn new(
            horizontal_accuracy_code: Option<HorizontalAccuracyCode>,
            vertical_accuracy_code: Option<VerticalAccuracyCode>,
            ganss_timing_of_cell_wanted: BitString,
            additional_assistance_data_request: BitString,
            measurement_validity: Option<MeasurementValidity>,
            i_e_extensions: Option<GANSSPositioningInstructionsIEExtensions>,
        ) -> Self {
            Self {
                horizontal_accuracy_code,
                vertical_accuracy_code,
                ganss_timing_of_cell_wanted,
                additional_assistance_data_request,
                measurement_validity,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "GANSS-PositioningMethodAndUsage")]
    pub struct GANSSPositioningMethodAndUsage(pub FixedOctetString<1usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"), identifier = "GANSS-Real-Time-Integrity")]
    pub struct GANSSRealTimeIntegrity(pub SequenceOf<GANSSRealTimeInformationItem>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSRealTimeInformationItemIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSRealTimeInformationItemIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSRealTimeInformationItemIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSRealTimeInformationItemIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSRealTimeInformationItemIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSRealTimeInformationItemIeExtensions(
        pub SequenceOf<AnonymousGANSSRealTimeInformationItemIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-RealTimeInformationItem")]
    #[non_exhaustive]
    pub struct GANSSRealTimeInformationItem {
        #[rasn(value("0..=63"), identifier = "bad-ganss-satId")]
        pub bad_ganss_sat_id: u8,
        #[rasn(size("8"), identifier = "bad-ganss-signalId")]
        pub bad_ganss_signal_id: Option<BitString>,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GANSSRealTimeInformationItemIeExtensions>,
    }
    impl GANSSRealTimeInformationItem {
        pub fn new(
            bad_ganss_sat_id: u8,
            bad_ganss_signal_id: Option<BitString>,
            ie_extensions: Option<GANSSRealTimeInformationItemIeExtensions>,
        ) -> Self {
            Self {
                bad_ganss_sat_id,
                bad_ganss_signal_id,
                ie_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSReferenceLocationIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSReferenceLocationIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSReferenceLocationIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSReferenceLocationIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSReferenceLocationIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSReferenceLocationIEExtensions(
        pub SequenceOf<AnonymousGANSSReferenceLocationIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-Reference-Location")]
    #[non_exhaustive]
    pub struct GANSSReferenceLocation {
        #[rasn(identifier = "ue-PositionEstimate")]
        pub ue_position_estimate: UEPositionEstimate,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<GANSSReferenceLocationIEExtensions>,
    }
    impl GANSSReferenceLocation {
        pub fn new(
            ue_position_estimate: UEPositionEstimate,
            i_e_extensions: Option<GANSSReferenceLocationIEExtensions>,
        ) -> Self {
            Self {
                ue_position_estimate,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSReferenceTimeIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSReferenceTimeIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSReferenceTimeIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSReferenceTimeIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSReferenceTimeIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSReferenceTimeIeExtensions(
        pub SequenceOf<AnonymousGANSSReferenceTimeIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-Reference-Time")]
    #[non_exhaustive]
    pub struct GANSSReferenceTime {
        #[rasn(value("0..=8191"), identifier = "ganssDay")]
        pub ganss_day: Option<u16>,
        #[rasn(value("0..=86399"), identifier = "ganssTod")]
        pub ganss_tod: u32,
        #[rasn(value("0..=127"), identifier = "ganssTodUncertainty")]
        pub ganss_tod_uncertainty: Option<u8>,
        #[rasn(identifier = "ganssTimeId")]
        pub ganss_time_id: Option<GANSSID>,
        #[rasn(identifier = "utran-ganssreferenceTime")]
        pub utran_ganssreference_time: Option<UTRANGANSSReferenceTimeDL>,
        #[rasn(identifier = "tutran-ganss-driftRate")]
        pub tutran_ganss_drift_rate: Option<TUTRANGANSSDriftRate>,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GANSSReferenceTimeIeExtensions>,
    }
    impl GANSSReferenceTime {
        pub fn new(
            ganss_day: Option<u16>,
            ganss_tod: u32,
            ganss_tod_uncertainty: Option<u8>,
            ganss_time_id: Option<GANSSID>,
            utran_ganssreference_time: Option<UTRANGANSSReferenceTimeDL>,
            tutran_ganss_drift_rate: Option<TUTRANGANSSDriftRate>,
            ie_extensions: Option<GANSSReferenceTimeIeExtensions>,
        ) -> Self {
            Self {
                ganss_day,
                ganss_tod,
                ganss_tod_uncertainty,
                ganss_time_id,
                utran_ganssreference_time,
                tutran_ganss_drift_rate,
                ie_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSReferenceTimeOnlyIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSReferenceTimeOnlyIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSReferenceTimeOnlyIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSReferenceTimeOnlyIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSReferenceTimeOnlyIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSReferenceTimeOnlyIEExtensions(
        pub SequenceOf<AnonymousGANSSReferenceTimeOnlyIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-Reference-Time-Only")]
    #[non_exhaustive]
    pub struct GANSSReferenceTimeOnly {
        #[rasn(value("0..=3599999"), identifier = "ganssTODmsec")]
        pub ganss_todmsec: u32,
        #[rasn(identifier = "ganssTimeID")]
        pub ganss_time_id: Option<GANSSID>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<GANSSReferenceTimeOnlyIEExtensions>,
    }
    impl GANSSReferenceTimeOnly {
        pub fn new(
            ganss_todmsec: u32,
            ganss_time_id: Option<GANSSID>,
            i_e_extensions: Option<GANSSReferenceTimeOnlyIEExtensions>,
        ) -> Self {
            Self {
                ganss_todmsec,
                ganss_time_id,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSReferenceMeasurementInfoIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSReferenceMeasurementInfoIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSReferenceMeasurementInfoIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSReferenceMeasurementInfoIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSReferenceMeasurementInfoIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSReferenceMeasurementInfoIeExtensions(
        pub SequenceOf<AnonymousGANSSReferenceMeasurementInfoIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-ReferenceMeasurementInfo")]
    #[non_exhaustive]
    pub struct GANSSReferenceMeasurementInfo {
        #[rasn(identifier = "ganssSignalId")]
        pub ganss_signal_id: Option<GANSSSignalID>,
        #[rasn(identifier = "satelliteInformation")]
        pub satellite_information: GANSSSatelliteInformation,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GANSSReferenceMeasurementInfoIeExtensions>,
    }
    impl GANSSReferenceMeasurementInfo {
        pub fn new(
            ganss_signal_id: Option<GANSSSignalID>,
            satellite_information: GANSSSatelliteInformation,
            ie_extensions: Option<GANSSReferenceMeasurementInfoIeExtensions>,
        ) -> Self {
            Self {
                ganss_signal_id,
                satellite_information,
                ie_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSReferenceTimeOnlyIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSReferenceTimeOnlyIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSReferenceTimeOnlyIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSReferenceTimeOnlyIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSReferenceTimeOnlyIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSReferenceTimeOnlyIeExtensions(
        pub SequenceOf<AnonymousGANSSReferenceTimeOnlyIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSSATInfoAlmanacGLOkpIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSSATInfoAlmanacGLOkpIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSSATInfoAlmanacGLOkpIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSSATInfoAlmanacGLOkpIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSSATInfoAlmanacGLOkpIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSSATInfoAlmanacGLOkpIeExtensions(
        pub SequenceOf<AnonymousGANSSSATInfoAlmanacGLOkpIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-SAT-Info-Almanac-GLOkp")]
    #[non_exhaustive]
    pub struct GANSSSATInfoAlmanacGLOkp {
        #[rasn(size("11"), identifier = "gloAlmNA")]
        pub glo_alm_na: BitString,
        #[rasn(size("5"), identifier = "gloAlmnA")]
        pub glo_almn_a: BitString,
        #[rasn(size("5"), identifier = "gloAlmHA")]
        pub glo_alm_ha: BitString,
        #[rasn(size("21"), identifier = "gloAlmLambdaA")]
        pub glo_alm_lambda_a: BitString,
        #[rasn(size("21"), identifier = "gloAlmTlambdaA")]
        pub glo_alm_tlambda_a: BitString,
        #[rasn(size("18"), identifier = "gloAlmDeltaIA")]
        pub glo_alm_delta_ia: BitString,
        #[rasn(size("22"), identifier = "gloAkmDeltaTA")]
        pub glo_akm_delta_ta: BitString,
        #[rasn(size("7"), identifier = "gloAlmDeltaTdotA")]
        pub glo_alm_delta_tdot_a: BitString,
        #[rasn(size("15"), identifier = "gloAlmEpsilonA")]
        pub glo_alm_epsilon_a: BitString,
        #[rasn(size("16"), identifier = "gloAlmOmegaA")]
        pub glo_alm_omega_a: BitString,
        #[rasn(size("10"), identifier = "gloAlmTauA")]
        pub glo_alm_tau_a: BitString,
        #[rasn(size("1"), identifier = "gloAlmCA")]
        pub glo_alm_ca: BitString,
        #[rasn(size("2"), identifier = "gloAlmMA")]
        pub glo_alm_ma: Option<BitString>,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GANSSSATInfoAlmanacGLOkpIeExtensions>,
    }
    impl GANSSSATInfoAlmanacGLOkp {
        pub fn new(
            glo_alm_na: BitString,
            glo_almn_a: BitString,
            glo_alm_ha: BitString,
            glo_alm_lambda_a: BitString,
            glo_alm_tlambda_a: BitString,
            glo_alm_delta_ia: BitString,
            glo_akm_delta_ta: BitString,
            glo_alm_delta_tdot_a: BitString,
            glo_alm_epsilon_a: BitString,
            glo_alm_omega_a: BitString,
            glo_alm_tau_a: BitString,
            glo_alm_ca: BitString,
            glo_alm_ma: Option<BitString>,
            ie_extensions: Option<GANSSSATInfoAlmanacGLOkpIeExtensions>,
        ) -> Self {
            Self {
                glo_alm_na,
                glo_almn_a,
                glo_alm_ha,
                glo_alm_lambda_a,
                glo_alm_tlambda_a,
                glo_alm_delta_ia,
                glo_akm_delta_ta,
                glo_alm_delta_tdot_a,
                glo_alm_epsilon_a,
                glo_alm_omega_a,
                glo_alm_tau_a,
                glo_alm_ca,
                glo_alm_ma,
                ie_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        delegate,
        size("1..=36"),
        identifier = "GANSS-SAT-Info-Almanac-GLOkpList"
    )]
    pub struct GANSSSATInfoAlmanacGLOkpList(pub SequenceOf<GANSSSATInfoAlmanacGLOkp>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSSATInfoAlmanacMIDIkpIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSSATInfoAlmanacMIDIkpIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSSATInfoAlmanacMIDIkpIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSSATInfoAlmanacMIDIkpIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSSATInfoAlmanacMIDIkpIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSSATInfoAlmanacMIDIkpIeExtensions(
        pub SequenceOf<AnonymousGANSSSATInfoAlmanacMIDIkpIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-SAT-Info-Almanac-MIDIkp")]
    #[non_exhaustive]
    pub struct GANSSSATInfoAlmanacMIDIkp {
        #[rasn(value("0..=63"), identifier = "svID")]
        pub sv_id: u8,
        #[rasn(size("11"), identifier = "midiAlmE")]
        pub midi_alm_e: BitString,
        #[rasn(size("11"), identifier = "midiAlmDeltaI")]
        pub midi_alm_delta_i: BitString,
        #[rasn(size("11"), identifier = "midiAlmOmegaDot")]
        pub midi_alm_omega_dot: BitString,
        #[rasn(size("17"), identifier = "midiAlmSqrtA")]
        pub midi_alm_sqrt_a: BitString,
        #[rasn(size("16"), identifier = "midiAlmOmega0")]
        pub midi_alm_omega0: BitString,
        #[rasn(size("16"), identifier = "midiAlmOmega")]
        pub midi_alm_omega: BitString,
        #[rasn(size("16"), identifier = "midiAlmMo")]
        pub midi_alm_mo: BitString,
        #[rasn(size("11"), identifier = "midiAlmaf0")]
        pub midi_almaf0: BitString,
        #[rasn(size("10"), identifier = "midiAlmaf1")]
        pub midi_almaf1: BitString,
        #[rasn(size("1"), identifier = "midiAlmL1Health")]
        pub midi_alm_l1_health: BitString,
        #[rasn(size("1"), identifier = "midiAlmL2Health")]
        pub midi_alm_l2_health: BitString,
        #[rasn(size("1"), identifier = "midiAlmL5Health")]
        pub midi_alm_l5_health: BitString,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GANSSSATInfoAlmanacMIDIkpIeExtensions>,
    }
    impl GANSSSATInfoAlmanacMIDIkp {
        pub fn new(
            sv_id: u8,
            midi_alm_e: BitString,
            midi_alm_delta_i: BitString,
            midi_alm_omega_dot: BitString,
            midi_alm_sqrt_a: BitString,
            midi_alm_omega0: BitString,
            midi_alm_omega: BitString,
            midi_alm_mo: BitString,
            midi_almaf0: BitString,
            midi_almaf1: BitString,
            midi_alm_l1_health: BitString,
            midi_alm_l2_health: BitString,
            midi_alm_l5_health: BitString,
            ie_extensions: Option<GANSSSATInfoAlmanacMIDIkpIeExtensions>,
        ) -> Self {
            Self {
                sv_id,
                midi_alm_e,
                midi_alm_delta_i,
                midi_alm_omega_dot,
                midi_alm_sqrt_a,
                midi_alm_omega0,
                midi_alm_omega,
                midi_alm_mo,
                midi_almaf0,
                midi_almaf1,
                midi_alm_l1_health,
                midi_alm_l2_health,
                midi_alm_l5_health,
                ie_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        delegate,
        size("1..=36"),
        identifier = "GANSS-SAT-Info-Almanac-MIDIkpList"
    )]
    pub struct GANSSSATInfoAlmanacMIDIkpList(pub SequenceOf<GANSSSATInfoAlmanacMIDIkp>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSSATInfoAlmanacNAVkpIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSSATInfoAlmanacNAVkpIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSSATInfoAlmanacNAVkpIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSSATInfoAlmanacNAVkpIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSSATInfoAlmanacNAVkpIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSSATInfoAlmanacNAVkpIeExtensions(
        pub SequenceOf<AnonymousGANSSSATInfoAlmanacNAVkpIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-SAT-Info-Almanac-NAVkp")]
    #[non_exhaustive]
    pub struct GANSSSATInfoAlmanacNAVkp {
        #[rasn(value("0..=63"), identifier = "svID")]
        pub sv_id: u8,
        #[rasn(size("16"), identifier = "navAlmE")]
        pub nav_alm_e: BitString,
        #[rasn(size("16"), identifier = "navAlmDeltaI")]
        pub nav_alm_delta_i: BitString,
        #[rasn(size("16"), identifier = "navAlmOMEGADOT")]
        pub nav_alm_omegadot: BitString,
        #[rasn(size("8"), identifier = "navAlmSVHealth")]
        pub nav_alm_svhealth: BitString,
        #[rasn(size("24"), identifier = "navAlmSqrtA")]
        pub nav_alm_sqrt_a: BitString,
        #[rasn(size("24"), identifier = "navAlmOMEGAo")]
        pub nav_alm_omegao: BitString,
        #[rasn(size("24"), identifier = "navAlmOmega")]
        pub nav_alm_omega: BitString,
        #[rasn(size("24"), identifier = "navAlmMo")]
        pub nav_alm_mo: BitString,
        #[rasn(size("11"), identifier = "navAlmaf0")]
        pub nav_almaf0: BitString,
        #[rasn(size("11"), identifier = "navAlmaf1")]
        pub nav_almaf1: BitString,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GANSSSATInfoAlmanacNAVkpIeExtensions>,
    }
    impl GANSSSATInfoAlmanacNAVkp {
        pub fn new(
            sv_id: u8,
            nav_alm_e: BitString,
            nav_alm_delta_i: BitString,
            nav_alm_omegadot: BitString,
            nav_alm_svhealth: BitString,
            nav_alm_sqrt_a: BitString,
            nav_alm_omegao: BitString,
            nav_alm_omega: BitString,
            nav_alm_mo: BitString,
            nav_almaf0: BitString,
            nav_almaf1: BitString,
            ie_extensions: Option<GANSSSATInfoAlmanacNAVkpIeExtensions>,
        ) -> Self {
            Self {
                sv_id,
                nav_alm_e,
                nav_alm_delta_i,
                nav_alm_omegadot,
                nav_alm_svhealth,
                nav_alm_sqrt_a,
                nav_alm_omegao,
                nav_alm_omega,
                nav_alm_mo,
                nav_almaf0,
                nav_almaf1,
                ie_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        delegate,
        size("1..=36"),
        identifier = "GANSS-SAT-Info-Almanac-NAVkpList"
    )]
    pub struct GANSSSATInfoAlmanacNAVkpList(pub SequenceOf<GANSSSATInfoAlmanacNAVkp>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSSATInfoAlmanacREDkpIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSSATInfoAlmanacREDkpIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSSATInfoAlmanacREDkpIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSSATInfoAlmanacREDkpIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSSATInfoAlmanacREDkpIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSSATInfoAlmanacREDkpIeExtensions(
        pub SequenceOf<AnonymousGANSSSATInfoAlmanacREDkpIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-SAT-Info-Almanac-REDkp")]
    #[non_exhaustive]
    pub struct GANSSSATInfoAlmanacREDkp {
        #[rasn(value("0..=63"), identifier = "svID")]
        pub sv_id: u8,
        #[rasn(size("8"), identifier = "redAlmDeltaA")]
        pub red_alm_delta_a: BitString,
        #[rasn(size("7"), identifier = "redAlmOmega0")]
        pub red_alm_omega0: BitString,
        #[rasn(size("7"), identifier = "redAlmPhi0")]
        pub red_alm_phi0: BitString,
        #[rasn(size("1"), identifier = "redAlmL1Health")]
        pub red_alm_l1_health: BitString,
        #[rasn(size("1"), identifier = "redAlmL2Health")]
        pub red_alm_l2_health: BitString,
        #[rasn(size("1"), identifier = "redAlmL5Health")]
        pub red_alm_l5_health: BitString,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GANSSSATInfoAlmanacREDkpIeExtensions>,
    }
    impl GANSSSATInfoAlmanacREDkp {
        pub fn new(
            sv_id: u8,
            red_alm_delta_a: BitString,
            red_alm_omega0: BitString,
            red_alm_phi0: BitString,
            red_alm_l1_health: BitString,
            red_alm_l2_health: BitString,
            red_alm_l5_health: BitString,
            ie_extensions: Option<GANSSSATInfoAlmanacREDkpIeExtensions>,
        ) -> Self {
            Self {
                sv_id,
                red_alm_delta_a,
                red_alm_omega0,
                red_alm_phi0,
                red_alm_l1_health,
                red_alm_l2_health,
                red_alm_l5_health,
                ie_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        delegate,
        size("1..=36"),
        identifier = "GANSS-SAT-Info-Almanac-REDkpList"
    )]
    pub struct GANSSSATInfoAlmanacREDkpList(pub SequenceOf<GANSSSATInfoAlmanacREDkp>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSSATInfoAlmanacSBASecefIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSSATInfoAlmanacSBASecefIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSSATInfoAlmanacSBASecefIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSSATInfoAlmanacSBASecefIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSSATInfoAlmanacSBASecefIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSSATInfoAlmanacSBASecefIeExtensions(
        pub SequenceOf<AnonymousGANSSSATInfoAlmanacSBASecefIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-SAT-Info-Almanac-SBASecef")]
    #[non_exhaustive]
    pub struct GANSSSATInfoAlmanacSBASecef {
        #[rasn(size("2"), identifier = "sbasAlmDataID")]
        pub sbas_alm_data_id: BitString,
        #[rasn(value("0..=63"), identifier = "svID")]
        pub sv_id: u8,
        #[rasn(size("8"), identifier = "sbasAlmHealth")]
        pub sbas_alm_health: BitString,
        #[rasn(size("15"), identifier = "sbasAlmXg")]
        pub sbas_alm_xg: BitString,
        #[rasn(size("15"), identifier = "sbasAlmYg")]
        pub sbas_alm_yg: BitString,
        #[rasn(size("9"), identifier = "sbasAlmZg")]
        pub sbas_alm_zg: BitString,
        #[rasn(size("3"), identifier = "sbasAlmXgdot")]
        pub sbas_alm_xgdot: BitString,
        #[rasn(size("3"), identifier = "sbasAlmYgDot")]
        pub sbas_alm_yg_dot: BitString,
        #[rasn(size("4"), identifier = "sbasAlmZgDot")]
        pub sbas_alm_zg_dot: BitString,
        #[rasn(size("11"), identifier = "sbasAlmTo")]
        pub sbas_alm_to: BitString,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GANSSSATInfoAlmanacSBASecefIeExtensions>,
    }
    impl GANSSSATInfoAlmanacSBASecef {
        pub fn new(
            sbas_alm_data_id: BitString,
            sv_id: u8,
            sbas_alm_health: BitString,
            sbas_alm_xg: BitString,
            sbas_alm_yg: BitString,
            sbas_alm_zg: BitString,
            sbas_alm_xgdot: BitString,
            sbas_alm_yg_dot: BitString,
            sbas_alm_zg_dot: BitString,
            sbas_alm_to: BitString,
            ie_extensions: Option<GANSSSATInfoAlmanacSBASecefIeExtensions>,
        ) -> Self {
            Self {
                sbas_alm_data_id,
                sv_id,
                sbas_alm_health,
                sbas_alm_xg,
                sbas_alm_yg,
                sbas_alm_zg,
                sbas_alm_xgdot,
                sbas_alm_yg_dot,
                sbas_alm_zg_dot,
                sbas_alm_to,
                ie_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        delegate,
        size("1..=36"),
        identifier = "GANSS-SAT-Info-Almanac-SBASecefList"
    )]
    pub struct GANSSSATInfoAlmanacSBASecefList(pub SequenceOf<GANSSSATInfoAlmanacSBASecef>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "GANSS-SBAS-ID")]
    #[non_exhaustive]
    pub enum GANSSSBASID {
        waas = 0,
        egnos = 1,
        msas = 2,
        gagan = 3,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSSBASIDsIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSSBASIDsIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSSBASIDsIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSSBASIDsIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSSBASIDsIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSSBASIDsIEExtensions(pub SequenceOf<AnonymousGANSSSBASIDsIEExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-SBAS-IDs")]
    #[non_exhaustive]
    pub struct GANSSSBASIDs {
        #[rasn(size("8"), identifier = "ganss-sbas-ids")]
        pub ganss_sbas_ids: BitString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<GANSSSBASIDsIEExtensions>,
    }
    impl GANSSSBASIDs {
        pub fn new(
            ganss_sbas_ids: BitString,
            i_e_extensions: Option<GANSSSBASIDsIEExtensions>,
        ) -> Self {
            Self {
                ganss_sbas_ids,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousAnonymousGANSSSatInfoNavIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousAnonymousGANSSSatInfoNavIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousAnonymousGANSSSatInfoNavIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousAnonymousGANSSSatInfoNavIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousAnonymousGANSSSatInfoNavIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct AnonymousGANSSSatInfoNavIeExtensions(
        pub SequenceOf<AnonymousAnonymousGANSSSatInfoNavIeExtensions>,
    );
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    #[non_exhaustive]
    pub struct AnonymousGANSSSatInfoNav {
        #[rasn(value("0..=63"), identifier = "satId")]
        pub sat_id: u8,
        #[rasn(size("9"), identifier = "svHealth")]
        pub sv_health: BitString,
        #[rasn(size("10"))]
        pub iod: BitString,
        #[rasn(identifier = "ganssClockModel")]
        pub ganss_clock_model: GANSSClockModel,
        #[rasn(identifier = "ganssOrbitModel")]
        pub ganss_orbit_model: GANSSOrbitModel,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<AnonymousGANSSSatInfoNavIeExtensions>,
    }
    impl AnonymousGANSSSatInfoNav {
        pub fn new(
            sat_id: u8,
            sv_health: BitString,
            iod: BitString,
            ganss_clock_model: GANSSClockModel,
            ganss_orbit_model: GANSSOrbitModel,
            ie_extensions: Option<AnonymousGANSSSatInfoNavIeExtensions>,
        ) -> Self {
            Self {
                sat_id,
                sv_health,
                iod,
                ganss_clock_model,
                ganss_orbit_model,
                ie_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"), identifier = "GANSS-Sat-Info-Nav")]
    pub struct GANSSSatInfoNav(pub SequenceOf<AnonymousGANSSSatInfoNav>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSSatelliteClockModelItemIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSSatelliteClockModelItemIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSSatelliteClockModelItemIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSSatelliteClockModelItemIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSSatelliteClockModelItemIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSSatelliteClockModelItemIeExtensions(
        pub SequenceOf<AnonymousGANSSSatelliteClockModelItemIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-SatelliteClockModelItem")]
    #[non_exhaustive]
    pub struct GANSSSatelliteClockModelItem {
        #[rasn(size("14"), identifier = "t-oc")]
        pub t_oc: BitString,
        #[rasn(size("6"), identifier = "a-i2")]
        pub a_i2: BitString,
        #[rasn(size("21"), identifier = "a-i1")]
        pub a_i1: BitString,
        #[rasn(size("31"), identifier = "a-i0")]
        pub a_i0: BitString,
        #[rasn(size("10"), identifier = "t-gd")]
        pub t_gd: Option<BitString>,
        #[rasn(size("8"))]
        pub sisa: BitString,
        #[rasn(value("0..=3"), identifier = "model-id")]
        pub model_id: Option<u8>,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GANSSSatelliteClockModelItemIeExtensions>,
    }
    impl GANSSSatelliteClockModelItem {
        pub fn new(
            t_oc: BitString,
            a_i2: BitString,
            a_i1: BitString,
            a_i0: BitString,
            t_gd: Option<BitString>,
            sisa: BitString,
            model_id: Option<u8>,
            ie_extensions: Option<GANSSSatelliteClockModelItemIeExtensions>,
        ) -> Self {
            Self {
                t_oc,
                a_i2,
                a_i1,
                a_i0,
                t_gd,
                sisa,
                model_id,
                ie_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"), identifier = "GANSS-SatelliteInformation")]
    pub struct GANSSSatelliteInformation(pub SequenceOf<GANSSSatelliteInformationItem>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSSatelliteInformationItemIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSSatelliteInformationItemIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSSatelliteInformationItemIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSSatelliteInformationItemIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSSatelliteInformationItemIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSSatelliteInformationItemIeExtensions(
        pub SequenceOf<AnonymousGANSSSatelliteInformationItemIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-SatelliteInformationItem")]
    #[non_exhaustive]
    pub struct GANSSSatelliteInformationItem {
        #[rasn(value("0..=63"), identifier = "ganssSatId")]
        pub ganss_sat_id: u8,
        #[rasn(value("-2048..=2047"), identifier = "dopplerZeroOrder")]
        pub doppler_zero_order: i16,
        #[rasn(identifier = "extraDoppler")]
        pub extra_doppler: Option<GANSSExtraDoppler>,
        #[rasn(value("0..=1023"), identifier = "codePhase")]
        pub code_phase: u16,
        #[rasn(value("0..=127"), identifier = "integerCodePhase")]
        pub integer_code_phase: u8,
        #[rasn(value("0..=31"), identifier = "codePhaseSearchWindow")]
        pub code_phase_search_window: u8,
        #[rasn(identifier = "azimuthAndElevation")]
        pub azimuth_and_elevation: Option<GANSSAzimuthAndElevation>,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GANSSSatelliteInformationItemIeExtensions>,
    }
    impl GANSSSatelliteInformationItem {
        pub fn new(
            ganss_sat_id: u8,
            doppler_zero_order: i16,
            extra_doppler: Option<GANSSExtraDoppler>,
            code_phase: u16,
            integer_code_phase: u8,
            code_phase_search_window: u8,
            azimuth_and_elevation: Option<GANSSAzimuthAndElevation>,
            ie_extensions: Option<GANSSSatelliteInformationItemIeExtensions>,
        ) -> Self {
            Self {
                ganss_sat_id,
                doppler_zero_order,
                extra_doppler,
                code_phase,
                integer_code_phase,
                code_phase_search_window,
                azimuth_and_elevation,
                ie_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=36"), identifier = "GANSS-SatelliteInformationKP")]
    pub struct GANSSSatelliteInformationKP(pub SequenceOf<GANSSSatelliteInformationKPItem>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSSatelliteInformationKPItemIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSSatelliteInformationKPItemIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSSatelliteInformationKPItemIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSSatelliteInformationKPItemIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSSatelliteInformationKPItemIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSSatelliteInformationKPItemIeExtensions(
        pub SequenceOf<AnonymousGANSSSatelliteInformationKPItemIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-SatelliteInformationKPItem")]
    #[non_exhaustive]
    pub struct GANSSSatelliteInformationKPItem {
        #[rasn(value("0..=63"), identifier = "satId")]
        pub sat_id: u8,
        #[rasn(size("11"), identifier = "ganss-e-alm")]
        pub ganss_e_alm: BitString,
        #[rasn(size("11"), identifier = "ganss-delta-I-alm")]
        pub ganss_delta_i_alm: BitString,
        #[rasn(size("11"), identifier = "ganss-omegadot-alm")]
        pub ganss_omegadot_alm: BitString,
        #[rasn(size("4"), identifier = "ganss-svStatusINAV-alm")]
        pub ganss_sv_status_inav_alm: BitString,
        #[rasn(size("2"), identifier = "ganss-svStatusFNAV-alm")]
        pub ganss_sv_status_fnav_alm: Option<BitString>,
        #[rasn(size("13"), identifier = "ganss-delta-a-sqrt-alm")]
        pub ganss_delta_a_sqrt_alm: BitString,
        #[rasn(size("16"), identifier = "ganss-omegazero-alm")]
        pub ganss_omegazero_alm: BitString,
        #[rasn(size("16"), identifier = "ganss-m-zero-alm")]
        pub ganss_m_zero_alm: BitString,
        #[rasn(size("16"), identifier = "ganss-omega-alm")]
        pub ganss_omega_alm: BitString,
        #[rasn(size("16"), identifier = "ganss-af-zero-alm")]
        pub ganss_af_zero_alm: BitString,
        #[rasn(size("13"), identifier = "ganss-af-one-alm")]
        pub ganss_af_one_alm: BitString,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GANSSSatelliteInformationKPItemIeExtensions>,
    }
    impl GANSSSatelliteInformationKPItem {
        pub fn new(
            sat_id: u8,
            ganss_e_alm: BitString,
            ganss_delta_i_alm: BitString,
            ganss_omegadot_alm: BitString,
            ganss_sv_status_inav_alm: BitString,
            ganss_sv_status_fnav_alm: Option<BitString>,
            ganss_delta_a_sqrt_alm: BitString,
            ganss_omegazero_alm: BitString,
            ganss_m_zero_alm: BitString,
            ganss_omega_alm: BitString,
            ganss_af_zero_alm: BitString,
            ganss_af_one_alm: BitString,
            ie_extensions: Option<GANSSSatelliteInformationKPItemIeExtensions>,
        ) -> Self {
            Self {
                sat_id,
                ganss_e_alm,
                ganss_delta_i_alm,
                ganss_omegadot_alm,
                ganss_sv_status_inav_alm,
                ganss_sv_status_fnav_alm,
                ganss_delta_a_sqrt_alm,
                ganss_omegazero_alm,
                ganss_m_zero_alm,
                ganss_omega_alm,
                ganss_af_zero_alm,
                ganss_af_one_alm,
                ie_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSSignalIDsIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSSignalIDsIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSSignalIDsIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSSignalIDsIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSSignalIDsIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSSignalIDsIEExtensions(pub SequenceOf<AnonymousGANSSSignalIDsIEExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-Signal-IDs")]
    #[non_exhaustive]
    pub struct GANSSSignalIDs {
        #[rasn(size("8"), identifier = "ganss-signal-ids")]
        pub ganss_signal_ids: BitString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<GANSSSignalIDsIEExtensions>,
    }
    impl GANSSSignalIDs {
        pub fn new(
            ganss_signal_ids: BitString,
            i_e_extensions: Option<GANSSSignalIDsIEExtensions>,
        ) -> Self {
            Self {
                ganss_signal_ids,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSSignalIDIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSSignalIDIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSSignalIDIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSSignalIDIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSSignalIDIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSSignalIDIeExtensions(pub SequenceOf<AnonymousGANSSSignalIDIeExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-SignalID")]
    #[non_exhaustive]
    pub struct GANSSSignalID {
        #[rasn(value("0..=3", extensible), identifier = "ganssSignalID")]
        pub ganss_signal_id: Integer,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GANSSSignalIDIeExtensions>,
    }
    impl GANSSSignalID {
        pub fn new(
            ganss_signal_id: Integer,
            ie_extensions: Option<GANSSSignalIDIeExtensions>,
        ) -> Self {
            Self {
                ganss_signal_id,
                ie_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "GANSS-StatusHealth")]
    pub enum GANSSStatusHealth {
        #[rasn(identifier = "udre-scale-1dot0")]
        udre_scale_1dot0 = 0,
        #[rasn(identifier = "udre-scale-0dot75")]
        udre_scale_0dot75 = 1,
        #[rasn(identifier = "udre-scale-0dot5")]
        udre_scale_0dot5 = 2,
        #[rasn(identifier = "udre-scale-0dot3")]
        udre_scale_0dot3 = 3,
        #[rasn(identifier = "udre-scale-Odot2")]
        udre_scale_Odot2 = 4,
        #[rasn(identifier = "udre-scale-0dot1")]
        udre_scale_0dot1 = 5,
        #[rasn(identifier = "no-data")]
        no_data = 6,
        #[rasn(identifier = "invalid-data")]
        invalid_data = 7,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum GANSSTimeModelGnssToId {
        gps = 0,
        #[rasn(extension_addition)]
        galileo = 1,
        #[rasn(extension_addition)]
        qzss = 2,
        #[rasn(extension_addition)]
        glonass = 3,
        #[rasn(extension_addition)]
        bds = 4,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSTimeModelIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSTimeModelIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSTimeModelIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSTimeModelIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSTimeModelIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSTimeModelIeExtensions(pub SequenceOf<AnonymousGANSSTimeModelIeExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-Time-Model")]
    #[non_exhaustive]
    pub struct GANSSTimeModel {
        #[rasn(value("0..=37799"), identifier = "ganss-time-model-refTime")]
        pub ganss_time_model_ref_time: u16,
        #[rasn(value("-2147483648..=2147483647"), identifier = "ganss-t-a0")]
        pub ganss_t_a0: i32,
        #[rasn(value("-8388608..=8388607"), identifier = "ganss-t-a1")]
        pub ganss_t_a1: Option<i32>,
        #[rasn(value("-64..=63"), identifier = "ganss-t-a2")]
        pub ganss_t_a2: Option<i8>,
        #[rasn(identifier = "gnss-to-id")]
        pub gnss_to_id: GANSSTimeModelGnssToId,
        #[rasn(value("0..=8191"), identifier = "ganss-wk-number")]
        pub ganss_wk_number: Option<u16>,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GANSSTimeModelIeExtensions>,
    }
    impl GANSSTimeModel {
        pub fn new(
            ganss_time_model_ref_time: u16,
            ganss_t_a0: i32,
            ganss_t_a1: Option<i32>,
            ganss_t_a2: Option<i8>,
            gnss_to_id: GANSSTimeModelGnssToId,
            ganss_wk_number: Option<u16>,
            ie_extensions: Option<GANSSTimeModelIeExtensions>,
        ) -> Self {
            Self {
                ganss_time_model_ref_time,
                ganss_t_a0,
                ganss_t_a1,
                ganss_t_a2,
                gnss_to_id,
                ganss_wk_number,
                ie_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSUTCModelIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSUTCModelIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSUTCModelIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSUTCModelIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSUTCModelIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSUTCModelIeExtensions(pub SequenceOf<AnonymousGANSSUTCModelIeExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-UTC-Model")]
    #[non_exhaustive]
    pub struct GANSSUTCModel {
        #[rasn(size("24"), identifier = "a-one-utc")]
        pub a_one_utc: BitString,
        #[rasn(size("32"), identifier = "a-zero-utc")]
        pub a_zero_utc: BitString,
        #[rasn(size("8"), identifier = "t-ot-utc")]
        pub t_ot_utc: BitString,
        #[rasn(size("8"), identifier = "w-n-t-utc")]
        pub w_n_t_utc: BitString,
        #[rasn(size("8"), identifier = "delta-t-ls-utc")]
        pub delta_t_ls_utc: BitString,
        #[rasn(size("8"), identifier = "w-n-lsf-utc")]
        pub w_n_lsf_utc: BitString,
        #[rasn(size("8"), identifier = "dn-utc")]
        pub dn_utc: BitString,
        #[rasn(size("8"), identifier = "delta-t-lsf-utc")]
        pub delta_t_lsf_utc: BitString,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GANSSUTCModelIeExtensions>,
    }
    impl GANSSUTCModel {
        pub fn new(
            a_one_utc: BitString,
            a_zero_utc: BitString,
            t_ot_utc: BitString,
            w_n_t_utc: BitString,
            delta_t_ls_utc: BitString,
            w_n_lsf_utc: BitString,
            dn_utc: BitString,
            delta_t_lsf_utc: BitString,
            ie_extensions: Option<GANSSUTCModelIeExtensions>,
        ) -> Self {
            Self {
                a_one_utc,
                a_zero_utc,
                t_ot_utc,
                w_n_t_utc,
                delta_t_ls_utc,
                w_n_lsf_utc,
                dn_utc,
                delta_t_lsf_utc,
                ie_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSUTRANTRUIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSUTRANTRUIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSUTRANTRUIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSUTRANTRUIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSUTRANTRUIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSUTRANTRUIeExtensions(pub SequenceOf<AnonymousGANSSUTRANTRUIeExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSS-UTRAN-TRU")]
    #[non_exhaustive]
    pub struct GANSSUTRANTRU {
        #[rasn(identifier = "gANSS-UTRAN-TimeRelationshipUncertainty")]
        pub g_anss_utran_time_relationship_uncertainty: GANSSUTRANTimeRelationshipUncertainty,
        #[rasn(identifier = "ganssId")]
        pub ganss_id: Option<GANSSID>,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GANSSUTRANTRUIeExtensions>,
    }
    impl GANSSUTRANTRU {
        pub fn new(
            g_anss_utran_time_relationship_uncertainty: GANSSUTRANTimeRelationshipUncertainty,
            ganss_id: Option<GANSSID>,
            ie_extensions: Option<GANSSUTRANTRUIeExtensions>,
        ) -> Self {
            Self {
                g_anss_utran_time_relationship_uncertainty,
                ganss_id,
                ie_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "GANSS-UTRAN-TimeRelationshipUncertainty")]
    #[non_exhaustive]
    pub enum GANSSUTRANTimeRelationshipUncertainty {
        #[rasn(identifier = "gANSS-UTRAN-TRU-50nano")]
        gANSS_UTRAN_TRU_50nano = 0,
        #[rasn(identifier = "gANSS-UTRAN-TRU-500nano")]
        gANSS_UTRAN_TRU_500nano = 1,
        #[rasn(identifier = "gANSS-UTRAN-TRU-1micro")]
        gANSS_UTRAN_TRU_1micro = 2,
        #[rasn(identifier = "gANSS-UTRAN-TRU-10micro")]
        gANSS_UTRAN_TRU_10micro = 3,
        #[rasn(identifier = "gANSS-UTRAN-TRU-1milli")]
        gANSS_UTRAN_TRU_1milli = 4,
        #[rasn(identifier = "gANSS-UTRAN-TRU-10milli")]
        gANSS_UTRAN_TRU_10milli = 5,
        #[rasn(identifier = "gANSS-UTRAN-TRU-100milli")]
        gANSS_UTRAN_TRU_100milli = 6,
        #[rasn(identifier = "gANSS-UTRAN-TRU-unreliable")]
        gANSS_UTRAN_TRU_unreliable = 7,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum GANSSCommonDataReqGanssReferenceTime {
        requested = 0,
        #[rasn(identifier = "not-requested")]
        not_requested = 1,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum GANSSCommonDataReqGanssIonosphericModel {
        requested = 0,
        #[rasn(identifier = "not-requested")]
        not_requested = 1,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum GANSSCommonDataReqGanssReferenceLocation {
        requested = 0,
        #[rasn(identifier = "not-requested")]
        not_requested = 1,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSCommonDataReqIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSCommonDataReqIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSCommonDataReqIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSCommonDataReqIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSCommonDataReqIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSCommonDataReqIeExtensions(
        pub SequenceOf<AnonymousGANSSCommonDataReqIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct GANSSCommonDataReq {
        #[rasn(identifier = "ganss-ReferenceTime")]
        pub ganss_reference_time: Option<GANSSCommonDataReqGanssReferenceTime>,
        #[rasn(identifier = "ganss-IonosphericModel")]
        pub ganss_ionospheric_model: Option<GANSSCommonDataReqGanssIonosphericModel>,
        #[rasn(identifier = "ganss-ReferenceLocation")]
        pub ganss_reference_location: Option<GANSSCommonDataReqGanssReferenceLocation>,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GANSSCommonDataReqIeExtensions>,
    }
    impl GANSSCommonDataReq {
        pub fn new(
            ganss_reference_time: Option<GANSSCommonDataReqGanssReferenceTime>,
            ganss_ionospheric_model: Option<GANSSCommonDataReqGanssIonosphericModel>,
            ganss_reference_location: Option<GANSSCommonDataReqGanssReferenceLocation>,
            ie_extensions: Option<GANSSCommonDataReqIeExtensions>,
        ) -> Self {
            Self {
                ganss_reference_time,
                ganss_ionospheric_model,
                ganss_reference_location,
                ie_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSGenericAssistanceDataIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSGenericAssistanceDataIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSGenericAssistanceDataIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSGenericAssistanceDataIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSGenericAssistanceDataIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSGenericAssistanceDataIeExtensions(
        pub SequenceOf<AnonymousGANSSGenericAssistanceDataIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct GANSSGenericAssistanceData {
        #[rasn(identifier = "ganssId")]
        pub ganss_id: Option<GANSSID>,
        #[rasn(identifier = "ganss-Real-Time-Integrity")]
        pub ganss_real_time_integrity: Option<GANSSRealTimeIntegrity>,
        #[rasn(identifier = "ganss-DataBitAssistance")]
        pub ganss_data_bit_assistance: Option<GANSSDataBitAssistance>,
        #[rasn(identifier = "dganss-Corrections")]
        pub dganss_corrections: Option<DGANSSCorrections>,
        #[rasn(identifier = "ganss-AlmanacAndSatelliteHealth")]
        pub ganss_almanac_and_satellite_health: Option<GANSSAlmanacAndSatelliteHealth>,
        #[rasn(identifier = "ganss-ReferenceMeasurementInfo")]
        pub ganss_reference_measurement_info: Option<GANSSReferenceMeasurementInfo>,
        #[rasn(identifier = "ganss-UTC-Model")]
        pub ganss_utc_model: Option<GANSSUTCModel>,
        #[rasn(identifier = "ganss-Time-Model")]
        pub ganss_time_model: Option<GANSSTimeModel>,
        #[rasn(identifier = "ganss-Navigation-Model")]
        pub ganss_navigation_model: Option<GANSSNavigationModel>,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GANSSGenericAssistanceDataIeExtensions>,
    }
    impl GANSSGenericAssistanceData {
        pub fn new(
            ganss_id: Option<GANSSID>,
            ganss_real_time_integrity: Option<GANSSRealTimeIntegrity>,
            ganss_data_bit_assistance: Option<GANSSDataBitAssistance>,
            dganss_corrections: Option<DGANSSCorrections>,
            ganss_almanac_and_satellite_health: Option<GANSSAlmanacAndSatelliteHealth>,
            ganss_reference_measurement_info: Option<GANSSReferenceMeasurementInfo>,
            ganss_utc_model: Option<GANSSUTCModel>,
            ganss_time_model: Option<GANSSTimeModel>,
            ganss_navigation_model: Option<GANSSNavigationModel>,
            ie_extensions: Option<GANSSGenericAssistanceDataIeExtensions>,
        ) -> Self {
            Self {
                ganss_id,
                ganss_real_time_integrity,
                ganss_data_bit_assistance,
                dganss_corrections,
                ganss_almanac_and_satellite_health,
                ganss_reference_measurement_info,
                ganss_utc_model,
                ganss_time_model,
                ganss_navigation_model,
                ie_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=8"))]
    pub struct GANSSGenericDataList(pub SequenceOf<GANSSGenericDataReq>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct GANSSGenericDataReq {
        #[rasn(identifier = "ganssID")]
        pub ganss_id: Option<GANSSID>,
        #[rasn(identifier = "ganss-realTimeIntegrity")]
        pub ganss_real_time_integrity: Option<GanssRealTimeIntegrityReq>,
        #[rasn(identifier = "ganss-dataBitAssistance")]
        pub ganss_data_bit_assistance: Option<GanssDataBits>,
        #[rasn(identifier = "dganssCorrections")]
        pub dganss_corrections: Option<DganssCorrectionsReq>,
        #[rasn(identifier = "ganss-almanacAndSatelliteHealth")]
        pub ganss_almanac_and_satellite_health: Option<GanssAlmanacAndSatelliteHealthReq>,
        #[rasn(identifier = "ganss-referenceMeasurementInfo")]
        pub ganss_reference_measurement_info: Option<GanssReferenceMeasurementInfoReq>,
        #[rasn(identifier = "ganss-utcModel")]
        pub ganss_utc_model: Option<GanssUtcModelReq>,
        #[rasn(identifier = "ganss-TimeModel-Gnss-Gnss")]
        pub ganss_time_model_gnss_gnss: Option<GanssTimeModelGnssGnss>,
        #[rasn(identifier = "navigationModel")]
        pub navigation_model: Option<NavigationModelGANSS>,
        #[rasn(extension_addition, identifier = "ganss-AddNavModelsReq")]
        pub ganss_add_nav_models_req: Option<AddNavigationModelsGANSS>,
        #[rasn(extension_addition, identifier = "ganss-AddUtcModelsReq")]
        pub ganss_add_utc_models_req: Option<GANSSAddUtcModelsReq>,
        #[rasn(extension_addition, identifier = "ganss-AuxInfoReq")]
        pub ganss_aux_info_req: Option<GANSSAuxInfoReq>,
        #[rasn(extension_addition, identifier = "ganss-SBAS-ID")]
        pub ganss_sbas_id: Option<GANSSSBASID>,
        #[rasn(extension_addition, identifier = "dBDS-Corrections")]
        pub d_bds_corrections: Option<DBDSCorrections>,
        #[rasn(extension_addition, identifier = "bDS-Ionospheric-Grid-Model-Request")]
        pub b_ds_ionospheric_grid_model_request: Option<BDSIonosphericGridModelRequest>,
    }
    impl GANSSGenericDataReq {
        pub fn new(
            ganss_id: Option<GANSSID>,
            ganss_real_time_integrity: Option<GanssRealTimeIntegrityReq>,
            ganss_data_bit_assistance: Option<GanssDataBits>,
            dganss_corrections: Option<DganssCorrectionsReq>,
            ganss_almanac_and_satellite_health: Option<GanssAlmanacAndSatelliteHealthReq>,
            ganss_reference_measurement_info: Option<GanssReferenceMeasurementInfoReq>,
            ganss_utc_model: Option<GanssUtcModelReq>,
            ganss_time_model_gnss_gnss: Option<GanssTimeModelGnssGnss>,
            navigation_model: Option<NavigationModelGANSS>,
            ganss_add_nav_models_req: Option<AddNavigationModelsGANSS>,
            ganss_add_utc_models_req: Option<GANSSAddUtcModelsReq>,
            ganss_aux_info_req: Option<GANSSAuxInfoReq>,
            ganss_sbas_id: Option<GANSSSBASID>,
            d_bds_corrections: Option<DBDSCorrections>,
            b_ds_ionospheric_grid_model_request: Option<BDSIonosphericGridModelRequest>,
        ) -> Self {
            Self {
                ganss_id,
                ganss_real_time_integrity,
                ganss_data_bit_assistance,
                dganss_corrections,
                ganss_almanac_and_satellite_health,
                ganss_reference_measurement_info,
                ganss_utc_model,
                ganss_time_model_gnss_gnss,
                navigation_model,
                ganss_add_nav_models_req,
                ganss_add_utc_models_req,
                ganss_aux_info_req,
                ganss_sbas_id,
                d_bds_corrections,
                b_ds_ionospheric_grid_model_request,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSIDIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSIDIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSIDIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSIDIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSIDIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSIDIeExtensions(pub SequenceOf<AnonymousGANSSIDIeExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct GANSSID {
        #[rasn(value("0..=7"), identifier = "ganss-ID")]
        pub ganss_id: u8,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GANSSIDIeExtensions>,
    }
    impl GANSSID {
        pub fn new(ganss_id: u8, ie_extensions: Option<GANSSIDIeExtensions>) -> Self {
            Self {
                ganss_id,
                ie_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousAnonymousGANSSMeasurementSignalListIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousAnonymousGANSSMeasurementSignalListIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousAnonymousGANSSMeasurementSignalListIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousAnonymousGANSSMeasurementSignalListIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousAnonymousGANSSMeasurementSignalListIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct AnonymousGANSSMeasurementSignalListIeExtensions(
        pub SequenceOf<AnonymousAnonymousGANSSMeasurementSignalListIeExtensions>,
    );
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    #[non_exhaustive]
    pub struct AnonymousGANSSMeasurementSignalList {
        #[rasn(identifier = "ganssSignalId")]
        pub ganss_signal_id: Option<GANSSSignalID>,
        #[rasn(value("0..=31"), identifier = "ganssCodePhaseAmbiguity")]
        pub ganss_code_phase_ambiguity: Option<u8>,
        #[rasn(identifier = "ganssMeasurementParameters")]
        pub ganss_measurement_parameters: GANSSMeasurementParameters,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<AnonymousGANSSMeasurementSignalListIeExtensions>,
    }
    impl AnonymousGANSSMeasurementSignalList {
        pub fn new(
            ganss_signal_id: Option<GANSSSignalID>,
            ganss_code_phase_ambiguity: Option<u8>,
            ganss_measurement_parameters: GANSSMeasurementParameters,
            ie_extensions: Option<AnonymousGANSSMeasurementSignalListIeExtensions>,
        ) -> Self {
            Self {
                ganss_signal_id,
                ganss_code_phase_ambiguity,
                ganss_measurement_parameters,
                ie_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=8"))]
    pub struct GANSSMeasurementSignalList(pub SequenceOf<AnonymousGANSSMeasurementSignalList>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct GANSSMultiFreqMeasRequested(pub FixedBitString<8usize>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSPositioningIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSPositioningIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSPositioningIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSPositioningIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSPositioningIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSPositioningIEExtensions(pub SequenceOf<AnonymousGANSSPositioningIEExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct GANSSPositioning {
        #[rasn(identifier = "ganssPositioningInstructions")]
        pub ganss_positioning_instructions: GANSSPositioningInstructions,
        #[rasn(identifier = "requestedDataValue")]
        pub requested_data_value: Option<RequestedDataValue>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<GANSSPositioningIEExtensions>,
    }
    impl GANSSPositioning {
        pub fn new(
            ganss_positioning_instructions: GANSSPositioningInstructions,
            requested_data_value: Option<RequestedDataValue>,
            i_e_extensions: Option<GANSSPositioningIEExtensions>,
        ) -> Self {
            Self {
                ganss_positioning_instructions,
                requested_data_value,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGANSSReqAddIonosphericModelIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGANSSReqAddIonosphericModelIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGANSSReqAddIonosphericModelIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGANSSReqAddIonosphericModelIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGANSSReqAddIonosphericModelIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GANSSReqAddIonosphericModelIEExtensions(
        pub SequenceOf<AnonymousGANSSReqAddIonosphericModelIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GANSSReq-AddIonosphericModel")]
    #[non_exhaustive]
    pub struct GANSSReqAddIonosphericModel {
        #[rasn(size("2"), identifier = "ganss-add-iono-mode-req")]
        pub ganss_add_iono_mode_req: BitString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<GANSSReqAddIonosphericModelIEExtensions>,
    }
    impl GANSSReqAddIonosphericModel {
        pub fn new(
            ganss_add_iono_mode_req: BitString,
            i_e_extensions: Option<GANSSReqAddIonosphericModelIEExtensions>,
        ) -> Self {
            Self {
                ganss_add_iono_mode_req,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(delegate, identifier = "GANSSReq-EarthOrientPara")]
    pub struct GANSSReqEarthOrientPara(pub bool);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct GANSScarrierPhaseRequested(pub FixedBitString<8usize>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGERANMeasuredResultsInfoIEExtenstionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGERANMeasuredResultsInfoIEExtenstions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGERANMeasuredResultsInfoIEExtenstionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGERANMeasuredResultsInfoIEExtenstions {
        pub fn new(
            id: u16,
            criticality: AnonymousGERANMeasuredResultsInfoIEExtenstionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GERANMeasuredResultsInfoIEExtenstions(
        pub SequenceOf<AnonymousGERANMeasuredResultsInfoIEExtenstions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GERAN-MeasuredResultsInfo")]
    #[non_exhaustive]
    pub struct GERANMeasuredResultsInfo {
        #[rasn(identifier = "gERANCellID")]
        pub g_erancell_id: Option<GERANCellGlobalID>,
        #[rasn(identifier = "gERANPhysicalCellID")]
        pub g_eranphysical_cell_id: GERANPhysicalCellID,
        #[rasn(identifier = "gSM-RSSI")]
        pub g_sm_rssi: GSMRSSI,
        #[rasn(identifier = "iE-Extenstions")]
        pub i_e_extenstions: Option<GERANMeasuredResultsInfoIEExtenstions>,
    }
    impl GERANMeasuredResultsInfo {
        pub fn new(
            g_erancell_id: Option<GERANCellGlobalID>,
            g_eranphysical_cell_id: GERANPhysicalCellID,
            g_sm_rssi: GSMRSSI,
            i_e_extenstions: Option<GERANMeasuredResultsInfoIEExtenstions>,
        ) -> Self {
            Self {
                g_erancell_id,
                g_eranphysical_cell_id,
                g_sm_rssi,
                i_e_extenstions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=6"), identifier = "GERAN-MeasuredResultsInfoList")]
    pub struct GERANMeasuredResultsInfoList(pub SequenceOf<GERANMeasuredResultsInfo>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGERANCellGlobalIDIEExtenstionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGERANCellGlobalIDIEExtenstions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGERANCellGlobalIDIEExtenstionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGERANCellGlobalIDIEExtenstions {
        pub fn new(
            id: u16,
            criticality: AnonymousGERANCellGlobalIDIEExtenstionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GERANCellGlobalIDIEExtenstions(
        pub SequenceOf<AnonymousGERANCellGlobalIDIEExtenstions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct GERANCellGlobalID {
        #[rasn(identifier = "plmn-Identity")]
        pub plmn_identity: PLMNIdentity,
        #[rasn(size("16"), identifier = "locationAreaCode")]
        pub location_area_code: BitString,
        #[rasn(size("16"), identifier = "cellIdentity")]
        pub cell_identity: BitString,
        #[rasn(identifier = "iE-Extenstions")]
        pub i_e_extenstions: Option<GERANCellGlobalIDIEExtenstions>,
    }
    impl GERANCellGlobalID {
        pub fn new(
            plmn_identity: PLMNIdentity,
            location_area_code: BitString,
            cell_identity: BitString,
            i_e_extenstions: Option<GERANCellGlobalIDIEExtenstions>,
        ) -> Self {
            Self {
                plmn_identity,
                location_area_code,
                cell_identity,
                i_e_extenstions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    pub struct GERANPhysicalCellID {
        pub bsic: GSMBSIC,
        pub arfcn: GSMBCCHARFCN,
    }
    impl GERANPhysicalCellID {
        pub fn new(bsic: GSMBSIC, arfcn: GSMBCCHARFCN) -> Self {
            Self { bsic, arfcn }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGLONASSclockModelIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGLONASSclockModelIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGLONASSclockModelIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGLONASSclockModelIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGLONASSclockModelIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GLONASSclockModelIeExtensions(
        pub SequenceOf<AnonymousGLONASSclockModelIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct GLONASSclockModel {
        #[rasn(size("22"), identifier = "gloTau")]
        pub glo_tau: BitString,
        #[rasn(size("11"), identifier = "gloGamma")]
        pub glo_gamma: BitString,
        #[rasn(size("5"), identifier = "gloDeltaTau")]
        pub glo_delta_tau: Option<BitString>,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GLONASSclockModelIeExtensions>,
    }
    impl GLONASSclockModel {
        pub fn new(
            glo_tau: BitString,
            glo_gamma: BitString,
            glo_delta_tau: Option<BitString>,
            ie_extensions: Option<GLONASSclockModelIeExtensions>,
        ) -> Self {
            Self {
                glo_tau,
                glo_gamma,
                glo_delta_tau,
                ie_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "GNSS-PositioningMethod")]
    pub struct GNSSPositioningMethod(pub FixedBitString<9usize>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGPSAcquisitionAssistanceIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGPSAcquisitionAssistanceIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGPSAcquisitionAssistanceIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGPSAcquisitionAssistanceIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGPSAcquisitionAssistanceIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GPSAcquisitionAssistanceIEExtensions(
        pub SequenceOf<AnonymousGPSAcquisitionAssistanceIEExtensions>,
    );
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " GPS-AcquisitionAssistance:"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GPS-AcquisitionAssistance")]
    #[non_exhaustive]
    pub struct GPSAcquisitionAssistance {
        #[rasn(value("0..=604799999"), identifier = "gps-TOW-1msec")]
        pub gps_tow_1msec: u32,
        #[rasn(identifier = "satelliteInformationList")]
        pub satellite_information_list: AcquisitionSatInfoList,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<GPSAcquisitionAssistanceIEExtensions>,
    }
    impl GPSAcquisitionAssistance {
        pub fn new(
            gps_tow_1msec: u32,
            satellite_information_list: AcquisitionSatInfoList,
            i_e_extensions: Option<GPSAcquisitionAssistanceIEExtensions>,
        ) -> Self {
            Self {
                gps_tow_1msec,
                satellite_information_list,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGPSAlmanacAndSatelliteHealthIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGPSAlmanacAndSatelliteHealthIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGPSAlmanacAndSatelliteHealthIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGPSAlmanacAndSatelliteHealthIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGPSAlmanacAndSatelliteHealthIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GPSAlmanacAndSatelliteHealthIEExtensions(
        pub SequenceOf<AnonymousGPSAlmanacAndSatelliteHealthIEExtensions>,
    );
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " GPS Almanac and Satellite Health"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GPS-AlmanacAndSatelliteHealth")]
    #[non_exhaustive]
    pub struct GPSAlmanacAndSatelliteHealth {
        #[rasn(size("8"), identifier = "wn-a")]
        pub wn_a: BitString,
        #[rasn(identifier = "almanacSatInfoList")]
        pub almanac_sat_info_list: AlmanacSatInfoList,
        #[rasn(size("364"), identifier = "svGlobalHealth")]
        pub sv_global_health: Option<BitString>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<GPSAlmanacAndSatelliteHealthIEExtensions>,
    }
    impl GPSAlmanacAndSatelliteHealth {
        pub fn new(
            wn_a: BitString,
            almanac_sat_info_list: AlmanacSatInfoList,
            sv_global_health: Option<BitString>,
            i_e_extensions: Option<GPSAlmanacAndSatelliteHealthIEExtensions>,
        ) -> Self {
            Self {
                wn_a,
                almanac_sat_info_list,
                sv_global_health,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGPSClockAndEphemerisParametersIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGPSClockAndEphemerisParametersIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGPSClockAndEphemerisParametersIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGPSClockAndEphemerisParametersIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGPSClockAndEphemerisParametersIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GPSClockAndEphemerisParametersIEExtensions(
        pub SequenceOf<AnonymousGPSClockAndEphemerisParametersIEExtensions>,
    );
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " GPS Clock And Ephemeris Parameters"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GPS-ClockAndEphemerisParameters")]
    #[non_exhaustive]
    pub struct GPSClockAndEphemerisParameters {
        #[rasn(size("2"), identifier = "codeOnL2")]
        pub code_on_l2: BitString,
        #[rasn(size("4"), identifier = "uraIndex")]
        pub ura_index: BitString,
        #[rasn(size("6"), identifier = "satHealth")]
        pub sat_health: BitString,
        #[rasn(size("10"))]
        pub iodc: BitString,
        #[rasn(size("1"), identifier = "l2Pflag")]
        pub l2_pflag: BitString,
        #[rasn(identifier = "sf1Revd")]
        pub sf1_revd: SubFrame1Reserved,
        #[rasn(size("8"), identifier = "t-GD")]
        pub t_gd: BitString,
        #[rasn(size("16"), identifier = "t-oc")]
        pub t_oc: BitString,
        #[rasn(size("8"))]
        pub af2: BitString,
        #[rasn(size("16"))]
        pub af1: BitString,
        #[rasn(size("22"))]
        pub af0: BitString,
        #[rasn(size("16"), identifier = "c-rs")]
        pub c_rs: BitString,
        #[rasn(size("16"), identifier = "delta-n")]
        pub delta_n: BitString,
        #[rasn(size("32"))]
        pub m0: BitString,
        #[rasn(size("16"), identifier = "c-uc")]
        pub c_uc: BitString,
        #[rasn(size("32"))]
        pub e: BitString,
        #[rasn(size("16"), identifier = "c-us")]
        pub c_us: BitString,
        #[rasn(size("32"), identifier = "a-Sqrt")]
        pub a_sqrt: BitString,
        #[rasn(size("16"), identifier = "t-oe")]
        pub t_oe: BitString,
        #[rasn(size("1"), identifier = "fitInterval")]
        pub fit_interval: BitString,
        #[rasn(size("5"))]
        pub aodo: BitString,
        #[rasn(size("16"), identifier = "c-ic")]
        pub c_ic: BitString,
        #[rasn(size("32"))]
        pub omega0: BitString,
        #[rasn(size("16"), identifier = "c-is")]
        pub c_is: BitString,
        #[rasn(size("32"))]
        pub i0: BitString,
        #[rasn(size("16"), identifier = "c-rc")]
        pub c_rc: BitString,
        #[rasn(size("32"))]
        pub omega: BitString,
        #[rasn(size("24"), identifier = "omegaDot")]
        pub omega_dot: BitString,
        #[rasn(size("14"), identifier = "iDot")]
        pub i_dot: BitString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<GPSClockAndEphemerisParametersIEExtensions>,
    }
    impl GPSClockAndEphemerisParameters {
        pub fn new(
            code_on_l2: BitString,
            ura_index: BitString,
            sat_health: BitString,
            iodc: BitString,
            l2_pflag: BitString,
            sf1_revd: SubFrame1Reserved,
            t_gd: BitString,
            t_oc: BitString,
            af2: BitString,
            af1: BitString,
            af0: BitString,
            c_rs: BitString,
            delta_n: BitString,
            m0: BitString,
            c_uc: BitString,
            e: BitString,
            c_us: BitString,
            a_sqrt: BitString,
            t_oe: BitString,
            fit_interval: BitString,
            aodo: BitString,
            c_ic: BitString,
            omega0: BitString,
            c_is: BitString,
            i0: BitString,
            c_rc: BitString,
            omega: BitString,
            omega_dot: BitString,
            i_dot: BitString,
            i_e_extensions: Option<GPSClockAndEphemerisParametersIEExtensions>,
        ) -> Self {
            Self {
                code_on_l2,
                ura_index,
                sat_health,
                iodc,
                l2_pflag,
                sf1_revd,
                t_gd,
                t_oc,
                af2,
                af1,
                af0,
                c_rs,
                delta_n,
                m0,
                c_uc,
                e,
                c_us,
                a_sqrt,
                t_oe,
                fit_interval,
                aodo,
                c_ic,
                omega0,
                c_is,
                i0,
                c_rc,
                omega,
                omega_dot,
                i_dot,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGPSIonosphericModelIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGPSIonosphericModelIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGPSIonosphericModelIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGPSIonosphericModelIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGPSIonosphericModelIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GPSIonosphericModelIEExtensions(
        pub SequenceOf<AnonymousGPSIonosphericModelIEExtensions>,
    );
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " GPS Ionospheric Model"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GPS-Ionospheric-Model")]
    #[non_exhaustive]
    pub struct GPSIonosphericModel {
        #[rasn(size("8"))]
        pub alfa0: BitString,
        #[rasn(size("8"))]
        pub alfa1: BitString,
        #[rasn(size("8"))]
        pub alfa2: BitString,
        #[rasn(size("8"))]
        pub alfa3: BitString,
        #[rasn(size("8"))]
        pub beta0: BitString,
        #[rasn(size("8"))]
        pub beta1: BitString,
        #[rasn(size("8"))]
        pub beta2: BitString,
        #[rasn(size("8"))]
        pub beta3: BitString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<GPSIonosphericModelIEExtensions>,
    }
    impl GPSIonosphericModel {
        pub fn new(
            alfa0: BitString,
            alfa1: BitString,
            alfa2: BitString,
            alfa3: BitString,
            beta0: BitString,
            beta1: BitString,
            beta2: BitString,
            beta3: BitString,
            i_e_extensions: Option<GPSIonosphericModelIEExtensions>,
        ) -> Self {
            Self {
                alfa0,
                alfa1,
                alfa2,
                alfa3,
                beta0,
                beta1,
                beta2,
                beta3,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGPSMeasuredResultsIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGPSMeasuredResultsIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGPSMeasuredResultsIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGPSMeasuredResultsIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGPSMeasuredResultsIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GPSMeasuredResultsIEExtensions(
        pub SequenceOf<AnonymousGPSMeasuredResultsIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GPS-MeasuredResults")]
    #[non_exhaustive]
    pub struct GPSMeasuredResults {
        #[rasn(value("0..=604799999"), identifier = "gps-TOW-1msec")]
        pub gps_tow_1msec: u32,
        #[rasn(identifier = "gps-MeasurementParamList")]
        pub gps_measurement_param_list: GPSMeasurementParamList,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<GPSMeasuredResultsIEExtensions>,
    }
    impl GPSMeasuredResults {
        pub fn new(
            gps_tow_1msec: u32,
            gps_measurement_param_list: GPSMeasurementParamList,
            i_e_extensions: Option<GPSMeasuredResultsIEExtensions>,
        ) -> Self {
            Self {
                gps_tow_1msec,
                gps_measurement_param_list,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGPSMeasurementParamIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGPSMeasurementParamIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGPSMeasurementParamIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGPSMeasurementParamIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGPSMeasurementParamIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GPSMeasurementParamIEExtensions(
        pub SequenceOf<AnonymousGPSMeasurementParamIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GPS-MeasurementParam")]
    #[non_exhaustive]
    pub struct GPSMeasurementParam {
        #[rasn(value("0..=63"), identifier = "satelliteID")]
        pub satellite_id: u8,
        #[rasn(value("0..=63"), identifier = "c-N0")]
        pub c_n0: u8,
        #[rasn(value("-32768..=32768"))]
        pub doppler: i32,
        #[rasn(value("0..=1022"), identifier = "wholeGPS-Chips")]
        pub whole_gps_chips: u16,
        #[rasn(value("0..=1023"), identifier = "fractionalGPS-Chips")]
        pub fractional_gps_chips: u16,
        #[rasn(identifier = "multipathIndicator")]
        pub multipath_indicator: MultipathIndicator,
        #[rasn(value("0..=63"), identifier = "pseudorangeRMS-Error")]
        pub pseudorange_rms_error: u8,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<GPSMeasurementParamIEExtensions>,
    }
    impl GPSMeasurementParam {
        pub fn new(
            satellite_id: u8,
            c_n0: u8,
            doppler: i32,
            whole_gps_chips: u16,
            fractional_gps_chips: u16,
            multipath_indicator: MultipathIndicator,
            pseudorange_rms_error: u8,
            i_e_extensions: Option<GPSMeasurementParamIEExtensions>,
        ) -> Self {
            Self {
                satellite_id,
                c_n0,
                doppler,
                whole_gps_chips,
                fractional_gps_chips,
                multipath_indicator,
                pseudorange_rms_error,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=16"), identifier = "GPS-MeasurementParamList")]
    pub struct GPSMeasurementParamList(pub SequenceOf<GPSMeasurementParam>);
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " GPS Navigation Model"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=16"), identifier = "GPS-NavigationModel")]
    pub struct GPSNavigationModel(pub SequenceOf<NavigationModelSatInfo>);
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " GPS Real Time Integrity"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags, identifier = "GPS-RealTimeIntegrity")]
    #[non_exhaustive]
    pub enum GPSRealTimeIntegrity {
        badSatellites(BadSatList),
        noBadSatellites(NoBadSatellites),
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGPSReferenceLocationIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGPSReferenceLocationIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGPSReferenceLocationIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGPSReferenceLocationIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGPSReferenceLocationIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GPSReferenceLocationIEExtensions(
        pub SequenceOf<AnonymousGPSReferenceLocationIEExtensions>,
    );
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " GPS Reference Location"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GPS-ReferenceLocation")]
    #[non_exhaustive]
    pub struct GPSReferenceLocation {
        #[rasn(identifier = "ue-PositionEstimate")]
        pub ue_position_estimate: UEPositionEstimate,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<GPSReferenceLocationIEExtensions>,
    }
    impl GPSReferenceLocation {
        pub fn new(
            ue_position_estimate: UEPositionEstimate,
            i_e_extensions: Option<GPSReferenceLocationIEExtensions>,
        ) -> Self {
            Self {
                ue_position_estimate,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGPSReferenceTimeIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGPSReferenceTimeIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGPSReferenceTimeIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGPSReferenceTimeIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGPSReferenceTimeIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GPSReferenceTimeIEExtensions(pub SequenceOf<AnonymousGPSReferenceTimeIEExtensions>);
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " GPS Reference Time"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GPS-ReferenceTime")]
    #[non_exhaustive]
    pub struct GPSReferenceTime {
        #[rasn(value("0..=1023"), identifier = "gps-Week")]
        pub gps_week: u16,
        #[rasn(value("0..=604799999"), identifier = "gps-TOW-1msec")]
        pub gps_tow_1msec: u32,
        #[rasn(identifier = "gps-TOW-AssistList")]
        pub gps_tow_assist_list: Option<GPSTOWAssistList>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<GPSReferenceTimeIEExtensions>,
    }
    impl GPSReferenceTime {
        pub fn new(
            gps_week: u16,
            gps_tow_1msec: u32,
            gps_tow_assist_list: Option<GPSTOWAssistList>,
            i_e_extensions: Option<GPSReferenceTimeIEExtensions>,
        ) -> Self {
            Self {
                gps_week,
                gps_tow_1msec,
                gps_tow_assist_list,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGPSTOWAssistIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGPSTOWAssistIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGPSTOWAssistIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGPSTOWAssistIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGPSTOWAssistIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GPSTOWAssistIEExtensions(pub SequenceOf<AnonymousGPSTOWAssistIEExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GPS-TOW-Assist")]
    #[non_exhaustive]
    pub struct GPSTOWAssist {
        #[rasn(value("0..=63"), identifier = "satID")]
        pub sat_id: u8,
        #[rasn(size("14"), identifier = "tlm-Message")]
        pub tlm_message: BitString,
        #[rasn(identifier = "antiSpoof")]
        pub anti_spoof: bool,
        pub alert: bool,
        #[rasn(size("2"), identifier = "tlm-Reserved")]
        pub tlm_reserved: BitString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<GPSTOWAssistIEExtensions>,
    }
    impl GPSTOWAssist {
        pub fn new(
            sat_id: u8,
            tlm_message: BitString,
            anti_spoof: bool,
            alert: bool,
            tlm_reserved: BitString,
            i_e_extensions: Option<GPSTOWAssistIEExtensions>,
        ) -> Self {
            Self {
                sat_id,
                tlm_message,
                anti_spoof,
                alert,
                tlm_reserved,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=16"), identifier = "GPS-TOW-AssistList")]
    pub struct GPSTOWAssistList(pub SequenceOf<GPSTOWAssist>);
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " GPS Transmission TOW"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "GPS-Transmission-TOW", value("0..=604799"))]
    pub struct GPSTransmissionTOW(pub u32);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGPSUTCModelIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGPSUTCModelIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGPSUTCModelIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGPSUTCModelIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGPSUTCModelIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GPSUTCModelIEExtensions(pub SequenceOf<AnonymousGPSUTCModelIEExtensions>);
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " GPS UTC Model"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GPS-UTC-Model")]
    #[non_exhaustive]
    pub struct GPSUTCModel {
        #[rasn(size("24"))]
        pub a1: BitString,
        #[rasn(size("32"))]
        pub a0: BitString,
        #[rasn(size("8"), identifier = "t-ot")]
        pub t_ot: BitString,
        #[rasn(size("8"), identifier = "delta-t-LS")]
        pub delta_t_ls: BitString,
        #[rasn(size("8"), identifier = "wn-t")]
        pub wn_t: BitString,
        #[rasn(size("8"), identifier = "wn-lsf")]
        pub wn_lsf: BitString,
        #[rasn(size("8"))]
        pub dn: BitString,
        #[rasn(size("8"), identifier = "delta-t-LSF")]
        pub delta_t_lsf: BitString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<GPSUTCModelIEExtensions>,
    }
    impl GPSUTCModel {
        pub fn new(
            a1: BitString,
            a0: BitString,
            t_ot: BitString,
            delta_t_ls: BitString,
            wn_t: BitString,
            wn_lsf: BitString,
            dn: BitString,
            delta_t_lsf: BitString,
            i_e_extensions: Option<GPSUTCModelIEExtensions>,
        ) -> Self {
            Self {
                a1,
                a0,
                t_ot,
                delta_t_ls,
                wn_t,
                wn_lsf,
                dn,
                delta_t_lsf,
                i_e_extensions,
            }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " GPS UTRAN Time Relationship Uncertainty"]
    #[doc = " nsec=nanosecond, usec=microsecond, msec=millisecond, sec=second"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "GPS-UTRAN-TRU")]
    #[non_exhaustive]
    pub enum GPSUTRANTRU {
        #[rasn(identifier = "nsec-50")]
        nsec_50 = 0,
        #[rasn(identifier = "nsec-500")]
        nsec_500 = 1,
        #[rasn(identifier = "usec-1")]
        usec_1 = 2,
        #[rasn(identifier = "usec-10")]
        usec_10 = 3,
        #[rasn(identifier = "msec-1")]
        msec_1 = 4,
        #[rasn(identifier = "msec-10")]
        msec_10 = 5,
        #[rasn(identifier = "msec-100")]
        msec_100 = 6,
        unreliable = 7,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "GPS-Week-Cycle", value("0..=7"))]
    pub struct GPSWeekCycle(pub u8);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGPSPositioningIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGPSPositioningIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGPSPositioningIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGPSPositioningIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGPSPositioningIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GPSPositioningIEExtensions(pub SequenceOf<AnonymousGPSPositioningIEExtensions>);
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " GPS and GANSS Positioning (Position Activation Request Message)"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct GPSPositioning {
        #[rasn(identifier = "gpsPositioningInstructions")]
        pub gps_positioning_instructions: GPSPositioningInstructions,
        #[rasn(identifier = "requestedDataValue")]
        pub requested_data_value: Option<RequestedDataValue>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<GPSPositioningIEExtensions>,
    }
    impl GPSPositioning {
        pub fn new(
            gps_positioning_instructions: GPSPositioningInstructions,
            requested_data_value: Option<RequestedDataValue>,
            i_e_extensions: Option<GPSPositioningIEExtensions>,
        ) -> Self {
            Self {
                gps_positioning_instructions,
                requested_data_value,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGPSPositioningInstructionsIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGPSPositioningInstructionsIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGPSPositioningInstructionsIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGPSPositioningInstructionsIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGPSPositioningInstructionsIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GPSPositioningInstructionsIEExtensions(
        pub SequenceOf<AnonymousGPSPositioningInstructionsIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct GPSPositioningInstructions {
        #[rasn(identifier = "horizontalAccuracyCode")]
        pub horizontal_accuracy_code: Option<HorizontalAccuracyCode>,
        #[rasn(identifier = "verticalAccuracyCode")]
        pub vertical_accuracy_code: Option<VerticalAccuracyCode>,
        #[rasn(identifier = "gpsTimingOfCellWanted")]
        pub gps_timing_of_cell_wanted: bool,
        #[rasn(identifier = "additionalAssistanceDataRequest")]
        pub additional_assistance_data_request: bool,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<GPSPositioningInstructionsIEExtensions>,
    }
    impl GPSPositioningInstructions {
        pub fn new(
            horizontal_accuracy_code: Option<HorizontalAccuracyCode>,
            vertical_accuracy_code: Option<VerticalAccuracyCode>,
            gps_timing_of_cell_wanted: bool,
            additional_assistance_data_request: bool,
            i_e_extensions: Option<GPSPositioningInstructionsIEExtensions>,
        ) -> Self {
            Self {
                horizontal_accuracy_code,
                vertical_accuracy_code,
                gps_timing_of_cell_wanted,
                additional_assistance_data_request,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGPSReferenceTimeUncertaintyIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGPSReferenceTimeUncertaintyIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGPSReferenceTimeUncertaintyIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGPSReferenceTimeUncertaintyIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGPSReferenceTimeUncertaintyIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GPSReferenceTimeUncertaintyIEExtensions(
        pub SequenceOf<AnonymousGPSReferenceTimeUncertaintyIEExtensions>,
    );
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " GPS Reference Time Uncertainty"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct GPSReferenceTimeUncertainty {
        #[rasn(value("0..=127"), identifier = "gps-RefTimeUNC")]
        pub gps_ref_time_unc: u8,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<GPSReferenceTimeUncertaintyIEExtensions>,
    }
    impl GPSReferenceTimeUncertainty {
        pub fn new(
            gps_ref_time_unc: u8,
            i_e_extensions: Option<GPSReferenceTimeUncertaintyIEExtensions>,
        ) -> Self {
            Self {
                gps_ref_time_unc,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "GSM-BCCH-ARFCN", value("0..=1023"))]
    pub struct GSMBCCHARFCN(pub u16);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "GSM-BSIC")]
    pub struct GSMBSIC {
        #[rasn(size("3"), identifier = "networkColourCode")]
        pub network_colour_code: BitString,
        #[rasn(size("3"), identifier = "baseStationColourCode")]
        pub base_station_colour_code: BitString,
    }
    impl GSMBSIC {
        pub fn new(network_colour_code: BitString, base_station_colour_code: BitString) -> Self {
            Self {
                network_colour_code,
                base_station_colour_code,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "GSM-RSSI", value("0..=63"))]
    pub struct GSMRSSI(pub u8);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousAnonymousGanssSatInfoAddNavListIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousAnonymousGanssSatInfoAddNavListIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousAnonymousGanssSatInfoAddNavListIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousAnonymousGanssSatInfoAddNavListIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousAnonymousGanssSatInfoAddNavListIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct AnonymousGanssSatInfoAddNavListIeExtensions(
        pub SequenceOf<AnonymousAnonymousGanssSatInfoAddNavListIeExtensions>,
    );
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    #[non_exhaustive]
    pub struct AnonymousGanssSatInfoAddNavList {
        #[rasn(value("0..=63"), identifier = "satId")]
        pub sat_id: u8,
        #[rasn(size("6"), identifier = "svHealth")]
        pub sv_health: BitString,
        #[rasn(size("11"))]
        pub iod: BitString,
        #[rasn(identifier = "ganssAddClockModels")]
        pub ganss_add_clock_models: GANSSAddClockModels,
        #[rasn(identifier = "ganssAddOrbitModels")]
        pub ganss_add_orbit_models: GANSSAddOrbitModels,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<AnonymousGanssSatInfoAddNavListIeExtensions>,
    }
    impl AnonymousGanssSatInfoAddNavList {
        pub fn new(
            sat_id: u8,
            sv_health: BitString,
            iod: BitString,
            ganss_add_clock_models: GANSSAddClockModels,
            ganss_add_orbit_models: GANSSAddOrbitModels,
            ie_extensions: Option<AnonymousGanssSatInfoAddNavListIeExtensions>,
        ) -> Self {
            Self {
                sat_id,
                sv_health,
                iod,
                ganss_add_clock_models,
                ganss_add_orbit_models,
                ie_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"), identifier = "Ganss-Sat-Info-AddNavList")]
    pub struct GanssSatInfoAddNavList(pub SequenceOf<AnonymousGanssSatInfoAddNavList>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGanssTimeModelGnssGnssIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGanssTimeModelGnssGnssIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGanssTimeModelGnssGnssIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGanssTimeModelGnssGnssIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGanssTimeModelGnssGnssIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GanssTimeModelGnssGnssIEExtensions(
        pub SequenceOf<AnonymousGanssTimeModelGnssGnssIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "Ganss-TimeModel-Gnss-Gnss")]
    #[non_exhaustive]
    pub struct GanssTimeModelGnssGnss {
        #[rasn(size("9"), identifier = "ganssTimeModelGnssGnssExt")]
        pub ganss_time_model_gnss_gnss_ext: BitString,
        #[rasn(identifier = "transmissionGanssTimeIndicator")]
        pub transmission_ganss_time_indicator: Option<TransmissionGanssTimeIndicator>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<GanssTimeModelGnssGnssIEExtensions>,
    }
    impl GanssTimeModelGnssGnss {
        pub fn new(
            ganss_time_model_gnss_gnss_ext: BitString,
            transmission_ganss_time_indicator: Option<TransmissionGanssTimeIndicator>,
            i_e_extensions: Option<GanssTimeModelGnssGnssIEExtensions>,
        ) -> Self {
            Self {
                ganss_time_model_gnss_gnss_ext,
                transmission_ganss_time_indicator,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGanssAlmanacAndSatelliteHealthReqIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGanssAlmanacAndSatelliteHealthReqIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGanssAlmanacAndSatelliteHealthReqIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGanssAlmanacAndSatelliteHealthReqIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGanssAlmanacAndSatelliteHealthReqIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GanssAlmanacAndSatelliteHealthReqIEExtensions(
        pub SequenceOf<AnonymousGanssAlmanacAndSatelliteHealthReqIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "Ganss-almanacAndSatelliteHealthReq")]
    #[non_exhaustive]
    pub struct GanssAlmanacAndSatelliteHealthReq {
        #[rasn(identifier = "transmissionGanssTimeIndicator")]
        pub transmission_ganss_time_indicator: Option<TransmissionGanssTimeIndicator>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<GanssAlmanacAndSatelliteHealthReqIEExtensions>,
    }
    impl GanssAlmanacAndSatelliteHealthReq {
        pub fn new(
            transmission_ganss_time_indicator: Option<TransmissionGanssTimeIndicator>,
            i_e_extensions: Option<GanssAlmanacAndSatelliteHealthReqIEExtensions>,
        ) -> Self {
            Self {
                transmission_ganss_time_indicator,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGanssRealTimeIntegrityReqIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGanssRealTimeIntegrityReqIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGanssRealTimeIntegrityReqIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGanssRealTimeIntegrityReqIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGanssRealTimeIntegrityReqIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GanssRealTimeIntegrityReqIEExtensions(
        pub SequenceOf<AnonymousGanssRealTimeIntegrityReqIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "Ganss-realTimeIntegrityReq")]
    #[non_exhaustive]
    pub struct GanssRealTimeIntegrityReq {
        #[rasn(identifier = "transmissionGanssTimeIndicator")]
        pub transmission_ganss_time_indicator: Option<TransmissionGanssTimeIndicator>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<GanssRealTimeIntegrityReqIEExtensions>,
    }
    impl GanssRealTimeIntegrityReq {
        pub fn new(
            transmission_ganss_time_indicator: Option<TransmissionGanssTimeIndicator>,
            i_e_extensions: Option<GanssRealTimeIntegrityReqIEExtensions>,
        ) -> Self {
            Self {
                transmission_ganss_time_indicator,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGanssReferenceMeasurementInfoReqIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGanssReferenceMeasurementInfoReqIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGanssReferenceMeasurementInfoReqIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGanssReferenceMeasurementInfoReqIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGanssReferenceMeasurementInfoReqIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GanssReferenceMeasurementInfoReqIEExtensions(
        pub SequenceOf<AnonymousGanssReferenceMeasurementInfoReqIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "Ganss-referenceMeasurementInfoReq")]
    #[non_exhaustive]
    pub struct GanssReferenceMeasurementInfoReq {
        #[rasn(identifier = "transmissionGanssTimeIndicator")]
        pub transmission_ganss_time_indicator: Option<TransmissionGanssTimeIndicator>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<GanssReferenceMeasurementInfoReqIEExtensions>,
    }
    impl GanssReferenceMeasurementInfoReq {
        pub fn new(
            transmission_ganss_time_indicator: Option<TransmissionGanssTimeIndicator>,
            i_e_extensions: Option<GanssReferenceMeasurementInfoReqIEExtensions>,
        ) -> Self {
            Self {
                transmission_ganss_time_indicator,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGanssUtcModelReqIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGanssUtcModelReqIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGanssUtcModelReqIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGanssUtcModelReqIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGanssUtcModelReqIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GanssUtcModelReqIEExtensions(pub SequenceOf<AnonymousGanssUtcModelReqIEExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "Ganss-utcModelReq")]
    #[non_exhaustive]
    pub struct GanssUtcModelReq {
        #[rasn(identifier = "transmissionGanssTimeIndicator")]
        pub transmission_ganss_time_indicator: Option<TransmissionGanssTimeIndicator>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<GanssUtcModelReqIEExtensions>,
    }
    impl GanssUtcModelReq {
        pub fn new(
            transmission_ganss_time_indicator: Option<TransmissionGanssTimeIndicator>,
            i_e_extensions: Option<GanssUtcModelReqIEExtensions>,
        ) -> Self {
            Self {
                transmission_ganss_time_indicator,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGanssCodePhaseAmbiguityExtIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGanssCodePhaseAmbiguityExtIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGanssCodePhaseAmbiguityExtIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGanssCodePhaseAmbiguityExtIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGanssCodePhaseAmbiguityExtIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GanssCodePhaseAmbiguityExtIeExtensions(
        pub SequenceOf<AnonymousGanssCodePhaseAmbiguityExtIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct GanssCodePhaseAmbiguityExt {
        #[rasn(value("32..=127"), identifier = "ganssCodePhaseAmbiguity-ext")]
        pub ganss_code_phase_ambiguity_ext: u8,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GanssCodePhaseAmbiguityExtIeExtensions>,
    }
    impl GanssCodePhaseAmbiguityExt {
        pub fn new(
            ganss_code_phase_ambiguity_ext: u8,
            ie_extensions: Option<GanssCodePhaseAmbiguityExtIeExtensions>,
        ) -> Self {
            Self {
                ganss_code_phase_ambiguity_ext,
                ie_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGanssDataBitsIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGanssDataBitsIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGanssDataBitsIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGanssDataBitsIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGanssDataBitsIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GanssDataBitsIEExtensions(pub SequenceOf<AnonymousGanssDataBitsIEExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct GanssDataBits {
        #[rasn(value("0..=86399"), identifier = "ganssTod")]
        pub ganss_tod: u32,
        #[rasn(identifier = "dataBitAssistancelist")]
        pub data_bit_assistancelist: ReqDataBitAssistanceList,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<GanssDataBitsIEExtensions>,
    }
    impl GanssDataBits {
        pub fn new(
            ganss_tod: u32,
            data_bit_assistancelist: ReqDataBitAssistanceList,
            i_e_extensions: Option<GanssDataBitsIEExtensions>,
        ) -> Self {
            Self {
                ganss_tod,
                data_bit_assistancelist,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGanssIntegerCodePhaseExtIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGanssIntegerCodePhaseExtIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGanssIntegerCodePhaseExtIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGanssIntegerCodePhaseExtIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGanssIntegerCodePhaseExtIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GanssIntegerCodePhaseExtIeExtensions(
        pub SequenceOf<AnonymousGanssIntegerCodePhaseExtIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct GanssIntegerCodePhaseExt {
        #[rasn(value("64..=127"), identifier = "ganssIntegerCodePhase-ext")]
        pub ganss_integer_code_phase_ext: u8,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<GanssIntegerCodePhaseExtIeExtensions>,
    }
    impl GanssIntegerCodePhaseExt {
        pub fn new(
            ganss_integer_code_phase_ext: u8,
            ie_extensions: Option<GanssIntegerCodePhaseExtIeExtensions>,
        ) -> Self {
            Self {
                ganss_integer_code_phase_ext,
                ie_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGanssReqGenericDataIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGanssReqGenericDataIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGanssReqGenericDataIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGanssReqGenericDataIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGanssReqGenericDataIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GanssReqGenericDataIEExtensions(
        pub SequenceOf<AnonymousGanssReqGenericDataIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct GanssReqGenericData {
        #[rasn(identifier = "ganssId")]
        pub ganss_id: Option<GANSSID>,
        #[rasn(identifier = "ganssRealTimeIntegrity")]
        pub ganss_real_time_integrity: Option<bool>,
        #[rasn(identifier = "ganssDifferentialCorrection")]
        pub ganss_differential_correction: Option<DGANSSSigIdReq>,
        #[rasn(identifier = "ganssAlmanac")]
        pub ganss_almanac: Option<bool>,
        #[rasn(identifier = "ganssNavigationModel")]
        pub ganss_navigation_model: Option<bool>,
        #[rasn(size("9"), identifier = "ganssTimeModelGnssGnss")]
        pub ganss_time_model_gnss_gnss: Option<BitString>,
        #[rasn(identifier = "ganssReferenceMeasurementInfo")]
        pub ganss_reference_measurement_info: Option<bool>,
        #[rasn(identifier = "ganssDataBits")]
        pub ganss_data_bits: Option<GanssDataBits>,
        #[rasn(identifier = "ganssUTCModel")]
        pub ganss_utcmodel: Option<bool>,
        #[rasn(identifier = "ganssNavigationModelAdditionalData")]
        pub ganss_navigation_model_additional_data: Option<NavigationModelGANSS>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<GanssReqGenericDataIEExtensions>,
    }
    impl GanssReqGenericData {
        pub fn new(
            ganss_id: Option<GANSSID>,
            ganss_real_time_integrity: Option<bool>,
            ganss_differential_correction: Option<DGANSSSigIdReq>,
            ganss_almanac: Option<bool>,
            ganss_navigation_model: Option<bool>,
            ganss_time_model_gnss_gnss: Option<BitString>,
            ganss_reference_measurement_info: Option<bool>,
            ganss_data_bits: Option<GanssDataBits>,
            ganss_utcmodel: Option<bool>,
            ganss_navigation_model_additional_data: Option<NavigationModelGANSS>,
            i_e_extensions: Option<GanssReqGenericDataIEExtensions>,
        ) -> Self {
            Self {
                ganss_id,
                ganss_real_time_integrity,
                ganss_differential_correction,
                ganss_almanac,
                ganss_navigation_model,
                ganss_time_model_gnss_gnss,
                ganss_reference_measurement_info,
                ganss_data_bits,
                ganss_utcmodel,
                ganss_navigation_model_additional_data,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=8"))]
    pub struct GanssRequestedGenericAssistanceDataList(pub SequenceOf<GanssReqGenericData>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("1..=144", extensible))]
    pub struct GapDuration(pub Integer);
    #[doc = " Unit frame"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("1..=14"))]
    pub struct GapLength(pub u8);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum GeographicalCoordinatesLatitudeSign {
        north = 0,
        south = 1,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousGeographicalCoordinatesIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousGeographicalCoordinatesIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousGeographicalCoordinatesIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousGeographicalCoordinatesIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousGeographicalCoordinatesIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct GeographicalCoordinatesIEExtensions(
        pub SequenceOf<AnonymousGeographicalCoordinatesIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct GeographicalCoordinates {
        #[rasn(identifier = "latitudeSign")]
        pub latitude_sign: GeographicalCoordinatesLatitudeSign,
        #[rasn(value("0..=8388607"))]
        pub latitude: u32,
        #[rasn(value("-8388608..=8388607"))]
        pub longitude: i32,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<GeographicalCoordinatesIEExtensions>,
    }
    impl GeographicalCoordinates {
        pub fn new(
            latitude_sign: GeographicalCoordinatesLatitudeSign,
            latitude: u32,
            longitude: i32,
            i_e_extensions: Option<GeographicalCoordinatesIEExtensions>,
        ) -> Self {
            Self {
                latitude_sign,
                latitude,
                longitude,
                i_e_extensions,
            }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Horizontal Accuracy Code"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=127"))]
    pub struct HorizontalAccuracyCode(pub u8);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    pub struct HorizontalSpeedAndBearing {
        #[rasn(value("0..=359"))]
        pub bearing: u16,
        #[rasn(value("0..=2047"), identifier = "horizontalSpeed")]
        pub horizontal_speed: u16,
    }
    impl HorizontalSpeedAndBearing {
        pub fn new(bearing: u16, horizontal_speed: u16) -> Self {
            Self {
                bearing,
                horizontal_speed,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousHorizontalVelocityIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousHorizontalVelocityIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousHorizontalVelocityIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousHorizontalVelocityIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousHorizontalVelocityIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct HorizontalVelocityIEExtensions(
        pub SequenceOf<AnonymousHorizontalVelocityIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct HorizontalVelocity {
        #[rasn(identifier = "horizontalSpeedAndBearing")]
        pub horizontal_speed_and_bearing: HorizontalSpeedAndBearing,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<HorizontalVelocityIEExtensions>,
    }
    impl HorizontalVelocity {
        pub fn new(
            horizontal_speed_and_bearing: HorizontalSpeedAndBearing,
            i_e_extensions: Option<HorizontalVelocityIEExtensions>,
        ) -> Self {
            Self {
                horizontal_speed_and_bearing,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousHorizontalVelocityWithUncertaintyIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousHorizontalVelocityWithUncertaintyIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousHorizontalVelocityWithUncertaintyIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousHorizontalVelocityWithUncertaintyIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousHorizontalVelocityWithUncertaintyIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct HorizontalVelocityWithUncertaintyIEExtensions(
        pub SequenceOf<AnonymousHorizontalVelocityWithUncertaintyIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct HorizontalVelocityWithUncertainty {
        #[rasn(identifier = "horizontalSpeedAndBearing")]
        pub horizontal_speed_and_bearing: HorizontalSpeedAndBearing,
        #[rasn(value("0..=255"), identifier = "uncertaintySpeed")]
        pub uncertainty_speed: u8,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<HorizontalVelocityWithUncertaintyIEExtensions>,
    }
    impl HorizontalVelocityWithUncertainty {
        pub fn new(
            horizontal_speed_and_bearing: HorizontalSpeedAndBearing,
            uncertainty_speed: u8,
            i_e_extensions: Option<HorizontalVelocityWithUncertaintyIEExtensions>,
        ) -> Self {
            Self {
                horizontal_speed_and_bearing,
                uncertainty_speed,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousHorizontalWithVerticalVelocityIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousHorizontalWithVerticalVelocityIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousHorizontalWithVerticalVelocityIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousHorizontalWithVerticalVelocityIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousHorizontalWithVerticalVelocityIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct HorizontalWithVerticalVelocityIEExtensions(
        pub SequenceOf<AnonymousHorizontalWithVerticalVelocityIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct HorizontalWithVerticalVelocity {
        #[rasn(identifier = "horizontalSpeedAndBearing")]
        pub horizontal_speed_and_bearing: HorizontalSpeedAndBearing,
        #[rasn(identifier = "verticalVelocity")]
        pub vertical_velocity: VerticalVelocity,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<HorizontalWithVerticalVelocityIEExtensions>,
    }
    impl HorizontalWithVerticalVelocity {
        pub fn new(
            horizontal_speed_and_bearing: HorizontalSpeedAndBearing,
            vertical_velocity: VerticalVelocity,
            i_e_extensions: Option<HorizontalWithVerticalVelocityIEExtensions>,
        ) -> Self {
            Self {
                horizontal_speed_and_bearing,
                vertical_velocity,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousHorizontalWithVerticalVelocityAndUncertaintyIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousHorizontalWithVerticalVelocityAndUncertaintyIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality:
            AnonymousHorizontalWithVerticalVelocityAndUncertaintyIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousHorizontalWithVerticalVelocityAndUncertaintyIEExtensions {
        pub fn new(
            id: u16,
            criticality : AnonymousHorizontalWithVerticalVelocityAndUncertaintyIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct HorizontalWithVerticalVelocityAndUncertaintyIEExtensions(
        pub SequenceOf<AnonymousHorizontalWithVerticalVelocityAndUncertaintyIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct HorizontalWithVerticalVelocityAndUncertainty {
        #[rasn(identifier = "horizontalSpeedAndBearing")]
        pub horizontal_speed_and_bearing: HorizontalSpeedAndBearing,
        #[rasn(identifier = "verticalVelocity")]
        pub vertical_velocity: VerticalVelocity,
        #[rasn(value("0..=255"), identifier = "horizontalUncertaintySpeed")]
        pub horizontal_uncertainty_speed: u8,
        #[rasn(value("0..=255"), identifier = "verticalUncertaintySpeed")]
        pub vertical_uncertainty_speed: u8,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<HorizontalWithVerticalVelocityAndUncertaintyIEExtensions>,
    }
    impl HorizontalWithVerticalVelocityAndUncertainty {
        pub fn new(
            horizontal_speed_and_bearing: HorizontalSpeedAndBearing,
            vertical_velocity: VerticalVelocity,
            horizontal_uncertainty_speed: u8,
            vertical_uncertainty_speed: u8,
            i_e_extensions: Option<HorizontalWithVerticalVelocityAndUncertaintyIEExtensions>,
        ) -> Self {
            Self {
                horizontal_speed_and_bearing,
                vertical_velocity,
                horizontal_uncertainty_speed,
                vertical_uncertainty_speed,
                i_e_extensions,
            }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " IMEI, IMSI"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " IMEI"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct IMEI(pub FixedOctetString<8usize>);
    #[doc = " IMSI"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("3..=8"))]
    pub struct IMSI(pub OctetString);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "IP-Length")]
    #[non_exhaustive]
    pub enum IPLength {
        ipl5 = 0,
        ipl10 = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "IP-Spacing")]
    #[non_exhaustive]
    pub enum IPSpacing {
        e5 = 0,
        e7 = 1,
        e10 = 2,
        e15 = 3,
        e20 = 4,
        e30 = 5,
        e40 = 6,
        e50 = 7,
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Include Velocity"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum IncludeVelocity {
        requested = 0,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousInformationAvailableIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousInformationAvailableIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousInformationAvailableIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousInformationAvailableIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousInformationAvailableIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct InformationAvailableIEExtensions(
        pub SequenceOf<AnonymousInformationAvailableIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct InformationAvailable {
        #[rasn(identifier = "requestedDataValue")]
        pub requested_data_value: RequestedDataValue,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<InformationAvailableIEExtensions>,
    }
    impl InformationAvailable {
        pub fn new(
            requested_data_value: RequestedDataValue,
            i_e_extensions: Option<InformationAvailableIEExtensions>,
        ) -> Self {
            Self {
                requested_data_value,
                i_e_extensions,
            }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Information Exchange ID"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=1048575"))]
    pub struct InformationExchangeID(pub u32);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(delegate)]
    pub struct InformationNotAvailable(pub ());
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Information Report Characteristics"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct InformationReportCharacteristics {
        #[rasn(identifier = "type")]
        pub r_type: InformationReportCharacteristicsType,
        pub periodicity: Option<InformationReportPeriodicity>,
    }
    impl InformationReportCharacteristics {
        pub fn new(
            r_type: InformationReportCharacteristicsType,
            periodicity: Option<InformationReportPeriodicity>,
        ) -> Self {
            Self {
                r_type,
                periodicity,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum InformationReportCharacteristicsType {
        onDemand = 0,
        periodic = 1,
        onModification = 2,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    #[non_exhaustive]
    pub enum InformationReportPeriodicity {
        #[rasn(value("1..=60", extensible))]
        min(Integer),
        #[rasn(value("1..=24", extensible))]
        hour(Integer),
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Information Type"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    #[non_exhaustive]
    pub enum InformationType {
        implicitInformation(MethodType),
        explicitInformation(ExplicitInformationList),
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousIonosphericModelIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousIonosphericModelIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousIonosphericModelIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousIonosphericModelIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousIonosphericModelIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct IonosphericModelIEExtensions(pub SequenceOf<AnonymousIonosphericModelIEExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct IonosphericModel {
        #[rasn(identifier = "transmissionTOWIndicator")]
        pub transmission_towindicator: TransmissionTOWIndicator,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<IonosphericModelIEExtensions>,
    }
    impl IonosphericModel {
        pub fn new(
            transmission_towindicator: TransmissionTOWIndicator,
            i_e_extensions: Option<IonosphericModelIEExtensions>,
        ) -> Self {
            Self {
                transmission_towindicator,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"))]
    pub struct MBSMeasurementList(pub SequenceOf<MBSMeasurementListElement>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousMBSMeasurementListElementIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousMBSMeasurementListElementIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousMBSMeasurementListElementIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousMBSMeasurementListElementIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousMBSMeasurementListElementIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct MBSMeasurementListElementIEExtensions(
        pub SequenceOf<AnonymousMBSMeasurementListElementIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "MBSMeasurementList-Element")]
    #[non_exhaustive]
    pub struct MBSMeasurementListElement {
        #[rasn(value("0..=32767"), identifier = "transmitterID")]
        pub transmitter_id: u16,
        #[rasn(value("0..=2097151"))]
        pub codephase: u32,
        #[rasn(value("0..=63"), identifier = "codephaseRMS")]
        pub codephase_rms: u8,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<MBSMeasurementListElementIEExtensions>,
    }
    impl MBSMeasurementListElement {
        pub fn new(
            transmitter_id: u16,
            codephase: u32,
            codephase_rms: u8,
            i_e_extensions: Option<MBSMeasurementListElementIEExtensions>,
        ) -> Self {
            Self {
                transmitter_id,
                codephase,
                codephase_rms,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "Max-Set-E-DPDCHs")]
    #[non_exhaustive]
    pub enum MaxSetEDPDCHs {
        vN64 = 0,
        vN32 = 1,
        vN16 = 2,
        vN8 = 3,
        v2xN4 = 4,
        v2xN2 = 5,
        v2xN2plus2xN4 = 6,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "MaxPRACH-MidambleShifts")]
    #[non_exhaustive]
    pub enum MaxPRACHMidambleShifts {
        shift4 = 0,
        shift8 = 1,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousMeasInstructionsUsedIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousMeasInstructionsUsedIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousMeasInstructionsUsedIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousMeasInstructionsUsedIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousMeasInstructionsUsedIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct MeasInstructionsUsedIEExtensions(
        pub SequenceOf<AnonymousMeasInstructionsUsedIEExtensions>,
    );
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Measurement Instructions Used"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct MeasInstructionsUsed {
        #[rasn(identifier = "measurementValidity")]
        pub measurement_validity: MeasurementValidity,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<MeasInstructionsUsedIEExtensions>,
    }
    impl MeasInstructionsUsed {
        pub fn new(
            measurement_validity: MeasurementValidity,
            i_e_extensions: Option<MeasInstructionsUsedIEExtensions>,
        ) -> Self {
            Self {
                measurement_validity,
                i_e_extensions,
            }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " GPS Measured Results"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=3"))]
    pub struct MeasuredResultsList(pub SequenceOf<GPSMeasuredResults>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum MeasurementValidityUeState {
        #[rasn(identifier = "cell-DCH")]
        cell_DCH = 0,
        #[rasn(identifier = "all-States-Except-Cell-DCH")]
        all_States_Except_Cell_DCH = 1,
        #[rasn(identifier = "all-States")]
        all_States = 2,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousMeasurementValidityIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousMeasurementValidityIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousMeasurementValidityIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousMeasurementValidityIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousMeasurementValidityIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct MeasurementValidityIEExtensions(
        pub SequenceOf<AnonymousMeasurementValidityIEExtensions>,
    );
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Measurement Validity"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct MeasurementValidity {
        #[rasn(identifier = "ue-State")]
        pub ue_state: MeasurementValidityUeState,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<MeasurementValidityIEExtensions>,
    }
    impl MeasurementValidity {
        pub fn new(
            ue_state: MeasurementValidityUeState,
            i_e_extensions: Option<MeasurementValidityIEExtensions>,
        ) -> Self {
            Self {
                ue_state,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousAnonymousMessageStructureIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousAnonymousMessageStructureIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousAnonymousMessageStructureIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousAnonymousMessageStructureIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousAnonymousMessageStructureIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct AnonymousMessageStructureIEExtensions(
        pub SequenceOf<AnonymousAnonymousMessageStructureIEExtensions>,
    );
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    #[non_exhaustive]
    pub struct AnonymousMessageStructure {
        #[rasn(identifier = "iE-ID")]
        pub i_e_id: ProtocolIEID,
        #[rasn(identifier = "repetitionNumber")]
        pub repetition_number: Option<MessageStructureRepetition>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<AnonymousMessageStructureIEExtensions>,
    }
    impl AnonymousMessageStructure {
        pub fn new(
            i_e_id: ProtocolIEID,
            repetition_number: Option<MessageStructureRepetition>,
            i_e_extensions: Option<AnonymousMessageStructureIEExtensions>,
        ) -> Self {
            Self {
                i_e_id,
                repetition_number,
                i_e_extensions,
            }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Message Structure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=256"))]
    pub struct MessageStructure(pub SequenceOf<AnonymousMessageStructure>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("1..=256"))]
    pub struct MessageStructureRepetition(pub u16);
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Method Type"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum MethodType {
        #[rasn(identifier = "ue-assisted")]
        ue_assisted = 0,
        #[rasn(identifier = "ue-based")]
        ue_based = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum MidambleConfigurationBurstType1And3 {
        v4 = 0,
        v8 = 1,
        v16 = 2,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum MidambleConfigurationBurstType2 {
        v3 = 0,
        v6 = 1,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    #[non_exhaustive]
    pub enum MidambleShiftAndBurstTypeType1MidambleAllocationMode {
        defaultMidamble(()),
        commonMidamble(()),
        ueSpecificMidamble(MidambleShiftLong),
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct MidambleShiftAndBurstTypeType1 {
        #[rasn(identifier = "midambleConfigurationBurstType1And3")]
        pub midamble_configuration_burst_type1_and3: MidambleConfigurationBurstType1And3,
        #[rasn(identifier = "midambleAllocationMode")]
        pub midamble_allocation_mode: MidambleShiftAndBurstTypeType1MidambleAllocationMode,
    }
    impl MidambleShiftAndBurstTypeType1 {
        pub fn new(
            midamble_configuration_burst_type1_and3: MidambleConfigurationBurstType1And3,
            midamble_allocation_mode: MidambleShiftAndBurstTypeType1MidambleAllocationMode,
        ) -> Self {
            Self {
                midamble_configuration_burst_type1_and3,
                midamble_allocation_mode,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    #[non_exhaustive]
    pub enum MidambleShiftAndBurstTypeType2MidambleAllocationMode {
        defaultMidamble(()),
        commonMidamble(()),
        ueSpecificMidamble(MidambleShiftShort),
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct MidambleShiftAndBurstTypeType2 {
        #[rasn(identifier = "midambleConfigurationBurstType2")]
        pub midamble_configuration_burst_type2: MidambleConfigurationBurstType2,
        #[rasn(identifier = "midambleAllocationMode")]
        pub midamble_allocation_mode: MidambleShiftAndBurstTypeType2MidambleAllocationMode,
    }
    impl MidambleShiftAndBurstTypeType2 {
        pub fn new(
            midamble_configuration_burst_type2: MidambleConfigurationBurstType2,
            midamble_allocation_mode: MidambleShiftAndBurstTypeType2MidambleAllocationMode,
        ) -> Self {
            Self {
                midamble_configuration_burst_type2,
                midamble_allocation_mode,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    #[non_exhaustive]
    pub enum MidambleShiftAndBurstTypeType3MidambleAllocationMode {
        defaultMidamble(()),
        ueSpecificMidamble(MidambleShiftLong),
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct MidambleShiftAndBurstTypeType3 {
        #[rasn(identifier = "midambleConfigurationBurstType1And3")]
        pub midamble_configuration_burst_type1_and3: MidambleConfigurationBurstType1And3,
        #[rasn(identifier = "midambleAllocationMode")]
        pub midamble_allocation_mode: MidambleShiftAndBurstTypeType3MidambleAllocationMode,
    }
    impl MidambleShiftAndBurstTypeType3 {
        pub fn new(
            midamble_configuration_burst_type1_and3: MidambleConfigurationBurstType1And3,
            midamble_allocation_mode: MidambleShiftAndBurstTypeType3MidambleAllocationMode,
        ) -> Self {
            Self {
                midamble_configuration_burst_type1_and3,
                midamble_allocation_mode,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    #[non_exhaustive]
    pub enum MidambleShiftAndBurstType {
        type1(MidambleShiftAndBurstTypeType1),
        type2(MidambleShiftAndBurstTypeType2),
        type3(MidambleShiftAndBurstTypeType3),
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=15"))]
    pub struct MidambleShiftLong(pub u8);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=5"))]
    pub struct MidambleShiftShort(pub u8);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum MultipathIndicator {
        nm = 0,
        low = 1,
        medium = 2,
        high = 3,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousNAVclockModelIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousNAVclockModelIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousNAVclockModelIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousNAVclockModelIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousNAVclockModelIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct NAVclockModelIeExtensions(pub SequenceOf<AnonymousNAVclockModelIeExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct NAVclockModel {
        #[rasn(size("16"), identifier = "navToc")]
        pub nav_toc: BitString,
        #[rasn(size("8"))]
        pub navaf2: BitString,
        #[rasn(size("16"))]
        pub navaf1: BitString,
        #[rasn(size("22"))]
        pub navaf0: BitString,
        #[rasn(size("8"), identifier = "navTgd")]
        pub nav_tgd: BitString,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<NAVclockModelIeExtensions>,
    }
    impl NAVclockModel {
        pub fn new(
            nav_toc: BitString,
            navaf2: BitString,
            navaf1: BitString,
            navaf0: BitString,
            nav_tgd: BitString,
            ie_extensions: Option<NAVclockModelIeExtensions>,
        ) -> Self {
            Self {
                nav_toc,
                navaf2,
                navaf1,
                navaf0,
                nav_tgd,
                ie_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousNavModelBDSKeplerianSetIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousNavModelBDSKeplerianSetIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousNavModelBDSKeplerianSetIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousNavModelBDSKeplerianSetIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousNavModelBDSKeplerianSetIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct NavModelBDSKeplerianSetIeExtensions(
        pub SequenceOf<AnonymousNavModelBDSKeplerianSetIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "NavModel-BDSKeplerianSet")]
    #[non_exhaustive]
    pub struct NavModelBDSKeplerianSet {
        #[rasn(size("4"), identifier = "uRAIndex-BDS")]
        pub u_raindex_bds: BitString,
        #[rasn(size("17"), identifier = "tOA-BDS")]
        pub t_oa_bds: BitString,
        #[rasn(size("32"), identifier = "a1-2-BDS")]
        pub a1_2_bds: BitString,
        #[rasn(size("32"), identifier = "e-BDS")]
        pub e_bds: BitString,
        #[rasn(size("32"), identifier = "oMG-BDS")]
        pub o_mg_bds: BitString,
        #[rasn(size("16"), identifier = "dLTn-BDS")]
        pub d_ltn_bds: BitString,
        #[rasn(size("32"), identifier = "m0-BDS")]
        pub m0_bds: BitString,
        #[rasn(size("32"), identifier = "oMG0-BDS")]
        pub o_mg0_bds: BitString,
        #[rasn(size("24"), identifier = "oMGdot-BDS")]
        pub o_mgdot_bds: BitString,
        #[rasn(size("32"), identifier = "i0-BDS")]
        pub i0_bds: BitString,
        #[rasn(size("14"), identifier = "iDOT-BDS")]
        pub i_dot_bds: BitString,
        #[rasn(size("18"), identifier = "cuc-BDS")]
        pub cuc_bds: BitString,
        #[rasn(size("18"), identifier = "cus-BDS")]
        pub cus_bds: BitString,
        #[rasn(size("18"), identifier = "crc-BDS")]
        pub crc_bds: BitString,
        #[rasn(size("18"), identifier = "crs-BDS")]
        pub crs_bds: BitString,
        #[rasn(size("18"), identifier = "cic-BDS")]
        pub cic_bds: BitString,
        #[rasn(size("18"), identifier = "cis-BDS")]
        pub cis_bds: BitString,
        #[rasn(size("5"), identifier = "aODE-BDS")]
        pub a_ode_bds: BitString,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<NavModelBDSKeplerianSetIeExtensions>,
    }
    impl NavModelBDSKeplerianSet {
        pub fn new(
            u_raindex_bds: BitString,
            t_oa_bds: BitString,
            a1_2_bds: BitString,
            e_bds: BitString,
            o_mg_bds: BitString,
            d_ltn_bds: BitString,
            m0_bds: BitString,
            o_mg0_bds: BitString,
            o_mgdot_bds: BitString,
            i0_bds: BitString,
            i_dot_bds: BitString,
            cuc_bds: BitString,
            cus_bds: BitString,
            crc_bds: BitString,
            crs_bds: BitString,
            cic_bds: BitString,
            cis_bds: BitString,
            a_ode_bds: BitString,
            ie_extensions: Option<NavModelBDSKeplerianSetIeExtensions>,
        ) -> Self {
            Self {
                u_raindex_bds,
                t_oa_bds,
                a1_2_bds,
                e_bds,
                o_mg_bds,
                d_ltn_bds,
                m0_bds,
                o_mg0_bds,
                o_mgdot_bds,
                i0_bds,
                i_dot_bds,
                cuc_bds,
                cus_bds,
                crc_bds,
                crs_bds,
                cic_bds,
                cis_bds,
                a_ode_bds,
                ie_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousNavModelCNAVKeplerianSetIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousNavModelCNAVKeplerianSetIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousNavModelCNAVKeplerianSetIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousNavModelCNAVKeplerianSetIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousNavModelCNAVKeplerianSetIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct NavModelCNAVKeplerianSetIeExtensions(
        pub SequenceOf<AnonymousNavModelCNAVKeplerianSetIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "NavModel-CNAVKeplerianSet")]
    #[non_exhaustive]
    pub struct NavModelCNAVKeplerianSet {
        #[rasn(size("11"), identifier = "cnavTop")]
        pub cnav_top: BitString,
        #[rasn(size("5"), identifier = "cnavURAindex")]
        pub cnav_uraindex: BitString,
        #[rasn(size("26"), identifier = "cnavDeltaA")]
        pub cnav_delta_a: BitString,
        #[rasn(size("25"), identifier = "cnavAdot")]
        pub cnav_adot: BitString,
        #[rasn(size("17"), identifier = "cnavDeltaNo")]
        pub cnav_delta_no: BitString,
        #[rasn(size("23"), identifier = "cnavDeltaNoDot")]
        pub cnav_delta_no_dot: BitString,
        #[rasn(size("33"), identifier = "cnavMo")]
        pub cnav_mo: BitString,
        #[rasn(size("33"), identifier = "cnavE")]
        pub cnav_e: BitString,
        #[rasn(size("33"), identifier = "cnavOmega")]
        pub cnav_omega: BitString,
        #[rasn(size("33"), identifier = "cnavOMEGA0")]
        pub cnav_omega0: BitString,
        #[rasn(size("17"), identifier = "cnavDeltaOmegaDot")]
        pub cnav_delta_omega_dot: BitString,
        #[rasn(size("33"), identifier = "cnavIo")]
        pub cnav_io: BitString,
        #[rasn(size("15"), identifier = "cnavIoDot")]
        pub cnav_io_dot: BitString,
        #[rasn(size("16"), identifier = "cnavCis")]
        pub cnav_cis: BitString,
        #[rasn(size("16"), identifier = "cnavCic")]
        pub cnav_cic: BitString,
        #[rasn(size("24"), identifier = "cnavCrs")]
        pub cnav_crs: BitString,
        #[rasn(size("24"), identifier = "cnavCrc")]
        pub cnav_crc: BitString,
        #[rasn(size("21"), identifier = "cnavCus")]
        pub cnav_cus: BitString,
        #[rasn(size("21"), identifier = "cnavCuc")]
        pub cnav_cuc: BitString,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<NavModelCNAVKeplerianSetIeExtensions>,
    }
    impl NavModelCNAVKeplerianSet {
        pub fn new(
            cnav_top: BitString,
            cnav_uraindex: BitString,
            cnav_delta_a: BitString,
            cnav_adot: BitString,
            cnav_delta_no: BitString,
            cnav_delta_no_dot: BitString,
            cnav_mo: BitString,
            cnav_e: BitString,
            cnav_omega: BitString,
            cnav_omega0: BitString,
            cnav_delta_omega_dot: BitString,
            cnav_io: BitString,
            cnav_io_dot: BitString,
            cnav_cis: BitString,
            cnav_cic: BitString,
            cnav_crs: BitString,
            cnav_crc: BitString,
            cnav_cus: BitString,
            cnav_cuc: BitString,
            ie_extensions: Option<NavModelCNAVKeplerianSetIeExtensions>,
        ) -> Self {
            Self {
                cnav_top,
                cnav_uraindex,
                cnav_delta_a,
                cnav_adot,
                cnav_delta_no,
                cnav_delta_no_dot,
                cnav_mo,
                cnav_e,
                cnav_omega,
                cnav_omega0,
                cnav_delta_omega_dot,
                cnav_io,
                cnav_io_dot,
                cnav_cis,
                cnav_cic,
                cnav_crs,
                cnav_crc,
                cnav_cus,
                cnav_cuc,
                ie_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousNavModelGLONASSecefIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousNavModelGLONASSecefIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousNavModelGLONASSecefIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousNavModelGLONASSecefIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousNavModelGLONASSecefIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct NavModelGLONASSecefIeExtensions(
        pub SequenceOf<AnonymousNavModelGLONASSecefIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "NavModel-GLONASSecef")]
    #[non_exhaustive]
    pub struct NavModelGLONASSecef {
        #[rasn(size("5"), identifier = "gloEn")]
        pub glo_en: BitString,
        #[rasn(size("2"), identifier = "gloP1")]
        pub glo_p1: BitString,
        #[rasn(size("1"), identifier = "gloP2")]
        pub glo_p2: BitString,
        #[rasn(size("2"), identifier = "gloM")]
        pub glo_m: Option<BitString>,
        #[rasn(size("27"), identifier = "gloX")]
        pub glo_x: BitString,
        #[rasn(size("24"), identifier = "gloXdot")]
        pub glo_xdot: BitString,
        #[rasn(size("5"), identifier = "gloXdotdot")]
        pub glo_xdotdot: BitString,
        #[rasn(size("27"), identifier = "gloY")]
        pub glo_y: BitString,
        #[rasn(size("24"), identifier = "gloYdot")]
        pub glo_ydot: BitString,
        #[rasn(size("5"), identifier = "gloYdotdot")]
        pub glo_ydotdot: BitString,
        #[rasn(size("27"), identifier = "gloZ")]
        pub glo_z: BitString,
        #[rasn(size("24"), identifier = "gloZdot")]
        pub glo_zdot: BitString,
        #[rasn(size("5"), identifier = "gloZdotdot")]
        pub glo_zdotdot: BitString,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<NavModelGLONASSecefIeExtensions>,
    }
    impl NavModelGLONASSecef {
        pub fn new(
            glo_en: BitString,
            glo_p1: BitString,
            glo_p2: BitString,
            glo_m: Option<BitString>,
            glo_x: BitString,
            glo_xdot: BitString,
            glo_xdotdot: BitString,
            glo_y: BitString,
            glo_ydot: BitString,
            glo_ydotdot: BitString,
            glo_z: BitString,
            glo_zdot: BitString,
            glo_zdotdot: BitString,
            ie_extensions: Option<NavModelGLONASSecefIeExtensions>,
        ) -> Self {
            Self {
                glo_en,
                glo_p1,
                glo_p2,
                glo_m,
                glo_x,
                glo_xdot,
                glo_xdotdot,
                glo_y,
                glo_ydot,
                glo_ydotdot,
                glo_z,
                glo_zdot,
                glo_zdotdot,
                ie_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousNavModelNAVKeplerianSetIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousNavModelNAVKeplerianSetIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousNavModelNAVKeplerianSetIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousNavModelNAVKeplerianSetIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousNavModelNAVKeplerianSetIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct NavModelNAVKeplerianSetIeExtensions(
        pub SequenceOf<AnonymousNavModelNAVKeplerianSetIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "NavModel-NAVKeplerianSet")]
    #[non_exhaustive]
    pub struct NavModelNAVKeplerianSet {
        #[rasn(size("4"), identifier = "navURA")]
        pub nav_ura: BitString,
        #[rasn(size("1"), identifier = "navFitFlag")]
        pub nav_fit_flag: BitString,
        #[rasn(size("16"), identifier = "navToe")]
        pub nav_toe: BitString,
        #[rasn(size("32"), identifier = "navOmega")]
        pub nav_omega: BitString,
        #[rasn(size("16"), identifier = "navDeltaN")]
        pub nav_delta_n: BitString,
        #[rasn(size("32"), identifier = "navM0")]
        pub nav_m0: BitString,
        #[rasn(size("24"), identifier = "navOmegaADot")]
        pub nav_omega_adot: BitString,
        #[rasn(size("32"), identifier = "navE")]
        pub nav_e: BitString,
        #[rasn(size("14"), identifier = "navIDot")]
        pub nav_idot: BitString,
        #[rasn(size("32"), identifier = "navAPowerHalf")]
        pub nav_apower_half: BitString,
        #[rasn(size("32"), identifier = "navI0")]
        pub nav_i0: BitString,
        #[rasn(size("32"), identifier = "navOmegaA0")]
        pub nav_omega_a0: BitString,
        #[rasn(size("16"), identifier = "navCrs")]
        pub nav_crs: BitString,
        #[rasn(size("16"), identifier = "navCis")]
        pub nav_cis: BitString,
        #[rasn(size("16"), identifier = "navCus")]
        pub nav_cus: BitString,
        #[rasn(size("16"), identifier = "navCrc")]
        pub nav_crc: BitString,
        #[rasn(size("16"), identifier = "navCic")]
        pub nav_cic: BitString,
        #[rasn(size("16"), identifier = "navCuc")]
        pub nav_cuc: BitString,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<NavModelNAVKeplerianSetIeExtensions>,
    }
    impl NavModelNAVKeplerianSet {
        pub fn new(
            nav_ura: BitString,
            nav_fit_flag: BitString,
            nav_toe: BitString,
            nav_omega: BitString,
            nav_delta_n: BitString,
            nav_m0: BitString,
            nav_omega_adot: BitString,
            nav_e: BitString,
            nav_idot: BitString,
            nav_apower_half: BitString,
            nav_i0: BitString,
            nav_omega_a0: BitString,
            nav_crs: BitString,
            nav_cis: BitString,
            nav_cus: BitString,
            nav_crc: BitString,
            nav_cic: BitString,
            nav_cuc: BitString,
            ie_extensions: Option<NavModelNAVKeplerianSetIeExtensions>,
        ) -> Self {
            Self {
                nav_ura,
                nav_fit_flag,
                nav_toe,
                nav_omega,
                nav_delta_n,
                nav_m0,
                nav_omega_adot,
                nav_e,
                nav_idot,
                nav_apower_half,
                nav_i0,
                nav_omega_a0,
                nav_crs,
                nav_cis,
                nav_cus,
                nav_crc,
                nav_cic,
                nav_cuc,
                ie_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousNavModelSBASecefIeExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousNavModelSBASecefIeExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousNavModelSBASecefIeExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousNavModelSBASecefIeExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousNavModelSBASecefIeExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct NavModelSBASecefIeExtensions(pub SequenceOf<AnonymousNavModelSBASecefIeExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "NavModel-SBASecef")]
    #[non_exhaustive]
    pub struct NavModelSBASecef {
        #[rasn(size("13"), identifier = "sbasTo")]
        pub sbas_to: Option<BitString>,
        #[rasn(size("4"), identifier = "sbasAccuracy")]
        pub sbas_accuracy: BitString,
        #[rasn(size("30"), identifier = "sbasXg")]
        pub sbas_xg: BitString,
        #[rasn(size("30"), identifier = "sbasYg")]
        pub sbas_yg: BitString,
        #[rasn(size("25"), identifier = "sbasZg")]
        pub sbas_zg: BitString,
        #[rasn(size("17"), identifier = "sbasXgDot")]
        pub sbas_xg_dot: BitString,
        #[rasn(size("17"), identifier = "sbasYgDot")]
        pub sbas_yg_dot: BitString,
        #[rasn(size("18"), identifier = "sbasZgDot")]
        pub sbas_zg_dot: BitString,
        #[rasn(size("10"), identifier = "sbasXgDotDot")]
        pub sbas_xg_dot_dot: BitString,
        #[rasn(size("10"), identifier = "sbagYgDotDot")]
        pub sbag_yg_dot_dot: BitString,
        #[rasn(size("10"), identifier = "sbasZgDotDot")]
        pub sbas_zg_dot_dot: BitString,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<NavModelSBASecefIeExtensions>,
    }
    impl NavModelSBASecef {
        pub fn new(
            sbas_to: Option<BitString>,
            sbas_accuracy: BitString,
            sbas_xg: BitString,
            sbas_yg: BitString,
            sbas_zg: BitString,
            sbas_xg_dot: BitString,
            sbas_yg_dot: BitString,
            sbas_zg_dot: BitString,
            sbas_xg_dot_dot: BitString,
            sbag_yg_dot_dot: BitString,
            sbas_zg_dot_dot: BitString,
            ie_extensions: Option<NavModelSBASecefIeExtensions>,
        ) -> Self {
            Self {
                sbas_to,
                sbas_accuracy,
                sbas_xg,
                sbas_yg,
                sbas_zg,
                sbas_xg_dot,
                sbas_yg_dot,
                sbas_zg_dot,
                sbas_xg_dot_dot,
                sbag_yg_dot_dot,
                sbas_zg_dot_dot,
                ie_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousNavModelAdditionalDataIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousNavModelAdditionalDataIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousNavModelAdditionalDataIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousNavModelAdditionalDataIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousNavModelAdditionalDataIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct NavModelAdditionalDataIEExtensions(
        pub SequenceOf<AnonymousNavModelAdditionalDataIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct NavModelAdditionalData {
        #[rasn(value("0..=1023"), identifier = "gps-Week")]
        pub gps_week: u16,
        #[rasn(value("0..=167"), identifier = "gps-TOE")]
        pub gps_toe: u8,
        #[rasn(value("0..=10"), identifier = "t-TOE-limit")]
        pub t_toe_limit: u8,
        #[rasn(identifier = "satRelatedDataList")]
        pub sat_related_data_list: SatelliteRelatedDataList,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<NavModelAdditionalDataIEExtensions>,
    }
    impl NavModelAdditionalData {
        pub fn new(
            gps_week: u16,
            gps_toe: u8,
            t_toe_limit: u8,
            sat_related_data_list: SatelliteRelatedDataList,
            i_e_extensions: Option<NavModelAdditionalDataIEExtensions>,
        ) -> Self {
            Self {
                gps_week,
                gps_toe,
                t_toe_limit,
                sat_related_data_list,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousNavigationModelIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousNavigationModelIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousNavigationModelIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousNavigationModelIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousNavigationModelIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct NavigationModelIEExtensions(pub SequenceOf<AnonymousNavigationModelIEExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct NavigationModel {
        #[rasn(identifier = "transmissionTOWIndicator")]
        pub transmission_towindicator: TransmissionTOWIndicator,
        #[rasn(identifier = "navModelAdditionalData")]
        pub nav_model_additional_data: Option<NavModelAdditionalData>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<NavigationModelIEExtensions>,
    }
    impl NavigationModel {
        pub fn new(
            transmission_towindicator: TransmissionTOWIndicator,
            nav_model_additional_data: Option<NavModelAdditionalData>,
            i_e_extensions: Option<NavigationModelIEExtensions>,
        ) -> Self {
            Self {
                transmission_towindicator,
                nav_model_additional_data,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousNavigationModelGANSSIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousNavigationModelGANSSIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousNavigationModelGANSSIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousNavigationModelGANSSIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousNavigationModelGANSSIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct NavigationModelGANSSIEExtensions(
        pub SequenceOf<AnonymousNavigationModelGANSSIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct NavigationModelGANSS {
        #[rasn(value("0..=4095"), identifier = "ganssWeek")]
        pub ganss_week: u16,
        #[rasn(value("0..=167"), identifier = "ganssTOE")]
        pub ganss_toe: u8,
        #[rasn(value("0..=10"), identifier = "t-toe-limit")]
        pub t_toe_limit: u8,
        #[rasn(identifier = "satRelatedDataListGANSS")]
        pub sat_related_data_list_ganss: SatelliteRelatedDataListGANSS,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<NavigationModelGANSSIEExtensions>,
    }
    impl NavigationModelGANSS {
        pub fn new(
            ganss_week: u16,
            ganss_toe: u8,
            t_toe_limit: u8,
            sat_related_data_list_ganss: SatelliteRelatedDataListGANSS,
            i_e_extensions: Option<NavigationModelGANSSIEExtensions>,
        ) -> Self {
            Self {
                ganss_week,
                ganss_toe,
                t_toe_limit,
                sat_related_data_list_ganss,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousNavigationModelSatInfoIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousNavigationModelSatInfoIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousNavigationModelSatInfoIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousNavigationModelSatInfoIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousNavigationModelSatInfoIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct NavigationModelSatInfoIEExtensions(
        pub SequenceOf<AnonymousNavigationModelSatInfoIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct NavigationModelSatInfo {
        #[rasn(value("0..=63"), identifier = "satID")]
        pub sat_id: u8,
        #[rasn(identifier = "satelliteStatus")]
        pub satellite_status: SatelliteStatus,
        #[rasn(identifier = "gps-clockAndEphemerisParms")]
        pub gps_clock_and_ephemeris_parms: Option<GPSClockAndEphemerisParameters>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<NavigationModelSatInfoIEExtensions>,
    }
    impl NavigationModelSatInfo {
        pub fn new(
            sat_id: u8,
            satellite_status: SatelliteStatus,
            gps_clock_and_ephemeris_parms: Option<GPSClockAndEphemerisParameters>,
            i_e_extensions: Option<NavigationModelSatInfoIEExtensions>,
        ) -> Self {
            Self {
                sat_id,
                satellite_status,
                gps_clock_and_ephemeris_parms,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousNetworkAssistedGANSSSupportGanssMode {
        networkBased = 0,
        #[rasn(identifier = "ue-Based")]
        ue_Based = 1,
        both = 2,
        none = 3,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousAnonymousNetworkAssistedGANSSSupportIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousAnonymousNetworkAssistedGANSSSupportIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousAnonymousNetworkAssistedGANSSSupportIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousAnonymousNetworkAssistedGANSSSupportIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousAnonymousNetworkAssistedGANSSSupportIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct AnonymousNetworkAssistedGANSSSupportIEExtensions(
        pub SequenceOf<AnonymousAnonymousNetworkAssistedGANSSSupportIEExtensions>,
    );
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    #[non_exhaustive]
    pub struct AnonymousNetworkAssistedGANSSSupport {
        #[rasn(identifier = "ganssID")]
        pub ganss_id: Option<GANSSID>,
        #[rasn(identifier = "ganssMode")]
        pub ganss_mode: AnonymousNetworkAssistedGANSSSupportGanssMode,
        #[rasn(identifier = "ganssSignalID")]
        pub ganss_signal_id: Option<GANSSSignalID>,
        #[rasn(identifier = "supportGANSSTimingOfCellFrame")]
        pub support_gansstiming_of_cell_frame: bool,
        #[rasn(identifier = "supportGANSSCarrierPhaseMeasurement")]
        pub support_gansscarrier_phase_measurement: bool,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<AnonymousNetworkAssistedGANSSSupportIEExtensions>,
    }
    impl AnonymousNetworkAssistedGANSSSupport {
        pub fn new(
            ganss_id: Option<GANSSID>,
            ganss_mode: AnonymousNetworkAssistedGANSSSupportGanssMode,
            ganss_signal_id: Option<GANSSSignalID>,
            support_gansstiming_of_cell_frame: bool,
            support_gansscarrier_phase_measurement: bool,
            i_e_extensions: Option<AnonymousNetworkAssistedGANSSSupportIEExtensions>,
        ) -> Self {
            Self {
                ganss_id,
                ganss_mode,
                ganss_signal_id,
                support_gansstiming_of_cell_frame,
                support_gansscarrier_phase_measurement,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=8"))]
    pub struct NetworkAssistedGANSSSupport(pub SequenceOf<AnonymousNetworkAssistedGANSSSupport>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum NetworkAssistedGPSSuport {
        #[rasn(identifier = "network-based")]
        network_based = 0,
        #[rasn(identifier = "ue-based")]
        ue_based = 1,
        both = 2,
        none = 3,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(delegate)]
    pub struct NoBadSatellites(pub ());
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "NumberOfFBI-Bits", value("0..=2"))]
    pub struct NumberOfFBIBits(pub u8);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousOTDOAAddMeasuredResultsInfoIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousOTDOAAddMeasuredResultsInfoIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousOTDOAAddMeasuredResultsInfoIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousOTDOAAddMeasuredResultsInfoIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousOTDOAAddMeasuredResultsInfoIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct OTDOAAddMeasuredResultsInfoIEExtensions(
        pub SequenceOf<AnonymousOTDOAAddMeasuredResultsInfoIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "OTDOA-AddMeasuredResultsInfo")]
    #[non_exhaustive]
    pub struct OTDOAAddMeasuredResultsInfo {
        #[rasn(identifier = "primaryCPICH-Info")]
        pub primary_cpich_info: PrimaryScramblingCode,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<OTDOAAddMeasuredResultsInfoIEExtensions>,
    }
    impl OTDOAAddMeasuredResultsInfo {
        pub fn new(
            primary_cpich_info: PrimaryScramblingCode,
            i_e_extensions: Option<OTDOAAddMeasuredResultsInfoIEExtensions>,
        ) -> Self {
            Self {
                primary_cpich_info,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousOTDOAMeasuredResultsInfoIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousOTDOAMeasuredResultsInfoIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousOTDOAMeasuredResultsInfoIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousOTDOAMeasuredResultsInfoIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousOTDOAMeasuredResultsInfoIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct OTDOAMeasuredResultsInfoIEExtensions(
        pub SequenceOf<AnonymousOTDOAMeasuredResultsInfoIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "OTDOA-MeasuredResultsInfo")]
    #[non_exhaustive]
    pub struct OTDOAMeasuredResultsInfo {
        #[rasn(identifier = "uC-ID")]
        pub u_c_id: UCID,
        #[rasn(identifier = "ue-SFNSFNTimeDifferenceType2Info")]
        pub ue_sfnsfntime_difference_type2_info: UESFNSFNTimeDifferenceType2Info,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<OTDOAMeasuredResultsInfoIEExtensions>,
    }
    impl OTDOAMeasuredResultsInfo {
        pub fn new(
            u_c_id: UCID,
            ue_sfnsfntime_difference_type2_info: UESFNSFNTimeDifferenceType2Info,
            i_e_extensions: Option<OTDOAMeasuredResultsInfoIEExtensions>,
        ) -> Self {
            Self {
                u_c_id,
                ue_sfnsfntime_difference_type2_info,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=32"), identifier = "OTDOA-MeasuredResultsInfoList")]
    pub struct OTDOAMeasuredResultsInfoList(pub SequenceOf<OTDOAMeasuredResultsInfo>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=16"), identifier = "OTDOA-MeasuredResultsSets")]
    pub struct OTDOAMeasuredResultsSets(pub SequenceOf<OTDOAMeasuredResultsInfoList>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousOTDOAMeasurementGroupIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousOTDOAMeasurementGroupIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousOTDOAMeasurementGroupIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousOTDOAMeasurementGroupIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousOTDOAMeasurementGroupIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct OTDOAMeasurementGroupIEExtensions(
        pub SequenceOf<AnonymousOTDOAMeasurementGroupIEExtensions>,
    );
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " OTDOA Measurement Group"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "OTDOA-MeasurementGroup")]
    #[non_exhaustive]
    pub struct OTDOAMeasurementGroup {
        #[rasn(identifier = "otdoa-ReferenceCellInfo")]
        pub otdoa_reference_cell_info: OTDOAReferenceCellInfo,
        #[rasn(identifier = "otdoa-NeighbourCellInfoList")]
        pub otdoa_neighbour_cell_info_list: OTDOANeighbourCellInfoList,
        #[rasn(identifier = "otdoa-MeasuredResultsSets")]
        pub otdoa_measured_results_sets: OTDOAMeasuredResultsSets,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<OTDOAMeasurementGroupIEExtensions>,
    }
    impl OTDOAMeasurementGroup {
        pub fn new(
            otdoa_reference_cell_info: OTDOAReferenceCellInfo,
            otdoa_neighbour_cell_info_list: OTDOANeighbourCellInfoList,
            otdoa_measured_results_sets: OTDOAMeasuredResultsSets,
            i_e_extensions: Option<OTDOAMeasurementGroupIEExtensions>,
        ) -> Self {
            Self {
                otdoa_reference_cell_info,
                otdoa_neighbour_cell_info_list,
                otdoa_measured_results_sets,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousOTDOANeighbourCellInfoIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousOTDOANeighbourCellInfoIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousOTDOANeighbourCellInfoIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousOTDOANeighbourCellInfoIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousOTDOANeighbourCellInfoIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct OTDOANeighbourCellInfoIEExtensions(
        pub SequenceOf<AnonymousOTDOANeighbourCellInfoIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "OTDOA-NeighbourCellInfo")]
    #[non_exhaustive]
    pub struct OTDOANeighbourCellInfo {
        #[rasn(identifier = "uC-ID")]
        pub u_c_id: UCID,
        #[rasn(identifier = "uTRANAccessPointPositionAltitude")]
        pub u_tranaccess_point_position_altitude: UTRANAccessPointPositionAltitude,
        #[rasn(identifier = "relativeTimingDifferenceInfo")]
        pub relative_timing_difference_info: RelativeTimingDifferenceInfo,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<OTDOANeighbourCellInfoIEExtensions>,
    }
    impl OTDOANeighbourCellInfo {
        pub fn new(
            u_c_id: UCID,
            u_tranaccess_point_position_altitude: UTRANAccessPointPositionAltitude,
            relative_timing_difference_info: RelativeTimingDifferenceInfo,
            i_e_extensions: Option<OTDOANeighbourCellInfoIEExtensions>,
        ) -> Self {
            Self {
                u_c_id,
                u_tranaccess_point_position_altitude,
                relative_timing_difference_info,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=32"), identifier = "OTDOA-NeighbourCellInfoList")]
    pub struct OTDOANeighbourCellInfoList(pub SequenceOf<OTDOANeighbourCellInfo>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousOTDOAReferenceCellInfoIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousOTDOAReferenceCellInfoIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousOTDOAReferenceCellInfoIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousOTDOAReferenceCellInfoIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousOTDOAReferenceCellInfoIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct OTDOAReferenceCellInfoIEExtensions(
        pub SequenceOf<AnonymousOTDOAReferenceCellInfoIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "OTDOA-ReferenceCellInfo")]
    #[non_exhaustive]
    pub struct OTDOAReferenceCellInfo {
        #[rasn(identifier = "uC-ID")]
        pub u_c_id: UCID,
        #[rasn(identifier = "uTRANAccessPointPositionAltitude")]
        pub u_tranaccess_point_position_altitude: UTRANAccessPointPositionAltitude,
        #[rasn(identifier = "tUTRANGPSMeasurementValueInfo")]
        pub t_utrangpsmeasurement_value_info: Option<TUTRANGPSMeasurementValueInfo>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<OTDOAReferenceCellInfoIEExtensions>,
    }
    impl OTDOAReferenceCellInfo {
        pub fn new(
            u_c_id: UCID,
            u_tranaccess_point_position_altitude: UTRANAccessPointPositionAltitude,
            t_utrangpsmeasurement_value_info: Option<TUTRANGPSMeasurementValueInfo>,
            i_e_extensions: Option<OTDOAReferenceCellInfoIEExtensions>,
        ) -> Self {
            Self {
                u_c_id,
                u_tranaccess_point_position_altitude,
                t_utrangpsmeasurement_value_info,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousOTDOAReferenceCellInfoSASCentricIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousOTDOAReferenceCellInfoSASCentricIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousOTDOAReferenceCellInfoSASCentricIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousOTDOAReferenceCellInfoSASCentricIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousOTDOAReferenceCellInfoSASCentricIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct OTDOAReferenceCellInfoSASCentricIEExtensions(
        pub SequenceOf<AnonymousOTDOAReferenceCellInfoSASCentricIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "OTDOA-ReferenceCellInfoSAS-centric")]
    #[non_exhaustive]
    pub struct OTDOAReferenceCellInfoSASCentric {
        #[rasn(identifier = "uC-ID")]
        pub u_c_id: UCID,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<OTDOAReferenceCellInfoSASCentricIEExtensions>,
    }
    impl OTDOAReferenceCellInfoSASCentric {
        pub fn new(
            u_c_id: UCID,
            i_e_extensions: Option<OTDOAReferenceCellInfoSASCentricIEExtensions>,
        ) -> Self {
            Self {
                u_c_id,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "OTDOA-SearchWindowSize")]
    #[non_exhaustive]
    pub enum OTDOASearchWindowSize {
        c20 = 0,
        c40 = 1,
        c80 = 2,
        c160 = 3,
        c320 = 4,
        c640 = 5,
        c1280 = 6,
        moreThan1280 = 7,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousOTDOAAssistanceDataIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousOTDOAAssistanceDataIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousOTDOAAssistanceDataIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousOTDOAAssistanceDataIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousOTDOAAssistanceDataIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct OTDOAAssistanceDataIEExtensions(
        pub SequenceOf<AnonymousOTDOAAssistanceDataIEExtensions>,
    );
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " OTDOA Assistance Data\t"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct OTDOAAssistanceData {
        #[rasn(identifier = "uE-Positioning-OTDOA-AssistanceData")]
        pub u_e_positioning_otdoa_assistance_data: UEPositioningOTDOAAssistanceData,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<OTDOAAssistanceDataIEExtensions>,
    }
    impl OTDOAAssistanceData {
        pub fn new(
            u_e_positioning_otdoa_assistance_data: UEPositioningOTDOAAssistanceData,
            i_e_extensions: Option<OTDOAAssistanceDataIEExtensions>,
        ) -> Self {
            Self {
                u_e_positioning_otdoa_assistance_data,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "PLMN-Identity")]
    pub struct PLMNIdentity(pub FixedOctetString<3usize>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousPRACHChannelInfoIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousPRACHChannelInfoIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousPRACHChannelInfoIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousPRACHChannelInfoIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousPRACHChannelInfoIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct PRACHChannelInfoIEExtensions(pub SequenceOf<AnonymousPRACHChannelInfoIEExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "PRACH-ChannelInfo")]
    #[non_exhaustive]
    pub struct PRACHChannelInfo {
        #[rasn(identifier = "pRACH-Info")]
        pub p_rach_info: PRACHInfo,
        #[rasn(identifier = "tFS")]
        pub t_fs: TransportFormatSet,
        #[rasn(identifier = "tFCS")]
        pub t_fcs: TFCS,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<PRACHChannelInfoIEExtensions>,
    }
    impl PRACHChannelInfo {
        pub fn new(
            p_rach_info: PRACHInfo,
            t_fs: TransportFormatSet,
            t_fcs: TFCS,
            i_e_extensions: Option<PRACHChannelInfoIEExtensions>,
        ) -> Self {
            Self {
                p_rach_info,
                t_fs,
                t_fcs,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousPRACHInfoFddIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousPRACHInfoFddIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousPRACHInfoFddIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousPRACHInfoFddIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousPRACHInfoFddIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct PRACHInfoFddIEExtensions(pub SequenceOf<AnonymousPRACHInfoFddIEExtensions>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PRACHInfoFdd {
        #[rasn(identifier = "availableSignatures")]
        pub available_signatures: AvailableSignatures,
        #[rasn(identifier = "availableSF")]
        pub available_sf: SFPRACH,
        #[rasn(identifier = "preambleScramblingCodeWordNumber")]
        pub preamble_scrambling_code_word_number: PreambleScramblingCodeWordNumber,
        #[rasn(identifier = "puncturingLimit")]
        pub puncturing_limit: PuncturingLimit,
        #[rasn(identifier = "availableSubChannelNumbers")]
        pub available_sub_channel_numbers: AvailableSubChannelNumbers,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<PRACHInfoFddIEExtensions>,
    }
    impl PRACHInfoFdd {
        pub fn new(
            available_signatures: AvailableSignatures,
            available_sf: SFPRACH,
            preamble_scrambling_code_word_number: PreambleScramblingCodeWordNumber,
            puncturing_limit: PuncturingLimit,
            available_sub_channel_numbers: AvailableSubChannelNumbers,
            i_e_extensions: Option<PRACHInfoFddIEExtensions>,
        ) -> Self {
            Self {
                available_signatures,
                available_sf,
                preamble_scrambling_code_word_number,
                puncturing_limit,
                available_sub_channel_numbers,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousPRACHInfoTddIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousPRACHInfoTddIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousPRACHInfoTddIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousPRACHInfoTddIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousPRACHInfoTddIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct PRACHInfoTddIEExtensions(pub SequenceOf<AnonymousPRACHInfoTddIEExtensions>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PRACHInfoTdd {
        #[rasn(identifier = "timeSlot")]
        pub time_slot: TimeSlot,
        #[rasn(identifier = "tdd-ChannelisationCode")]
        pub tdd_channelisation_code: TDDChannelisationCode,
        #[rasn(identifier = "maxPRACH-MidambleShifts")]
        pub max_prach_midamble_shifts: MaxPRACHMidambleShifts,
        #[rasn(identifier = "pRACH-Midamble")]
        pub p_rach_midamble: PRACHMidamble,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<PRACHInfoTddIEExtensions>,
    }
    impl PRACHInfoTdd {
        pub fn new(
            time_slot: TimeSlot,
            tdd_channelisation_code: TDDChannelisationCode,
            max_prach_midamble_shifts: MaxPRACHMidambleShifts,
            p_rach_midamble: PRACHMidamble,
            i_e_extensions: Option<PRACHInfoTddIEExtensions>,
        ) -> Self {
            Self {
                time_slot,
                tdd_channelisation_code,
                max_prach_midamble_shifts,
                p_rach_midamble,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags, identifier = "PRACH-Info")]
    #[non_exhaustive]
    pub enum PRACHInfo {
        fdd(PRACHInfoFdd),
        tdd(PRACHInfoTdd),
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "PRACH-Midamble")]
    #[non_exhaustive]
    pub enum PRACHMidamble {
        inverted = 0,
        direct = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=16"))]
    pub struct PRACHparameters(pub SequenceOf<PRACHChannelInfo>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("-2047..=2047"))]
    pub struct PRC(pub i16);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("46..=158"))]
    pub struct Pathloss(pub u8);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousPeriodicLocationInfoIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousPeriodicLocationInfoIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousPeriodicLocationInfoIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousPeriodicLocationInfoIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousPeriodicLocationInfoIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct PeriodicLocationInfoIEExtensions(
        pub SequenceOf<AnonymousPeriodicLocationInfoIEExtensions>,
    );
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Periodic Location Info"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PeriodicLocationInfo {
        #[rasn(value("1..=8639999", extensible), identifier = "reportingAmount")]
        pub reporting_amount: Integer,
        #[rasn(value("1..=8639999", extensible), identifier = "reportingInterval")]
        pub reporting_interval: Integer,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<PeriodicLocationInfoIEExtensions>,
    }
    impl PeriodicLocationInfo {
        pub fn new(
            reporting_amount: Integer,
            reporting_interval: Integer,
            i_e_extensions: Option<PeriodicLocationInfoIEExtensions>,
        ) -> Self {
            Self {
                reporting_amount,
                reporting_interval,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousPeriodicPosCalcInfoIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousPeriodicPosCalcInfoIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousPeriodicPosCalcInfoIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousPeriodicPosCalcInfoIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousPeriodicPosCalcInfoIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct PeriodicPosCalcInfoIEExtensions(
        pub SequenceOf<AnonymousPeriodicPosCalcInfoIEExtensions>,
    );
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Periodic Position Calculation Info"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PeriodicPosCalcInfo {
        #[rasn(value("0..=32767", extensible), identifier = "referenceNumber")]
        pub reference_number: Integer,
        #[rasn(
            value("1..=8639999", extensible),
            identifier = "amountOutstandingRequests"
        )]
        pub amount_outstanding_requests: Integer,
        #[rasn(value("1..=8639999", extensible), identifier = "reportingInterval")]
        pub reporting_interval: Integer,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<PeriodicPosCalcInfoIEExtensions>,
    }
    impl PeriodicPosCalcInfo {
        pub fn new(
            reference_number: Integer,
            amount_outstanding_requests: Integer,
            reporting_interval: Integer,
            i_e_extensions: Option<PeriodicPosCalcInfoIEExtensions>,
        ) -> Self {
            Self {
                reference_number,
                amount_outstanding_requests,
                reporting_interval,
                i_e_extensions,
            }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Periodic Termination Cause"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum PeriodicTerminationCause {
        #[rasn(identifier = "rrc-state-transition")]
        rrc_state_transition = 0,
        #[rasn(identifier = "cancelled-by-srnc")]
        cancelled_by_srnc = 1,
        #[rasn(identifier = "cancelled-by-sas")]
        cancelled_by_sas = 2,
        undefined = 3,
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousPositionDataIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousPositionDataIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousPositionDataIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousPositionDataIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousPositionDataIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct PositionDataIEExtensions(pub SequenceOf<AnonymousPositionDataIEExtensions>);
    #[doc = " **************************************************"]
    #[doc = ""]
    #[doc = " Position Data"]
    #[doc = ""]
    #[doc = " **************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PositionData {
        #[rasn(identifier = "positioningDataDiscriminator")]
        pub positioning_data_discriminator: PositioningDataDiscriminator,
        #[rasn(identifier = "positioningDataSet")]
        pub positioning_data_set: Option<PositioningDataSet>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<PositionDataIEExtensions>,
    }
    impl PositionData {
        pub fn new(
            positioning_data_discriminator: PositioningDataDiscriminator,
            positioning_data_set: Option<PositioningDataSet>,
            i_e_extensions: Option<PositionDataIEExtensions>,
        ) -> Self {
            Self {
                positioning_data_discriminator,
                positioning_data_set,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousPositionDataUEbasedIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousPositionDataUEbasedIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousPositionDataUEbasedIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousPositionDataUEbasedIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousPositionDataUEbasedIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct PositionDataUEbasedIEExtensions(
        pub SequenceOf<AnonymousPositionDataUEbasedIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PositionDataUEbased {
        #[rasn(size("16"), identifier = "positionData")]
        pub position_data: BitString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<PositionDataUEbasedIEExtensions>,
    }
    impl PositionDataUEbased {
        pub fn new(
            position_data: BitString,
            i_e_extensions: Option<PositionDataUEbasedIEExtensions>,
        ) -> Self {
            Self {
                position_data,
                i_e_extensions,
            }
        }
    }
    #[doc = "******************************************"]
    #[doc = ""]
    #[doc = " Positioning Response Time"]
    #[doc = ""]
    #[doc = "******************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "Positioning-ResponseTime")]
    #[non_exhaustive]
    pub enum PositioningResponseTime {
        ms250 = 0,
        ms500 = 1,
        s1 = 2,
        s2 = 3,
        s3 = 4,
        s4 = 5,
        s6 = 6,
        s8 = 7,
        s12 = 8,
        s16 = 9,
        s20 = 10,
        s24 = 11,
        s28 = 12,
        s32 = 13,
        s64 = 14,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct PositioningDataDiscriminator(pub FixedBitString<4usize>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=9"))]
    pub struct PositioningDataSet(pub SequenceOf<PositioningMethodAndUsage>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousPositioningMethodIEExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousPositioningMethodIEExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousPositioningMethodIEExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousPositioningMethodIEExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousPositioningMethodIEExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct PositioningMethodIEExtensions(
        pub SequenceOf<AnonymousPositioningMethodIEExtensions>,
    );
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Positioning Method"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PositioningMethod {
        #[rasn(identifier = "additionalMethodType")]
        pub additional_method_type: AdditionalMethodType,
        #[rasn(identifier = "selectedPositionMethod")]
        pub selected_position_method: SelectedPositionMethod,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<PositioningMethodIEExtensions>,
    }
    impl PositioningMethod {
        pub fn new(
            additional_method_type: AdditionalMethodType,
            selected_position_method: SelectedPositionMethod,
            i_e_extensions: Option<PositioningMethodIEExtensions>,
        ) -> Self {
            Self {
                additional_method_type,
                selected_position_method,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate)]
    pub struct PositioningMethodAndUsage(pub FixedOctetString<1usize>);
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Positioning Priority"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum PositioningPriority {
        #[rasn(identifier = "high-priority")]
        high_priority = 0,
        #[rasn(identifier = "normal-priority")]
        normal_priority = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=15"))]
    pub struct PreambleScramblingCodeWordNumber(pub u8);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=511"))]
    pub struct PrimaryScramblingCode(pub u16);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=15"))]
    pub struct PuncturingLimit(pub u8);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "RLC-Size", value("129..=5055"))]
    pub struct RLCSize(pub u16);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("-127..=127"))]
    pub struct RRC(pub i8);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum RRCstateChangeNewUeState {
        #[rasn(identifier = "cell-DCH")]
        cell_DCH = 0,
        #[rasn(identifier = "cell-FACH")]
        cell_FACH = 1,
        #[rasn(identifier = "cell-PCH")]
        cell_PCH = 2,
        #[rasn(identifier = "ura-PCH")]
        ura_PCH = 3,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousRRCstateChangeIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousRRCstateChangeIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct RRCstateChangeIEExtensions(pub SequenceOf<AnonymousRRCstateChangeIEExtensions>);
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " RRC State Change"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct RRCstateChange {
        #[rasn(identifier = "new-ue-State")]
        pub new_ue_state: RRCstateChangeNewUeState,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<RRCstateChangeIEExtensions>,
    }
    impl RRCstateChange {
        pub fn new(
            new_ue_state: RRCstateChangeNewUeState,
            i_e_extensions: Option<RRCstateChangeIEExtensions>,
        ) -> Self {
            Self {
                new_ue_state,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(delegate)]
    pub struct RealTimeIntegrity(pub ());
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=8"), identifier = "Reference-E-TFCI-Information")]
    pub struct ReferenceETFCIInformation(pub SequenceOf<ReferenceETFCIInformationItem>);
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousReferenceETFCIInformationItemIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousReferenceETFCIInformationItemIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct ReferenceETFCIInformationItemIEExtensions(
        pub SequenceOf<AnonymousReferenceETFCIInformationItemIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "Reference-E-TFCI-Information-Item")]
    #[non_exhaustive]
    pub struct ReferenceETFCIInformationItem {
        #[rasn(identifier = "reference-E-TFCI")]
        pub reference_e_tfci: ETFCI,
        #[rasn(identifier = "reference-E-TFCI-PO")]
        pub reference_e_tfci_po: ReferenceETFCIPO,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ReferenceETFCIInformationItemIEExtensions>,
    }
    impl ReferenceETFCIInformationItem {
        pub fn new(
            reference_e_tfci: ETFCI,
            reference_e_tfci_po: ReferenceETFCIPO,
            i_e_extensions: Option<ReferenceETFCIInformationItemIEExtensions>,
        ) -> Self {
            Self {
                reference_e_tfci,
                reference_e_tfci_po,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "Reference-E-TFCI-PO", value("0..=8"))]
    pub struct ReferenceETFCIPO(pub u8);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    #[non_exhaustive]
    pub enum ReferenceCellPosition {
        ellipsoidPoint(GeographicalCoordinates),
        ellipsoidPointWithAltitude(GAPointWithAltitude),
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(delegate)]
    pub struct ReferenceLocation(pub ());
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(delegate)]
    pub struct ReferenceTime(pub ());
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    #[non_exhaustive]
    pub enum ReferenceTimeChoice {
        #[rasn(identifier = "utran-GPSReferenceTimeResult")]
        utran_GPSReferenceTimeResult(UTRANGPSReferenceTimeResult),
        #[rasn(
            value("0..=604799999", extensible),
            identifier = "gps-ReferenceTimeOnly"
        )]
        gps_ReferenceTimeOnly(Integer),
        #[rasn(identifier = "cell-Timing")]
        cell_Timing(CellTiming),
        #[rasn(extension_addition, identifier = "extension-ReferenceTimeChoice")]
        extension_ReferenceTimeChoice(ExtensionReferenceTimeChoice),
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    #[non_exhaustive]
    pub enum RelativeTimingDifferenceInfo {
        sFNSFNMeasurementValueInfo(SFNSFNMeasurementValueInfo),
        tUTRANGPSMeasurementValueInfo(TUTRANGPSMeasurementValueInfo),
        #[rasn(extension_addition)]
        tUTRANGANSSMeasurementValueInfo(TUTRANGANSSMeasurementValueInfo),
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("1..=63"))]
    pub struct RepetitionLength(pub u8);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum RepetitionPeriod {
        v1 = 0,
        v2 = 1,
        v4 = 2,
        v8 = 3,
        v16 = 4,
        v32 = 5,
        v64 = 6,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "INTEGER", value("0..=63"))]
    pub struct AnonymousReqDataBitAssistanceListGanssSatelliteInfo(pub u8);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"))]
    pub struct ReqDataBitAssistanceListGanssSatelliteInfo(
        pub SequenceOf<AnonymousReqDataBitAssistanceListGanssSatelliteInfo>,
    );
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousReqDataBitAssistanceListIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousReqDataBitAssistanceListIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct ReqDataBitAssistanceListIEExtensions(
        pub SequenceOf<AnonymousReqDataBitAssistanceListIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct ReqDataBitAssistanceList {
        #[rasn(size("8"), identifier = "ganssSignalID")]
        pub ganss_signal_id: BitString,
        #[rasn(value("0..=15"), identifier = "ganssDataBitInterval")]
        pub ganss_data_bit_interval: u8,
        #[rasn(identifier = "ganssSatelliteInfo")]
        pub ganss_satellite_info: Option<ReqDataBitAssistanceListGanssSatelliteInfo>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ReqDataBitAssistanceListIEExtensions>,
    }
    impl ReqDataBitAssistanceList {
        pub fn new(
            ganss_signal_id: BitString,
            ganss_data_bit_interval: u8,
            ganss_satellite_info: Option<ReqDataBitAssistanceListGanssSatelliteInfo>,
            i_e_extensions: Option<ReqDataBitAssistanceListIEExtensions>,
        ) -> Self {
            Self {
                ganss_signal_id,
                ganss_data_bit_interval,
                ganss_satellite_info,
                i_e_extensions,
            }
        }
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousRequestTypeIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousRequestTypeIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct RequestTypeIEExtensions(pub SequenceOf<AnonymousRequestTypeIEExtensions>);
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Request Type"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct RequestType {
        pub event: RequestTypeEvent,
        #[rasn(identifier = "reportArea")]
        pub report_area: RequestTypeReportArea,
        #[rasn(identifier = "horizontalaccuracyCode")]
        pub horizontalaccuracy_code: Option<RequestTypeAccuracyCode>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<RequestTypeIEExtensions>,
    }
    impl RequestType {
        pub fn new(
            event: RequestTypeEvent,
            report_area: RequestTypeReportArea,
            horizontalaccuracy_code: Option<RequestTypeAccuracyCode>,
            i_e_extensions: Option<RequestTypeIEExtensions>,
        ) -> Self {
            Self {
                event,
                report_area,
                horizontalaccuracy_code,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=127"))]
    pub struct RequestTypeAccuracyCode(pub u8);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum RequestTypeEvent {
        #[rasn(identifier = "stop-change-of-service-area")]
        stop_change_of_service_area = 0,
        direct = 1,
        #[rasn(identifier = "change-of-service-area")]
        change_of_service_area = 2,
        #[rasn(identifier = "stop-direct")]
        stop_direct = 3,
        #[rasn(extension_addition)]
        periodic = 4,
        #[rasn(extension_addition, identifier = "stop-periodic")]
        stop_periodic = 5,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum RequestTypeReportArea {
        #[rasn(identifier = "service-area")]
        service_area = 0,
        #[rasn(identifier = "geographical-area")]
        geographical_area = 1,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousRequestedCellIDGERANMeasurementsIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousRequestedCellIDGERANMeasurementsIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct RequestedCellIDGERANMeasurementsIEExtensions(
        pub SequenceOf<AnonymousRequestedCellIDGERANMeasurementsIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct RequestedCellIDGERANMeasurements {
        #[rasn(identifier = "rSSIMeasurementsWanted")]
        pub r_ssimeasurements_wanted: bool,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<RequestedCellIDGERANMeasurementsIEExtensions>,
    }
    impl RequestedCellIDGERANMeasurements {
        pub fn new(
            r_ssimeasurements_wanted: bool,
            i_e_extensions: Option<RequestedCellIDGERANMeasurementsIEExtensions>,
        ) -> Self {
            Self {
                r_ssimeasurements_wanted,
                i_e_extensions,
            }
        }
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousRequestedCellIDMeasurementsFddIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousRequestedCellIDMeasurementsFddIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct RequestedCellIDMeasurementsFddIEExtensions(
        pub SequenceOf<AnonymousRequestedCellIDMeasurementsFddIEExtensions>,
    );
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct RequestedCellIDMeasurementsFdd {
        #[rasn(identifier = "roundTripTimeInfoWanted")]
        pub round_trip_time_info_wanted: bool,
        #[rasn(identifier = "pathlossWanted")]
        pub pathloss_wanted: bool,
        #[rasn(identifier = "roundTripTimeInfoWithType1Wanted")]
        pub round_trip_time_info_with_type1_wanted: bool,
        #[rasn(identifier = "cpichRSCPWanted")]
        pub cpich_rscpwanted: bool,
        #[rasn(identifier = "cpicEcNoWanted")]
        pub cpic_ec_no_wanted: bool,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<RequestedCellIDMeasurementsFddIEExtensions>,
    }
    impl RequestedCellIDMeasurementsFdd {
        pub fn new(
            round_trip_time_info_wanted: bool,
            pathloss_wanted: bool,
            round_trip_time_info_with_type1_wanted: bool,
            cpich_rscpwanted: bool,
            cpic_ec_no_wanted: bool,
            i_e_extensions: Option<RequestedCellIDMeasurementsFddIEExtensions>,
        ) -> Self {
            Self {
                round_trip_time_info_wanted,
                pathloss_wanted,
                round_trip_time_info_with_type1_wanted,
                cpich_rscpwanted,
                cpic_ec_no_wanted,
                i_e_extensions,
            }
        }
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousRequestedCellIDMeasurementsTddIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousRequestedCellIDMeasurementsTddIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct RequestedCellIDMeasurementsTddIEExtensions(
        pub SequenceOf<AnonymousRequestedCellIDMeasurementsTddIEExtensions>,
    );
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct RequestedCellIDMeasurementsTdd {
        #[rasn(identifier = "rxTimingDeviationInfoWanted")]
        pub rx_timing_deviation_info_wanted: bool,
        #[rasn(identifier = "pathlossWanted")]
        pub pathloss_wanted: bool,
        #[rasn(identifier = "rxTimingDeviationLCRInfoWanted")]
        pub rx_timing_deviation_lcrinfo_wanted: bool,
        #[rasn(identifier = "rxTimingDeviation768InfoWanted")]
        pub rx_timing_deviation768_info_wanted: bool,
        #[rasn(identifier = "rxTimingDeviation384extInfoWanted")]
        pub rx_timing_deviation384ext_info_wanted: bool,
        #[rasn(identifier = "angleOfArrivalLCRWanted")]
        pub angle_of_arrival_lcrwanted: bool,
        #[rasn(identifier = "timingAdvanceLCRWanted")]
        pub timing_advance_lcrwanted: bool,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<RequestedCellIDMeasurementsTddIEExtensions>,
    }
    impl RequestedCellIDMeasurementsTdd {
        pub fn new(
            rx_timing_deviation_info_wanted: bool,
            pathloss_wanted: bool,
            rx_timing_deviation_lcrinfo_wanted: bool,
            rx_timing_deviation768_info_wanted: bool,
            rx_timing_deviation384ext_info_wanted: bool,
            angle_of_arrival_lcrwanted: bool,
            timing_advance_lcrwanted: bool,
            i_e_extensions: Option<RequestedCellIDMeasurementsTddIEExtensions>,
        ) -> Self {
            Self {
                rx_timing_deviation_info_wanted,
                pathloss_wanted,
                rx_timing_deviation_lcrinfo_wanted,
                rx_timing_deviation768_info_wanted,
                rx_timing_deviation384ext_info_wanted,
                angle_of_arrival_lcrwanted,
                timing_advance_lcrwanted,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    #[non_exhaustive]
    pub enum RequestedCellIDMeasurements {
        fdd(RequestedCellIDMeasurementsFdd),
        tdd(RequestedCellIDMeasurementsTdd),
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousRequestedDataValueIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousRequestedDataValueIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct RequestedDataValueIEExtensions(
        pub SequenceOf<AnonymousRequestedDataValueIEExtensions>,
    );
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Requested Data Value"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct RequestedDataValue {
        #[rasn(identifier = "gpsAlmanacAndSatelliteHealth")]
        pub gps_almanac_and_satellite_health: Option<GPSAlmanacAndSatelliteHealth>,
        #[rasn(identifier = "gps-UTC-Model")]
        pub gps_utc_model: Option<GPSUTCModel>,
        #[rasn(identifier = "gps-Ionospheric-Model")]
        pub gps_ionospheric_model: Option<GPSIonosphericModel>,
        #[rasn(identifier = "gps-NavigationModel")]
        pub gps_navigation_model: Option<GPSNavigationModel>,
        #[rasn(identifier = "dgpsCorrections")]
        pub dgps_corrections: Option<DGPSCorrections>,
        #[rasn(identifier = "referenceTime")]
        pub reference_time: Option<GPSReferenceTime>,
        #[rasn(identifier = "gps-AcquisitionAssistance")]
        pub gps_acquisition_assistance: Option<GPSAcquisitionAssistance>,
        #[rasn(identifier = "gps-RealTime-Integrity")]
        pub gps_real_time_integrity: Option<GPSRealTimeIntegrity>,
        #[rasn(identifier = "almanacAndSatelliteHealthSIB")]
        pub almanac_and_satellite_health_sib: Option<AlmanacAndSatelliteHealthSIB>,
        #[rasn(identifier = "gps-Transmission-TOW")]
        pub gps_transmission_tow: Option<GPSTransmissionTOW>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<RequestedDataValueIEExtensions>,
    }
    impl RequestedDataValue {
        pub fn new(
            gps_almanac_and_satellite_health: Option<GPSAlmanacAndSatelliteHealth>,
            gps_utc_model: Option<GPSUTCModel>,
            gps_ionospheric_model: Option<GPSIonosphericModel>,
            gps_navigation_model: Option<GPSNavigationModel>,
            dgps_corrections: Option<DGPSCorrections>,
            reference_time: Option<GPSReferenceTime>,
            gps_acquisition_assistance: Option<GPSAcquisitionAssistance>,
            gps_real_time_integrity: Option<GPSRealTimeIntegrity>,
            almanac_and_satellite_health_sib: Option<AlmanacAndSatelliteHealthSIB>,
            gps_transmission_tow: Option<GPSTransmissionTOW>,
            i_e_extensions: Option<RequestedDataValueIEExtensions>,
        ) -> Self {
            Self {
                gps_almanac_and_satellite_health,
                gps_utc_model,
                gps_ionospheric_model,
                gps_navigation_model,
                dgps_corrections,
                reference_time,
                gps_acquisition_assistance,
                gps_real_time_integrity,
                almanac_and_satellite_health_sib,
                gps_transmission_tow,
                i_e_extensions,
            }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Requested Data Value Information"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    pub enum RequestedDataValueInformation {
        informationAvailable(InformationAvailable),
        informationNotAvailable(InformationNotAvailable),
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Response Time"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum ResponseTime {
        #[rasn(identifier = "low-delay")]
        low_delay = 0,
        #[rasn(identifier = "delay-tolerant")]
        delay_tolerant = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=32766"))]
    pub struct RoundTripTime(pub u16);
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousRoundTripTimeInfoIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousRoundTripTimeInfoIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct RoundTripTimeInfoIEExtensions(
        pub SequenceOf<AnonymousRoundTripTimeInfoIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct RoundTripTimeInfo {
        #[rasn(identifier = "ue-RxTxTimeDifferenceType2")]
        pub ue_rx_tx_time_difference_type2: UERxTxTimeDifferenceType2,
        #[rasn(identifier = "ue-PositioningMeasQuality")]
        pub ue_positioning_meas_quality: UEPositioningMeasQuality,
        #[rasn(identifier = "roundTripTime")]
        pub round_trip_time: RoundTripTime,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<RoundTripTimeInfoIEExtensions>,
    }
    impl RoundTripTimeInfo {
        pub fn new(
            ue_rx_tx_time_difference_type2: UERxTxTimeDifferenceType2,
            ue_positioning_meas_quality: UEPositioningMeasQuality,
            round_trip_time: RoundTripTime,
            i_e_extensions: Option<RoundTripTimeInfoIEExtensions>,
        ) -> Self {
            Self {
                ue_rx_tx_time_difference_type2,
                ue_positioning_meas_quality,
                round_trip_time,
                i_e_extensions,
            }
        }
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousRoundTripTimeInfoWithType1IEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousRoundTripTimeInfoWithType1IEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct RoundTripTimeInfoWithType1IEExtensions(
        pub SequenceOf<AnonymousRoundTripTimeInfoWithType1IEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct RoundTripTimeInfoWithType1 {
        #[rasn(identifier = "ue-RxTxTimeDifferenceType1")]
        pub ue_rx_tx_time_difference_type1: UERxTxTimeDifferenceType1,
        #[rasn(identifier = "roundTripTime")]
        pub round_trip_time: RoundTripTime,
        #[rasn(identifier = "extendedRoundTripTime")]
        pub extended_round_trip_time: Option<ExtendedRoundTripTime>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<RoundTripTimeInfoWithType1IEExtensions>,
    }
    impl RoundTripTimeInfoWithType1 {
        pub fn new(
            ue_rx_tx_time_difference_type1: UERxTxTimeDifferenceType1,
            round_trip_time: RoundTripTime,
            extended_round_trip_time: Option<ExtendedRoundTripTime>,
            i_e_extensions: Option<RoundTripTimeInfoWithType1IEExtensions>,
        ) -> Self {
            Self {
                ue_rx_tx_time_difference_type1,
                round_trip_time,
                extended_round_trip_time,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=8191"))]
    pub struct RxTimingDeviation(pub u16);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=32767"))]
    pub struct RxTimingDeviation384ext(pub u16);
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousRxTimingDeviation384extInfoIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousRxTimingDeviation384extInfoIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct RxTimingDeviation384extInfoIEExtensions(
        pub SequenceOf<AnonymousRxTimingDeviation384extInfoIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct RxTimingDeviation384extInfo {
        #[rasn(identifier = "rxTimingDeviation384ext")]
        pub rx_timing_deviation384ext: RxTimingDeviation384ext,
        #[rasn(identifier = "timingAdvance384ext")]
        pub timing_advance384ext: TimingAdvance384ext,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<RxTimingDeviation384extInfoIEExtensions>,
    }
    impl RxTimingDeviation384extInfo {
        pub fn new(
            rx_timing_deviation384ext: RxTimingDeviation384ext,
            timing_advance384ext: TimingAdvance384ext,
            i_e_extensions: Option<RxTimingDeviation384extInfoIEExtensions>,
        ) -> Self {
            Self {
                rx_timing_deviation384ext,
                timing_advance384ext,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=65535"))]
    pub struct RxTimingDeviation768(pub u16);
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousRxTimingDeviation768InfoIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousRxTimingDeviation768InfoIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct RxTimingDeviation768InfoIEExtensions(
        pub SequenceOf<AnonymousRxTimingDeviation768InfoIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct RxTimingDeviation768Info {
        #[rasn(identifier = "rxTimingDeviation768")]
        pub rx_timing_deviation768: RxTimingDeviation768,
        #[rasn(identifier = "timingAdvance768")]
        pub timing_advance768: TimingAdvance768,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<RxTimingDeviation768InfoIEExtensions>,
    }
    impl RxTimingDeviation768Info {
        pub fn new(
            rx_timing_deviation768: RxTimingDeviation768,
            timing_advance768: TimingAdvance768,
            i_e_extensions: Option<RxTimingDeviation768InfoIEExtensions>,
        ) -> Self {
            Self {
                rx_timing_deviation768,
                timing_advance768,
                i_e_extensions,
            }
        }
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousRxTimingDeviationInfoIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousRxTimingDeviationInfoIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct RxTimingDeviationInfoIEExtensions(
        pub SequenceOf<AnonymousRxTimingDeviationInfoIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct RxTimingDeviationInfo {
        #[rasn(identifier = "rxTimingDeviation")]
        pub rx_timing_deviation: RxTimingDeviation,
        #[rasn(identifier = "timingAdvance")]
        pub timing_advance: TimingAdvance,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<RxTimingDeviationInfoIEExtensions>,
    }
    impl RxTimingDeviationInfo {
        pub fn new(
            rx_timing_deviation: RxTimingDeviation,
            timing_advance: TimingAdvance,
            i_e_extensions: Option<RxTimingDeviationInfoIEExtensions>,
        ) -> Self {
            Self {
                rx_timing_deviation,
                timing_advance,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=511"))]
    pub struct RxTimingDeviationLCR(pub u16);
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousRxTimingDeviationLCRInfoIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousRxTimingDeviationLCRInfoIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct RxTimingDeviationLCRInfoIEExtensions(
        pub SequenceOf<AnonymousRxTimingDeviationLCRInfoIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct RxTimingDeviationLCRInfo {
        #[rasn(identifier = "rxTimingDeviationLCR")]
        pub rx_timing_deviation_lcr: RxTimingDeviationLCR,
        #[rasn(identifier = "timingAdvanceLCR")]
        pub timing_advance_lcr: TimingAdvanceLCR,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<RxTimingDeviationLCRInfoIEExtensions>,
    }
    impl RxTimingDeviationLCRInfo {
        pub fn new(
            rx_timing_deviation_lcr: RxTimingDeviationLCR,
            timing_advance_lcr: TimingAdvanceLCR,
            i_e_extensions: Option<RxTimingDeviationLCRInfoIEExtensions>,
        ) -> Self {
            Self {
                rx_timing_deviation_lcr,
                timing_advance_lcr,
                i_e_extensions,
            }
        }
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousSBASclockModelIeExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousSBASclockModelIeExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct SBASclockModelIeExtensions(pub SequenceOf<AnonymousSBASclockModelIeExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct SBASclockModel {
        #[rasn(size("13"), identifier = "sbasTo")]
        pub sbas_to: BitString,
        #[rasn(size("12"), identifier = "sbasAgfo")]
        pub sbas_agfo: BitString,
        #[rasn(size("8"), identifier = "sbasAgf1")]
        pub sbas_agf1: BitString,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<SBASclockModelIeExtensions>,
    }
    impl SBASclockModel {
        pub fn new(
            sbas_to: BitString,
            sbas_agfo: BitString,
            sbas_agf1: BitString,
            ie_extensions: Option<SBASclockModelIeExtensions>,
        ) -> Self {
            Self {
                sbas_to,
                sbas_agfo,
                sbas_agf1,
                ie_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "SF-PRACH")]
    #[non_exhaustive]
    pub enum SFPRACH {
        sfpr32 = 0,
        sfpr64 = 1,
        sfpr128 = 2,
        sfpr256 = 3,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=4095"))]
    pub struct SFN(pub u16);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "SFN-Offset-Validity")]
    pub enum SFNOffsetValidity {
        #[rasn(identifier = "false")]
        R_false = 0,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "SFN-SFN-Drift")]
    #[non_exhaustive]
    pub enum SFNSFNDrift {
        sfnsfndrift0 = 0,
        sfnsfndrift1 = 1,
        sfnsfndrift2 = 2,
        sfnsfndrift3 = 3,
        sfnsfndrift4 = 4,
        sfnsfndrift5 = 5,
        sfnsfndrift8 = 6,
        sfnsfndrift10 = 7,
        sfnsfndrift15 = 8,
        sfnsfndrift25 = 9,
        sfnsfndrift35 = 10,
        sfnsfndrift50 = 11,
        sfnsfndrift65 = 12,
        sfnsfndrift80 = 13,
        sfnsfndrift100 = 14,
        #[rasn(identifier = "sfnsfndrift-1")]
        sfnsfndrift_1 = 15,
        #[rasn(identifier = "sfnsfndrift-2")]
        sfnsfndrift_2 = 16,
        #[rasn(identifier = "sfnsfndrift-3")]
        sfnsfndrift_3 = 17,
        #[rasn(identifier = "sfnsfndrift-4")]
        sfnsfndrift_4 = 18,
        #[rasn(identifier = "sfnsfndrift-5")]
        sfnsfndrift_5 = 19,
        #[rasn(identifier = "sfnsfndrift-8")]
        sfnsfndrift_8 = 20,
        #[rasn(identifier = "sfnsfndrift-10")]
        sfnsfndrift_10 = 21,
        #[rasn(identifier = "sfnsfndrift-15")]
        sfnsfndrift_15 = 22,
        #[rasn(identifier = "sfnsfndrift-25")]
        sfnsfndrift_25 = 23,
        #[rasn(identifier = "sfnsfndrift-35")]
        sfnsfndrift_35 = 24,
        #[rasn(identifier = "sfnsfndrift-50")]
        sfnsfndrift_50 = 25,
        #[rasn(identifier = "sfnsfndrift-65")]
        sfnsfndrift_65 = 26,
        #[rasn(identifier = "sfnsfndrift-80")]
        sfnsfndrift_80 = 27,
        #[rasn(identifier = "sfnsfndrift-100")]
        sfnsfndrift_100 = 28,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousSFNSFNRelTimeDifference1IEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousSFNSFNRelTimeDifference1IEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct SFNSFNRelTimeDifference1IEExtensions(
        pub SequenceOf<AnonymousSFNSFNRelTimeDifference1IEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SFN-SFN-RelTimeDifference1")]
    #[non_exhaustive]
    pub struct SFNSFNRelTimeDifference1 {
        #[rasn(value("0..=4095"), identifier = "sfn-Offset")]
        pub sfn_offset: u16,
        #[rasn(value("0..=38399"), identifier = "sfn-sfn-Reltimedifference")]
        pub sfn_sfn_reltimedifference: u16,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<SFNSFNRelTimeDifference1IEExtensions>,
    }
    impl SFNSFNRelTimeDifference1 {
        pub fn new(
            sfn_offset: u16,
            sfn_sfn_reltimedifference: u16,
            i_e_extensions: Option<SFNSFNRelTimeDifference1IEExtensions>,
        ) -> Self {
            Self {
                sfn_offset,
                sfn_sfn_reltimedifference,
                i_e_extensions,
            }
        }
    }
    #[doc = " Unit chip, Step 1/16 chip, Range 0.. 255/16 chip"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("-100..=100"))]
    pub struct SFNSFNDriftRate(pub i8);
    #[doc = " Unit chip/s, Step 1/256 chip/s, Range -100/256..+100/256 chip/s"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=100"))]
    pub struct SFNSFNDriftRateQuality(pub u8);
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousSFNSFNMeasurementValueInfoIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousSFNSFNMeasurementValueInfoIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct SFNSFNMeasurementValueInfoIEExtensions(
        pub SequenceOf<AnonymousSFNSFNMeasurementValueInfoIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct SFNSFNMeasurementValueInfo {
        #[rasn(identifier = "sFNSFNValue")]
        pub s_fnsfnvalue: SFNSFNValue,
        #[rasn(identifier = "sFNSFNQuality")]
        pub s_fnsfnquality: Option<SFNSFNQuality>,
        #[rasn(identifier = "sFNSFNDriftRate")]
        pub s_fnsfndrift_rate: SFNSFNDriftRate,
        #[rasn(identifier = "sFNSFNDriftRateQuality")]
        pub s_fnsfndrift_rate_quality: Option<SFNSFNDriftRateQuality>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<SFNSFNMeasurementValueInfoIEExtensions>,
    }
    impl SFNSFNMeasurementValueInfo {
        pub fn new(
            s_fnsfnvalue: SFNSFNValue,
            s_fnsfnquality: Option<SFNSFNQuality>,
            s_fnsfndrift_rate: SFNSFNDriftRate,
            s_fnsfndrift_rate_quality: Option<SFNSFNDriftRateQuality>,
            i_e_extensions: Option<SFNSFNMeasurementValueInfoIEExtensions>,
        ) -> Self {
            Self {
                s_fnsfnvalue,
                s_fnsfnquality,
                s_fnsfndrift_rate,
                s_fnsfndrift_rate_quality,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=255"))]
    pub struct SFNSFNQuality(pub u8);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=614399"))]
    pub struct SFNSFNValue(pub u32);
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousSatelliteInformationBDSKPItemIeExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousSatelliteInformationBDSKPItemIeExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct SatelliteInformationBDSKPItemIeExtensions(
        pub SequenceOf<AnonymousSatelliteInformationBDSKPItemIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "Satellite-Information-BDS-KP-Item")]
    #[non_exhaustive]
    pub struct SatelliteInformationBDSKPItem {
        #[rasn(value("0..=63"), identifier = "sVID-BDS")]
        pub s_vid_bds: u8,
        #[rasn(size("8"), identifier = "tOA-BDS")]
        pub t_oa_bds: BitString,
        #[rasn(size("24"), identifier = "a21-BDS")]
        pub a21_bds: BitString,
        #[rasn(size("17"), identifier = "e-BDS")]
        pub e_bds: BitString,
        #[rasn(size("24"), identifier = "omg-lower-BDS")]
        pub omg_lower_bds: BitString,
        #[rasn(size("24"), identifier = "m0-BDS")]
        pub m0_bds: BitString,
        #[rasn(size("24"), identifier = "omg-0-BDS")]
        pub omg_0_bds: BitString,
        #[rasn(size("17"), identifier = "omg-upper-BDS")]
        pub omg_upper_bds: BitString,
        #[rasn(size("16"), identifier = "delta-i-BDS")]
        pub delta_i_bds: BitString,
        #[rasn(size("11"), identifier = "a0-BDS")]
        pub a0_bds: BitString,
        #[rasn(size("11"), identifier = "a1-BDS")]
        pub a1_bds: BitString,
        #[rasn(size("9"), identifier = "hea-BDS")]
        pub hea_bds: Option<BitString>,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<SatelliteInformationBDSKPItemIeExtensions>,
    }
    impl SatelliteInformationBDSKPItem {
        pub fn new(
            s_vid_bds: u8,
            t_oa_bds: BitString,
            a21_bds: BitString,
            e_bds: BitString,
            omg_lower_bds: BitString,
            m0_bds: BitString,
            omg_0_bds: BitString,
            omg_upper_bds: BitString,
            delta_i_bds: BitString,
            a0_bds: BitString,
            a1_bds: BitString,
            hea_bds: Option<BitString>,
            ie_extensions: Option<SatelliteInformationBDSKPItemIeExtensions>,
        ) -> Self {
            Self {
                s_vid_bds,
                t_oa_bds,
                a21_bds,
                e_bds,
                omg_lower_bds,
                m0_bds,
                omg_0_bds,
                omg_upper_bds,
                delta_i_bds,
                a0_bds,
                a1_bds,
                hea_bds,
                ie_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        delegate,
        size("1..=36"),
        identifier = "Satellite-Information-BDS-KP-List"
    )]
    pub struct SatelliteInformationBDSKPList(pub SequenceOf<SatelliteInformationBDSKPItem>);
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousSatelliteRelatedDataIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousSatelliteRelatedDataIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct SatelliteRelatedDataIEExtensions(
        pub SequenceOf<AnonymousSatelliteRelatedDataIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct SatelliteRelatedData {
        #[rasn(value("0..=63"), identifier = "satID")]
        pub sat_id: u8,
        #[rasn(value("0..=255"))]
        pub iode: u8,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<SatelliteRelatedDataIEExtensions>,
    }
    impl SatelliteRelatedData {
        pub fn new(
            sat_id: u8,
            iode: u8,
            i_e_extensions: Option<SatelliteRelatedDataIEExtensions>,
        ) -> Self {
            Self {
                sat_id,
                iode,
                i_e_extensions,
            }
        }
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousSatelliteRelatedDataGANSSIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousSatelliteRelatedDataGANSSIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct SatelliteRelatedDataGANSSIEExtensions(
        pub SequenceOf<AnonymousSatelliteRelatedDataGANSSIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct SatelliteRelatedDataGANSS {
        #[rasn(value("0..=63"), identifier = "satID")]
        pub sat_id: u8,
        #[rasn(size("10"))]
        pub iod: BitString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<SatelliteRelatedDataGANSSIEExtensions>,
    }
    impl SatelliteRelatedDataGANSS {
        pub fn new(
            sat_id: u8,
            iod: BitString,
            i_e_extensions: Option<SatelliteRelatedDataGANSSIEExtensions>,
        ) -> Self {
            Self {
                sat_id,
                iod,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("0..=16"))]
    pub struct SatelliteRelatedDataList(pub SequenceOf<SatelliteRelatedData>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("0..=64"))]
    pub struct SatelliteRelatedDataListGANSS(pub SequenceOf<SatelliteRelatedDataGANSS>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum SatelliteStatus {
        #[rasn(identifier = "ns-NN")]
        ns_NN = 0,
        #[rasn(identifier = "es-SN")]
        es_SN = 1,
        #[rasn(identifier = "es-NN")]
        es_NN = 2,
        rev2 = 3,
        rev = 4,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum ScramblingCodeType {
        shortSC = 0,
        longSC = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum SelectedPositionMethod {
        oTDOA = 0,
        gPS = 1,
        #[rasn(identifier = "oTDOA-or-GPS")]
        oTDOA_or_GPS = 2,
        #[rasn(identifier = "cell-id")]
        cell_id = 3,
        uTDOA = 4,
        #[rasn(extension_addition)]
        gNSS = 5,
        #[rasn(extension_addition, identifier = "oTDOA-or-GNSS")]
        oTDOA_or_GNSS = 6,
        #[rasn(extension_addition, identifier = "gPS-and-AddPos")]
        gPS_and_AddPos = 7,
        #[rasn(extension_addition, identifier = "oTDOA-or-GPS-and-AddPos")]
        oTDOA_or_GPS_and_AddPos = 8,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("1..=256"))]
    pub struct SpecialBurstScheduling(pub u16);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    pub struct SubFrame1Reserved {
        #[rasn(size("23"))]
        pub reserved1: BitString,
        #[rasn(size("24"))]
        pub reserved2: BitString,
        #[rasn(size("24"))]
        pub reserved3: BitString,
        #[rasn(size("16"))]
        pub reserved4: BitString,
    }
    impl SubFrame1Reserved {
        pub fn new(
            reserved1: BitString,
            reserved2: BitString,
            reserved3: BitString,
            reserved4: BitString,
        ) -> Self {
            Self {
                reserved1,
                reserved2,
                reserved3,
                reserved4,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(delegate)]
    pub struct SupportGANSSNonNativeADchoices(pub bool);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "TDD-ChannelisationCode")]
    #[non_exhaustive]
    pub enum TDDChannelisationCode {
        chCode1div1 = 0,
        chCode2div1 = 1,
        chCode2div2 = 2,
        chCode4div1 = 3,
        chCode4div2 = 4,
        chCode4div3 = 5,
        chCode4div4 = 6,
        chCode8div1 = 7,
        chCode8div2 = 8,
        chCode8div3 = 9,
        chCode8div4 = 10,
        chCode8div5 = 11,
        chCode8div6 = 12,
        chCode8div7 = 13,
        chCode8div8 = 14,
        chCode16div1 = 15,
        chCode16div2 = 16,
        chCode16div3 = 17,
        chCode16div4 = 18,
        chCode16div5 = 19,
        chCode16div6 = 20,
        chCode16div7 = 21,
        chCode16div8 = 22,
        chCode16div9 = 23,
        chCode16div10 = 24,
        chCode16div11 = 25,
        chCode16div12 = 26,
        chCode16div13 = 27,
        chCode16div14 = 28,
        chCode16div15 = 29,
        chCode16div16 = 30,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags, identifier = "TDD-DPCHOffset")]
    pub enum TDDDPCHOffset {
        #[rasn(value("0..=255"))]
        initialOffset(u8),
        #[rasn(value("0..=63"))]
        noinitialOffset(u8),
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=240"), identifier = "TDD-UL-Code-Information")]
    pub struct TDDULCodeInformation(pub SequenceOf<TDDULCodeInformationItem>);
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousTDDULCodeInformationItemIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousTDDULCodeInformationItemIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct TDDULCodeInformationItemIEExtensions(
        pub SequenceOf<AnonymousTDDULCodeInformationItemIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "TDD-UL-Code-InformationItem")]
    #[non_exhaustive]
    pub struct TDDULCodeInformationItem {
        #[rasn(identifier = "tdd-ChannelisationCode")]
        pub tdd_channelisation_code: TDDChannelisationCode,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<TDDULCodeInformationItemIEExtensions>,
    }
    impl TDDULCodeInformationItem {
        pub fn new(
            tdd_channelisation_code: TDDChannelisationCode,
            i_e_extensions: Option<TDDULCodeInformationItemIEExtensions>,
        ) -> Self {
            Self {
                tdd_channelisation_code,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "TFCI-Coding")]
    #[non_exhaustive]
    pub enum TFCICoding {
        v4 = 0,
        v8 = 1,
        v16 = 2,
        v32 = 3,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=1024"))]
    pub struct TFCS(pub SequenceOf<CTFC>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=269"))]
    pub struct TGD(pub Integer);
    #[doc = " 0 = Undefined, only one transmission gap in the transmission gap pattern sequence "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=511"))]
    pub struct TGPRC(pub u16);
    #[doc = " 0 = infinity"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("1..=6"))]
    pub struct TGPSID(pub u8);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=14"))]
    pub struct TGSN(pub u8);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "TUTRAN-GANSS-DriftRate")]
    #[non_exhaustive]
    pub enum TUTRANGANSSDriftRate {
        #[rasn(identifier = "uTRAN-GANSSDrift0")]
        uTRAN_GANSSDrift0 = 0,
        #[rasn(identifier = "uTRAN-GANSSDrift1")]
        uTRAN_GANSSDrift1 = 1,
        #[rasn(identifier = "uTRAN-GANSSDrift2")]
        uTRAN_GANSSDrift2 = 2,
        #[rasn(identifier = "uTRAN-GANSSDrift5")]
        uTRAN_GANSSDrift5 = 3,
        #[rasn(identifier = "uTRAN-GANSSDrift10")]
        uTRAN_GANSSDrift10 = 4,
        #[rasn(identifier = "uTRAN-GANSSDrift15")]
        uTRAN_GANSSDrift15 = 5,
        #[rasn(identifier = "uTRAN-GANSSDrift25")]
        uTRAN_GANSSDrift25 = 6,
        #[rasn(identifier = "uTRAN-GANSSDrift50")]
        uTRAN_GANSSDrift50 = 7,
        #[rasn(identifier = "uTRAN-GANSSDrift-1")]
        uTRAN_GANSSDrift_1 = 8,
        #[rasn(identifier = "uTRAN-GANSSDrift-2")]
        uTRAN_GANSSDrift_2 = 9,
        #[rasn(identifier = "uTRAN-GANSSDrift-5")]
        uTRAN_GANSSDrift_5 = 10,
        #[rasn(identifier = "uTRAN-GANSSDrift-10")]
        uTRAN_GANSSDrift_10 = 11,
        #[rasn(identifier = "uTRAN-GANSSDrift-15")]
        uTRAN_GANSSDrift_15 = 12,
        #[rasn(identifier = "uTRAN-GANSSDrift-25")]
        uTRAN_GANSSDrift_25 = 13,
        #[rasn(identifier = "uTRAN-GANSSDrift-50")]
        uTRAN_GANSSDrift_50 = 14,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    pub struct TUTRANGANSS {
        #[rasn(value("0..=16383"), identifier = "ms-part")]
        pub ms_part: u16,
        #[rasn(value("0..=4294967295"), identifier = "ls-part")]
        pub ls_part: u32,
    }
    impl TUTRANGANSS {
        pub fn new(ms_part: u16, ls_part: u32) -> Self {
            Self { ms_part, ls_part }
        }
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousTUTRANGANSSMeasurementValueInfoIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousTUTRANGANSSMeasurementValueInfoIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct TUTRANGANSSMeasurementValueInfoIEExtensions(
        pub SequenceOf<AnonymousTUTRANGANSSMeasurementValueInfoIEExtensions>,
    );
    #[doc = " Unit chip/s, Step 1/256 chip/s, Range 0..50/256 chip/s"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct TUTRANGANSSMeasurementValueInfo {
        #[rasn(identifier = "ganssID")]
        pub ganss_id: Option<GANSSID>,
        #[rasn(identifier = "sFN")]
        pub s_fn: SFN,
        #[rasn(identifier = "tUTRANGANSS")]
        pub t_utranganss: TUTRANGANSS,
        #[rasn(value("0..=255"), identifier = "tUTRANGANSSQuality")]
        pub t_utranganssquality: Option<u8>,
        #[rasn(value("-50..=50"), identifier = "tUTRANGANSSDriftRate")]
        pub t_utranganssdrift_rate: i8,
        #[rasn(value("0..=50"), identifier = "tUTRANGANSSDriftRateQuality")]
        pub t_utranganssdrift_rate_quality: Option<u8>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<TUTRANGANSSMeasurementValueInfoIEExtensions>,
    }
    impl TUTRANGANSSMeasurementValueInfo {
        pub fn new(
            ganss_id: Option<GANSSID>,
            s_fn: SFN,
            t_utranganss: TUTRANGANSS,
            t_utranganssquality: Option<u8>,
            t_utranganssdrift_rate: i8,
            t_utranganssdrift_rate_quality: Option<u8>,
            i_e_extensions: Option<TUTRANGANSSMeasurementValueInfoIEExtensions>,
        ) -> Self {
            Self {
                ganss_id,
                s_fn,
                t_utranganss,
                t_utranganssquality,
                t_utranganssdrift_rate,
                t_utranganssdrift_rate_quality,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    pub struct TUTRANGPS {
        #[rasn(value("0..=16383"), identifier = "ms-part")]
        pub ms_part: u16,
        #[rasn(value("0..=4294967295"), identifier = "ls-part")]
        pub ls_part: u32,
    }
    impl TUTRANGPS {
        pub fn new(ms_part: u16, ls_part: u32) -> Self {
            Self { ms_part, ls_part }
        }
    }
    #[doc = " Unit chip, Step 1/16 chip, Range 0.. 255/16 chip"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("-50..=50"))]
    pub struct TUTRANGPSDriftRate(pub i8);
    #[doc = " Unit chip/s, Step 1/256 chip/s, Range -50/256..+50/256 chip/s"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=50"))]
    pub struct TUTRANGPSDriftRateQuality(pub u8);
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousTUTRANGPSMeasurementValueInfoIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousTUTRANGPSMeasurementValueInfoIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct TUTRANGPSMeasurementValueInfoIEExtensions(
        pub SequenceOf<AnonymousTUTRANGPSMeasurementValueInfoIEExtensions>,
    );
    #[doc = " Unit chip/s, Step 1/256 chip/s, Range 0..100/256 chip/s"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct TUTRANGPSMeasurementValueInfo {
        #[rasn(identifier = "sFN")]
        pub s_fn: SFN,
        #[rasn(identifier = "tUTRANGPS")]
        pub t_utrangps: TUTRANGPS,
        #[rasn(identifier = "tUTRANGPSQuality")]
        pub t_utrangpsquality: Option<TUTRANGPSQuality>,
        #[rasn(identifier = "tUTRANGPSDriftRate")]
        pub t_utrangpsdrift_rate: TUTRANGPSDriftRate,
        #[rasn(identifier = "tUTRANGPSDriftRateQuality")]
        pub t_utrangpsdrift_rate_quality: Option<TUTRANGPSDriftRateQuality>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<TUTRANGPSMeasurementValueInfoIEExtensions>,
    }
    impl TUTRANGPSMeasurementValueInfo {
        pub fn new(
            s_fn: SFN,
            t_utrangps: TUTRANGPS,
            t_utrangpsquality: Option<TUTRANGPSQuality>,
            t_utrangpsdrift_rate: TUTRANGPSDriftRate,
            t_utrangpsdrift_rate_quality: Option<TUTRANGPSDriftRateQuality>,
            i_e_extensions: Option<TUTRANGPSMeasurementValueInfoIEExtensions>,
        ) -> Self {
            Self {
                s_fn,
                t_utrangps,
                t_utrangpsquality,
                t_utrangpsdrift_rate,
                t_utrangpsdrift_rate_quality,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=255"))]
    pub struct TUTRANGPSQuality(pub u8);
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousTbsTTIInfoIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousTbsTTIInfoIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct TbsTTIInfoIEExtensions(pub SequenceOf<AnonymousTbsTTIInfoIEExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct TbsTTIInfo {
        #[rasn(identifier = "tTIInfo")]
        pub t_tiinfo: Option<TransportFormatSetTransmissionTimeIntervalDynamic>,
        #[rasn(identifier = "numberOfTbs")]
        pub number_of_tbs: TransportFormatSetNrOfTransportBlocks,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<TbsTTIInfoIEExtensions>,
    }
    impl TbsTTIInfo {
        pub fn new(
            t_tiinfo: Option<TransportFormatSetTransmissionTimeIntervalDynamic>,
            number_of_tbs: TransportFormatSetNrOfTransportBlocks,
            i_e_extensions: Option<TbsTTIInfoIEExtensions>,
        ) -> Self {
            Self {
                t_tiinfo,
                number_of_tbs,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=14"))]
    pub struct TimeSlot(pub u8);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=63"))]
    pub struct TimingAdvance(pub u8);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=255"))]
    pub struct TimingAdvance384ext(pub u8);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=511"))]
    pub struct TimingAdvance768(pub u16);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=2047"))]
    pub struct TimingAdvanceLCR(pub u16);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "TimingAdvanceLCR-R7", value("0..=8191"))]
    pub struct TimingAdvanceLCRR7(pub u16);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=32"))]
    pub struct TrChInfoList(pub SequenceOf<ULTrCHInfo>);
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousAnonymousTransmissionGapPatternSequenceInformationIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousAnonymousTransmissionGapPatternSequenceInformationIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct AnonymousTransmissionGapPatternSequenceInformationIEExtensions(
        pub SequenceOf<AnonymousAnonymousTransmissionGapPatternSequenceInformationIEExtensions>,
    );
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    #[non_exhaustive]
    pub struct AnonymousTransmissionGapPatternSequenceInformation {
        #[rasn(identifier = "tGPSID")]
        pub t_gpsid: TGPSID,
        #[rasn(identifier = "tGSN")]
        pub t_gsn: TGSN,
        #[rasn(identifier = "tGL1")]
        pub t_gl1: GapLength,
        #[rasn(identifier = "tGL2")]
        pub t_gl2: Option<GapLength>,
        #[rasn(identifier = "tGD")]
        pub t_gd: TGD,
        #[rasn(identifier = "tGPL1")]
        pub t_gpl1: GapDuration,
        #[rasn(identifier = "uplink-Compressed-Mode-Method")]
        pub uplink_compressed_mode_method: UplinkCompressedModeMethod,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<AnonymousTransmissionGapPatternSequenceInformationIEExtensions>,
    }
    impl AnonymousTransmissionGapPatternSequenceInformation {
        pub fn new(
            t_gpsid: TGPSID,
            t_gsn: TGSN,
            t_gl1: GapLength,
            t_gl2: Option<GapLength>,
            t_gd: TGD,
            t_gpl1: GapDuration,
            uplink_compressed_mode_method: UplinkCompressedModeMethod,
            i_e_extensions: Option<AnonymousTransmissionGapPatternSequenceInformationIEExtensions>,
        ) -> Self {
            Self {
                t_gpsid,
                t_gsn,
                t_gl1,
                t_gl2,
                t_gd,
                t_gpl1,
                uplink_compressed_mode_method,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        delegate,
        size("1..=6"),
        identifier = "Transmission-Gap-Pattern-Sequence-Information"
    )]
    pub struct TransmissionGapPatternSequenceInformation(
        pub SequenceOf<AnonymousTransmissionGapPatternSequenceInformation>,
    );
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousAnonymousTransmissionGapPatternSequenceStatusListIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousAnonymousTransmissionGapPatternSequenceStatusListIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct AnonymousTransmissionGapPatternSequenceStatusListIEExtensions(
        pub SequenceOf<AnonymousAnonymousTransmissionGapPatternSequenceStatusListIEExtensions>,
    );
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    #[non_exhaustive]
    pub struct AnonymousTransmissionGapPatternSequenceStatusList {
        #[rasn(identifier = "tGPSID")]
        pub t_gpsid: TGPSID,
        #[rasn(identifier = "tGPRC")]
        pub t_gprc: TGPRC,
        #[rasn(identifier = "tGCFN")]
        pub t_gcfn: CFN,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<AnonymousTransmissionGapPatternSequenceStatusListIEExtensions>,
    }
    impl AnonymousTransmissionGapPatternSequenceStatusList {
        pub fn new(
            t_gpsid: TGPSID,
            t_gprc: TGPRC,
            t_gcfn: CFN,
            i_e_extensions: Option<AnonymousTransmissionGapPatternSequenceStatusListIEExtensions>,
        ) -> Self {
            Self {
                t_gpsid,
                t_gprc,
                t_gcfn,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        delegate,
        size("1..=6"),
        identifier = "Transmission-Gap-Pattern-Sequence-Status-List"
    )]
    pub struct TransmissionGapPatternSequenceStatusList(
        pub SequenceOf<AnonymousTransmissionGapPatternSequenceStatusList>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum TransmissionGanssTimeIndicator {
        requested = 0,
        #[rasn(identifier = "not-Requested")]
        not_Requested = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum TransmissionTOWIndicator {
        requested = 0,
        #[rasn(identifier = "not-Requested")]
        not_Requested = 1,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousTransportFormatSetIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousTransportFormatSetIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct TransportFormatSetIEExtensions(
        pub SequenceOf<AnonymousTransportFormatSetIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct TransportFormatSet {
        #[rasn(identifier = "dynamicPart")]
        pub dynamic_part: TransportFormatSetDynamicPartList,
        #[rasn(identifier = "semi-staticPart")]
        pub semi_static_part: TransportFormatSetSemiStaticPart,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<TransportFormatSetIEExtensions>,
    }
    impl TransportFormatSet {
        pub fn new(
            dynamic_part: TransportFormatSetDynamicPartList,
            semi_static_part: TransportFormatSetSemiStaticPart,
            i_e_extensions: Option<TransportFormatSetIEExtensions>,
        ) -> Self {
            Self {
                dynamic_part,
                semi_static_part,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "TransportFormatSet-CRC-Size")]
    #[non_exhaustive]
    pub enum TransportFormatSetCRCSize {
        v0 = 0,
        v8 = 1,
        v12 = 2,
        v16 = 3,
        v24 = 4,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "TransportFormatSet-ChannelCodingType")]
    #[non_exhaustive]
    pub enum TransportFormatSetChannelCodingType {
        #[rasn(identifier = "no-codingTDD")]
        no_codingTDD = 0,
        #[rasn(identifier = "convolutional-coding")]
        convolutional_coding = 1,
        #[rasn(identifier = "turbo-coding")]
        turbo_coding = 2,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "TransportFormatSet-CodingRate")]
    #[non_exhaustive]
    pub enum TransportFormatSetCodingRate {
        half = 0,
        third = 1,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousAnonymousTransportFormatSetDynamicPartListIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousAnonymousTransportFormatSetDynamicPartListIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct AnonymousTransportFormatSetDynamicPartListIEExtensions(
        pub SequenceOf<AnonymousAnonymousTransportFormatSetDynamicPartListIEExtensions>,
    );
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    #[non_exhaustive]
    pub struct AnonymousTransportFormatSetDynamicPartList {
        #[rasn(identifier = "rlc-Size")]
        pub rlc_size: RLCSize,
        #[rasn(size("1..=32"), identifier = "numberOfTbsTTIList")]
        pub number_of_tbs_ttilist: SequenceOf<TbsTTIInfo>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<AnonymousTransportFormatSetDynamicPartListIEExtensions>,
    }
    impl AnonymousTransportFormatSetDynamicPartList {
        pub fn new(
            rlc_size: RLCSize,
            number_of_tbs_ttilist: SequenceOf<TbsTTIInfo>,
            i_e_extensions: Option<AnonymousTransportFormatSetDynamicPartListIEExtensions>,
        ) -> Self {
            Self {
                rlc_size,
                number_of_tbs_ttilist,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        delegate,
        size("1..=32"),
        identifier = "TransportFormatSet-DynamicPartList"
    )]
    pub struct TransportFormatSetDynamicPartList(
        pub SequenceOf<AnonymousTransportFormatSetDynamicPartList>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        delegate,
        identifier = "TransportFormatSet-NrOfTransportBlocks",
        value("0..=512")
    )]
    pub struct TransportFormatSetNrOfTransportBlocks(pub u16);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        delegate,
        identifier = "TransportFormatSet-RateMatchingAttribute",
        value("1..=256")
    )]
    pub struct TransportFormatSetRateMatchingAttribute(pub u16);
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousTransportFormatSetSemiStaticPartIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousTransportFormatSetSemiStaticPartIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct TransportFormatSetSemiStaticPartIEExtensions(
        pub SequenceOf<AnonymousTransportFormatSetSemiStaticPartIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "TransportFormatSet-Semi-staticPart")]
    #[non_exhaustive]
    pub struct TransportFormatSetSemiStaticPart {
        #[rasn(identifier = "transmissionTimeInterval")]
        pub transmission_time_interval: TransportFormatSetTransmissionTimeIntervalSemiStatic,
        #[rasn(identifier = "channelCoding")]
        pub channel_coding: TransportFormatSetChannelCodingType,
        #[rasn(identifier = "codingRate")]
        pub coding_rate: Option<TransportFormatSetCodingRate>,
        #[rasn(identifier = "rateMatchingAttribute")]
        pub rate_matching_attribute: TransportFormatSetRateMatchingAttribute,
        #[rasn(identifier = "cRC-Size")]
        pub c_rc_size: TransportFormatSetCRCSize,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<TransportFormatSetSemiStaticPartIEExtensions>,
    }
    impl TransportFormatSetSemiStaticPart {
        pub fn new(
            transmission_time_interval: TransportFormatSetTransmissionTimeIntervalSemiStatic,
            channel_coding: TransportFormatSetChannelCodingType,
            coding_rate: Option<TransportFormatSetCodingRate>,
            rate_matching_attribute: TransportFormatSetRateMatchingAttribute,
            c_rc_size: TransportFormatSetCRCSize,
            i_e_extensions: Option<TransportFormatSetSemiStaticPartIEExtensions>,
        ) -> Self {
            Self {
                transmission_time_interval,
                channel_coding,
                coding_rate,
                rate_matching_attribute,
                c_rc_size,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(
        enumerated,
        identifier = "TransportFormatSet-TransmissionTimeIntervalDynamic"
    )]
    #[non_exhaustive]
    pub enum TransportFormatSetTransmissionTimeIntervalDynamic {
        #[rasn(identifier = "msec-10")]
        msec_10 = 0,
        #[rasn(identifier = "msec-20")]
        msec_20 = 1,
        #[rasn(identifier = "msec-40")]
        msec_40 = 2,
        #[rasn(identifier = "msec-80")]
        msec_80 = 3,
        dynamic = 4,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(
        enumerated,
        identifier = "TransportFormatSet-TransmissionTimeIntervalSemiStatic"
    )]
    #[non_exhaustive]
    pub enum TransportFormatSetTransmissionTimeIntervalSemiStatic {
        #[rasn(identifier = "msec-5")]
        msec_5 = 0,
        #[rasn(identifier = "msec-10")]
        msec_10 = 1,
        #[rasn(identifier = "msec-20")]
        msec_20 = 2,
        #[rasn(identifier = "msec-40")]
        msec_40 = 3,
        #[rasn(identifier = "msec-80")]
        msec_80 = 4,
        dynamic = 5,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum TypeOfError {
        #[rasn(identifier = "not-understood")]
        not_understood = 0,
        missing = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=16383"))]
    pub struct UARFCN(pub u16);
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousUCIDIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousUCIDIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct UCIDIEExtensions(pub SequenceOf<AnonymousUCIDIEExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "UC-ID")]
    #[non_exhaustive]
    pub struct UCID {
        #[rasn(value("0..=4095"), identifier = "rNC-ID")]
        pub r_nc_id: u16,
        #[rasn(value("0..=65535"), identifier = "c-ID")]
        pub c_id: u16,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<UCIDIEExtensions>,
    }
    impl UCID {
        pub fn new(r_nc_id: u16, c_id: u16, i_e_extensions: Option<UCIDIEExtensions>) -> Self {
            Self {
                r_nc_id,
                c_id,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum UDRE {
        lessThan1 = 0,
        #[rasn(identifier = "between1-and-4")]
        between1_and_4 = 1,
        #[rasn(identifier = "between4-and-8")]
        between4_and_8 = 2,
        over8 = 3,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum UDREGrowthRate {
        #[rasn(identifier = "growth-1-point-5")]
        growth_1_point_5 = 0,
        #[rasn(identifier = "growth-2")]
        growth_2 = 1,
        #[rasn(identifier = "growth-4")]
        growth_4 = 2,
        #[rasn(identifier = "growth-6")]
        growth_6 = 3,
        #[rasn(identifier = "growth-8")]
        growth_8 = 4,
        #[rasn(identifier = "growth-10")]
        growth_10 = 5,
        #[rasn(identifier = "growth-12")]
        growth_12 = 6,
        #[rasn(identifier = "growth-16")]
        growth_16 = 7,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum UDREValidityTime {
        #[rasn(identifier = "val-20sec")]
        val_20sec = 0,
        #[rasn(identifier = "val-40sec")]
        val_40sec = 1,
        #[rasn(identifier = "val-80sec")]
        val_80sec = 2,
        #[rasn(identifier = "val-160sec")]
        val_160sec = 3,
        #[rasn(identifier = "val-320sec")]
        val_320sec = 4,
        #[rasn(identifier = "val-640sec")]
        val_640sec = 5,
        #[rasn(identifier = "val-1280sec")]
        val_1280sec = 6,
        #[rasn(identifier = "val-2560sec")]
        val_2560sec = 7,
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " UE-PositionEstimate (i.e., Geographical Area)"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " UE-PositionEstimate is based on Geographical Area Description in 23.032"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags, identifier = "UE-PositionEstimate")]
    #[non_exhaustive]
    pub enum UEPositionEstimate {
        point(GAPoint),
        pointWithUnCertainty(GAPointWithUnCertainty),
        polygon(GAPolygon),
        pointWithUncertaintyEllipse(GAPointWithUnCertaintyEllipse),
        pointWithAltitude(GAPointWithAltitude),
        pointWithAltitudeAndUncertaintyEllipsoid(GAPointWithAltitudeAndUncertaintyEllipsoid),
        ellipsoidArc(GAEllipsoidArc),
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousUEPositionEstimateInfoIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousUEPositionEstimateInfoIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct UEPositionEstimateInfoIEExtensions(
        pub SequenceOf<AnonymousUEPositionEstimateInfoIEExtensions>,
    );
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " UE-PositionEstimateInfo"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "UE-PositionEstimateInfo")]
    #[non_exhaustive]
    pub struct UEPositionEstimateInfo {
        #[rasn(identifier = "referenceTimeChoice")]
        pub reference_time_choice: ReferenceTimeChoice,
        #[rasn(identifier = "ue-positionEstimate")]
        pub ue_position_estimate: UEPositionEstimate,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<UEPositionEstimateInfoIEExtensions>,
    }
    impl UEPositionEstimateInfo {
        pub fn new(
            reference_time_choice: ReferenceTimeChoice,
            ue_position_estimate: UEPositionEstimate,
            i_e_extensions: Option<UEPositionEstimateInfoIEExtensions>,
        ) -> Self {
            Self {
                reference_time_choice,
                ue_position_estimate,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UEPositioningIPDLParametersModeSpecificInfoFdd {
        #[rasn(identifier = "ip-Spacing")]
        pub ip_spacing: IPSpacing,
        #[rasn(identifier = "ip-Length")]
        pub ip_length: IPLength,
        #[rasn(value("0..=9"), identifier = "ip-Offset")]
        pub ip_offset: u8,
        #[rasn(value("0..=63"))]
        pub seed: u8,
    }
    impl UEPositioningIPDLParametersModeSpecificInfoFdd {
        pub fn new(ip_spacing: IPSpacing, ip_length: IPLength, ip_offset: u8, seed: u8) -> Self {
            Self {
                ip_spacing,
                ip_length,
                ip_offset,
                seed,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UEPositioningIPDLParametersModeSpecificInfoTdd {}
    impl UEPositioningIPDLParametersModeSpecificInfoTdd {
        pub fn new() -> Self {
            Self {}
        }
    }
    impl std::default::Default for UEPositioningIPDLParametersModeSpecificInfoTdd {
        fn default() -> Self {
            Self {}
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    #[non_exhaustive]
    pub enum UEPositioningIPDLParametersModeSpecificInfo {
        fdd(UEPositioningIPDLParametersModeSpecificInfoFdd),
        tdd(UEPositioningIPDLParametersModeSpecificInfoTdd),
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousUEPositioningIPDLParametersIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousUEPositioningIPDLParametersIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct UEPositioningIPDLParametersIEExtensions(
        pub SequenceOf<AnonymousUEPositioningIPDLParametersIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "UE-Positioning-IPDL-Parameters")]
    #[non_exhaustive]
    pub struct UEPositioningIPDLParameters {
        #[rasn(identifier = "modeSpecificInfo")]
        pub mode_specific_info: UEPositioningIPDLParametersModeSpecificInfo,
        #[rasn(identifier = "burstModeParameters")]
        pub burst_mode_parameters: Option<BurstModeParameters>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<UEPositioningIPDLParametersIEExtensions>,
    }
    impl UEPositioningIPDLParameters {
        pub fn new(
            mode_specific_info: UEPositioningIPDLParametersModeSpecificInfo,
            burst_mode_parameters: Option<BurstModeParameters>,
            i_e_extensions: Option<UEPositioningIPDLParametersIEExtensions>,
        ) -> Self {
            Self {
                mode_specific_info,
                burst_mode_parameters,
                i_e_extensions,
            }
        }
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousUEPositioningOTDOAAssistanceDataIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousUEPositioningOTDOAAssistanceDataIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct UEPositioningOTDOAAssistanceDataIEExtensions(
        pub SequenceOf<AnonymousUEPositioningOTDOAAssistanceDataIEExtensions>,
    );
    #[doc = " ************************************"]
    #[doc = ""]
    #[doc = " UE Positioning OTDOA Assistance Data"]
    #[doc = ""]
    #[doc = " ************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "UE-Positioning-OTDOA-AssistanceData")]
    #[non_exhaustive]
    pub struct UEPositioningOTDOAAssistanceData {
        #[rasn(identifier = "ue-positioning-OTDOA-ReferenceCellInfo")]
        pub ue_positioning_otdoa_reference_cell_info: Option<UEPositioningOTDOAReferenceCellInfo>,
        #[rasn(identifier = "ue-positioning-OTDOA-NeighbourCellList")]
        pub ue_positioning_otdoa_neighbour_cell_list: Option<UEPositioningOTDOANeighbourCellList>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<UEPositioningOTDOAAssistanceDataIEExtensions>,
    }
    impl UEPositioningOTDOAAssistanceData {
        pub fn new(
            ue_positioning_otdoa_reference_cell_info: Option<UEPositioningOTDOAReferenceCellInfo>,
            ue_positioning_otdoa_neighbour_cell_list: Option<UEPositioningOTDOANeighbourCellList>,
            i_e_extensions: Option<UEPositioningOTDOAAssistanceDataIEExtensions>,
        ) -> Self {
            Self {
                ue_positioning_otdoa_reference_cell_info,
                ue_positioning_otdoa_neighbour_cell_list,
                i_e_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UEPositioningOTDOANeighbourCellInfoModeSpecificInfoFdd {
        #[rasn(identifier = "primaryCPICH-Info")]
        pub primary_cpich_info: PrimaryScramblingCode,
    }
    impl UEPositioningOTDOANeighbourCellInfoModeSpecificInfoFdd {
        pub fn new(primary_cpich_info: PrimaryScramblingCode) -> Self {
            Self { primary_cpich_info }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UEPositioningOTDOANeighbourCellInfoModeSpecificInfoTdd {
        #[rasn(identifier = "cellParameterID")]
        pub cell_parameter_id: CellParameterID,
    }
    impl UEPositioningOTDOANeighbourCellInfoModeSpecificInfoTdd {
        pub fn new(cell_parameter_id: CellParameterID) -> Self {
            Self { cell_parameter_id }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    #[non_exhaustive]
    pub enum UEPositioningOTDOANeighbourCellInfoModeSpecificInfo {
        fdd(UEPositioningOTDOANeighbourCellInfoModeSpecificInfoFdd),
        tdd(UEPositioningOTDOANeighbourCellInfoModeSpecificInfoTdd),
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UEPositioningOTDOANeighbourCellInfoPositioningModeUeBased {
        #[rasn(value("-20000..=20000"), identifier = "relativeNorth")]
        pub relative_north: Option<i16>,
        #[rasn(value("-20000..=20000"), identifier = "relativeEast")]
        pub relative_east: Option<i16>,
        #[rasn(value("-4000..=4000"), identifier = "relativeAltitude")]
        pub relative_altitude: Option<i16>,
        #[rasn(identifier = "fineSFN-SFN")]
        pub fine_sfn_sfn: Option<FineSFNSFN>,
        #[rasn(value("0..=32766"), identifier = "roundTripTime")]
        pub round_trip_time: Option<u16>,
    }
    impl UEPositioningOTDOANeighbourCellInfoPositioningModeUeBased {
        pub fn new(
            relative_north: Option<i16>,
            relative_east: Option<i16>,
            relative_altitude: Option<i16>,
            fine_sfn_sfn: Option<FineSFNSFN>,
            round_trip_time: Option<u16>,
        ) -> Self {
            Self {
                relative_north,
                relative_east,
                relative_altitude,
                fine_sfn_sfn,
                round_trip_time,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UEPositioningOTDOANeighbourCellInfoPositioningModeUeAssisted {}
    impl UEPositioningOTDOANeighbourCellInfoPositioningModeUeAssisted {
        pub fn new() -> Self {
            Self {}
        }
    }
    impl std::default::Default for UEPositioningOTDOANeighbourCellInfoPositioningModeUeAssisted {
        fn default() -> Self {
            Self {}
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    #[non_exhaustive]
    pub enum UEPositioningOTDOANeighbourCellInfoPositioningMode {
        ueBased(UEPositioningOTDOANeighbourCellInfoPositioningModeUeBased),
        ueAssisted(UEPositioningOTDOANeighbourCellInfoPositioningModeUeAssisted),
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousUEPositioningOTDOANeighbourCellInfoIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousUEPositioningOTDOANeighbourCellInfoIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct UEPositioningOTDOANeighbourCellInfoIEExtensions(
        pub SequenceOf<AnonymousUEPositioningOTDOANeighbourCellInfoIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "UE-Positioning-OTDOA-NeighbourCellInfo")]
    #[non_exhaustive]
    pub struct UEPositioningOTDOANeighbourCellInfo {
        #[rasn(identifier = "modeSpecificInfo")]
        pub mode_specific_info: UEPositioningOTDOANeighbourCellInfoModeSpecificInfo,
        #[rasn(identifier = "frequencyInfo")]
        pub frequency_info: Option<FrequencyInfo>,
        #[rasn(identifier = "ue-positioning-IPDL-Paremeters")]
        pub ue_positioning_ipdl_paremeters: Option<UEPositioningIPDLParameters>,
        #[rasn(identifier = "sfn-SFN-RelTimeDifference")]
        pub sfn_sfn_rel_time_difference: SFNSFNRelTimeDifference1,
        #[rasn(identifier = "sfn-Offset-Validity")]
        pub sfn_offset_validity: Option<SFNOffsetValidity>,
        #[rasn(identifier = "sfn-SFN-Drift")]
        pub sfn_sfn_drift: Option<SFNSFNDrift>,
        #[rasn(identifier = "searchWindowSize")]
        pub search_window_size: OTDOASearchWindowSize,
        #[rasn(identifier = "positioningMode")]
        pub positioning_mode: UEPositioningOTDOANeighbourCellInfoPositioningMode,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<UEPositioningOTDOANeighbourCellInfoIEExtensions>,
    }
    impl UEPositioningOTDOANeighbourCellInfo {
        pub fn new(
            mode_specific_info: UEPositioningOTDOANeighbourCellInfoModeSpecificInfo,
            frequency_info: Option<FrequencyInfo>,
            ue_positioning_ipdl_paremeters: Option<UEPositioningIPDLParameters>,
            sfn_sfn_rel_time_difference: SFNSFNRelTimeDifference1,
            sfn_offset_validity: Option<SFNOffsetValidity>,
            sfn_sfn_drift: Option<SFNSFNDrift>,
            search_window_size: OTDOASearchWindowSize,
            positioning_mode: UEPositioningOTDOANeighbourCellInfoPositioningMode,
            i_e_extensions: Option<UEPositioningOTDOANeighbourCellInfoIEExtensions>,
        ) -> Self {
            Self {
                mode_specific_info,
                frequency_info,
                ue_positioning_ipdl_paremeters,
                sfn_sfn_rel_time_difference,
                sfn_offset_validity,
                sfn_sfn_drift,
                search_window_size,
                positioning_mode,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        delegate,
        size("1..=32"),
        identifier = "UE-Positioning-OTDOA-NeighbourCellList"
    )]
    pub struct UEPositioningOTDOANeighbourCellList(
        pub SequenceOf<UEPositioningOTDOANeighbourCellInfo>,
    );
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UEPositioningOTDOAReferenceCellInfoModeSpecificInfoFdd {
        #[rasn(identifier = "primaryCPICH-Info")]
        pub primary_cpich_info: PrimaryScramblingCode,
    }
    impl UEPositioningOTDOAReferenceCellInfoModeSpecificInfoFdd {
        pub fn new(primary_cpich_info: PrimaryScramblingCode) -> Self {
            Self { primary_cpich_info }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UEPositioningOTDOAReferenceCellInfoModeSpecificInfoTdd {
        #[rasn(identifier = "cellParameterID")]
        pub cell_parameter_id: CellParameterID,
    }
    impl UEPositioningOTDOAReferenceCellInfoModeSpecificInfoTdd {
        pub fn new(cell_parameter_id: CellParameterID) -> Self {
            Self { cell_parameter_id }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    #[non_exhaustive]
    pub enum UEPositioningOTDOAReferenceCellInfoModeSpecificInfo {
        fdd(UEPositioningOTDOAReferenceCellInfoModeSpecificInfoFdd),
        tdd(UEPositioningOTDOAReferenceCellInfoModeSpecificInfoTdd),
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UEPositioningOTDOAReferenceCellInfoPositioningModeUeBased {
        #[rasn(identifier = "cellPosition")]
        pub cell_position: Option<ReferenceCellPosition>,
        #[rasn(value("0..=32766"), identifier = "roundTripTime")]
        pub round_trip_time: Option<u16>,
    }
    impl UEPositioningOTDOAReferenceCellInfoPositioningModeUeBased {
        pub fn new(
            cell_position: Option<ReferenceCellPosition>,
            round_trip_time: Option<u16>,
        ) -> Self {
            Self {
                cell_position,
                round_trip_time,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UEPositioningOTDOAReferenceCellInfoPositioningModeUeAssisted {}
    impl UEPositioningOTDOAReferenceCellInfoPositioningModeUeAssisted {
        pub fn new() -> Self {
            Self {}
        }
    }
    impl std::default::Default for UEPositioningOTDOAReferenceCellInfoPositioningModeUeAssisted {
        fn default() -> Self {
            Self {}
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    #[non_exhaustive]
    pub enum UEPositioningOTDOAReferenceCellInfoPositioningMode {
        ueBased(UEPositioningOTDOAReferenceCellInfoPositioningModeUeBased),
        ueAssisted(UEPositioningOTDOAReferenceCellInfoPositioningModeUeAssisted),
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousUEPositioningOTDOAReferenceCellInfoIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousUEPositioningOTDOAReferenceCellInfoIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct UEPositioningOTDOAReferenceCellInfoIEExtensions(
        pub SequenceOf<AnonymousUEPositioningOTDOAReferenceCellInfoIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "UE-Positioning-OTDOA-ReferenceCellInfo")]
    #[non_exhaustive]
    pub struct UEPositioningOTDOAReferenceCellInfo {
        pub sfn: Option<SFN>,
        #[rasn(identifier = "modeSpecificInfo")]
        pub mode_specific_info: UEPositioningOTDOAReferenceCellInfoModeSpecificInfo,
        #[rasn(identifier = "frequencyInfo")]
        pub frequency_info: Option<FrequencyInfo>,
        #[rasn(identifier = "positioningMode")]
        pub positioning_mode: UEPositioningOTDOAReferenceCellInfoPositioningMode,
        #[rasn(identifier = "ue-positioning-IPDL-Paremeters")]
        pub ue_positioning_ipdl_paremeters: Option<UEPositioningIPDLParameters>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<UEPositioningOTDOAReferenceCellInfoIEExtensions>,
    }
    impl UEPositioningOTDOAReferenceCellInfo {
        pub fn new(
            sfn: Option<SFN>,
            mode_specific_info: UEPositioningOTDOAReferenceCellInfoModeSpecificInfo,
            frequency_info: Option<FrequencyInfo>,
            positioning_mode: UEPositioningOTDOAReferenceCellInfoPositioningMode,
            ue_positioning_ipdl_paremeters: Option<UEPositioningIPDLParameters>,
            i_e_extensions: Option<UEPositioningOTDOAReferenceCellInfoIEExtensions>,
        ) -> Self {
            Self {
                sfn,
                mode_specific_info,
                frequency_info,
                positioning_mode,
                ue_positioning_ipdl_paremeters,
                i_e_extensions,
            }
        }
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousUEPositioningCapabilityIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousUEPositioningCapabilityIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct UEPositioningCapabilityIEExtensions(
        pub SequenceOf<AnonymousUEPositioningCapabilityIEExtensions>,
    );
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " UE Positioning Capability"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "UE-PositioningCapability")]
    #[non_exhaustive]
    pub struct UEPositioningCapability {
        #[rasn(identifier = "standAloneLocationMethodsSupported")]
        pub stand_alone_location_methods_supported: bool,
        #[rasn(identifier = "ueBasedOTDOASupported")]
        pub ue_based_otdoasupported: bool,
        #[rasn(identifier = "networkAssistedGPSSupport")]
        pub network_assisted_gpssupport: NetworkAssistedGPSSuport,
        #[rasn(identifier = "supportGPSTimingOfCellFrame")]
        pub support_gpstiming_of_cell_frame: bool,
        #[rasn(identifier = "supportForIPDL")]
        pub support_for_ipdl: bool,
        #[rasn(identifier = "supportForRxTxTimeDiff")]
        pub support_for_rx_tx_time_diff: bool,
        #[rasn(identifier = "supportForUEAGPSinCellPCH")]
        pub support_for_ueagpsin_cell_pch: bool,
        #[rasn(identifier = "supportForSFNSFNTimeDiff")]
        pub support_for_sfnsfntime_diff: bool,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<UEPositioningCapabilityIEExtensions>,
    }
    impl UEPositioningCapability {
        pub fn new(
            stand_alone_location_methods_supported: bool,
            ue_based_otdoasupported: bool,
            network_assisted_gpssupport: NetworkAssistedGPSSuport,
            support_gpstiming_of_cell_frame: bool,
            support_for_ipdl: bool,
            support_for_rx_tx_time_diff: bool,
            support_for_ueagpsin_cell_pch: bool,
            support_for_sfnsfntime_diff: bool,
            i_e_extensions: Option<UEPositioningCapabilityIEExtensions>,
        ) -> Self {
            Self {
                stand_alone_location_methods_supported,
                ue_based_otdoasupported,
                network_assisted_gpssupport,
                support_gpstiming_of_cell_frame,
                support_for_ipdl,
                support_for_rx_tx_time_diff,
                support_for_ueagpsin_cell_pch,
                support_for_sfnsfntime_diff,
                i_e_extensions,
            }
        }
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousUEPositioningMeasQualityIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousUEPositioningMeasQualityIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct UEPositioningMeasQualityIEExtensions(
        pub SequenceOf<AnonymousUEPositioningMeasQualityIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "UE-PositioningMeasQuality")]
    #[non_exhaustive]
    pub struct UEPositioningMeasQuality {
        #[rasn(size("2"), identifier = "stdResolution")]
        pub std_resolution: BitString,
        #[rasn(size("3"), identifier = "numberOfMeasurements")]
        pub number_of_measurements: BitString,
        #[rasn(size("5"), identifier = "stdOfMeasurements")]
        pub std_of_measurements: BitString,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<UEPositioningMeasQualityIEExtensions>,
    }
    impl UEPositioningMeasQuality {
        pub fn new(
            std_resolution: BitString,
            number_of_measurements: BitString,
            std_of_measurements: BitString,
            i_e_extensions: Option<UEPositioningMeasQualityIEExtensions>,
        ) -> Self {
            Self {
                std_resolution,
                number_of_measurements,
                std_of_measurements,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        delegate,
        identifier = "UE-RxTxTimeDifferenceType1",
        value("768..=1280")
    )]
    pub struct UERxTxTimeDifferenceType1(pub u16);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "UE-RxTxTimeDifferenceType2", value("0..=8191"))]
    pub struct UERxTxTimeDifferenceType2(pub u16);
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousUESFNSFNTimeDifferenceType2InfoIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousUESFNSFNTimeDifferenceType2InfoIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct UESFNSFNTimeDifferenceType2InfoIEExtensions(
        pub SequenceOf<AnonymousUESFNSFNTimeDifferenceType2InfoIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "UE-SFNSFNTimeDifferenceType2Info")]
    #[non_exhaustive]
    pub struct UESFNSFNTimeDifferenceType2Info {
        #[rasn(value("0..=40961"), identifier = "ue-SFNSFNTimeDifferenceType2")]
        pub ue_sfnsfntime_difference_type2: u16,
        #[rasn(identifier = "ue-PositioningMeasQuality")]
        pub ue_positioning_meas_quality: UEPositioningMeasQuality,
        #[rasn(value("0..=65535"), identifier = "measurementDelay")]
        pub measurement_delay: u16,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<UESFNSFNTimeDifferenceType2InfoIEExtensions>,
    }
    impl UESFNSFNTimeDifferenceType2Info {
        pub fn new(
            ue_sfnsfntime_difference_type2: u16,
            ue_positioning_meas_quality: UEPositioningMeasQuality,
            measurement_delay: u16,
            i_e_extensions: Option<UESFNSFNTimeDifferenceType2InfoIEExtensions>,
        ) -> Self {
            Self {
                ue_sfnsfntime_difference_type2,
                ue_positioning_meas_quality,
                measurement_delay,
                i_e_extensions,
            }
        }
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousULDPCHInfoFddIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousULDPCHInfoFddIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct ULDPCHInfoFddIEExtensions(pub SequenceOf<AnonymousULDPCHInfoFddIEExtensions>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct ULDPCHInfoFdd {
        #[rasn(identifier = "scramblingCodeType")]
        pub scrambling_code_type: ScramblingCodeType,
        #[rasn(identifier = "scramblingCode")]
        pub scrambling_code: ULScramblingCode,
        #[rasn(identifier = "tfci-Existence")]
        pub tfci_existence: bool,
        #[rasn(identifier = "numberOfFBI-Bits")]
        pub number_of_fbi_bits: NumberOfFBIBits,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ULDPCHInfoFddIEExtensions>,
    }
    impl ULDPCHInfoFdd {
        pub fn new(
            scrambling_code_type: ScramblingCodeType,
            scrambling_code: ULScramblingCode,
            tfci_existence: bool,
            number_of_fbi_bits: NumberOfFBIBits,
            i_e_extensions: Option<ULDPCHInfoFddIEExtensions>,
        ) -> Self {
            Self {
                scrambling_code_type,
                scrambling_code,
                tfci_existence,
                number_of_fbi_bits,
                i_e_extensions,
            }
        }
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousULDPCHInfoTddIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousULDPCHInfoTddIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct ULDPCHInfoTddIEExtensions(pub SequenceOf<AnonymousULDPCHInfoTddIEExtensions>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct ULDPCHInfoTdd {
        #[rasn(identifier = "cellParameterID")]
        pub cell_parameter_id: CellParameterID,
        #[rasn(identifier = "tFCI-Coding")]
        pub t_fci_coding: TFCICoding,
        #[rasn(identifier = "punctureLimit")]
        pub puncture_limit: PuncturingLimit,
        #[rasn(identifier = "repetitionPeriod")]
        pub repetition_period: RepetitionPeriod,
        #[rasn(identifier = "repetitionLength")]
        pub repetition_length: RepetitionLength,
        #[rasn(identifier = "tdd-DPCHOffset")]
        pub tdd_dpchoffset: TDDDPCHOffset,
        #[rasn(identifier = "uL-Timeslot-Information")]
        pub u_l_timeslot_information: ULTimeslotInformation,
        #[rasn(identifier = "frameOffset")]
        pub frame_offset: FrameOffset,
        #[rasn(identifier = "specialBurstScheduling")]
        pub special_burst_scheduling: SpecialBurstScheduling,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ULDPCHInfoTddIEExtensions>,
    }
    impl ULDPCHInfoTdd {
        pub fn new(
            cell_parameter_id: CellParameterID,
            t_fci_coding: TFCICoding,
            puncture_limit: PuncturingLimit,
            repetition_period: RepetitionPeriod,
            repetition_length: RepetitionLength,
            tdd_dpchoffset: TDDDPCHOffset,
            u_l_timeslot_information: ULTimeslotInformation,
            frame_offset: FrameOffset,
            special_burst_scheduling: SpecialBurstScheduling,
            i_e_extensions: Option<ULDPCHInfoTddIEExtensions>,
        ) -> Self {
            Self {
                cell_parameter_id,
                t_fci_coding,
                puncture_limit,
                repetition_period,
                repetition_length,
                tdd_dpchoffset,
                u_l_timeslot_information,
                frame_offset,
                special_burst_scheduling,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags, identifier = "UL-DPCHInfo")]
    #[non_exhaustive]
    pub enum ULDPCHInfo {
        fdd(ULDPCHInfoFdd),
        tdd(ULDPCHInfoTdd),
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousULInformationFDDIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousULInformationFDDIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct ULInformationFDDIEExtensions(pub SequenceOf<AnonymousULInformationFDDIEExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "UL-InformationFDD")]
    #[non_exhaustive]
    pub struct ULInformationFDD {
        #[rasn(identifier = "transmissionGapPatternSequenceInfo")]
        pub transmission_gap_pattern_sequence_info: TransmissionGapPatternSequenceInformation,
        #[rasn(identifier = "activePatternSequenceInfo")]
        pub active_pattern_sequence_info: ActivePatternSequenceInformation,
        #[rasn(identifier = "cFN")]
        pub c_fn: CFN,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ULInformationFDDIEExtensions>,
    }
    impl ULInformationFDD {
        pub fn new(
            transmission_gap_pattern_sequence_info: TransmissionGapPatternSequenceInformation,
            active_pattern_sequence_info: ActivePatternSequenceInformation,
            c_fn: CFN,
            i_e_extensions: Option<ULInformationFDDIEExtensions>,
        ) -> Self {
            Self {
                transmission_gap_pattern_sequence_info,
                active_pattern_sequence_info,
                c_fn,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "UL-ScramblingCode", value("0..=16777215"))]
    pub struct ULScramblingCode(pub u32);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=15"), identifier = "UL-Timeslot-Information")]
    pub struct ULTimeslotInformation(pub SequenceOf<ULTimeslotInformationItem>);
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousULTimeslotInformationItemIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousULTimeslotInformationItemIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct ULTimeslotInformationItemIEExtensions(
        pub SequenceOf<AnonymousULTimeslotInformationItemIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "UL-Timeslot-InformationItem")]
    #[non_exhaustive]
    pub struct ULTimeslotInformationItem {
        #[rasn(identifier = "timeSlot")]
        pub time_slot: TimeSlot,
        #[rasn(identifier = "midambleShiftAndBurstType")]
        pub midamble_shift_and_burst_type: MidambleShiftAndBurstType,
        #[rasn(identifier = "tFCI-Presence")]
        pub t_fci_presence: bool,
        #[rasn(identifier = "uL-Code-InformationList")]
        pub u_l_code_information_list: TDDULCodeInformation,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ULTimeslotInformationItemIEExtensions>,
    }
    impl ULTimeslotInformationItem {
        pub fn new(
            time_slot: TimeSlot,
            midamble_shift_and_burst_type: MidambleShiftAndBurstType,
            t_fci_presence: bool,
            u_l_code_information_list: TDDULCodeInformation,
            i_e_extensions: Option<ULTimeslotInformationItemIEExtensions>,
        ) -> Self {
            Self {
                time_slot,
                midamble_shift_and_burst_type,
                t_fci_presence,
                u_l_code_information_list,
                i_e_extensions,
            }
        }
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousULTrCHInfoIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousULTrCHInfoIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct ULTrCHInfoIEExtensions(pub SequenceOf<AnonymousULTrCHInfoIEExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "UL-TrCHInfo")]
    #[non_exhaustive]
    pub struct ULTrCHInfo {
        #[rasn(identifier = "uL-TrCHtype")]
        pub u_l_tr_chtype: ULTrCHType,
        pub tfs: TransportFormatSet,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<ULTrCHInfoIEExtensions>,
    }
    impl ULTrCHInfo {
        pub fn new(
            u_l_tr_chtype: ULTrCHType,
            tfs: TransportFormatSet,
            i_e_extensions: Option<ULTrCHInfoIEExtensions>,
        ) -> Self {
            Self {
                u_l_tr_chtype,
                tfs,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "UL-TrCHType")]
    #[non_exhaustive]
    pub enum ULTrCHType {
        dch = 0,
        usch = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "USCH-SchedulingOffset", value("0..=255"))]
    pub struct USCHSchedulingOffset(pub u8);
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousUTCmodelSet1IeExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousUTCmodelSet1IeExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct UTCmodelSet1IeExtensions(pub SequenceOf<AnonymousUTCmodelSet1IeExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UTCmodelSet1 {
        #[rasn(size("16"), identifier = "utcA0")]
        pub utc_a0: BitString,
        #[rasn(size("13"), identifier = "utcA1")]
        pub utc_a1: BitString,
        #[rasn(size("7"), identifier = "utcA2")]
        pub utc_a2: BitString,
        #[rasn(size("8"), identifier = "utcDeltaTls")]
        pub utc_delta_tls: BitString,
        #[rasn(size("16"), identifier = "utcTot")]
        pub utc_tot: BitString,
        #[rasn(size("13"), identifier = "utcWNot")]
        pub utc_wnot: BitString,
        #[rasn(size("8"), identifier = "utcWNlsf")]
        pub utc_wnlsf: BitString,
        #[rasn(size("4"), identifier = "utcDN")]
        pub utc_dn: BitString,
        #[rasn(size("8"), identifier = "utcDeltaTlsf")]
        pub utc_delta_tlsf: BitString,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<UTCmodelSet1IeExtensions>,
    }
    impl UTCmodelSet1 {
        pub fn new(
            utc_a0: BitString,
            utc_a1: BitString,
            utc_a2: BitString,
            utc_delta_tls: BitString,
            utc_tot: BitString,
            utc_wnot: BitString,
            utc_wnlsf: BitString,
            utc_dn: BitString,
            utc_delta_tlsf: BitString,
            ie_extensions: Option<UTCmodelSet1IeExtensions>,
        ) -> Self {
            Self {
                utc_a0,
                utc_a1,
                utc_a2,
                utc_delta_tls,
                utc_tot,
                utc_wnot,
                utc_wnlsf,
                utc_dn,
                utc_delta_tlsf,
                ie_extensions,
            }
        }
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousUTCmodelSet2IeExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousUTCmodelSet2IeExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct UTCmodelSet2IeExtensions(pub SequenceOf<AnonymousUTCmodelSet2IeExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UTCmodelSet2 {
        #[rasn(size("11"), identifier = "nA")]
        pub n_a: BitString,
        #[rasn(size("32"), identifier = "tauC")]
        pub tau_c: BitString,
        #[rasn(identifier = "deltaUT1")]
        pub delta_ut1: Option<DeltaUT1>,
        #[rasn(size("2"))]
        pub kp: Option<BitString>,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<UTCmodelSet2IeExtensions>,
    }
    impl UTCmodelSet2 {
        pub fn new(
            n_a: BitString,
            tau_c: BitString,
            delta_ut1: Option<DeltaUT1>,
            kp: Option<BitString>,
            ie_extensions: Option<UTCmodelSet2IeExtensions>,
        ) -> Self {
            Self {
                n_a,
                tau_c,
                delta_ut1,
                kp,
                ie_extensions,
            }
        }
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousUTCmodelSet3IeExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousUTCmodelSet3IeExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct UTCmodelSet3IeExtensions(pub SequenceOf<AnonymousUTCmodelSet3IeExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UTCmodelSet3 {
        #[rasn(size("24"), identifier = "utcA1wnt")]
        pub utc_a1wnt: BitString,
        #[rasn(size("32"), identifier = "utcA0wnt")]
        pub utc_a0wnt: BitString,
        #[rasn(size("8"), identifier = "utcTot")]
        pub utc_tot: BitString,
        #[rasn(size("8"), identifier = "utcWNt")]
        pub utc_wnt: BitString,
        #[rasn(size("8"), identifier = "utcDeltaTls")]
        pub utc_delta_tls: BitString,
        #[rasn(size("8"), identifier = "utcWNlsf")]
        pub utc_wnlsf: BitString,
        #[rasn(size("8"), identifier = "utcDN")]
        pub utc_dn: BitString,
        #[rasn(size("8"), identifier = "utcDeltaTlsf")]
        pub utc_delta_tlsf: BitString,
        #[rasn(size("3"), identifier = "utcStandardID")]
        pub utc_standard_id: BitString,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<UTCmodelSet3IeExtensions>,
    }
    impl UTCmodelSet3 {
        pub fn new(
            utc_a1wnt: BitString,
            utc_a0wnt: BitString,
            utc_tot: BitString,
            utc_wnt: BitString,
            utc_delta_tls: BitString,
            utc_wnlsf: BitString,
            utc_dn: BitString,
            utc_delta_tlsf: BitString,
            utc_standard_id: BitString,
            ie_extensions: Option<UTCmodelSet3IeExtensions>,
        ) -> Self {
            Self {
                utc_a1wnt,
                utc_a0wnt,
                utc_tot,
                utc_wnt,
                utc_delta_tls,
                utc_wnlsf,
                utc_dn,
                utc_delta_tlsf,
                utc_standard_id,
                ie_extensions,
            }
        }
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousUTCmodelSet4IeExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousUTCmodelSet4IeExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct UTCmodelSet4IeExtensions(pub SequenceOf<AnonymousUTCmodelSet4IeExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UTCmodelSet4 {
        #[rasn(size("32"), identifier = "utca0-BDS")]
        pub utca0_bds: BitString,
        #[rasn(size("24"), identifier = "utca1-BDS")]
        pub utca1_bds: BitString,
        #[rasn(size("8"), identifier = "utcDeltatLS-BDS")]
        pub utc_deltat_ls_bds: BitString,
        #[rasn(size("8"), identifier = "utcWNt")]
        pub utc_wnt: BitString,
        #[rasn(size("8"), identifier = "utcDeltaTls")]
        pub utc_delta_tls: BitString,
        #[rasn(size("8"), identifier = "utcWNlsf-BDS")]
        pub utc_wnlsf_bds: BitString,
        #[rasn(size("8"), identifier = "utcDN-BDS")]
        pub utc_dn_bds: BitString,
        #[rasn(size("8"), identifier = "utcDeltaTlsf-BDS")]
        pub utc_delta_tlsf_bds: BitString,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<UTCmodelSet4IeExtensions>,
    }
    impl UTCmodelSet4 {
        pub fn new(
            utca0_bds: BitString,
            utca1_bds: BitString,
            utc_deltat_ls_bds: BitString,
            utc_wnt: BitString,
            utc_delta_tls: BitString,
            utc_wnlsf_bds: BitString,
            utc_dn_bds: BitString,
            utc_delta_tlsf_bds: BitString,
            ie_extensions: Option<UTCmodelSet4IeExtensions>,
        ) -> Self {
            Self {
                utca0_bds,
                utca1_bds,
                utc_deltat_ls_bds,
                utc_wnt,
                utc_delta_tls,
                utc_wnlsf_bds,
                utc_dn_bds,
                utc_delta_tlsf_bds,
                ie_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "UTDOA-BitCount", value("0..=5000"))]
    pub struct UTDOABitCount(pub u16);
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousUTDOACELLDCHIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousUTDOACELLDCHIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct UTDOACELLDCHIEExtensions(pub SequenceOf<AnonymousUTDOACELLDCHIEExtensions>);
    #[doc = " ***********************************"]
    #[doc = ""]
    #[doc = " UTDOA Cell DCH Information"]
    #[doc = ""]
    #[doc = " ***********************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "UTDOA-CELLDCH")]
    #[non_exhaustive]
    pub struct UTDOACELLDCH {
        #[rasn(identifier = "uL-DPCHInfo")]
        pub u_l_dpchinfo: ULDPCHInfo,
        #[rasn(identifier = "compressedModeAssistanceData")]
        pub compressed_mode_assistance_data: Option<CompressedModeAssistanceData>,
        #[rasn(identifier = "dCH-Information")]
        pub d_ch_information: Option<DCHInformation>,
        #[rasn(identifier = "e-DPCH-Information")]
        pub e_dpch_information: Option<EDPCHInformation>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<UTDOACELLDCHIEExtensions>,
    }
    impl UTDOACELLDCH {
        pub fn new(
            u_l_dpchinfo: ULDPCHInfo,
            compressed_mode_assistance_data: Option<CompressedModeAssistanceData>,
            d_ch_information: Option<DCHInformation>,
            e_dpch_information: Option<EDPCHInformation>,
            i_e_extensions: Option<UTDOACELLDCHIEExtensions>,
        ) -> Self {
            Self {
                u_l_dpchinfo,
                compressed_mode_assistance_data,
                d_ch_information,
                e_dpch_information,
                i_e_extensions,
            }
        }
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousUTDOACELLFACHIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousUTDOACELLFACHIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct UTDOACELLFACHIEExtensions(pub SequenceOf<AnonymousUTDOACELLFACHIEExtensions>);
    #[doc = " Number of frames between special burst transmission during DTX"]
    #[doc = " **********************************"]
    #[doc = ""]
    #[doc = " UTDOA Cell Fach Information"]
    #[doc = ""]
    #[doc = " **********************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "UTDOA-CELLFACH")]
    #[non_exhaustive]
    pub struct UTDOACELLFACH {
        #[rasn(identifier = "pRACHparameters")]
        pub p_rachparameters: PRACHparameters,
        #[rasn(identifier = "cRNTI")]
        pub c_rnti: CRNTI,
        #[rasn(identifier = "uschParameters")]
        pub usch_parameters: Option<UschParameters>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<UTDOACELLFACHIEExtensions>,
    }
    impl UTDOACELLFACH {
        pub fn new(
            p_rachparameters: PRACHparameters,
            c_rnti: CRNTI,
            usch_parameters: Option<UschParameters>,
            i_e_extensions: Option<UTDOACELLFACHIEExtensions>,
        ) -> Self {
            Self {
                p_rachparameters,
                c_rnti,
                usch_parameters,
                i_e_extensions,
            }
        }
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousUTDOAGroupIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousUTDOAGroupIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct UTDOAGroupIEExtensions(pub SequenceOf<AnonymousUTDOAGroupIEExtensions>);
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " UTDOA Group"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "UTDOA-Group")]
    #[non_exhaustive]
    pub struct UTDOAGroup {
        #[rasn(identifier = "uC-ID")]
        pub u_c_id: UCID,
        #[rasn(identifier = "frequencyInfo")]
        pub frequency_info: FrequencyInfo,
        #[rasn(identifier = "uTDOA-ChannelSettings")]
        pub u_tdoa_channel_settings: UTDOARRCState,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<UTDOAGroupIEExtensions>,
    }
    impl UTDOAGroup {
        pub fn new(
            u_c_id: UCID,
            frequency_info: FrequencyInfo,
            u_tdoa_channel_settings: UTDOARRCState,
            i_e_extensions: Option<UTDOAGroupIEExtensions>,
        ) -> Self {
            Self {
                u_c_id,
                frequency_info,
                u_tdoa_channel_settings,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags, identifier = "UTDOA-RRCState")]
    #[non_exhaustive]
    pub enum UTDOARRCState {
        #[rasn(identifier = "uTDOA-CELLDCH")]
        uTDOA_CELLDCH(UTDOACELLDCH),
        #[rasn(identifier = "uTDOA-CELLFACH")]
        uTDOA_CELLFACH(UTDOACELLFACH),
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, identifier = "UTDOA-TimeInterval", value("0..=3000"))]
    pub struct UTDOATimeInterval(pub u16);
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousUTDOAPositioningIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousUTDOAPositioningIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct UTDOAPositioningIEExtensions(pub SequenceOf<AnonymousUTDOAPositioningIEExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UTDOAPositioning {
        #[rasn(identifier = "utdoa-BitCount")]
        pub utdoa_bit_count: UTDOABitCount,
        #[rasn(identifier = "utdoa-timeInterval")]
        pub utdoa_time_interval: UTDOATimeInterval,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<UTDOAPositioningIEExtensions>,
    }
    impl UTDOAPositioning {
        pub fn new(
            utdoa_bit_count: UTDOABitCount,
            utdoa_time_interval: UTDOATimeInterval,
            i_e_extensions: Option<UTDOAPositioningIEExtensions>,
        ) -> Self {
            Self {
                utdoa_bit_count,
                utdoa_time_interval,
                i_e_extensions,
            }
        }
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousUTRANGANSSReferenceTimeDLIeExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousUTRANGANSSReferenceTimeDLIeExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct UTRANGANSSReferenceTimeDLIeExtensions(
        pub SequenceOf<AnonymousUTRANGANSSReferenceTimeDLIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "UTRAN-GANSSReferenceTimeDL")]
    #[non_exhaustive]
    pub struct UTRANGANSSReferenceTimeDL {
        #[rasn(value("0..=3999999"), identifier = "utran-GANSSTimingOfCellFrames")]
        pub utran_gansstiming_of_cell_frames: u32,
        #[rasn(identifier = "uC-ID")]
        pub u_c_id: Option<UCID>,
        #[rasn(value("0..=4095"), identifier = "referenceSfn")]
        pub reference_sfn: u16,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<UTRANGANSSReferenceTimeDLIeExtensions>,
    }
    impl UTRANGANSSReferenceTimeDL {
        pub fn new(
            utran_gansstiming_of_cell_frames: u32,
            u_c_id: Option<UCID>,
            reference_sfn: u16,
            ie_extensions: Option<UTRANGANSSReferenceTimeDLIeExtensions>,
        ) -> Self {
            Self {
                utran_gansstiming_of_cell_frames,
                u_c_id,
                reference_sfn,
                ie_extensions,
            }
        }
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousUTRANGANSSReferenceTimeResultIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousUTRANGANSSReferenceTimeResultIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct UTRANGANSSReferenceTimeResultIEExtensions(
        pub SequenceOf<AnonymousUTRANGANSSReferenceTimeResultIEExtensions>,
    );
    #[doc = "******************************************"]
    #[doc = ""]
    #[doc = " UTRAN-GANSS Reference Time Result"]
    #[doc = ""]
    #[doc = "******************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "UTRAN-GANSSReferenceTimeResult")]
    #[non_exhaustive]
    pub struct UTRANGANSSReferenceTimeResult {
        #[rasn(
            value("0..=345599999999", extensible),
            identifier = "ue-GANSSTimingOfCell"
        )]
        pub ue_gansstiming_of_cell: Integer,
        #[rasn(identifier = "ganss-Time-ID")]
        pub ganss_time_id: Option<GANSSID>,
        #[rasn(value("0..=127"), identifier = "ganssTodUncertainty")]
        pub ganss_tod_uncertainty: Option<u8>,
        #[rasn(identifier = "uC-ID")]
        pub u_c_id: UCID,
        #[rasn(value("0..=4095"))]
        pub sfn: u16,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<UTRANGANSSReferenceTimeResultIEExtensions>,
    }
    impl UTRANGANSSReferenceTimeResult {
        pub fn new(
            ue_gansstiming_of_cell: Integer,
            ganss_time_id: Option<GANSSID>,
            ganss_tod_uncertainty: Option<u8>,
            u_c_id: UCID,
            sfn: u16,
            i_e_extensions: Option<UTRANGANSSReferenceTimeResultIEExtensions>,
        ) -> Self {
            Self {
                ue_gansstiming_of_cell,
                ganss_time_id,
                ganss_tod_uncertainty,
                u_c_id,
                sfn,
                i_e_extensions,
            }
        }
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousUTRANGANSSReferenceTimeULIeExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousUTRANGANSSReferenceTimeULIeExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct UTRANGANSSReferenceTimeULIeExtensions(
        pub SequenceOf<AnonymousUTRANGANSSReferenceTimeULIeExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "UTRAN-GANSSReferenceTimeUL")]
    #[non_exhaustive]
    pub struct UTRANGANSSReferenceTimeUL {
        #[rasn(value("0..=345599999999"), identifier = "ue-GANSSTimingOfCellFrames")]
        pub ue_gansstiming_of_cell_frames: u64,
        #[rasn(identifier = "gANSS-TimeId")]
        pub g_anss_time_id: Option<GANSSID>,
        #[rasn(value("0..=127"), identifier = "gANSS-TimeUncertainty")]
        pub g_anss_time_uncertainty: Option<u8>,
        #[rasn(identifier = "uC-ID")]
        pub u_c_id: UCID,
        #[rasn(value("0..=4095"), identifier = "referenceSfn")]
        pub reference_sfn: u16,
        #[rasn(identifier = "ie-Extensions")]
        pub ie_extensions: Option<UTRANGANSSReferenceTimeULIeExtensions>,
    }
    impl UTRANGANSSReferenceTimeUL {
        pub fn new(
            ue_gansstiming_of_cell_frames: u64,
            g_anss_time_id: Option<GANSSID>,
            g_anss_time_uncertainty: Option<u8>,
            u_c_id: UCID,
            reference_sfn: u16,
            ie_extensions: Option<UTRANGANSSReferenceTimeULIeExtensions>,
        ) -> Self {
            Self {
                ue_gansstiming_of_cell_frames,
                g_anss_time_id,
                g_anss_time_uncertainty,
                u_c_id,
                reference_sfn,
                ie_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "UTRAN-GPS-DriftRate")]
    #[non_exhaustive]
    pub enum UTRANGPSDriftRate {
        #[rasn(identifier = "utran-GPSDrift0")]
        utran_GPSDrift0 = 0,
        #[rasn(identifier = "utran-GPSDrift1")]
        utran_GPSDrift1 = 1,
        #[rasn(identifier = "utran-GPSDrift2")]
        utran_GPSDrift2 = 2,
        #[rasn(identifier = "utran-GPSDrift5")]
        utran_GPSDrift5 = 3,
        #[rasn(identifier = "utran-GPSDrift10")]
        utran_GPSDrift10 = 4,
        #[rasn(identifier = "utran-GPSDrift15")]
        utran_GPSDrift15 = 5,
        #[rasn(identifier = "utran-GPSDrift25")]
        utran_GPSDrift25 = 6,
        #[rasn(identifier = "utran-GPSDrift50")]
        utran_GPSDrift50 = 7,
        #[rasn(identifier = "utran-GPSDrift-1")]
        utran_GPSDrift_1 = 8,
        #[rasn(identifier = "utran-GPSDrift-2")]
        utran_GPSDrift_2 = 9,
        #[rasn(identifier = "utran-GPSDrift-5")]
        utran_GPSDrift_5 = 10,
        #[rasn(identifier = "utran-GPSDrift-10")]
        utran_GPSDrift_10 = 11,
        #[rasn(identifier = "utran-GPSDrift-15")]
        utran_GPSDrift_15 = 12,
        #[rasn(identifier = "utran-GPSDrift-25")]
        utran_GPSDrift_25 = 13,
        #[rasn(identifier = "utran-GPSDrift-50")]
        utran_GPSDrift_50 = 14,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousUTRANGPSReferenceTimeIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousUTRANGPSReferenceTimeIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct UTRANGPSReferenceTimeIEExtensions(
        pub SequenceOf<AnonymousUTRANGPSReferenceTimeIEExtensions>,
    );
    #[doc = "******************************************"]
    #[doc = ""]
    #[doc = " UTRAN-GPS Reference Time"]
    #[doc = ""]
    #[doc = "******************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "UTRAN-GPSReferenceTime")]
    #[non_exhaustive]
    pub struct UTRANGPSReferenceTime {
        #[rasn(
            value("0..=2322431999999", extensible),
            identifier = "utran-GPSTimingOfCell"
        )]
        pub utran_gpstiming_of_cell: Integer,
        #[rasn(identifier = "uC-ID")]
        pub u_c_id: Option<UCID>,
        #[rasn(value("0..=4095"))]
        pub sfn: u16,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<UTRANGPSReferenceTimeIEExtensions>,
    }
    impl UTRANGPSReferenceTime {
        pub fn new(
            utran_gpstiming_of_cell: Integer,
            u_c_id: Option<UCID>,
            sfn: u16,
            i_e_extensions: Option<UTRANGPSReferenceTimeIEExtensions>,
        ) -> Self {
            Self {
                utran_gpstiming_of_cell,
                u_c_id,
                sfn,
                i_e_extensions,
            }
        }
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousUTRANGPSReferenceTimeResultIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousUTRANGPSReferenceTimeResultIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct UTRANGPSReferenceTimeResultIEExtensions(
        pub SequenceOf<AnonymousUTRANGPSReferenceTimeResultIEExtensions>,
    );
    #[doc = "******************************************"]
    #[doc = ""]
    #[doc = " UTRAN-GPS Reference Time Result"]
    #[doc = ""]
    #[doc = "******************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "UTRAN-GPSReferenceTimeResult")]
    #[non_exhaustive]
    pub struct UTRANGPSReferenceTimeResult {
        #[rasn(
            value("0..=37158911999999", extensible),
            identifier = "ue-GPSTimingOfCell"
        )]
        pub ue_gpstiming_of_cell: Integer,
        #[rasn(identifier = "uC-ID")]
        pub u_c_id: UCID,
        #[rasn(value("0..=4095"))]
        pub sfn: u16,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<UTRANGPSReferenceTimeResultIEExtensions>,
    }
    impl UTRANGPSReferenceTimeResult {
        pub fn new(
            ue_gpstiming_of_cell: Integer,
            u_c_id: UCID,
            sfn: u16,
            i_e_extensions: Option<UTRANGPSReferenceTimeResultIEExtensions>,
        ) -> Self {
            Self {
                ue_gpstiming_of_cell,
                u_c_id,
                sfn,
                i_e_extensions,
            }
        }
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousUTRANAccessPointPositionAltitudeIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousUTRANAccessPointPositionAltitudeIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct UTRANAccessPointPositionAltitudeIEExtensions(
        pub SequenceOf<AnonymousUTRANAccessPointPositionAltitudeIEExtensions>,
    );
    #[doc = " Actual value RoundTripTime = IE value * 0.0625 + 876"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UTRANAccessPointPositionAltitude {
        #[rasn(identifier = "geographicalCoordinates")]
        pub geographical_coordinates: GeographicalCoordinates,
        #[rasn(identifier = "ga-AltitudeAndDirection")]
        pub ga_altitude_and_direction: Option<GAAltitudeAndDirection>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<UTRANAccessPointPositionAltitudeIEExtensions>,
    }
    impl UTRANAccessPointPositionAltitude {
        pub fn new(
            geographical_coordinates: GeographicalCoordinates,
            ga_altitude_and_direction: Option<GAAltitudeAndDirection>,
            i_e_extensions: Option<UTRANAccessPointPositionAltitudeIEExtensions>,
        ) -> Self {
            Self {
                geographical_coordinates,
                ga_altitude_and_direction,
                i_e_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated, identifier = "Uplink-Compressed-Mode-Method")]
    #[non_exhaustive]
    pub enum UplinkCompressedModeMethod {
        sFdiv2 = 0,
        #[rasn(identifier = "higher-layer-scheduling")]
        higher_layer_scheduling = 1,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousUschParametersIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousUschParametersIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct UschParametersIEExtensions(pub SequenceOf<AnonymousUschParametersIEExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UschParameters {
        #[rasn(identifier = "cellParameterID")]
        pub cell_parameter_id: CellParameterID,
        #[rasn(identifier = "tFCI-Coding")]
        pub t_fci_coding: TFCICoding,
        #[rasn(identifier = "punctureLimit")]
        pub puncture_limit: PuncturingLimit,
        #[rasn(identifier = "repetitionPeriod")]
        pub repetition_period: RepetitionPeriod,
        #[rasn(identifier = "uSCH-SchedulingOffset")]
        pub u_sch_scheduling_offset: USCHSchedulingOffset,
        #[rasn(identifier = "uL-Timeslot-Information")]
        pub u_l_timeslot_information: ULTimeslotInformation,
        #[rasn(identifier = "tFCS")]
        pub t_fcs: TFCS,
        #[rasn(identifier = "trChInfo")]
        pub tr_ch_info: TrChInfoList,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<UschParametersIEExtensions>,
    }
    impl UschParameters {
        pub fn new(
            cell_parameter_id: CellParameterID,
            t_fci_coding: TFCICoding,
            puncture_limit: PuncturingLimit,
            repetition_period: RepetitionPeriod,
            u_sch_scheduling_offset: USCHSchedulingOffset,
            u_l_timeslot_information: ULTimeslotInformation,
            t_fcs: TFCS,
            tr_ch_info: TrChInfoList,
            i_e_extensions: Option<UschParametersIEExtensions>,
        ) -> Self {
            Self {
                cell_parameter_id,
                t_fci_coding,
                puncture_limit,
                repetition_period,
                u_sch_scheduling_offset,
                u_l_timeslot_information,
                t_fcs,
                tr_ch_info,
                i_e_extensions,
            }
        }
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousUtcModelIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousUtcModelIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct UtcModelIEExtensions(pub SequenceOf<AnonymousUtcModelIEExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct UtcModel {
        #[rasn(identifier = "transmissionTOWIndicator")]
        pub transmission_towindicator: TransmissionTOWIndicator,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<UtcModelIEExtensions>,
    }
    impl UtcModel {
        pub fn new(
            transmission_towindicator: TransmissionTOWIndicator,
            i_e_extensions: Option<UtcModelIEExtensions>,
        ) -> Self {
            Self {
                transmission_towindicator,
                i_e_extensions,
            }
        }
    }
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " VelocityEstimate "]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[doc = " VelocityEstimate is based on Description of Velocity in 23.032"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(choice, automatic_tags)]
    #[non_exhaustive]
    pub enum VelocityEstimate {
        horizontalVelocity(HorizontalVelocity),
        horizontalWithVerticalVelocity(HorizontalWithVerticalVelocity),
        horizontalVelocityWithUncertainty(HorizontalVelocityWithUncertainty),
        horizontalWithVerticalVelocityAndUncertainty(HorizontalWithVerticalVelocityAndUncertainty),
    }
    #[doc = " Range 0..0.9375 step size 0.0625"]
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Vertical Accuracy Code"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, value("0..=127"))]
    pub struct VerticalAccuracyCode(pub u8);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum VerticalSpeedDirection {
        upward = 0,
        downward = 1,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    pub struct VerticalVelocity {
        #[rasn(value("0..=255"), identifier = "verticalSpeed")]
        pub vertical_speed: u8,
        #[rasn(identifier = "verticalSpeedDirection")]
        pub vertical_speed_direction: VerticalSpeedDirection,
    }
    impl VerticalVelocity {
        pub fn new(vertical_speed: u8, vertical_speed_direction: VerticalSpeedDirection) -> Self {
            Self {
                vertical_speed,
                vertical_speed_direction,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=64"))]
    pub struct WLANMeasurementList(pub SequenceOf<WLANMeasurementListElement>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    #[non_exhaustive]
    pub enum WLANMeasurementListElementWlanRTTunits {
        microseconds = 0,
        hundredsofnanoseconds = 1,
        tensofnanoseconds = 2,
        nanoseconds = 3,
        tenthsofnanosecond = 4,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousWLANMeasurementListElementIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousWLANMeasurementListElementIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct WLANMeasurementListElementIEExtensions(
        pub SequenceOf<AnonymousWLANMeasurementListElementIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "WLANMeasurementList-Element")]
    #[non_exhaustive]
    pub struct WLANMeasurementListElement {
        #[rasn(size("6"), identifier = "wlanBSSID")]
        pub wlan_bssid: OctetString,
        #[rasn(size("1..=32"), identifier = "wlanSSID")]
        pub wlan_ssid: Option<OctetString>,
        #[rasn(value("-127..=128"), identifier = "wlanRSSI")]
        pub wlan_rssi: Option<i16>,
        #[rasn(value("0..=16777215"), identifier = "wlanRTTvalue")]
        pub wlan_rttvalue: Option<u32>,
        #[rasn(identifier = "wlanRTTunits")]
        pub wlan_rttunits: Option<WLANMeasurementListElementWlanRTTunits>,
        #[rasn(value("0..=255"), identifier = "wlanRTTaccuracy")]
        pub wlan_rttaccuracy: Option<u8>,
        #[rasn(value("0..=256"), identifier = "wlanAPChannelFrequency")]
        pub wlan_apchannel_frequency: Option<u16>,
        #[rasn(identifier = "wlanServingFlag")]
        pub wlan_serving_flag: Option<bool>,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<WLANMeasurementListElementIEExtensions>,
    }
    impl WLANMeasurementListElement {
        pub fn new(
            wlan_bssid: OctetString,
            wlan_ssid: Option<OctetString>,
            wlan_rssi: Option<i16>,
            wlan_rttvalue: Option<u32>,
            wlan_rttunits: Option<WLANMeasurementListElementWlanRTTunits>,
            wlan_rttaccuracy: Option<u8>,
            wlan_apchannel_frequency: Option<u16>,
            wlan_serving_flag: Option<bool>,
            i_e_extensions: Option<WLANMeasurementListElementIEExtensions>,
        ) -> Self {
            Self {
                wlan_bssid,
                wlan_ssid,
                wlan_rssi,
                wlan_rttvalue,
                wlan_rttunits,
                wlan_rttaccuracy,
                wlan_apchannel_frequency,
                wlan_serving_flag,
                i_e_extensions,
            }
        }
    }
    pub static MAX_NR_OF_DPCHS: LazyLock<Integer> = LazyLock::new(|| Integer::from(240i128));
    pub static MAX_NR_OF_ULTSS: LazyLock<Integer> = LazyLock::new(|| Integer::from(15i128));
}
#[allow(
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused,
    clippy::too_many_arguments
)]
pub mod pcap_pdu_contents {
    extern crate alloc;
    use super::pcap_common_data_types::PrivateIEID;
    use super::pcap_common_data_types::TransactionID;
    use super::pcap_common_data_types::{Criticality, Presence, ProtocolIEID};
    use super::pcap_constants::{
        ID_ACCURACY_FULFILMENT_INDICATOR, ID_ADDITIONAL_GANSS_ASSIST_DATA_REQUIRED,
        ID_ADDITIONAL_GPSASSIST_DATA_REQUIRED, ID_ADD_POS_MEASURED_RESULTS, ID_AMOUNT_OF_REPORTING,
        ID_CAUSE, ID_CELL_IDPOSITIONING, ID_CELL_ID_IRATMEASURED_RESULTS_SETS,
        ID_CELL_ID_MEASURED_RESULTS_SETS, ID_CLIENT_TYPE, ID_CRITICALITY_DIAGNOSTICS,
        ID_ENVIRONMENT_CHARACTERISATION, ID_GANSSPOSITIONING, ID_GANSS_MEASURED_RESULTS_LIST,
        ID_GANSS_UTRAN_TRU, ID_GPSPOSITIONING, ID_GPS_MEASURED_RESULTS_LIST, ID_GPS_UTRAN_TRU,
        ID_HORIZONTAL_ACCURACY_CODE, ID_IMEI, ID_IMSI, ID_INCLUDE_VELOCITY,
        ID_INFORMATION_EXCHANGE_ID, ID_INFORMATION_EXCHANGE_OBJECT_TYPE_INF_EX_RPRT,
        ID_INFORMATION_EXCHANGE_OBJECT_TYPE_INF_EX_RQST,
        ID_INFORMATION_EXCHANGE_OBJECT_TYPE_INF_EX_RSP, ID_INFORMATION_REPORT_CHARACTERISTICS,
        ID_INFORMATION_TYPE, ID_MEAS_INSTRUCTIONS_USED, ID_OTDOAASSISTANCE_DATA,
        ID_OTDOA_MEASURED_RESULTS_SETS, ID_OTDOA_MEASUREMENT_GROUP, ID_OTDOA_REFERENCE_CELL_INFO,
        ID_PERIODIC_LOCATION_INFO, ID_PERIODIC_POS_CALC_INFO, ID_PERIODIC_TERMINATION_CAUSE,
        ID_POSITIONING_METHOD, ID_POSITIONING_PRIORITY, ID_POSITIONING_RESPONSE_TIME,
        ID_POSITION_DATA, ID_REQUESTED_DATA_VALUE, ID_REQUESTED_DATA_VALUE_INFORMATION,
        ID_REQUEST_TYPE, ID_RESPONSE_TIME, ID_RRCSTATE_CHANGE, ID_TRANSACTION_ID, ID_UC_ID,
        ID_UC_ID_INF_EX_RQST, ID_UE_POSITIONING_CAPABILITY, ID_UE_POSITION_ESTIMATE,
        ID_UE_POSITION_ESTIMATE_INFO, ID_UTDOAPOSITIONING, ID_UTDOA_GROUP, ID_VELOCITY_ESTIMATE,
        ID_VERTICAL_ACCURACY_CODE,
    };
    use super::pcap_containers::*;
    use super::pcap_ies::*;
    use core::borrow::Borrow;
    use rasn::prelude::*;
    use std::sync::LazyLock;
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousAbortProtocolIEsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousAbortProtocolIEs {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousAbortProtocolIEsCriticality,
        pub value: Any,
    }
    impl AnonymousAbortProtocolIEs {
        pub fn new(id: u16, criticality: AnonymousAbortProtocolIEsCriticality, value: Any) -> Self {
            Self {
                id,
                criticality,
                value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("0..=65535"))]
    pub struct AbortProtocolIEs(pub SequenceOf<AnonymousAbortProtocolIEs>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousAbortProtocolExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousAbortProtocolExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousAbortProtocolExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousAbortProtocolExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousAbortProtocolExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct AbortProtocolExtensions(pub SequenceOf<AnonymousAbortProtocolExtensions>);
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " ABORT"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct Abort {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: AbortProtocolIEs,
        #[rasn(identifier = "protocolExtensions")]
        pub protocol_extensions: Option<AbortProtocolExtensions>,
    }
    impl Abort {
        pub fn new(
            protocol_ies: AbortProtocolIEs,
            protocol_extensions: Option<AbortProtocolExtensions>,
        ) -> Self {
            Self {
                protocol_ies,
                protocol_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousErrorIndicationProtocolIEsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousErrorIndicationProtocolIEs {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousErrorIndicationProtocolIEsCriticality,
        pub value: Any,
    }
    impl AnonymousErrorIndicationProtocolIEs {
        pub fn new(
            id: u16,
            criticality: AnonymousErrorIndicationProtocolIEsCriticality,
            value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("0..=65535"))]
    pub struct ErrorIndicationProtocolIEs(pub SequenceOf<AnonymousErrorIndicationProtocolIEs>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousErrorIndicationProtocolExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousErrorIndicationProtocolExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousErrorIndicationProtocolExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousErrorIndicationProtocolExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousErrorIndicationProtocolExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct ErrorIndicationProtocolExtensions(
        pub SequenceOf<AnonymousErrorIndicationProtocolExtensions>,
    );
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Error Indication"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct ErrorIndication {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: ErrorIndicationProtocolIEs,
        #[rasn(identifier = "protocolExtensions")]
        pub protocol_extensions: Option<ErrorIndicationProtocolExtensions>,
    }
    impl ErrorIndication {
        pub fn new(
            protocol_ies: ErrorIndicationProtocolIEs,
            protocol_extensions: Option<ErrorIndicationProtocolExtensions>,
        ) -> Self {
            Self {
                protocol_ies,
                protocol_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum ExtensionInformationExchangeObjectTypeInfExRqstCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        automatic_tags,
        identifier = "Extension-InformationExchangeObjectType-InfEx-Rqst"
    )]
    pub struct ExtensionInformationExchangeObjectTypeInfExRqst {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: ExtensionInformationExchangeObjectTypeInfExRqstCriticality,
        pub value: Any,
    }
    impl ExtensionInformationExchangeObjectTypeInfExRqst {
        pub fn new(
            id: u16,
            criticality: ExtensionInformationExchangeObjectTypeInfExRqstCriticality,
            value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousInformationExchangeFailureIndicationProtocolIEsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousInformationExchangeFailureIndicationProtocolIEs {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousInformationExchangeFailureIndicationProtocolIEsCriticality,
        pub value: Any,
    }
    impl AnonymousInformationExchangeFailureIndicationProtocolIEs {
        pub fn new(
            id: u16,
            criticality: AnonymousInformationExchangeFailureIndicationProtocolIEsCriticality,
            value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("0..=65535"))]
    pub struct InformationExchangeFailureIndicationProtocolIEs(
        pub SequenceOf<AnonymousInformationExchangeFailureIndicationProtocolIEs>,
    );
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousInformationExchangeFailureIndicationProtocolExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousInformationExchangeFailureIndicationProtocolExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousInformationExchangeFailureIndicationProtocolExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousInformationExchangeFailureIndicationProtocolExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousInformationExchangeFailureIndicationProtocolExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct InformationExchangeFailureIndicationProtocolExtensions(
        pub SequenceOf<AnonymousInformationExchangeFailureIndicationProtocolExtensions>,
    );
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " INFORMATION EXCHANGE FAILURE INDICATION"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct InformationExchangeFailureIndication {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: InformationExchangeFailureIndicationProtocolIEs,
        #[rasn(identifier = "protocolExtensions")]
        pub protocol_extensions: Option<InformationExchangeFailureIndicationProtocolExtensions>,
    }
    impl InformationExchangeFailureIndication {
        pub fn new(
            protocol_ies: InformationExchangeFailureIndicationProtocolIEs,
            protocol_extensions: Option<InformationExchangeFailureIndicationProtocolExtensions>,
        ) -> Self {
            Self {
                protocol_ies,
                protocol_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousInformationExchangeInitiationFailureProtocolIEsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousInformationExchangeInitiationFailureProtocolIEs {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousInformationExchangeInitiationFailureProtocolIEsCriticality,
        pub value: Any,
    }
    impl AnonymousInformationExchangeInitiationFailureProtocolIEs {
        pub fn new(
            id: u16,
            criticality: AnonymousInformationExchangeInitiationFailureProtocolIEsCriticality,
            value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("0..=65535"))]
    pub struct InformationExchangeInitiationFailureProtocolIEs(
        pub SequenceOf<AnonymousInformationExchangeInitiationFailureProtocolIEs>,
    );
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousInformationExchangeInitiationFailureProtocolExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousInformationExchangeInitiationFailureProtocolExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousInformationExchangeInitiationFailureProtocolExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousInformationExchangeInitiationFailureProtocolExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousInformationExchangeInitiationFailureProtocolExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct InformationExchangeInitiationFailureProtocolExtensions(
        pub SequenceOf<AnonymousInformationExchangeInitiationFailureProtocolExtensions>,
    );
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " INFORMATION EXCHANGE INITIATION FAILURE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct InformationExchangeInitiationFailure {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: InformationExchangeInitiationFailureProtocolIEs,
        #[rasn(identifier = "protocolExtensions")]
        pub protocol_extensions: Option<InformationExchangeInitiationFailureProtocolExtensions>,
    }
    impl InformationExchangeInitiationFailure {
        pub fn new(
            protocol_ies: InformationExchangeInitiationFailureProtocolIEs,
            protocol_extensions: Option<InformationExchangeInitiationFailureProtocolExtensions>,
        ) -> Self {
            Self {
                protocol_ies,
                protocol_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousInformationExchangeInitiationRequestProtocolIEsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousInformationExchangeInitiationRequestProtocolIEs {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousInformationExchangeInitiationRequestProtocolIEsCriticality,
        pub value: Any,
    }
    impl AnonymousInformationExchangeInitiationRequestProtocolIEs {
        pub fn new(
            id: u16,
            criticality: AnonymousInformationExchangeInitiationRequestProtocolIEsCriticality,
            value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("0..=65535"))]
    pub struct InformationExchangeInitiationRequestProtocolIEs(
        pub SequenceOf<AnonymousInformationExchangeInitiationRequestProtocolIEs>,
    );
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousInformationExchangeInitiationRequestProtocolExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousInformationExchangeInitiationRequestProtocolExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousInformationExchangeInitiationRequestProtocolExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousInformationExchangeInitiationRequestProtocolExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousInformationExchangeInitiationRequestProtocolExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct InformationExchangeInitiationRequestProtocolExtensions(
        pub SequenceOf<AnonymousInformationExchangeInitiationRequestProtocolExtensions>,
    );
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " INFORMATION EXCHANGE INITIATION REQUEST"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct InformationExchangeInitiationRequest {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: InformationExchangeInitiationRequestProtocolIEs,
        #[rasn(identifier = "protocolExtensions")]
        pub protocol_extensions: Option<InformationExchangeInitiationRequestProtocolExtensions>,
    }
    impl InformationExchangeInitiationRequest {
        pub fn new(
            protocol_ies: InformationExchangeInitiationRequestProtocolIEs,
            protocol_extensions: Option<InformationExchangeInitiationRequestProtocolExtensions>,
        ) -> Self {
            Self {
                protocol_ies,
                protocol_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousInformationExchangeInitiationResponseProtocolIEsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousInformationExchangeInitiationResponseProtocolIEs {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousInformationExchangeInitiationResponseProtocolIEsCriticality,
        pub value: Any,
    }
    impl AnonymousInformationExchangeInitiationResponseProtocolIEs {
        pub fn new(
            id: u16,
            criticality: AnonymousInformationExchangeInitiationResponseProtocolIEsCriticality,
            value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("0..=65535"))]
    pub struct InformationExchangeInitiationResponseProtocolIEs(
        pub SequenceOf<AnonymousInformationExchangeInitiationResponseProtocolIEs>,
    );
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousInformationExchangeInitiationResponseProtocolExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousInformationExchangeInitiationResponseProtocolExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality:
            AnonymousInformationExchangeInitiationResponseProtocolExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousInformationExchangeInitiationResponseProtocolExtensions {
        pub fn new(
            id: u16,
            criticality : AnonymousInformationExchangeInitiationResponseProtocolExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct InformationExchangeInitiationResponseProtocolExtensions(
        pub SequenceOf<AnonymousInformationExchangeInitiationResponseProtocolExtensions>,
    );
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " INFORMATION EXCHANGE INITIATION RESPONSE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct InformationExchangeInitiationResponse {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: InformationExchangeInitiationResponseProtocolIEs,
        #[rasn(identifier = "protocolExtensions")]
        pub protocol_extensions: Option<InformationExchangeInitiationResponseProtocolExtensions>,
    }
    impl InformationExchangeInitiationResponse {
        pub fn new(
            protocol_ies: InformationExchangeInitiationResponseProtocolIEs,
            protocol_extensions: Option<InformationExchangeInitiationResponseProtocolExtensions>,
        ) -> Self {
            Self {
                protocol_ies,
                protocol_extensions,
            }
        }
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        choice,
        automatic_tags,
        identifier = "InformationExchangeObjectType-InfEx-Rprt"
    )]
    #[non_exhaustive]
    pub enum InformationExchangeObjectTypeInfExRprt {
        referencePosition(RefPositionInfExRprt),
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        choice,
        automatic_tags,
        identifier = "InformationExchangeObjectType-InfEx-Rqst"
    )]
    #[non_exhaustive]
    pub enum InformationExchangeObjectTypeInfExRqst {
        referencePosition(RefPositionInfExRqst),
        #[rasn(
            extension_addition,
            identifier = "extension-InformationExchangeObjectType-InfEx-Rqst"
        )]
        extension_InformationExchangeObjectType_InfEx_Rqst(
            ExtensionInformationExchangeObjectTypeInfExRqst,
        ),
    }
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(
        choice,
        automatic_tags,
        identifier = "InformationExchangeObjectType-InfEx-Rsp"
    )]
    #[non_exhaustive]
    pub enum InformationExchangeObjectTypeInfExRsp {
        referencePosition(RefPositionInfExRsp),
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousInformationExchangeTerminationRequestProtocolIEsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousInformationExchangeTerminationRequestProtocolIEs {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousInformationExchangeTerminationRequestProtocolIEsCriticality,
        pub value: Any,
    }
    impl AnonymousInformationExchangeTerminationRequestProtocolIEs {
        pub fn new(
            id: u16,
            criticality: AnonymousInformationExchangeTerminationRequestProtocolIEsCriticality,
            value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("0..=65535"))]
    pub struct InformationExchangeTerminationRequestProtocolIEs(
        pub SequenceOf<AnonymousInformationExchangeTerminationRequestProtocolIEs>,
    );
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousInformationExchangeTerminationRequestProtocolExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousInformationExchangeTerminationRequestProtocolExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality:
            AnonymousInformationExchangeTerminationRequestProtocolExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousInformationExchangeTerminationRequestProtocolExtensions {
        pub fn new(
            id: u16,
            criticality : AnonymousInformationExchangeTerminationRequestProtocolExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct InformationExchangeTerminationRequestProtocolExtensions(
        pub SequenceOf<AnonymousInformationExchangeTerminationRequestProtocolExtensions>,
    );
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " INFORMATION EXCHANGE TERMINATION REQUEST"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct InformationExchangeTerminationRequest {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: InformationExchangeTerminationRequestProtocolIEs,
        #[rasn(identifier = "protocolExtensions")]
        pub protocol_extensions: Option<InformationExchangeTerminationRequestProtocolExtensions>,
    }
    impl InformationExchangeTerminationRequest {
        pub fn new(
            protocol_ies: InformationExchangeTerminationRequestProtocolIEs,
            protocol_extensions: Option<InformationExchangeTerminationRequestProtocolExtensions>,
        ) -> Self {
            Self {
                protocol_ies,
                protocol_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousInformationReportProtocolIEsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousInformationReportProtocolIEs {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousInformationReportProtocolIEsCriticality,
        pub value: Any,
    }
    impl AnonymousInformationReportProtocolIEs {
        pub fn new(
            id: u16,
            criticality: AnonymousInformationReportProtocolIEsCriticality,
            value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("0..=65535"))]
    pub struct InformationReportProtocolIEs(pub SequenceOf<AnonymousInformationReportProtocolIEs>);
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousInformationReportProtocolExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousInformationReportProtocolExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousInformationReportProtocolExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousInformationReportProtocolExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousInformationReportProtocolExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct InformationReportProtocolExtensions(
        pub SequenceOf<AnonymousInformationReportProtocolExtensions>,
    );
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " INFORMATION REPORT"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct InformationReport {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: InformationReportProtocolIEs,
        #[rasn(identifier = "protocolExtensions")]
        pub protocol_extensions: Option<InformationReportProtocolExtensions>,
    }
    impl InformationReport {
        pub fn new(
            protocol_ies: InformationReportProtocolIEs,
            protocol_extensions: Option<InformationReportProtocolExtensions>,
        ) -> Self {
            Self {
                protocol_ies,
                protocol_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousPositionActivationFailureProtocolIEsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousPositionActivationFailureProtocolIEs {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousPositionActivationFailureProtocolIEsCriticality,
        pub value: Any,
    }
    impl AnonymousPositionActivationFailureProtocolIEs {
        pub fn new(
            id: u16,
            criticality: AnonymousPositionActivationFailureProtocolIEsCriticality,
            value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("0..=65535"))]
    pub struct PositionActivationFailureProtocolIEs(
        pub SequenceOf<AnonymousPositionActivationFailureProtocolIEs>,
    );
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousPositionActivationFailureProtocolExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousPositionActivationFailureProtocolExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousPositionActivationFailureProtocolExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousPositionActivationFailureProtocolExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousPositionActivationFailureProtocolExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct PositionActivationFailureProtocolExtensions(
        pub SequenceOf<AnonymousPositionActivationFailureProtocolExtensions>,
    );
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " POSITION ACTIVATION FAILURE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PositionActivationFailure {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: PositionActivationFailureProtocolIEs,
        #[rasn(identifier = "protocolExtensions")]
        pub protocol_extensions: Option<PositionActivationFailureProtocolExtensions>,
    }
    impl PositionActivationFailure {
        pub fn new(
            protocol_ies: PositionActivationFailureProtocolIEs,
            protocol_extensions: Option<PositionActivationFailureProtocolExtensions>,
        ) -> Self {
            Self {
                protocol_ies,
                protocol_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousPositionActivationRequestProtocolIEsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousPositionActivationRequestProtocolIEs {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousPositionActivationRequestProtocolIEsCriticality,
        pub value: Any,
    }
    impl AnonymousPositionActivationRequestProtocolIEs {
        pub fn new(
            id: u16,
            criticality: AnonymousPositionActivationRequestProtocolIEsCriticality,
            value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("0..=65535"))]
    pub struct PositionActivationRequestProtocolIEs(
        pub SequenceOf<AnonymousPositionActivationRequestProtocolIEs>,
    );
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousPositionActivationRequestProtocolExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousPositionActivationRequestProtocolExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousPositionActivationRequestProtocolExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousPositionActivationRequestProtocolExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousPositionActivationRequestProtocolExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct PositionActivationRequestProtocolExtensions(
        pub SequenceOf<AnonymousPositionActivationRequestProtocolExtensions>,
    );
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " POSITION ACTIVATION REQUEST"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PositionActivationRequest {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: PositionActivationRequestProtocolIEs,
        #[rasn(identifier = "protocolExtensions")]
        pub protocol_extensions: Option<PositionActivationRequestProtocolExtensions>,
    }
    impl PositionActivationRequest {
        pub fn new(
            protocol_ies: PositionActivationRequestProtocolIEs,
            protocol_extensions: Option<PositionActivationRequestProtocolExtensions>,
        ) -> Self {
            Self {
                protocol_ies,
                protocol_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousPositionActivationResponseProtocolIEsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousPositionActivationResponseProtocolIEs {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousPositionActivationResponseProtocolIEsCriticality,
        pub value: Any,
    }
    impl AnonymousPositionActivationResponseProtocolIEs {
        pub fn new(
            id: u16,
            criticality: AnonymousPositionActivationResponseProtocolIEsCriticality,
            value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("0..=65535"))]
    pub struct PositionActivationResponseProtocolIEs(
        pub SequenceOf<AnonymousPositionActivationResponseProtocolIEs>,
    );
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousPositionActivationResponseProtocolExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousPositionActivationResponseProtocolExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousPositionActivationResponseProtocolExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousPositionActivationResponseProtocolExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousPositionActivationResponseProtocolExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct PositionActivationResponseProtocolExtensions(
        pub SequenceOf<AnonymousPositionActivationResponseProtocolExtensions>,
    );
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " POSITION ACTIVATION RESPONSE"]
    #[doc = " "]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PositionActivationResponse {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: PositionActivationResponseProtocolIEs,
        #[rasn(identifier = "protocolExtensions")]
        pub protocol_extensions: Option<PositionActivationResponseProtocolExtensions>,
    }
    impl PositionActivationResponse {
        pub fn new(
            protocol_ies: PositionActivationResponseProtocolIEs,
            protocol_extensions: Option<PositionActivationResponseProtocolExtensions>,
        ) -> Self {
            Self {
                protocol_ies,
                protocol_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousPositionCalculationFailureProtocolIEsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousPositionCalculationFailureProtocolIEs {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousPositionCalculationFailureProtocolIEsCriticality,
        pub value: Any,
    }
    impl AnonymousPositionCalculationFailureProtocolIEs {
        pub fn new(
            id: u16,
            criticality: AnonymousPositionCalculationFailureProtocolIEsCriticality,
            value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("0..=65535"))]
    pub struct PositionCalculationFailureProtocolIEs(
        pub SequenceOf<AnonymousPositionCalculationFailureProtocolIEs>,
    );
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousPositionCalculationFailureProtocolExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousPositionCalculationFailureProtocolExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousPositionCalculationFailureProtocolExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousPositionCalculationFailureProtocolExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousPositionCalculationFailureProtocolExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct PositionCalculationFailureProtocolExtensions(
        pub SequenceOf<AnonymousPositionCalculationFailureProtocolExtensions>,
    );
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Position Calculation Failure"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PositionCalculationFailure {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: PositionCalculationFailureProtocolIEs,
        #[rasn(identifier = "protocolExtensions")]
        pub protocol_extensions: Option<PositionCalculationFailureProtocolExtensions>,
    }
    impl PositionCalculationFailure {
        pub fn new(
            protocol_ies: PositionCalculationFailureProtocolIEs,
            protocol_extensions: Option<PositionCalculationFailureProtocolExtensions>,
        ) -> Self {
            Self {
                protocol_ies,
                protocol_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousPositionCalculationRequestProtocolIEsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousPositionCalculationRequestProtocolIEs {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousPositionCalculationRequestProtocolIEsCriticality,
        pub value: Any,
    }
    impl AnonymousPositionCalculationRequestProtocolIEs {
        pub fn new(
            id: u16,
            criticality: AnonymousPositionCalculationRequestProtocolIEsCriticality,
            value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("0..=65535"))]
    pub struct PositionCalculationRequestProtocolIEs(
        pub SequenceOf<AnonymousPositionCalculationRequestProtocolIEs>,
    );
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousPositionCalculationRequestProtocolExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousPositionCalculationRequestProtocolExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousPositionCalculationRequestProtocolExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousPositionCalculationRequestProtocolExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousPositionCalculationRequestProtocolExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct PositionCalculationRequestProtocolExtensions(
        pub SequenceOf<AnonymousPositionCalculationRequestProtocolExtensions>,
    );
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Position Calculation Request"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PositionCalculationRequest {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: PositionCalculationRequestProtocolIEs,
        #[rasn(identifier = "protocolExtensions")]
        pub protocol_extensions: Option<PositionCalculationRequestProtocolExtensions>,
    }
    impl PositionCalculationRequest {
        pub fn new(
            protocol_ies: PositionCalculationRequestProtocolIEs,
            protocol_extensions: Option<PositionCalculationRequestProtocolExtensions>,
        ) -> Self {
            Self {
                protocol_ies,
                protocol_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousPositionCalculationResponseProtocolIEsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousPositionCalculationResponseProtocolIEs {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousPositionCalculationResponseProtocolIEsCriticality,
        pub value: Any,
    }
    impl AnonymousPositionCalculationResponseProtocolIEs {
        pub fn new(
            id: u16,
            criticality: AnonymousPositionCalculationResponseProtocolIEsCriticality,
            value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("0..=65535"))]
    pub struct PositionCalculationResponseProtocolIEs(
        pub SequenceOf<AnonymousPositionCalculationResponseProtocolIEs>,
    );
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousPositionCalculationResponseProtocolExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousPositionCalculationResponseProtocolExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousPositionCalculationResponseProtocolExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousPositionCalculationResponseProtocolExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousPositionCalculationResponseProtocolExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct PositionCalculationResponseProtocolExtensions(
        pub SequenceOf<AnonymousPositionCalculationResponseProtocolExtensions>,
    );
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " Position Calculation Response"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PositionCalculationResponse {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: PositionCalculationResponseProtocolIEs,
        #[rasn(identifier = "protocolExtensions")]
        pub protocol_extensions: Option<PositionCalculationResponseProtocolExtensions>,
    }
    impl PositionCalculationResponse {
        pub fn new(
            protocol_ies: PositionCalculationResponseProtocolIEs,
            protocol_extensions: Option<PositionCalculationResponseProtocolExtensions>,
        ) -> Self {
            Self {
                protocol_ies,
                protocol_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousPositionInitiationFailureProtocolIEsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousPositionInitiationFailureProtocolIEs {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousPositionInitiationFailureProtocolIEsCriticality,
        pub value: Any,
    }
    impl AnonymousPositionInitiationFailureProtocolIEs {
        pub fn new(
            id: u16,
            criticality: AnonymousPositionInitiationFailureProtocolIEsCriticality,
            value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("0..=65535"))]
    pub struct PositionInitiationFailureProtocolIEs(
        pub SequenceOf<AnonymousPositionInitiationFailureProtocolIEs>,
    );
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousPositionInitiationFailureProtocolExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousPositionInitiationFailureProtocolExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousPositionInitiationFailureProtocolExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousPositionInitiationFailureProtocolExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousPositionInitiationFailureProtocolExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct PositionInitiationFailureProtocolExtensions(
        pub SequenceOf<AnonymousPositionInitiationFailureProtocolExtensions>,
    );
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " POSITION INITIATION FAILURE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PositionInitiationFailure {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: PositionInitiationFailureProtocolIEs,
        #[rasn(identifier = "protocolExtensions")]
        pub protocol_extensions: Option<PositionInitiationFailureProtocolExtensions>,
    }
    impl PositionInitiationFailure {
        pub fn new(
            protocol_ies: PositionInitiationFailureProtocolIEs,
            protocol_extensions: Option<PositionInitiationFailureProtocolExtensions>,
        ) -> Self {
            Self {
                protocol_ies,
                protocol_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousPositionInitiationRequestProtocolIEsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousPositionInitiationRequestProtocolIEs {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousPositionInitiationRequestProtocolIEsCriticality,
        pub value: Any,
    }
    impl AnonymousPositionInitiationRequestProtocolIEs {
        pub fn new(
            id: u16,
            criticality: AnonymousPositionInitiationRequestProtocolIEsCriticality,
            value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("0..=65535"))]
    pub struct PositionInitiationRequestProtocolIEs(
        pub SequenceOf<AnonymousPositionInitiationRequestProtocolIEs>,
    );
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousPositionInitiationRequestProtocolExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousPositionInitiationRequestProtocolExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousPositionInitiationRequestProtocolExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousPositionInitiationRequestProtocolExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousPositionInitiationRequestProtocolExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct PositionInitiationRequestProtocolExtensions(
        pub SequenceOf<AnonymousPositionInitiationRequestProtocolExtensions>,
    );
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " POSITION INITIATION REQUEST"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PositionInitiationRequest {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: PositionInitiationRequestProtocolIEs,
        #[rasn(identifier = "protocolExtensions")]
        pub protocol_extensions: Option<PositionInitiationRequestProtocolExtensions>,
    }
    impl PositionInitiationRequest {
        pub fn new(
            protocol_ies: PositionInitiationRequestProtocolIEs,
            protocol_extensions: Option<PositionInitiationRequestProtocolExtensions>,
        ) -> Self {
            Self {
                protocol_ies,
                protocol_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousPositionInitiationResponseProtocolIEsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousPositionInitiationResponseProtocolIEs {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousPositionInitiationResponseProtocolIEsCriticality,
        pub value: Any,
    }
    impl AnonymousPositionInitiationResponseProtocolIEs {
        pub fn new(
            id: u16,
            criticality: AnonymousPositionInitiationResponseProtocolIEsCriticality,
            value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("0..=65535"))]
    pub struct PositionInitiationResponseProtocolIEs(
        pub SequenceOf<AnonymousPositionInitiationResponseProtocolIEs>,
    );
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousPositionInitiationResponseProtocolExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousPositionInitiationResponseProtocolExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousPositionInitiationResponseProtocolExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousPositionInitiationResponseProtocolExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousPositionInitiationResponseProtocolExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct PositionInitiationResponseProtocolExtensions(
        pub SequenceOf<AnonymousPositionInitiationResponseProtocolExtensions>,
    );
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " POSITION INITIATION RESPONSE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PositionInitiationResponse {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: PositionInitiationResponseProtocolIEs,
        #[rasn(identifier = "protocolExtensions")]
        pub protocol_extensions: Option<PositionInitiationResponseProtocolExtensions>,
    }
    impl PositionInitiationResponse {
        pub fn new(
            protocol_ies: PositionInitiationResponseProtocolIEs,
            protocol_extensions: Option<PositionInitiationResponseProtocolExtensions>,
        ) -> Self {
            Self {
                protocol_ies,
                protocol_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousPositionParameterModificationProtocolIEsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousPositionParameterModificationProtocolIEs {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousPositionParameterModificationProtocolIEsCriticality,
        pub value: Any,
    }
    impl AnonymousPositionParameterModificationProtocolIEs {
        pub fn new(
            id: u16,
            criticality: AnonymousPositionParameterModificationProtocolIEsCriticality,
            value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("0..=65535"))]
    pub struct PositionParameterModificationProtocolIEs(
        pub SequenceOf<AnonymousPositionParameterModificationProtocolIEs>,
    );
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousPositionParameterModificationProtocolExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousPositionParameterModificationProtocolExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousPositionParameterModificationProtocolExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousPositionParameterModificationProtocolExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousPositionParameterModificationProtocolExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct PositionParameterModificationProtocolExtensions(
        pub SequenceOf<AnonymousPositionParameterModificationProtocolExtensions>,
    );
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " POSITION PARAMETER MODIFICATION"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PositionParameterModification {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: PositionParameterModificationProtocolIEs,
        #[rasn(identifier = "protocolExtensions")]
        pub protocol_extensions: Option<PositionParameterModificationProtocolExtensions>,
    }
    impl PositionParameterModification {
        pub fn new(
            protocol_ies: PositionParameterModificationProtocolIEs,
            protocol_extensions: Option<PositionParameterModificationProtocolExtensions>,
        ) -> Self {
            Self {
                protocol_ies,
                protocol_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousPositionPeriodicReportProtocolIEsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousPositionPeriodicReportProtocolIEs {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousPositionPeriodicReportProtocolIEsCriticality,
        pub value: Any,
    }
    impl AnonymousPositionPeriodicReportProtocolIEs {
        pub fn new(
            id: u16,
            criticality: AnonymousPositionPeriodicReportProtocolIEsCriticality,
            value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("0..=65535"))]
    pub struct PositionPeriodicReportProtocolIEs(
        pub SequenceOf<AnonymousPositionPeriodicReportProtocolIEs>,
    );
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousPositionPeriodicReportProtocolExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousPositionPeriodicReportProtocolExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousPositionPeriodicReportProtocolExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousPositionPeriodicReportProtocolExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousPositionPeriodicReportProtocolExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct PositionPeriodicReportProtocolExtensions(
        pub SequenceOf<AnonymousPositionPeriodicReportProtocolExtensions>,
    );
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " POSITION PERIODIC REPORT"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PositionPeriodicReport {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: PositionPeriodicReportProtocolIEs,
        #[rasn(identifier = "protocolExtensions")]
        pub protocol_extensions: Option<PositionPeriodicReportProtocolExtensions>,
    }
    impl PositionPeriodicReport {
        pub fn new(
            protocol_ies: PositionPeriodicReportProtocolIEs,
            protocol_extensions: Option<PositionPeriodicReportProtocolExtensions>,
        ) -> Self {
            Self {
                protocol_ies,
                protocol_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousPositionPeriodicResultProtocolIEsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousPositionPeriodicResultProtocolIEs {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousPositionPeriodicResultProtocolIEsCriticality,
        pub value: Any,
    }
    impl AnonymousPositionPeriodicResultProtocolIEs {
        pub fn new(
            id: u16,
            criticality: AnonymousPositionPeriodicResultProtocolIEsCriticality,
            value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("0..=65535"))]
    pub struct PositionPeriodicResultProtocolIEs(
        pub SequenceOf<AnonymousPositionPeriodicResultProtocolIEs>,
    );
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousPositionPeriodicResultProtocolExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousPositionPeriodicResultProtocolExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousPositionPeriodicResultProtocolExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousPositionPeriodicResultProtocolExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousPositionPeriodicResultProtocolExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct PositionPeriodicResultProtocolExtensions(
        pub SequenceOf<AnonymousPositionPeriodicResultProtocolExtensions>,
    );
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " POSITION PERIODIC RESULT"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PositionPeriodicResult {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: PositionPeriodicResultProtocolIEs,
        #[rasn(identifier = "protocolExtensions")]
        pub protocol_extensions: Option<PositionPeriodicResultProtocolExtensions>,
    }
    impl PositionPeriodicResult {
        pub fn new(
            protocol_ies: PositionPeriodicResultProtocolIEs,
            protocol_extensions: Option<PositionPeriodicResultProtocolExtensions>,
        ) -> Self {
            Self {
                protocol_ies,
                protocol_extensions,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousPositionPeriodicTerminationProtocolIEsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousPositionPeriodicTerminationProtocolIEs {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousPositionPeriodicTerminationProtocolIEsCriticality,
        pub value: Any,
    }
    impl AnonymousPositionPeriodicTerminationProtocolIEs {
        pub fn new(
            id: u16,
            criticality: AnonymousPositionPeriodicTerminationProtocolIEsCriticality,
            value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("0..=65535"))]
    pub struct PositionPeriodicTerminationProtocolIEs(
        pub SequenceOf<AnonymousPositionPeriodicTerminationProtocolIEs>,
    );
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash, Copy)]
    #[rasn(enumerated)]
    pub enum AnonymousPositionPeriodicTerminationProtocolExtensionsCriticality {
        reject = 0,
        ignore = 1,
        notify = 2,
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousPositionPeriodicTerminationProtocolExtensions {
        #[rasn(value("0..=65535"))]
        pub id: u16,
        pub criticality: AnonymousPositionPeriodicTerminationProtocolExtensionsCriticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousPositionPeriodicTerminationProtocolExtensions {
        pub fn new(
            id: u16,
            criticality: AnonymousPositionPeriodicTerminationProtocolExtensionsCriticality,
            extension_value: Any,
        ) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct PositionPeriodicTerminationProtocolExtensions(
        pub SequenceOf<AnonymousPositionPeriodicTerminationProtocolExtensions>,
    );
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " POSITION PERIODIC TERMINATION"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PositionPeriodicTermination {
        #[rasn(identifier = "protocolIEs")]
        pub protocol_ies: PositionPeriodicTerminationProtocolIEs,
        #[rasn(identifier = "protocolExtensions")]
        pub protocol_extensions: Option<PositionPeriodicTerminationProtocolExtensions>,
    }
    impl PositionPeriodicTermination {
        pub fn new(
            protocol_ies: PositionPeriodicTerminationProtocolIEs,
            protocol_extensions: Option<PositionPeriodicTerminationProtocolExtensions>,
        ) -> Self {
            Self {
                protocol_ies,
                protocol_extensions,
            }
        }
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousPrivateMessagePrivateIEs {
        pub id: PrivateIEID,
        pub criticality: Criticality,
        pub value: Any,
    }
    impl AnonymousPrivateMessagePrivateIEs {
        pub fn new(id: PrivateIEID, criticality: Criticality, value: Any) -> Self {
            Self {
                id,
                criticality,
                value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct PrivateMessagePrivateIEs(pub SequenceOf<AnonymousPrivateMessagePrivateIEs>);
    #[doc = " **************************************************************"]
    #[doc = ""]
    #[doc = " PRIVATE MESSAGE"]
    #[doc = ""]
    #[doc = " **************************************************************"]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags)]
    #[non_exhaustive]
    pub struct PrivateMessage {
        #[rasn(identifier = "privateIEs")]
        pub private_ies: PrivateMessagePrivateIEs,
    }
    impl PrivateMessage {
        pub fn new(private_ies: PrivateMessagePrivateIEs) -> Self {
            Self { private_ies }
        }
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousRefPositionInfExRprtIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousRefPositionInfExRprtIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct RefPositionInfExRprtIEExtensions(
        pub SequenceOf<AnonymousRefPositionInfExRprtIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "RefPosition-InfEx-Rprt")]
    #[non_exhaustive]
    pub struct RefPositionInfExRprt {
        #[rasn(identifier = "requestedDataValueInformation")]
        pub requested_data_value_information: RequestedDataValueInformation,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<RefPositionInfExRprtIEExtensions>,
    }
    impl RefPositionInfExRprt {
        pub fn new(
            requested_data_value_information: RequestedDataValueInformation,
            i_e_extensions: Option<RefPositionInfExRprtIEExtensions>,
        ) -> Self {
            Self {
                requested_data_value_information,
                i_e_extensions,
            }
        }
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousRefPositionInfExRqstIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousRefPositionInfExRqstIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct RefPositionInfExRqstIEExtensions(
        pub SequenceOf<AnonymousRefPositionInfExRqstIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "RefPosition-InfEx-Rqst")]
    #[non_exhaustive]
    pub struct RefPositionInfExRqst {
        #[rasn(identifier = "referencePositionEstimate")]
        pub reference_position_estimate: UEPositionEstimate,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<RefPositionInfExRqstIEExtensions>,
    }
    impl RefPositionInfExRqst {
        pub fn new(
            reference_position_estimate: UEPositionEstimate,
            i_e_extensions: Option<RefPositionInfExRqstIEExtensions>,
        ) -> Self {
            Self {
                reference_position_estimate,
                i_e_extensions,
            }
        }
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousRefPositionInfExRspIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousRefPositionInfExRspIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct RefPositionInfExRspIEExtensions(
        pub SequenceOf<AnonymousRefPositionInfExRspIEExtensions>,
    );
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "RefPosition-InfEx-Rsp")]
    #[non_exhaustive]
    pub struct RefPositionInfExRsp {
        #[rasn(identifier = "requestedDataValue")]
        pub requested_data_value: RequestedDataValue,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<RefPositionInfExRspIEExtensions>,
    }
    impl RefPositionInfExRsp {
        pub fn new(
            requested_data_value: RequestedDataValue,
            i_e_extensions: Option<RefPositionInfExRspIEExtensions>,
        ) -> Self {
            Self {
                requested_data_value,
                i_e_extensions,
            }
        }
    }
    #[doc = " Anonymous SEQUENCE OF member "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "SEQUENCE")]
    pub struct AnonymousUCIDInfExRqstIEExtensions {
        pub id: ProtocolIEID,
        pub criticality: Criticality,
        #[rasn(identifier = "extensionValue")]
        pub extension_value: Any,
    }
    impl AnonymousUCIDInfExRqstIEExtensions {
        pub fn new(id: ProtocolIEID, criticality: Criticality, extension_value: Any) -> Self {
            Self {
                id,
                criticality,
                extension_value,
            }
        }
    }
    #[doc = " Inner type "]
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(delegate, size("1..=65535"))]
    pub struct UCIDInfExRqstIEExtensions(pub SequenceOf<AnonymousUCIDInfExRqstIEExtensions>);
    #[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Hash)]
    #[rasn(automatic_tags, identifier = "UC-ID-InfEx-Rqst")]
    #[non_exhaustive]
    pub struct UCIDInfExRqst {
        #[rasn(identifier = "referenceUC-ID")]
        pub reference_uc_id: UCID,
        #[rasn(identifier = "iE-Extensions")]
        pub i_e_extensions: Option<UCIDInfExRqstIEExtensions>,
    }
    impl UCIDInfExRqst {
        pub fn new(
            reference_uc_id: UCID,
            i_e_extensions: Option<UCIDInfExRqstIEExtensions>,
        ) -> Self {
            Self {
                reference_uc_id,
                i_e_extensions,
            }
        }
    }
}
