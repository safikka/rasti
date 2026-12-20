use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::Path;

use serde::Deserialize;

use crate::error::RastiError;

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub node_name: String,
    #[serde(default = "default_queue_size")]
    pub queue_size: usize,
    #[serde(default = "default_session_timeout")]
    pub session_timeout_sec: u64,
    #[serde(default)]
    pub log: LogConfig,
    pub http_server: HttpServerConfig,
    pub mongo: MongoConfig,
    pub sctp: SctpConfig,
    pub m3ua: M3uaConfig,
}

fn default_queue_size() -> usize {
    200_000
}

fn default_session_timeout() -> u64 {
    30
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct LogConfig {
    #[serde(default)]
    pub path: String,
    #[serde(default = "default_rotate_mb")]
    pub rotate_size_mb: usize,
}

fn default_rotate_mb() -> usize {
    10
}

#[derive(Debug, Clone, Deserialize)]
pub struct HttpServerConfig {
    pub http_uri: String,
    pub http_endpoint: String,
    #[serde(default = "default_http_timeout")]
    pub http_timeout_sec: u64,
    #[serde(default = "default_route_type")]
    pub default_route_type: String,
}

fn default_http_timeout() -> u64 {
    30
}

fn default_route_type() -> String {
    "rncSubscriberLocation".to_string()
}

#[derive(Debug, Clone, Deserialize)]
pub struct MongoConfig {
    pub mongo_uri: String,
    pub mongo_db_name: String,
    pub collections: HashMap<String, String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SctpConfig {
    #[serde(default = "default_heartbeat")]
    pub heartbeat_ms: u32,
    pub links: Vec<SctpLinkConfig>,
}

fn default_heartbeat() -> u32 {
    50_000
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub enum LinkMode {
    #[serde(rename = "C")]
    Client,
    #[serde(rename = "S")]
    Server,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SctpLinkConfig {
    pub link_id: u32,
    pub mode: LinkMode,
    #[serde(default)]
    pub local_ips: Vec<String>,
    pub local_port: u16,
    #[serde(default)]
    pub remote_ips: Vec<String>,
    #[serde(default)]
    pub remote_port: u16,
    #[serde(default)]
    pub comment: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct M3uaConfig {
    pub local_as: LocalAsConfig,
    pub remote_as: Vec<RemoteAsConfig>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LocalAsConfig {
    pub opc: u32,
    pub ni: u8,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RemoteAsConfig {
    pub ras_id: u32,
    pub route_type: String,
    pub dpc: u32,
    pub routing_context: u32,
    pub link_ids: Vec<u32>,
}

#[derive(Debug, Clone, Copy)]
pub struct TelcoRoute {
    pub link_id: u32,
    pub dpc: u32,
    pub routing_context: u32,
}

impl Config {
    pub fn load<P: AsRef<Path>>(path: P) -> Result<Self, RastiError> {
        let raw = fs::read_to_string(path.as_ref()).map_err(|e| {
            RastiError::Config(format!(
                "Failed to read config file '{}': {}",
                path.as_ref().display(),
                e
            ))
        })?;

        let mut cfg: Config = toml::from_str(&raw)
            .map_err(|e| RastiError::Config(format!("TOML syntax/schema error: {}", e)))?;

        cfg.apply_env_overrides()?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Override parameter via Env for scale container
    fn apply_env_overrides(&mut self) -> Result<(), RastiError> {
        if let Ok(val) = env::var("RASTI_NODE_NAME") {
            if !val.trim().is_empty() {
                self.node_name = val;
            }
        }
        if let Ok(val) = env::var("RASTI_OPC") {
            self.m3ua.local_as.opc = val
                .parse()
                .map_err(|_| RastiError::Config("Invalid RASTI_OPC value".into()))?;
        }
        if let Ok(val) = env::var("RASTI_HTTP_URI") {
            if !val.trim().is_empty() {
                self.http_server.http_uri = val;
            }
        }
        if let Ok(val) = env::var("RASTI_MONGO_URI") {
            if !val.trim().is_empty() {
                self.mongo.mongo_uri = val;
            }
        }

        // Override per link port/IP if set (ie. RASTI_LINK_1_LOCAL_PORT=9011)
        for link in &mut self.sctp.links {
            let port_key = format!("RASTI_LINK_{}_LOCAL_PORT", link.link_id);
            if let Ok(val) = env::var(&port_key) {
                link.local_port = val
                    .parse()
                    .map_err(|_| RastiError::Config(format!("Invalid {} value", port_key)))?;
            }

            let ips_key = format!("RASTI_LINK_{}_LOCAL_IPS", link.link_id);
            if let Ok(val) = env::var(&ips_key) {
                link.local_ips = val
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
            }
        }

        Ok(())
    }

    fn validate(&self) -> Result<(), RastiError> {
        if self.sctp.links.is_empty() {
            return Err(RastiError::Config(
                "At least one [[sctp.links]] entry must be configured".into(),
            ));
        }
        if self.m3ua.remote_as.is_empty() {
            return Err(RastiError::Config(
                "At least one [[m3ua.remote_as]] entry must be configured".into(),
            ));
        }
        Ok(())
    }

    /// Resolve LinkID, DPC, dan Routing Context based on `type` from request HTTP
    pub fn resolve_route(&self, route_type: &str) -> Result<TelcoRoute, RastiError> {
        let ras = self
            .m3ua
            .remote_as
            .iter()
            .find(|r| r.route_type == route_type)
            .ok_or_else(|| {
                RastiError::InvalidRequest(format!("No M3UA remote_as configured for type '{}'", route_type))
            })?;

        let link_id = *ras.link_ids.first().ok_or_else(|| {
            RastiError::Config(format!("RemoteAS {} has no link_ids configured", ras.ras_id))
        })?;

        Ok(TelcoRoute {
            link_id,
            dpc: ras.dpc,
            routing_context: ras.routing_context,
        })
    }

    /// Resolve nama collection name MongoDB based on `type` from request HTTP
    pub fn resolve_collection(&self, route_type: &str) -> Result<&str, RastiError> {
        self.mongo
            .collections
            .get(route_type)
            .map(|s| s.as_str())
            .ok_or_else(|| {
                RastiError::InvalidRequest(format!(
                    "No MongoDB collection configured for type '{}'",
                    route_type
                ))
            })
    }
}
