//! 3GPP TS 24.008 Binary Coded Decimal (BCD) packers for PLMN (MCC/MNC) and Mobile Identities (IMSI/IMEI).

/// Packs 3-digit MCC and 2- or 3-digit MNC strings into 3GPP TS 24.008 BCD octets.
pub(crate) fn pack_mcc_mnc_to_bcd(mcc: &str, mnc: &str, out: &mut Vec<u8>) -> Result<(), String> {
    let d_mcc: Vec<u8> = mcc
        .bytes()
        .filter(|b| b.is_ascii_digit())
        .map(|b| b - b'0')
        .collect();
    let d_mnc: Vec<u8> = mnc
        .bytes()
        .filter(|b| b.is_ascii_digit())
        .map(|b| b - b'0')
        .collect();

    if d_mcc.len() != 3 || (d_mnc.len() != 2 && d_mnc.len() != 3) {
        return Err(
            "Malformed cell identifier network digits: MCC must be 3, MNC must be 2 or 3 digits."
                .into(),
        );
    }

    let octet_4 = d_mcc[1].wrapping_shl(4) | d_mcc[0];
    let mnc_dig3 = if d_mnc.len() == 3 { d_mnc[2] } else { 0x0F };
    let octet_5 = mnc_dig3.wrapping_shl(4) | d_mcc[2];
    let octet_6 = d_mnc[1].wrapping_shl(4) | d_mnc[0];

    out.push(octet_4);
    out.push(octet_5);
    out.push(octet_6);
    Ok(())
}

/// Encodes an IMSI (`identity_type = 0x01`) or IMEI (`identity_type = 0x02`) into 3GPP TS 24.008 Mobile Identity BCD format.
pub(crate) fn encode_mobile_identity_bcd(digits: &str, identity_type: u8) -> Vec<u8> {
    let clean: Vec<u8> = digits
        .bytes()
        .filter(|b| b.is_ascii_digit())
        .map(|b| b - b'0')
        .collect();

    if clean.is_empty() {
        return vec![identity_type & 0x07];
    }

    let is_odd: u8 = if (clean.len() % 2) != 0 { 1 } else { 0 };
    let first_digit = clean[0];
    let mut out = Vec::with_capacity(1 + clean.len() / 2);
    out.push(first_digit.wrapping_shl(4) | is_odd.wrapping_shl(3) | (identity_type & 0x07));

    let mut i = 1usize;
    while i < clean.len() {
        let low = clean[i];
        let high = if i + 1 < clean.len() {
            clean[i + 1]
        } else {
            0x0F
        };
        out.push(high.wrapping_shl(4) | low);
        i += 2;
    }
    out
}
