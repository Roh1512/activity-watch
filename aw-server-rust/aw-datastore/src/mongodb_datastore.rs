#[cfg(feature = "mongodb_support")]
use std::collections::HashMap;

#[cfg(feature = "mongodb_support")]
use chrono::{DateTime, Utc};

#[cfg(feature = "mongodb_support")]
use mongodb::{
    bson::{doc, Document},
    options::{ClientOptions, IndexOptions},
    Client, Collection, Database,
};

#[cfg(feature = "mongodb_support")]
use serde_json::{Map, Value};

#[cfg(feature = "mongodb_support")]
use aw_models::{Bucket, BucketMetadata, Event};

#[cfg(feature = "mongodb_support")]
use super::DatastoreError;

#[cfg(feature = "mongodb_support")]
pub struct MongoDBDatastore {
    db: Database,
    #[allow(dead_code)]
    client: Client,
}

#[cfg(feature = "mongodb_support")]
impl MongoDBDatastore {
    pub async fn new(connection_string: &str, db_name: &str) -> Result<Self, DatastoreError> {
        let client_options = ClientOptions::parse(connection_string)
            .await
            .map_err(|e| DatastoreError::InternalError(format!("Failed to parse MongoDB URI: {}", e)))?;

        let client = Client::with_options(client_options)
            .map_err(|e| DatastoreError::InternalError(format!("Failed to create MongoDB client: {}", e)))?;

        let db = client.database(db_name);

        // Create indexes
        Self::create_indexes(&db).await?;

        Ok(MongoDBDatastore { db, client })
    }

    async fn create_indexes(db: &Database) -> Result<(), DatastoreError> {
        // Index on buckets collection
        let buckets: Collection<Document> = db.collection("buckets");
        let bucket_index = doc! {
            "name": 1,
        };
        buckets
            .create_index(
                mongodb::IndexModel::builder()
                    .keys(bucket_index)
                    .options(IndexOptions::builder().unique(true).build())
                    .build(),
                None,
            )
            .await
            .map_err(|e| DatastoreError::InternalError(format!("Failed to create bucket index: {}", e)))?;

        // Index on events collection
        let events: Collection<Document> = db.collection("events");
        
        // Index for bucket_id
        let event_bucket_index = doc! {
            "bucket_id": 1,
        };
        events
            .create_index(
                mongodb::IndexModel::builder()
                    .keys(event_bucket_index)
                    .build(),
                None,
            )
            .await
            .map_err(|e| DatastoreError::InternalError(format!("Failed to create event bucket index: {}", e)))?;

        // Index for timestamp
        let event_timestamp_index = doc! {
            "timestamp": 1,
        };
        events
            .create_index(
                mongodb::IndexModel::builder()
                    .keys(event_timestamp_index)
                    .build(),
                None,
            )
            .await
            .map_err(|e| DatastoreError::InternalError(format!("Failed to create event timestamp index: {}", e)))?;

        // Compound index for bucket_id and timestamp
        let event_compound_index = doc! {
            "bucket_id": 1,
            "timestamp": -1,
        };
        events
            .create_index(
                mongodb::IndexModel::builder()
                    .keys(event_compound_index)
                    .build(),
                None,
            )
            .await
            .map_err(|e| DatastoreError::InternalError(format!("Failed to create event compound index: {}", e)))?;

        // Index on users collection
        let users: Collection<Document> = db.collection("users");
        let user_email_index = doc! {
            "email": 1,
        };
        users
            .create_index(
                mongodb::IndexModel::builder()
                    .keys(user_email_index)
                    .options(IndexOptions::builder().unique(true).build())
                    .build(),
                None,
            )
            .await
            .map_err(|e| DatastoreError::InternalError(format!("Failed to create user email index: {}", e)))?;

        // Index on admins collection
        let admins: Collection<Document> = db.collection("admins");
        let admin_username_index = doc! {
            "username": 1,
        };
        admins
            .create_index(
                mongodb::IndexModel::builder()
                    .keys(admin_username_index)
                    .options(IndexOptions::builder().unique(true).build())
                    .build(),
                None,
            )
            .await
            .map_err(|e| DatastoreError::InternalError(format!("Failed to create admin username index: {}", e)))?;

        Ok(())
    }

    pub async fn create_bucket(
        &self,
        bucket_id: &str,
        bucket_type: &str,
        client: &str,
        hostname: &str,
        created: DateTime<Utc>,
        data: Option<Map<String, Value>>,
        user_id: Option<String>,
    ) -> Result<(), DatastoreError> {
        let buckets: Collection<Document> = self.db.collection("buckets");

        let data_map = data.unwrap_or_else(Map::new);
        let mut doc = doc! {
            "name": bucket_id,
            "type": bucket_type,
            "client": client,
            "hostname": hostname,
            "created": created.to_rfc3339(),
            "data": mongodb::bson::to_bson(&data_map)
                .map_err(|e| DatastoreError::InternalError(format!("Failed to serialize data: {}", e)))?,
        };

        if let Some(uid) = user_id {
            doc.insert("user_id", uid);
        }

        buckets
            .insert_one(doc, None)
            .await
            .map_err(|e| {
                if e.to_string().contains("duplicate key") {
                    DatastoreError::BucketAlreadyExists(bucket_id.to_string())
                } else {
                    DatastoreError::InternalError(format!("Failed to create bucket: {}", e))
                }
            })?;

        Ok(())
    }

    pub async fn delete_bucket(&self, bucket_id: &str) -> Result<(), DatastoreError> {
        let buckets: Collection<Document> = self.db.collection("buckets");
        let events: Collection<Document> = self.db.collection("events");

        // First check if bucket exists
        let filter = doc! { "name": bucket_id };
        let bucket = buckets
            .find_one(filter.clone(), None)
            .await
            .map_err(|e| DatastoreError::InternalError(format!("Failed to find bucket: {}", e)))?;

        if bucket.is_none() {
            return Err(DatastoreError::NoSuchBucket(bucket_id.to_string()));
        }

        // Delete all events in the bucket
        let events_filter = doc! { "bucket_id": bucket_id };
        events
            .delete_many(events_filter, None)
            .await
            .map_err(|e| DatastoreError::InternalError(format!("Failed to delete events: {}", e)))?;

        // Delete the bucket
        buckets
            .delete_one(filter, None)
            .await
            .map_err(|e| DatastoreError::InternalError(format!("Failed to delete bucket: {}", e)))?;

        Ok(())
    }

    pub async fn get_buckets(&self) -> Result<HashMap<String, Bucket>, DatastoreError> {
        let buckets: Collection<Document> = self.db.collection("buckets");

        let mut cursor = buckets
            .find(None, None)
            .await
            .map_err(|e| DatastoreError::InternalError(format!("Failed to get buckets: {}", e)))?;

        let mut result = HashMap::new();

        use futures::stream::StreamExt;
        while let Some(doc) = cursor.next().await {
            let doc = doc.map_err(|e| DatastoreError::InternalError(format!("Failed to read bucket: {}", e)))?;
            
            let name = doc.get_str("name").unwrap_or("").to_string();
            let bucket_type = doc.get_str("type").unwrap_or("").to_string();
            let client = doc.get_str("client").unwrap_or("").to_string();
            let hostname = doc.get_str("hostname").unwrap_or("").to_string();
            let created_str = doc.get_str("created").unwrap_or("");
            let created = DateTime::parse_from_rfc3339(created_str)
                .map(|dt| Some(dt.with_timezone(&Utc)))
                .unwrap_or(None);

            let data: Map<String, Value> = if let Some(data_bson) = doc.get("data") {
                mongodb::bson::from_bson(data_bson.clone())
                    .unwrap_or_else(|_| Map::new())
            } else {
                Map::new()
            };

            let bucket = Bucket {
                bid: None,
                id: name.clone(),
                _type: bucket_type,
                client,
                hostname,
                created,
                data,
                metadata: BucketMetadata::default(),
                events: None,
                last_updated: None,
            };

            result.insert(name, bucket);
        }

        Ok(result)
    }

    pub async fn get_bucket(&self, bucket_id: &str) -> Result<Bucket, DatastoreError> {
        let buckets: Collection<Document> = self.db.collection("buckets");

        let filter = doc! { "name": bucket_id };
        let doc = buckets
            .find_one(filter, None)
            .await
            .map_err(|e| DatastoreError::InternalError(format!("Failed to find bucket: {}", e)))?
            .ok_or_else(|| DatastoreError::NoSuchBucket(bucket_id.to_string()))?;

        let name = doc.get_str("name").unwrap_or("").to_string();
        let bucket_type = doc.get_str("type").unwrap_or("").to_string();
        let client = doc.get_str("client").unwrap_or("").to_string();
        let hostname = doc.get_str("hostname").unwrap_or("").to_string();
        let created_str = doc.get_str("created").unwrap_or("");
        let created = DateTime::parse_from_rfc3339(created_str)
            .map(|dt| Some(dt.with_timezone(&Utc)))
            .unwrap_or(None);

        let data: Map<String, Value> = if let Some(data_bson) = doc.get("data") {
            mongodb::bson::from_bson(data_bson.clone())
                .unwrap_or_else(|_| Map::new())
        } else {
            Map::new()
        };

        Ok(Bucket {
            bid: None,
            id: name,
            _type: bucket_type,
            client,
            hostname,
            created,
            data,
            metadata: BucketMetadata::default(),
            events: None,
            last_updated: None,
        })
    }

    pub async fn insert_events(
        &self,
        bucket_id: &str,
        events: Vec<Event>,
    ) -> Result<Vec<Event>, DatastoreError> {
        let events_collection: Collection<Document> = self.db.collection("events");

        let mut inserted_events = Vec::new();

        for event in events {
            let doc = doc! {
                "bucket_id": bucket_id,
                "timestamp": event.timestamp.to_rfc3339(),
                "duration": event.duration.num_seconds() as f64 + event.duration.num_nanoseconds().unwrap_or(0) as f64 / 1_000_000_000.0,
                "data": mongodb::bson::to_bson(&event.data)
                    .map_err(|e| DatastoreError::InternalError(format!("Failed to serialize event data: {}", e)))?,
            };

            let result = events_collection
                .insert_one(doc, None)
                .await
                .map_err(|e| DatastoreError::InternalError(format!("Failed to insert event: {}", e)))?;

            let inserted_id = result.inserted_id.as_object_id()
                .map(|oid| oid.to_hex())
                .unwrap_or_default();

            let mut event_with_id = event.clone();
            event_with_id.id = Some(inserted_id.parse::<i64>().unwrap_or(0));
            inserted_events.push(event_with_id);
        }

        Ok(inserted_events)
    }

    pub async fn get_events(
        &self,
        bucket_id: &str,
        start: Option<DateTime<Utc>>,
        end: Option<DateTime<Utc>>,
        limit: Option<i64>,
    ) -> Result<Vec<Event>, DatastoreError> {
        let events: Collection<Document> = self.db.collection("events");

        let mut filter = doc! { "bucket_id": bucket_id };

        if start.is_some() || end.is_some() {
            let mut timestamp_filter = doc! {};
            if let Some(start_time) = start {
                timestamp_filter.insert("$gte", start_time.to_rfc3339());
            }
            if let Some(end_time) = end {
                timestamp_filter.insert("$lte", end_time.to_rfc3339());
            }
            filter.insert("timestamp", timestamp_filter);
        }

        let options = mongodb::options::FindOptions::builder()
            .sort(doc! { "timestamp": -1 })
            .limit(limit)
            .build();

        let mut cursor = events
            .find(filter, options)
            .await
            .map_err(|e| DatastoreError::InternalError(format!("Failed to get events: {}", e)))?;

        let mut result = Vec::new();

        use futures::stream::StreamExt;
        while let Some(doc) = cursor.next().await {
            let doc = doc.map_err(|e| DatastoreError::InternalError(format!("Failed to read event: {}", e)))?;

            let timestamp_str = doc.get_str("timestamp").unwrap_or("");
            let timestamp = DateTime::parse_from_rfc3339(timestamp_str)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now());

            let duration_secs = doc.get_f64("duration").unwrap_or(0.0);
            let duration = chrono::Duration::nanoseconds((duration_secs * 1_000_000_000.0) as i64);

            let data: Map<String, Value> = if let Some(data_bson) = doc.get("data") {
                mongodb::bson::from_bson(data_bson.clone())
                    .unwrap_or_else(|_| Map::new())
            } else {
                Map::new()
            };

            let id = doc.get_object_id("_id")
                .map(|oid| oid.to_hex().parse::<i64>().unwrap_or(0))
                .ok();

            result.push(Event {
                id,
                timestamp,
                duration,
                data,
            });
        }

        Ok(result)
    }

    pub async fn get_event_count(
        &self,
        bucket_id: &str,
        start: Option<DateTime<Utc>>,
        end: Option<DateTime<Utc>>,
    ) -> Result<i64, DatastoreError> {
        let events: Collection<Document> = self.db.collection("events");

        let mut filter = doc! { "bucket_id": bucket_id };

        if start.is_some() || end.is_some() {
            let mut timestamp_filter = doc! {};
            if let Some(start_time) = start {
                timestamp_filter.insert("$gte", start_time.to_rfc3339());
            }
            if let Some(end_time) = end {
                timestamp_filter.insert("$lte", end_time.to_rfc3339());
            }
            filter.insert("timestamp", timestamp_filter);
        }

        let count = events
            .count_documents(filter, None)
            .await
            .map_err(|e| DatastoreError::InternalError(format!("Failed to count events: {}", e)))?;

        Ok(count as i64)
    }

    pub fn get_database(&self) -> &Database {
        &self.db
    }
}
