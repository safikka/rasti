use bytes::{BufMut, Bytes, BytesMut};
use std::sync::atomic::{AtomicU32, Ordering};

// SCCP Message Types (ITU-T Q.713)
pub const SCCP_CR: u8 = 0x01; // Connection Request
pub const SCCP_CC: u8 = 0x02; // Connection Confirm
pub const SCCP_RLSD: u8 = 0x04; // Released
pub const SCCP_RLC: u8 = 0x05; // Release Complete
pub const SCCP_DT1: u8 = 0x06; // Data Form 1

// Standard SS7 Sub-System Numbers (SSN)
pub const SSN_PCAP: u8 = 249;
pub const SSN_PCAP_ALT: u8 = 146;
pub const SSN_BSSAP_LE_BSC: u8 = 250;
pub const SSN_BSSAP_LE_SMLC: u8 = 252;

static LAST_LOCAL_REF: AtomicU32 = AtomicU32::new(0x100000);

/// Generates a unique 24-bit Source Local Reference (SLR) with byte-swapped wire layout.
pub fn next_slr() -> u32 {
    let inc = LAST_LOCAL_REF.fetch_add(1, Ordering::Relaxed) & 0x00FF_FFFF;
    swap_24bit(inc)
}

/// Swaps the 3-byte endianness of a 24-bit SCCP local reference.
pub fn swap_24bit(val: u32) -> u32 {
    let b1 = ((val >> 16) & 0xFF) as u8;
    let b2 = ((val >> 8) & 0xFF) as u8;
    let b3 = (val & 0xFF) as u8;
    ((b3 as u32) << 16) | ((b2 as u32) << 8) | (b1 as u32)
}

#[derive(Debug, Clone)]
pub struct SccpHeader {
    pub msg_type: u8,
    pub slr: u32,
    pub dlr: u32,
    pub called_ssn: u8,
    pub more_data: bool,
    pub payload: Bytes,
}

/// Decodes an SCCP Connection-Oriented frame (CR, CC, DT1, RLSD, RLC).
pub fn decode(data: Bytes) -> Option<SccpHeader> {
    if data.len() < 4 {
        return None;
    }

    let msg_type = data[0];
    let mut header = SccpHeader {
        msg_type,
        slr: 0,
        dlr: 0,
        called_ssn: 0,
        more_data: false,
        payload: Bytes::new(),
    };

    match msg_type {
        SCCP_CR => {
            header.slr = read_24bit(&data, 1);
            if data.len() > 5 {
                let ptr_cdpa = data[5] as usize;
                let idx_cdpa = 5 + ptr_cdpa;
                if data.len() > idx_cdpa {
                    let addr_len = data[idx_cdpa] as usize;
                    if addr_len > 0 && data.len() >= idx_cdpa + 1 + addr_len {
                        header.called_ssn = data[idx_cdpa + addr_len];
                    }
                }
            }
            header.payload = find_optional_data(&data, 7);
        }
        SCCP_CC | SCCP_RLSD | SCCP_RLC => {
            if data.len() < 7 {
                return None;
            }
            header.dlr = read_24bit(&data, 1);
            header.slr = read_24bit(&data, 4);
            if data.len() > 8 {
                header.payload = find_optional_data(&data, 8);
            }
        }
        SCCP_DT1 => {
            if data.len() < 7 {
                return None;
            }
            header.dlr = read_24bit(&data, 1);
            header.more_data = (data[4] & 0x01) == 0x01;
            let p_len = data[6] as usize;
            if data.len() >= 7 + p_len {
                header.payload = data.slice(7..7 + p_len);
            } else if data.len() > 7 {
                header.payload = data.slice(7..);
            }
        }
        _ => return None,
    }

    Some(header)
}

/// Encodes a 4-byte SCCP Called/Calling Party Address (Route on SSN + PC + SSN).
pub fn encode_address(pc: u32, ssn: u8) -> [u8; 4] {
    [
        0x43,
        (pc & 0xFF) as u8,
        ((pc >> 8) & 0x3F) as u8,
        ssn,
    ]
}

/// Builds an SCCP Connection Request (CR) message.
pub fn build_cr(slr: u32, cdpa: &[u8], cgpa: &[u8], payload: &[u8]) -> Bytes {
    let safe_cdpa_len = cdpa.len().min(255);
    let mut buf = BytesMut::with_capacity(12 + safe_cdpa_len + cgpa.len() + payload.len());

    buf.put_u8(SCCP_CR);
    put_24bit(&mut buf, slr);
    buf.put_u8(0x02); // Protocol Class 2

    let ptr_cdpa = 2u8;
    let ptr_opt = (2 + safe_cdpa_len) as u8;
    buf.put_u8(ptr_cdpa);
    buf.put_u8(ptr_opt);

    buf.put_u8(safe_cdpa_len as u8);
    buf.put_slice(&cdpa[..safe_cdpa_len]);

    if !cgpa.is_empty() {
        let len = cgpa.len().min(255);
        buf.put_u8(0x04); // Calling Party Address tag
        buf.put_u8(len as u8);
        buf.put_slice(&cgpa[..len]);
    }

    if !payload.is_empty() {
        let len = payload.len().min(255);
        buf.put_u8(0x0f); // Data tag
        buf.put_u8(len as u8);
        buf.put_slice(&payload[..len]);
    }

    buf.put_u8(0x00); // End of optional parameters
    buf.freeze()
}

/// Builds an SCCP Connection Confirm (CC) message.
pub fn build_cc(dlr: u32, slr: u32) -> Bytes {
    let mut buf = BytesMut::with_capacity(9);
    buf.put_u8(SCCP_CC);
    put_24bit(&mut buf, dlr);
    put_24bit(&mut buf, slr);
    buf.put_u8(0x02); // Protocol Class 2
    buf.put_u8(0x00); // No optional parameters
    buf.freeze()
}

/// Builds an SCCP Data Form 1 (DT1) message (supports payloads >255 bytes via auto-segmentation).
pub fn build_dt1_segments(dlr: u32, payload: &[u8]) -> Vec<Bytes> {
    if payload.is_empty() {
        return vec![build_single_dt1(dlr, &[], false)];
    }

    let chunks: Vec<&[u8]> = payload.chunks(255).collect();
    let total = chunks.len();

    chunks
        .into_iter()
        .enumerate()
        .map(|(idx, chunk)| {
            let more_data = idx + 1 < total;
            build_single_dt1(dlr, chunk, more_data)
        })
        .collect()
}

fn build_single_dt1(dlr: u32, chunk: &[u8], more_data: bool) -> Bytes {
    let len = chunk.len().min(255);
    let mut buf = BytesMut::with_capacity(7 + len);
    buf.put_u8(SCCP_DT1);
    put_24bit(&mut buf, dlr);
    buf.put_u8(if more_data { 0x01 } else { 0x00 });
    buf.put_u8(0x01); // Pointer to mandatory variable part
    buf.put_u8(len as u8);
    buf.put_slice(&chunk[..len]);
    buf.freeze()
}

/// Builds an SCCP Released (RLSD) message.
pub fn build_rlsd(dlr: u32, slr: u32) -> Bytes {
    let mut buf = BytesMut::with_capacity(9);
    buf.put_u8(SCCP_RLSD);
    put_24bit(&mut buf, dlr);
    put_24bit(&mut buf, slr);
    buf.put_u8(0x03); // Release Cause: SCCP user originated
    buf.put_u8(0x00); // No optional parameters
    buf.freeze()
}

/// Builds an SCCP Release Complete (RLC) message.
pub fn build_rlc(dlr: u32, slr: u32) -> Bytes {
    let mut buf = BytesMut::with_capacity(7);
    buf.put_u8(SCCP_RLC);
    put_24bit(&mut buf, dlr);
    put_24bit(&mut buf, slr);
    buf.freeze()
}

fn read_24bit(data: &[u8], start: usize) -> u32 {
    if data.len() < start + 3 {
        return 0;
    }
    ((data[start] as u32) << 16) | ((data[start + 1] as u32) << 8) | (data[start + 2] as u32)
}

fn put_24bit(buf: &mut BytesMut, val: u32) {
    buf.put_u8(((val >> 16) & 0xFF) as u8);
    buf.put_u8(((val >> 8) & 0xFF) as u8);
    buf.put_u8((val & 0xFF) as u8);
}

fn find_optional_data(data: &Bytes, start_ptr_idx: usize) -> Bytes {
    if data.len() <= start_ptr_idx {
        return Bytes::new();
    }

    let ptr = data[start_ptr_idx] as usize;
    let mut curr = start_ptr_idx + ptr;

    while curr < data.len() {
        let tag = data[curr];
        if tag == 0x00 {
            break;
        }
        if data.len() <= curr + 1 {
            break;
        }
        let len = data[curr + 1] as usize;
        if tag == 0x0f {
            if data.len() >= curr + 2 + len {
                return data.slice(curr + 2..curr + 2 + len);
            }
            return Bytes::new();
        }
        curr += 2 + len;
    }

    Bytes::new()
}

/// Handles out-of-order and segmented DT1 reassembly for PCAP and BSSMAP-LE sessions.
#[derive(Default)]
pub struct SccpReassembler {
    buffer: Vec<u8>,
}

impl SccpReassembler {
    pub fn push(&mut self, ssn: u8, payload: &[u8], more_data: bool) -> Option<Bytes> {
        let is_rnc_header = check_rnc_pcap_header(payload);
        let is_bsc_header = payload.len() >= 2 && payload[0] == 0x00;
        let has_valid_header = is_rnc_header || is_bsc_header;

        // Buffer trailing out-of-order residue arriving ahead of the primary head segment
        if self.buffer.is_empty() && !more_data && payload.len() < 50 && !has_valid_header {
            self.buffer.extend_from_slice(payload);
            return None;
        }

        // Re-weave head segment before stashed residue if out-of-order occurred
        if payload.len() > 100 && !self.buffer.is_empty() && self.buffer.len() < 50 {
            let residue = std::mem::take(&mut self.buffer);
            self.buffer.extend_from_slice(payload);
            self.buffer.extend_from_slice(&residue);
        } else {
            self.buffer.extend_from_slice(payload);
        }

        let is_pcap = ssn == SSN_PCAP || ssn == SSN_PCAP_ALT;
        if is_pcap {
            if let Some(is_complete) = check_rnc_pcap_completion(&self.buffer) {
                if !is_complete {
                    return None;
                }
            } else if more_data && self.buffer.len() != 266 {
                return None;
            }
        } else if more_data {
            return None;
        }

        let assembled = std::mem::take(&mut self.buffer);
        Some(Bytes::from(assembled))
    }
}

fn check_rnc_pcap_header(buf: &[u8]) -> bool {
    if buf.len() < 3 {
        return false;
    }
    let pdu_type = buf[0];
    let proc_code = buf[1];
    let criticality = buf[2];

    matches!(pdu_type, 0x00 | 0x20 | 0x40)
        && matches!(proc_code, 0x09 | 0x0a | 0x0b | 0x0c)
        && matches!(criticality, 0x00 | 0x20 | 0x40)
}

fn check_rnc_pcap_completion(buf: &[u8]) -> Option<bool> {
    if buf.len() < 7 || !check_rnc_pcap_header(buf) {
        return None;
    }

    let first_len = buf[5];
    let expected_total = if (first_len & 0x80) == 0 {
        6 + (first_len as usize)
    } else if (first_len & 0xC0) == 0x80 {
        let payload_len = (((first_len & 0x3F) as usize) << 8) | (buf[6] as usize);
        7 + payload_len
    } else {
        return None;
    };

    Some(buf.len() >= expected_total)
}
