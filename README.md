# RASTI — RAN & SIGTRAN Test Injector

**RASTI** is a stateful **RNC (3G/UMTS)** and **BSC (2G/GSM)** network simulator written in Rust. It is designed to validate and stress-test **SMLC** (Serving Mobile Location Centre) and **SAS** (Standalone SMLC) nodes in **High Accuracy Locate** scenarios over SIGTRAN (`SCTP` / `M3UA` / `SCCP`).

## Overview

Testing positioning servers requires more than stateless packet generation. RASTI acts as a stateful signaling peer capable of managing connection-oriented SCCP dialogues, maintaining per-session state machines, enforcing session watchdog timers, and dynamically responding to multi-step positioning exchanges.

### Key Goals
* **Single-Language Architecture:** Pure Rust codebase eliminating multi-language FFI/CGO overhead and proprietary ASN.1 library dependencies.
* **Stateful Connection-Oriented Sessions:** Tracks `SLR`/`DLR` mappings and full transaction lifecycles (`CR` → `CC` → `DT1` → `RLSD` / `RLC`) with isolated per-session watchdog timers.
* **Hybrid Payload Engine:** Supports raw hex PDU injection for rapid testing and malformed packet simulation, alongside native Rust codecs (`rasn` for UPER/APER, `deku` for binary framing).
* **Scenario-Driven Execution:** HTTP REST trigger interface backed by MongoDB scenario templates for automated and concurrent traffic generation.

## Protocol Stack

```text
+---------------------------------------------------+

|       Application Layer (BSSMAP / RRLP / PCAP)    |
|         [Raw Hex Injection | Native Codecs]       |
+---------------------------------------------------+

|       SCCP (Connection-Oriented & Unitdata)       |
+---------------------------------------------------+

|       M3UA (ASP State Machine & Routing)          |
+---------------------------------------------------+

|       SCTP (Linux lksctp / Multihoming)           |
+---------------------------------------------------+
```

## Architecture & Roadmap

* **Phase 1 — Transport & Signaling Core (MVP):**
  * [ ] HTTP trigger server (`axum`) & MongoDB scenario fetcher
  * [ ] Linux `lksctp` association manager (`async-sctp`)
  * [ ] M3UA state machine (`ASPUP`, `ASPAC`, `BEAT`, `DATA`)
  * [ ] Stateful SCCP connection-oriented session engine with per-session watchdog timers
  * [ ] Raw PDU hex injection support
* **Phase 2 — Native RAN/Positioning Codecs:**
  * [ ] BSSMAP-LE binary codec (`deku`)
  * [ ] RRLP (3GPP TS 44.031 - UPER) & PCAP (3GPP TS 25.453 - APER) codecs (`rasn`)
  * [ ] Dynamic auto-response rule engine for multi-step Assistance Data & Positioning exchanges

## Prerequisites (Linux / Rocky Linux 9)

RASTI relies on the Linux kernel `lksctp` stack. Ensure the SCTP kernel module and development headers are installed:

```bash
# Install lksctp headers and tools
sudo dnf --enablerepo=devel install lksctp-tools lksctp-tools-devel -y

# Enable SCTP kernel module
sudo modprobe sctp
checksctp  # Expected output: SCTP supported
```

Ensure you have a recent Rust toolchain installed via [rustup](https://rustup.rs).

## Getting Started

```bash
# Clone the repository
git clone
cd rasti

# Build the project
cargo build
```

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.
