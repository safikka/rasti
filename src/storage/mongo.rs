use crate::config::MongoConfig;
use crate::error::RastiError;
use mongodb::{
    bson::{self, doc, Document},
    Client, Database,
};
use serde_json::Value;
use std::collections::HashMap;
use tracing::{debug, info};

#[derive(Clone)]
pub struct MongoRepo {
    db: Database,
}

impl MongoRepo {
    /// Connects to MongoDB, verifies connectivity with a ping, and checks configured collections.
    pub async fn connect(cfg: &MongoConfig) -> Result<Self, RastiError> {
        let client = Client::with_uri_str(&cfg.mongo_uri)
            .await
            .map_err(|e| RastiError::Database(format!("MongoDB client init failed: {e}")))?;

        let db = client.database(&cfg.mongo_db_name);

        db.run_command(doc! { "ping": 1 })
            .await
            .map_err(|e| RastiError::Database(format!("MongoDB ping failed: {e}")))?;

        let existing_colls = db
            .list_collection_names()
            .await
            .map_err(|e| RastiError::Database(format!("Failed listing collections: {e}")))?;

        for (route_type, coll_name) in &cfg.collections {
            if !existing_colls.contains(coll_name) {
                return Err(RastiError::Database(format!(
                    "Configured collection '{}' (for route '{}') not found in database '{}'",
                    coll_name, route_type, cfg.mongo_db_name
                )));
            }
        }

        info!(
            db = %cfg.mongo_db_name,
            collections = ?cfg.collections,
            "[ <<< DB   ] MongoDB connection and collections verified"
        );

        Ok(Self { db })
    }

    /// Fetches all scenario event blocks inside the "events" object for a given Simulation ID.
    pub async fn get_events_by_simulation_id(
        &self,
        collection_name: &str,
        simulation_id: i64,
    ) -> Result<HashMap<String, Value>, RastiError> {
        let coll = self.db.collection::<Document>(collection_name);

        let filter = doc! {
            "$or": [
                { "simulationId": simulation_id },
                { "simulation_id": simulation_id },
                { "simulationId": simulation_id as i32 },
                { "simulation_id": simulation_id as i32 },
            ]
        };

        let doc = coll
            .find_one(filter)
            .await
            .map_err(|e| RastiError::Database(format!("MongoDB query failed: {e}")))?
            .ok_or_else(|| {
                RastiError::InvalidRequest(format!(
                    "SimulationID {} not found in collection '{}'",
                    simulation_id, collection_name
                ))
            })?;

        let json_val: Value = bson::from_bson(bson::Bson::Document(doc))
            .map_err(|e| RastiError::Internal(format!("BSON to JSON conversion failed: {e}")))?;

        let source_obj = json_val
            .get("events")
            .and_then(|v| v.as_object())
            .or_else(|| json_val.as_object());

        let mut events = HashMap::new();
        if let Some(obj) = source_obj {
            for (k, v) in obj {
                events.insert(k.clone(), v.clone());
            }
        }

        debug!(
            collection = %collection_name,
            simulation_id,
            "[ <<< DB   ] Fetched simulation scenario"
        );

        Ok(events)
    }
}
