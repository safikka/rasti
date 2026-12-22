//! Bit-level packers for 3GPP TS 24.008 Classmark 3 and TS 44.018 GSM Measurement Reports.

use serde_json::Value;

/// Bit-level writer for packing unaligned bitfields into MSB-first byte vectors.
struct BitstreamWriter {
    payload: Vec<u8>,
    cur_byte: u8,
    bit_count: u8,
}

impl BitstreamWriter {
    fn new() -> Self {
        Self {
            payload: Vec::with_capacity(8),
            cur_byte: 0,
            bit_count: 0,
        }
    }

    fn write_bits(&mut self, val: u8, num_bits: u8) {
        for i in (0..num_bits).rev() {
            let bit = (val >> i) & 1;
            self.cur_byte = (self.cur_byte << 1) | bit;
            self.bit_count += 1;
            if self.bit_count == 8 {
                self.payload.push(self.cur_byte);
                self.cur_byte = 0;
                self.bit_count = 0;
            }
        }
    }

    fn flush(&mut self) {
        if self.bit_count > 0 {
            self.cur_byte <<= 8 - self.bit_count;
            self.payload.push(self.cur_byte);
            self.cur_byte = 0;
            self.bit_count = 0;
        }
    }
}

/// Bit-packs a 3GPP TS 24.008 Classmark Information Type 3 value from a structured JSON map.
pub(crate) fn encode_classmark_3_value(cm3_obj: &serde_json::Map<String, Value>) -> Vec<u8> {
    let mut writer = BitstreamWriter::new();

    // 1. Spare bit (1 bit)
    writer.write_bits(0, 1);

    // 2. Multiband supported (3 bits)
    let multiband = cm3_obj
        .get("multiband_supported")
        .and_then(|v| v.as_str())
        .unwrap_or("101");
    let mb_val = u8::from_str_radix(multiband.trim(), 2).unwrap_or(5);
    writer.write_bits(mb_val, 3);

    // 3. A5 ciphering bits (4 bits)
    if let Some(a5) = cm3_obj.get("a5_bits").and_then(|v| v.as_object()) {
        writer.write_bits(a5.get("a5_7").and_then(|v| v.as_i64()).unwrap_or(0) as u8, 1);
        writer.write_bits(a5.get("a5_6").and_then(|v| v.as_i64()).unwrap_or(0) as u8, 1);
        writer.write_bits(a5.get("a5_5").and_then(|v| v.as_i64()).unwrap_or(0) as u8, 1);
        writer.write_bits(a5.get("a5_4").and_then(|v| v.as_i64()).unwrap_or(0) as u8, 1);
    } else {
        writer.write_bits(0, 4);
    }

    // Conditional radio capabilities based on multiband bitmask
    match multiband.trim() {
        "101" | "110" => {
            writer.write_bits(
                cm3_obj
                    .get("associated_radio_capability_2")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0) as u8,
                4,
            );
            writer.write_bits(
                cm3_obj
                    .get("associated_radio_capability_1")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0) as u8,
                4,
            );
        }
        "001" | "010" | "100" => {
            writer.write_bits(0, 4);
            writer.write_bits(
                cm3_obj
                    .get("associated_radio_capability_1")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0) as u8,
                4,
            );
        }
        _ => {}
    }

    // 4. R-GSM Band Support Group
    if let Some(r_obj) = cm3_obj.get("r_support").and_then(|v| v.as_object()) {
        writer.write_bits(1, 1);
        writer.write_bits(
            r_obj
                .get("r_gsm_band_associated_radio_capability")
                .and_then(|v| v.as_i64())
                .unwrap_or(0) as u8,
            3,
        );
    } else {
        writer.write_bits(0, 1);
    }

    // 5. HSCSD Multi-Slot Capability Group
    if let Some(hscsd) = cm3_obj
        .get("hscsd_multi_slot_capability")
        .and_then(|v| v.as_object())
    {
        writer.write_bits(1, 1);
        writer.write_bits(
            hscsd
                .get("hscsd_multi_slot_class")
                .and_then(|v| v.as_i64())
                .unwrap_or(0) as u8,
            5,
        );
    } else {
        writer.write_bits(0, 1);
    }

    // 6. UCS2 Treatment & Extended Measurement Capability
    writer.write_bits(
        cm3_obj
            .get("ucs2_treatment")
            .and_then(|v| v.as_i64())
            .unwrap_or(0) as u8,
        1,
    );
    writer.write_bits(
        cm3_obj
            .get("extended_measurement_capability")
            .and_then(|v| v.as_i64())
            .unwrap_or(0) as u8,
        1,
    );

    // 7. MS Measurement Capability Group
    if let Some(meas) = cm3_obj
        .get("ms_measurement_capability")
        .and_then(|v| v.as_object())
    {
        writer.write_bits(1, 1);
        writer.write_bits(
            meas.get("sms_value").and_then(|v| v.as_i64()).unwrap_or(0) as u8,
            4,
        );
        writer.write_bits(
            meas.get("sm_value").and_then(|v| v.as_i64()).unwrap_or(0) as u8,
            4,
        );
    } else {
        writer.write_bits(0, 1);
    }

    // 8. MS Positioning Method Capability Group
    if let Some(pos) = cm3_obj
        .get("ms_positioning_method_capability")
        .and_then(|v| v.as_object())
    {
        writer.write_bits(1, 1);
        let pos_method: u8 = if let Some(raw_pm) = pos.get("ms_positioning_method").and_then(|v| v.as_u64()) {
            (raw_pm as u8) & 0x1F
        } else {
            let mut pm: u8 = 0;
            if pos.get("ms_assisted_e_otd").and_then(|v| v.as_bool()).unwrap_or(false) { pm |= 1 << 4; }
            if pos.get("ms_based_e_otd").and_then(|v| v.as_bool()).unwrap_or(false) { pm |= 1 << 3; }
            if pos.get("ms_assisted_gps").and_then(|v| v.as_bool()).unwrap_or(false) { pm |= 1 << 2; }
            if pos.get("ms_based_gps").and_then(|v| v.as_bool()).unwrap_or(false) { pm |= 1 << 1; }
            if pos.get("ms_conventional_gps").and_then(|v| v.as_bool()).unwrap_or(false) { pm |= 1 << 0; }
            pm
        };
        writer.write_bits(pos_method, 5);
    } else {
        writer.write_bits(0, 1);
    }

    writer.flush();
    writer.payload
}
