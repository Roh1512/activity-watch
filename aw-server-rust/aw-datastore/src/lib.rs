#[macro_use]
extern crate log;

#[macro_export]
macro_rules! json_map {
    { $( $key:literal : $value:expr),* } => {{
        use serde_json::Value;
        use serde_json::map::Map;
        #[allow(unused_mut)]
        let mut map : Map<String, Value> = Map::new();
        $(
          map.insert( $key.to_string(), json!($value) );
        )*
        map
    }};
}

mod datastore;
mod legacy_import;
mod worker;

#[cfg(feature = "mongodb_support")]
pub mod mongodb_datastore;

pub use self::datastore::DatastoreInstance;
pub use self::worker::Datastore;

#[cfg(feature = "mongodb_support")]
pub use self::mongodb_datastore::MongoDBDatastore;

#[derive(Debug, Clone)]
pub enum DatastoreMethod {
    Memory(),
    File(String),
    #[cfg(feature = "mongodb_support")]
    MongoDB(String, String), // connection_string, database_name
}

/* TODO: Implement this as a proper error */
#[derive(Debug, Clone)]
pub enum DatastoreError {
    NoSuchBucket(String),
    BucketAlreadyExists(String),
    NoSuchKey(String),
    MpscError,
    InternalError(String),
    // Errors specific to when migrate is disabled
    Uninitialized(String),
    OldDbVersion(String),
}
