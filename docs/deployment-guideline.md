# RASTI — Deployment Guideline (Rocky Linux 9.9)

This document provides step-by-step instructions to provision a clean **Rocky Linux 9.9** virtual machine from scratch, configure kernel SCTP support, deploy **RASTI** (RNC/BSC SIGTRAN & RAN Simulator) alongside **MongoDB** using Docker Compose, seed simulation scenarios, and execute an end-to-end HTTP trigger test.

---

## 1. Host Prerequisites & OS Preparation (Rocky Linux 9.9)

### 1.1 Enable Kernel `sctp` Module
Docker containers share the host Linux kernel. The `sctp` kernel module must be loaded and persisted on the Rocky Linux 9.9 host before starting any RASTI containers.

```bash
# Load the sctp kernel module immediately and configure auto-load at boot
sudo modprobe sctp
echo "sctp" | sudo tee /etc/modules-load.d/sctp.conf

# Verify that the module is active
lsmod | grep sctp
```

### 1.2 Install Docker Engine & Docker Compose Plugin
Run the following commands on a clean Rocky Linux 9.9 host:

```bash
sudo dnf install -y dnf-plugins-core tar gzip curl jq
sudo dnf config-manager --add-repo https://docker.com
sudo dnf install -y docker-ce docker-ce-cli containerd.io docker-compose-plugin

sudo systemctl enable --now docker
sudo usermod -aG docker \$USER
newgrp docker
```

### 1.3 [OPTIONAL - Can be skipped] Configure Host Firewall (`firewalld`)
Allow inbound/outbound **SCTP** traffic (for SIGTRAN M3UA links to STP/SAS/SMLC) and **TCP** traffic (for the HTTP Control Plane gateway):

```bash
# Default ports for 1 RNC instance (HTTP 4001, SCTP 29051) and 1 BSC instance (HTTP 4101, SCTP 29151)
sudo firewall-cmd --permanent --add-port=4001/tcp
sudo firewall-cmd --permanent --add-port=4101/tcp
sudo firewall-cmd --permanent --add-port=29051/sctp
sudo firewall-cmd --permanent --add-port=29151/sctp
sudo firewall-cmd --reload
```

*(Note: When scaling to multiple instances, open the corresponding TCP/SCTP port ranges defined in `docker/docker-compose.yml`.)*

---

## 2. Package Extraction & Network Configuration

### 2.1 Verify and Extract the Release Archive
Upload `rasti-<VERSION>-linux-x86_64.tar.bz2` and its `.md5` checksum file to your deployment directory (e.g., `/srv/rasti/`):

```bash
mkdir -p /srv/rasti && cd /srv/rasti
md5sum -c rasti-0.1.0-linux-x86_64.tar.bz2.md5sum
tar -xf rasti-0.1.0-linux-x86_64.tar.bz2
cd rasti-0.1.0
```

### 2.2 Configure SIGTRAN / SS7 Parameters
Edit the base configuration templates to match your lab STP / SAS / SMLC routing plan:
* **`conf/rasti.rnc.toml`** — RNC simulator template (PCAP / SSN 249)
* **`conf/rasti.bsc.toml`** — BSC simulator template (BSSMAP-LE / SSN 250)

Key parameters to verify in both files:

```toml
[log]
path = "/app/var/log/rasti.log"
rotate_size_mb = 10

[mongo]
mongo_uri = "mongodb://127.0.0.1:27017"
mongo_db_name = "smlc_resp_db"

[mongo.collections]
rncSubscriberLocation = "subscriber_data_rnc"
bscSubscriberLocation = "subscriber_data_bsc"

[sctp]
heartbeat_ms = 50000

[[sctp.links]]
link_id = 1
mode = "C"                          # "C" = Client (initiate SCTP), "S" = Server
local_ips = ["192.168.57.14"]       # Host NIC IP address on Rocky Linux 9.9
local_port = 29051
remote_ips = ["192.168.57.11"]      # Peer STP / SAS / SMLC IP address
remote_port = 2905

[m3ua.local_as]
opc = 1001                          # Originating Point Code (OPC) for RASTI
ni = 2                              # Network Indicator (2 = National)

[[m3ua.remote_as]]
ras_id = 1
route_type = "rncSubscriberLocation"
dpc = 2001                          # Destination Point Code (DPC) for SAS / SMLC
routing_context = 100
link_ids = [1]
```

---

## 3. Build & Start Containers (`rasti-mongo`, `rnc-01`, `bsc-01`)

### 3.1 Prepare Persistent Host Directories
Create the persistent data and per-instance log directories prior to starting Compose:

```bash
mkdir -p data/mongo backups instances/rnc-01/var/log instances/bsc-01/var/log
```

### 3.2 Build Image and Launch Stack
```bash
docker compose -f docker/docker-compose.yml up -d --build
```

### 3.3 Verify Container Health & M3UA Handshake
```bash
docker compose -f docker/docker-compose.yml ps
docker logs -f rasti-rnc-01
```

Expected startup log indicators:
* `[ <<< SS7  ] M3UA: ASP ACTIVE Confirmed!`
* `RASTI HTTP gateway online addr=0.0.0.0:4001 endpoint=/api/v1/locate`

Per-instance physical log files are simultaneously written to the host at:
* `instances/rnc-01/var/log/rasti.log`
* `instances/bsc-01/var/log/rasti.log`

---

## 4. Initialize MongoDB (`smlc_resp_db`) & Seed Scenarios

Use the bundled management script `scripts/mongo-seed.sh` to create the `smlc_resp_db` database, create unique indexes on `subscriber_data_rnc` and `subscriber_data_bsc`, and load the default simulation scenarios:

```bash
./scripts/mongo-seed.sh init
```

### Additional Scenario Management Commands
* **Export / Dump all scenarios to JSON:**
  ```bash
  ./scripts/mongo-seed.sh dump
  # Output saved to: backups/rasti-YYYYMMDD-HHMMSS/
  ```
* **Restore scenarios from a backup directory:**
  ```bash
  ./scripts/mongo-seed.sh restore backups/rasti-20261221-225700
  ```

---

## 5. End-to-End Verification (HTTP Trigger Execution)

### 5.1 Test RNC Scenario (`simulationId: 1` — Native PCAP APER Codec)
```bash
curl -s -X POST http://127.0.0 \
  -H "Content-Type: application/json" \
  -d '{
    "version": "1.0",
    "uuid": "devops-smoke-rnc-01",
    "type": "rncSubscriberLocation",
    "param": {
      "simulationId": 1,
      "ismscDid": 1001
    }
  }' | jq .
```

### 5.2 Test BSC Scenario (`simulationId: 2` — BSSMAP-LE / BSSLAP TA)
```bash
curl -s -X POST http://127.0.0 \
  -H "Content-Type: application/json" \
  -d '{
    "version": "1.0",
    "uuid": "devops-smoke-bsc-02",
    "type": "bscSubscriberLocation",
    "param": {
      "simulationId": 2,
      "ismscDid": 1001
    }
  }' | jq .
```

### Expected Response (`HTTP 200 OK`)
```json
{
  "version": "1.1",
  "uuid": "devops-smoke-rnc-01",
  "requestUuid": "8d4a3f1e-9b2c-4e8a-a1d2-6c9f0b3e7a11",
  "type": "rncSubscriberLocation",
  "isAsync": false,
  "param": {
    "uePositionEstimate": {
      "typeOfShape": 1,
      "degreesOfLatitude": 0.620974,
      "degreesOfLongitude": 34.096627,
      "uncertaintyCode": 34,
      "uncertaintySemiMajor": 0,
      "uncertaintySemiMinor": 0,
      "orientationOfMajorAxis": 0,
      "altitude": 0,
      "uncertaintyAltitude": 0,
      "innerRadius": 0,
      "uncertaintyRadius": 0,
      "offsetAngle": 0,
      "includedAngle": 0,
      "confidence": 0,
      "gadPolygon": {}
    },
    "positionData": {
      "positioningMethodAndUsage": 18
    },
    "lcsCause": {},
    "userError": 0,
    "providerError": 0,
    "networkError": 0,
    "deliveryError": 0
  }
}
```

---

## 6. Scaling Multi-Instance Nodes (e.g., 10 RNC + 10 BSC)

Because `rasti` supports runtime environment variable overrides, DevOps can scale horizontally without rebuilding the image or duplicating `.toml` configuration files:

1. **Create a log directory for each additional instance:**
   ```bash
   mkdir -p instances/rnc-02/var/log instances/bsc-02/var/log
   ```

2. **Add the new service block to `docker/docker-compose.yml` with unique ports and OPC:**
   ```yaml
     rnc-02:
       image: rasti:\${RASTI_VERSION:-0.1.0}
       container_name: rasti-rnc-02
       restart: unless-stopped
       network_mode: host
       cap_add:
         - NET_ADMIN
         - NET_RAW
       depends_on:
         - rasti-mongo
         - rnc-01
       environment:
         RASTI_NODE_NAME: "RNC-SIM-02"
         RASTI_OPC: "1002"
         RASTI_HTTP_URI: "0.0.0.0:4002"
         RASTI_LINK_1_LOCAL_PORT: "29052"
       volumes:
         - ../conf/rasti.rnc.toml:/app/conf/rasti.toml:ro
         - ../instances/rnc-02/var/log:/app/var/log
   ```

3. **Start the new instance without disrupting active containers:**
   ```bash
   docker compose -f docker/docker-compose.yml up -d rnc-02
   ```

---

## 7. Troubleshooting

| Symptom | Root Cause | Resolution |
| :--- | :--- | :--- |
| `Protocol not supported (os error 93)` on startup | Kernel `sctp` module is not loaded on the host | Run `sudo modprobe sctp` on the Rocky Linux 9.9 host |
| SCTP association stuck in `CONNECTING` | Firewall blocking SCTP port or unreachable peer IP/port | Open the SCTP port in `firewalld` and verify peer connectivity |
| `M3UA: ASP ACTIVE` never appears | Mismatch in `opc`, `dpc`, `routing_context`, or `ni` with STP | Align `[m3ua]` values in `conf/*.toml` with STP AS/ASP configuration |
| HTTP `400 Bad Request` (`No MongoDB collection configured`) | Database `smlc_resp_db` not initialized or `simulationId` missing | Run `./scripts/mongo-seed.sh init` and verify documents in MongoDB |
