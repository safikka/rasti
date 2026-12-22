# RASTI — Deployment Guideline (Rocky Linux 9.9)

This document provides complete instructions for provisioning a clean **Rocky Linux 9.9** virtual machine, deploying **RASTI** (RNC/BSC SIGTRAN & RAN Simulator) and **MongoDB** via Podman Compose, managing configurations and logs, executing test triggers, scaling nodes, and troubleshooting common lab issues.

---

## 1. Package Directory Layout

Extracting the release archive (`rasti-<VERSION>.tar.bz2`) produces the following clean layout:

```text
rasti-<VERSION>/
├── bin/
│   └── rasti                     # Stripped release binary
├── conf/
│   ├── rasti.bsc.toml            # Base BSC (BSSMAP-LE) configuration template
│   └── rasti.rnc.toml            # Base RNC (PCAP) configuration template
├── db/
│   ├── bsc_example.json          # Default BSC simulation scenarios
│   └── rnc_example.json          # Default RNC simulation scenarios
├── docker/
│   ├── Podmanfile                # Rocky Linux 9 minimal runtime image
│   └── docker-compose.yml        # Multi-container orchestration (MongoDB + RNC + BSC)
├── docs/
│   └── DEPLOYMENT_GUIDELINE.md   # This deployment & operations manual
├── etc/
│   ├── backups/                  # MongoDB JSON dumps created by mongo-seed.sh
│   ├── data/mongo/               # Persistent MongoDB storage volume
│   └── instances/                # Per-instance runtime logs (rnc-01, bsc-01, ...)
└── tools/
    ├── install.sh                # Zero-touch host provisioner & container launcher
    ├── uninstall.sh              # Safe teardown & cleanup script
    ├── mongo-seed.sh             # MongoDB schema migration, seed, dump & restore CLI
    ├── rasti-locate.sh           # HTTP trigger CLI helper for QA & DevOps
    └── scale-compose.sh          # Helper to scale RNC/BSC instances
```

---

## 2. Zero-Touch Installation on a Clean Rocky Linux 9.9 VM

1. **Verify and extract the release archive:**
   ```bash
   tar -xf rasti-1.5.0.tar.bz2
   cd rasti-1.5.0
   ```

2. **Run the automated installer:**
   ```bash
   chmod +x tools/*.sh
   ./tools/install.sh --all
   ```
   `install.sh` automatically performs:
   * Installs missing OS packages (`curl`, `tar`, `gzip`, `jq`, `lksctp-tools`, `kernel-modules-extra`).
   * Loads and persists the kernel `sctp` module (`/etc/modules-load.d/sctp.conf`).
   * Installs Podman Engine & Podman Compose v2 plugin and enables `docker.service`.
   * Disables `firewalld` and sets SELinux to `disabled` so lab SIGTRAN/SCTP traffic and host volume mounts work without friction.
   * Builds the `rasti` Podman image, starts `rasti-mongo`, `rasti-rnc-01`, and `rasti-bsc-01`, and seeds `smlc_resp_db` (`subscriber_data_rnc` & `subscriber_data_bsc`).

3. **Activate Podman group membership in your current SSH session (if installed as a non-root user):**
   ```bash
   newgrp docker
   ```

### Installer & Uninstaller CLI Reference
* `./tools/install.sh --check-dep` — Provision OS packages, SCTP module, Podman, and disable firewalld/SELinux only.
* `./tools/install.sh --up` — Build Podman image and start containers only.
* `./tools/install.sh --migrate-db` — Re-initialize `smlc_resp_db` indexes and upsert default seed scenarios.
* `./tools/uninstall.sh` — Stop and remove containers (preserves MongoDB data, logs, and Podman image).
* `./tools/uninstall.sh --with-image` — Stop containers and remove local `rasti` Podman image.
* `./tools/uninstall.sh -i -p -y` — Complete factory reset (removes containers, image, `etc/data/mongo`, and instance logs; preserves `etc/backups`).

---

## 3. Configuration Management (`conf/*.toml` & `docker-compose.yml`)

RASTI uses **host networking (`network_mode: host`)**, meaning containers bind directly to the VM's physical/virtual network interface IP.

### 3.1 Configuration Precedence (Important!)
Settings in `conf/rasti.*.toml` are loaded first, and **environment variables in `docker/docker-compose.yml` override matching `.toml` fields** at startup:
* `RASTI_NODE_NAME` -> overrides `node_name`
* `RASTI_OPC` -> overrides `m3ua.local_as.opc`
* `RASTI_HTTP_URI` -> overrides `http_server.http_uri`
* `RASTI_MONGO_URI` -> overrides `mongo.mongo_uri`
* `RASTI_LINK_1_LOCAL_PORT` -> overrides `sctp.links[0].local_port`
* `RASTI_LINK_1_LOCAL_IPS` -> overrides `sctp.links[0].local_ips`

### 3.2 Editing Configuration & Applying Changes
1. **Update peer IP/port, DPC, Routing Context, and log path in `conf/rasti.bsc.toml` / `conf/rasti.rnc.toml`:**
   ```toml
   [log]
   path = "/app/var/log/rasti.log"   # Must point to /app/var/log/rasti.log for host volume mapping
   rotate_size_mb = 10

   [sctp]
   heartbeat_ms = 5000

   [[sctp.links]]
   link_id = 1
   mode = "C"                          # "C" = Client, "S" = Server
   local_ips = ["192.168.57.20"]       # Host VM IP address
   local_port = 9001
   remote_ips = ["192.168.57.122"]     # Peer STP / SAS / iSMLC IP address
   remote_port = 9001

   [m3ua.local_as]
   opc = 702
   ni = 2

   [[m3ua.remote_as]]
   ras_id = 1
   route_type = "bscSubscriberLocation"
   dpc = 1198
   routing_context = 2130
   link_ids = [1]
   ```

2. **Ensure privileged SCTP access and matching ports in `docker/docker-compose.yml`:**
   ```yaml
     bsc-01:
       image: rasti:${RASTI_VERSION:-0.1.0}
       pull_policy: never
       container_name: rasti-bsc-01
       restart: unless-stopped
       network_mode: host
       privileged: true
       security_opt:
         - seccomp:unconfined
       environment:
         RASTI_NODE_NAME: "BSC-SIM-01"
         RASTI_OPC: "702"
         RASTI_HTTP_URI: "0.0.0.0:4005"
         RASTI_LINK_1_LOCAL_PORT: "9001"
   ```

3. **Apply changes:**
   * **If you only edited `conf/*.toml`:**
     ```bash
     podman-compose -f docker/docker-compose.yml restart rnc-01 bsc-01
     ```
   * **If you edited `docker/docker-compose.yml` (ports, OPC, env vars, or flags):**
     ```bash
     podman-compose -f docker/docker-compose.yml up -d --force-recreate rnc-01 bsc-01
     ```

### 3.3 Running Dual-Stack (BSC + RNC) on a Single Container for Quick Lab Testing
A single RASTI instance can serve both `bscSubscriberLocation` and `rncSubscriberLocation` over one SCTP association by defining both `[[m3ua.remote_as]]` entries in `conf/rasti.bsc.toml`:

```toml
[[m3ua.remote_as]]
ras_id = 1
route_type = "bscSubscriberLocation"
dpc = 1198
routing_context = 2130
link_ids = [1]

[[m3ua.remote_as]]
ras_id = 2
route_type = "rncSubscriberLocation"
dpc = 1198
routing_context = 2130
link_ids = [1]
```
Restart `bsc-01` (`podman-compose -f docker/docker-compose.yml restart bsc-01`) and trigger both types against port `4005`.

---

## 4. Reading Logs & Service Operations

### 4.1 Live Log Monitoring
* **From physical host log files (recommended):**
  ```bash
  # Tail BSC log
  tail -f etc/instances/bsc-01/var/log/rasti.log

  # Tail RNC log
  tail -f etc/instances/rnc-01/var/log/rasti.log

  # Tail both simultaneously
  tail -f etc/instances/rnc-01/var/log/rasti.log etc/instances/bsc-01/var/log/rasti.log
  ```
* **From Podman stdout logs:**
  ```bash
  podman logs -f --tail 100 rasti-bsc-01
  podman logs -f --tail 100 rasti-rnc-01
  ```

### 4.2 Service Management Commands
```bash
# Check container status
podman-compose -f docker/docker-compose.yml ps

# Stop or start individual nodes
podman stop rasti-rnc-01
podman start rasti-rnc-01

# Inspect active environment overrides inside a container
podman exec rasti-bsc-01 env | grep -E "RASTI_|RUST_LOG"
```

---

## 5. Executing Test Triggers & Managing Scenarios

### 5.1 Trigger Locate Requests (`./tools/rasti-locate.sh`)
```bash
# Trigger BSC scenario (simulationId: 2) on port 4005
./tools/rasti-locate.sh --simulationId 2 --type bsc --port 4005

# Trigger RNC scenario (simulationId: 1) on port 4006
./tools/rasti-locate.sh --simulationId 1 --type rnc --port 4006
```

### 5.2 MongoDB Scenario Backup & Restore (`./tools/mongo-seed.sh`)
```bash
# Seed or reset default scenarios in smlc_resp_db
./tools/mongo-seed.sh init

# Export all scenarios to etc/backups/rasti-YYYYMMDD-HHMMSS/
./tools/mongo-seed.sh dump

# Restore scenarios from a backup directory
./tools/mongo-seed.sh restore etc/backups/rasti-20261222-150000
```

---

## 6. Step-by-Step Walkthrough: From `rasti-<VERSION>.tar.bz2` to Live SS7 Connection

Follow these exact steps from the moment you receive `rasti-<VERSION>.tar.bz2` on a brand-new Rocky Linux 9.9 VM until RASTI is connected to iSAS/iSMLC and answering locate triggers.

### Step 1: Verify Checksum & Extract the Package
Upload `rasti-1.5.0.tar.bz2` and `rasti-1.5.0.tar.bz2.md5sum` to your working directory (e.g., `/home/firstwap` or `/srv/rasti`), then verify and extract:

```bash
# 1. Verify file integrity
md5sum -c rasti-1.5.0.tar.bz2.md5sum

# 2. Extract the archive (install bzip2 first if tar complains about bzip2)
sudo dnf install -y bzip2 tar
tar -xjf rasti-1.5.0.tar.bz2

# 3. Enter the extracted directory
cd rasti-1.5.0
```

### Step 2: Run the Zero-Touch Auto-Installer
Run `install.sh` once. It will automatically install Podman, Podman Compose, `lksctp-tools`, load the `sctp` kernel module, disable `firewalld` & SELinux, build the container image, launch MongoDB + RNC + BSC containers, and seed the default database (`smlc_resp_db`):

```bash
chmod +x tools/*.sh
./tools/install.sh --all
```

If you ran `install.sh` as a non-root user (like `firstwap`), activate the newly added `docker` group in your current terminal:

```bash
newgrp docker
```

### Step 3: Set Your VM IP, Peer IP, Point Codes & Ports
Before RASTI can connect to your lab SAS or iSMLC, update two places with your lab network values:

1. **Edit `conf/rasti.bsc.toml` (and `conf/rasti.rnc.toml` if using RNC):**
   Set `local_ips` to **this VM's IP** (e.g., `192.168.57.20`), `remote_ips` / `remote_port` to your **SAS/iSMLC peer IP & port** (e.g., `192.168.57.122:9001`), and match `opc`, `dpc`, and `routing_context` with your peer's config:
   ```toml
   [log]
   path = "/app/var/log/rasti.log"
   rotate_size_mb = 10

   [sctp]
   heartbeat_ms = 5000

   [[sctp.links]]
   link_id = 1
   mode = "C"
   local_ips = ["192.168.57.20"]       # <-- Replace with THIS VM's IP
   local_port = 9001
   remote_ips = ["192.168.57.122"]     # <-- Replace with PEER (iSMLC/SAS) IP
   remote_port = 9001

   [m3ua.local_as]
   opc = 702                           # <-- Replace with RASTI OPC
   ni = 2

   [[m3ua.remote_as]]
   ras_id = 1
   route_type = "bscSubscriberLocation"
   dpc = 1198                          # <-- Replace with PEER DPC
   routing_context = 2130              # <-- Replace with PEER Routing Context
   link_ids = [1]
   ```

2. **Match the override variables in `docker/docker-compose.yml`:**
   Open `docker/docker-compose.yml` and ensure `RASTI_OPC`, `RASTI_HTTP_URI`, and `RASTI_LINK_1_LOCAL_PORT` match your `.toml` settings (and that `privileged: true` + `security_opt: [seccomp:unconfined]` are enabled):
   ```yaml
     bsc-01:
       image: rasti:${RASTI_VERSION:-0.1.0}
       pull_policy: never
       container_name: rasti-bsc-01
       restart: unless-stopped
       network_mode: host
       privileged: true
       security_opt:
         - seccomp:unconfined
       environment:
         RASTI_NODE_NAME: "BSC-SIM-01"
         RASTI_OPC: "702"
         RASTI_HTTP_URI: "0.0.0.0:4005"
         RASTI_MONGO_URI: "mongodb://127.0.0.1:27017"
         RASTI_LINK_1_LOCAL_PORT: "9001"
         RUST_LOG: "info,rasti=debug"
   ```

### Step 4: Recreate Containers & Confirm `M3UA: ASP ACTIVE`
Apply your updated network settings and watch the live log:

```bash
podman-compose -f docker/docker-compose.yml up -d --force-recreate rnc-01 bsc-01
tail -f etc/instances/bsc-01/var/log/rasti.log
```

**Success indicator:** Wait until you see these exact lines in the log (press `Ctrl+C` to exit `tail`):
```text
INFO rasti::transport::sctp: SCTP client association established link_id=1
INFO rasti::sigtran::m3ua: [ <<< SS7  ] M3UA: ASP ACTIVE Confirmed!
```

### Step 5: Fire Your First End-to-End Locate Request
With `M3UA: ASP ACTIVE Confirmed!` in the log, send a test locate trigger using the bundled helper script:

```bash
# Test BSC scenario (simulationId: 2)
./tools/rasti-locate.sh --simulationId 2 --type bsc --port 4005

# Test RNC scenario (simulationId: 1)
./tools/rasti-locate.sh --simulationId 1 --type rnc --port 4006
```

If RASTI returns `HTTP 200 OK` with `uePositionEstimate` (latitude/longitude coordinates) and `userError: 0`, your deployment is 100% operational.

---

## 7. Frequently Asked Questions (FAQ) & Troubleshooting

### Q1: `SCTP dial failed ... Protocol not available (os error 92)` (`ENOPROTOOPT`)
There are two distinct causes for `os error 92`:
1. **Local host `sctp` module not loaded or Podman seccomp blocking SCTP syscalls:**
   * Verify `lsmod | grep sctp` on the host (`sudo modprobe sctp` if empty).
   * Ensure `privileged: true` and `security_opt: ["seccomp:unconfined"]` are present on the service in `docker/docker-compose.yml`.
2. **Remote peer (e.g., iSMLC / SAS) returning `ICMP protocol 132 unreachable`:**
   * Run `sudo tcpdump -i any host <PEER_IP> -n -c 4`. If you see `Out IP ... sctp [INIT]` followed by `In IP <PEER_IP> > <LOCAL_IP>: ICMP ... protocol 132 unreachable`, the peer server is rejecting SCTP.
   * On the peer VM: ensure its SCTP stack/daemon (e.g., Dialogic `gctload`/`sctpd` or kernel `sctp`) is running, reloaded with your host IP, and not blocked by `firewalld` or `nftables`.

### Q2: I edited `opc` or `local_port` in `conf/rasti.bsc.toml`, why is the container still using the old value?
Environment variables under `environment:` in `docker/docker-compose.yml` (`RASTI_OPC`, `RASTI_LINK_1_LOCAL_PORT`, `RASTI_HTTP_URI`) take precedence over `.toml` files. Update those variables in `docker/docker-compose.yml` and run `podman-compose -f docker/docker-compose.yml up -d --force-recreate`.

### Q3: `etc/instances/bsc-01/var/log/rasti.log` is empty or stops updating
Check `[log]` in `conf/rasti.bsc.toml`. The `path` inside the container must be set to `path = "/app/var/log/rasti.log"` so it writes into the mounted volume (`/app/var/log` -> `etc/instances/bsc-01/var/log`). Restart the container after updating `path`.

### Q4: `podman-compose up` tries to pull `rasti:version` from Podman Hub (`pull access denied`)
Ensure `pull_policy: never` is set on both `rnc-01` and `bsc-01` in `docker/docker-compose.yml` so Podman Compose always uses the locally built `rasti` image.

### Q5: `Failed creating log directory '/app/var/log': Permission denied` when running `./bin/rasti` directly on the host
`/app/var/log` is the container mount path. When running `./bin/rasti` manually outside Podman for debugging, either run with `sudo ./bin/rasti conf/rasti.bsc.toml` or temporarily set `path = "var/log/rasti.log"` in your local `.toml` file.

### Q6: `modprobe: FATAL: Module sctp not found in directory /lib/modules/...` during `install.sh`
This happens when the VM is running an older kernel (e.g., `el9_8`) and `dnf` installs `kernel-modules-extra` for a newer kernel (`el9_9`). Reboot the VM (`sudo reboot`) so it boots into the newly installed kernel, then re-run `./tools/install.sh`.
