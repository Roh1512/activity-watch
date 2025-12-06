//! Admin initialization module
//! 
//! This module handles automatic creation of the admin account on server startup.
//! It reads credentials from environment variables and creates the admin in MongoDB
//! if no admin account exists.

use chrono::Utc;
use mongodb::{
    bson::{doc, Document},
    options::ClientOptions,
    Client,
};

use crate::auth::{hash_password, verify_password};
use aw_models::User;

const ENV_ADMIN_USERNAME: &str = "AW_ADMIN_USERNAME";
const ENV_ADMIN_PASSWORD: &str = "AW_ADMIN_PASSWORD";
const ENV_MONGODB_URI: &str = "MONGODB_URI";
const ENV_MONGODB_DB: &str = "MONGODB_DB";

/// Initialize admin account in MongoDB if it doesn't exist
/// 
/// This function:
/// 1. Reads admin credentials from environment variables
/// 2. Connects to MongoDB
/// 3. Checks if any admin exists
/// 4. If no admin exists, creates one with hashed password
pub async fn init_admin() -> Result<(), String> {
    // Read environment variables
    let username = match std::env::var(ENV_ADMIN_USERNAME) {
        Ok(u) => u,
        Err(_) => {
            info!("No {} set, skipping admin initialization", ENV_ADMIN_USERNAME);
            return Ok(());
        }
    };

    let password = match std::env::var(ENV_ADMIN_PASSWORD) {
        Ok(p) => p,
        Err(_) => {
            warn!("{} is set but {} is not, skipping admin initialization", 
                  ENV_ADMIN_USERNAME, ENV_ADMIN_PASSWORD);
            return Ok(());
        }
    };

    let mongodb_uri = match std::env::var(ENV_MONGODB_URI) {
        Ok(uri) => uri,
        Err(_) => {
            info!("No {} set, skipping admin initialization (MongoDB not configured)", ENV_MONGODB_URI);
            return Ok(());
        }
    };

    let mongodb_db = std::env::var(ENV_MONGODB_DB)
        .unwrap_or_else(|_| "activitywatch".to_string());

    info!("Initializing admin account in MongoDB...");
    info!("MongoDB URI: {} (database: {})", mongodb_uri, mongodb_db);

    // Connect to MongoDB
    let mut client_options = ClientOptions::parse(&mongodb_uri)
        .await
        .map_err(|e| format!("Failed to parse MongoDB URI: {}. Check your MONGODB_URI in .env file.", e))?;

    // Set app name for connection tracking
    client_options.app_name = Some("ActivityWatch".to_string());

    let client = Client::with_options(client_options)
        .map_err(|e| format!("Failed to create MongoDB client: {}", e))?;
    
    // Test the connection
    client
        .database("admin")
        .run_command(mongodb::bson::doc! { "ping": 1 }, None)
        .await
        .map_err(|e| format!("Failed to connect to MongoDB: {}. Make sure MongoDB is running and the URI is correct.", e))?;
    
    info!("Successfully connected to MongoDB");

    let db = client.database(&mongodb_db);
    let admins = db.collection::<mongodb::bson::Document>("admins");

    // Check if any admin exists
    let existing_admin = admins
        .find_one(doc! {}, None)
        .await
        .map_err(|e| format!("Failed to query admins collection: {}", e))?;

    if existing_admin.is_some() {
        info!("Admin account already exists, skipping creation");
        return Ok(());
    }

    // Hash the password
    let password_hash = hash_password(&password)
        .map_err(|e| format!("Failed to hash password: {}", e))?;

    // Create admin document
    let admin_doc = doc! {
        "username": &username,
        "password_hash": &password_hash,
        "role": "SuperAdmin",
        "created_at": Utc::now().to_rfc3339(),
        "last_login": null,
    };

    // Insert admin
    admins
        .insert_one(admin_doc, None)
        .await
        .map_err(|e| format!("Failed to create admin: {}", e))?;

    info!("Successfully created admin account: {}", username);
    Ok(())
}

/// Verify admin credentials against MongoDB
/// 
/// Returns the admin's role if credentials are valid, None otherwise
pub async fn verify_admin_credentials(username: &str, password: &str) -> Result<Option<String>, String> {
    let mongodb_uri = match std::env::var(ENV_MONGODB_URI) {
        Ok(uri) => uri,
        Err(_) => return Err("MongoDB not configured".to_string()),
    };

    let mongodb_db = std::env::var(ENV_MONGODB_DB)
        .unwrap_or_else(|_| "activitywatch".to_string());

    let (_client, db) = connect_to_mongodb(&mongodb_uri, &mongodb_db).await?;
    let admins = db.collection::<Document>("admins");

    // Find admin by username
    let admin = admins
        .find_one(doc! { "username": username }, None)
        .await
        .map_err(|e| format!("Failed to query admin: {}. Check MongoDB authentication.", e))?;

    match admin {
        Some(admin_doc) => {
            let stored_hash = admin_doc.get_str("password_hash")
                .map_err(|_| "Invalid admin document: missing password_hash")?;
            
            // Verify password
            let is_valid = crate::auth::verify_password(password, stored_hash)
                .map_err(|e| format!("Failed to verify password: {}", e))?;

            if is_valid {
                let role = admin_doc.get_str("role")
                    .unwrap_or("Admin")
                    .to_string();
                
                // Update last_login
                let _ = admins.update_one(
                    doc! { "username": username },
                    doc! { "$set": { "last_login": Utc::now().to_rfc3339() } },
                    None,
                ).await;

                Ok(Some(role))
            } else {
                Ok(None)
            }
        }
        None => Ok(None),
    }
}

/// Helper function to connect to MongoDB (used for initialization)
async fn connect_to_mongodb(mongodb_uri: &str, mongodb_db: &str) -> Result<(Client, mongodb::Database), String> {
    let mut client_options = ClientOptions::parse(mongodb_uri)
        .await
        .map_err(|e| format!("Failed to parse MongoDB URI: {}", e))?;
    
    client_options.app_name = Some("ActivityWatch".to_string());

    let client = Client::with_options(client_options)
        .map_err(|e| format!("Failed to create MongoDB client: {}", e))?;
    
    // Test connection
    client
        .database("admin")
        .run_command(doc! { "ping": 1 }, None)
        .await
        .map_err(|e| format!("Failed to connect to MongoDB: {}. Make sure MongoDB is running and accessible.", e))?;

    let db = client.database(mongodb_db);
    Ok((client, db))
}

/// Helper function to get database from client
fn get_database(client: &Client, db_name: &str) -> mongodb::Database {
    client.database(db_name)
}

/// Get MongoDB client from ServerState or create new connection (fallback)
async fn get_mongodb_client_or_connect() -> Result<(Client, String), String> {
    let mongodb_uri = std::env::var(ENV_MONGODB_URI)
        .map_err(|_| "MongoDB not configured".to_string())?;
    let mongodb_db = std::env::var(ENV_MONGODB_DB)
        .unwrap_or_else(|_| "activitywatch".to_string());
    
    let (client, _db) = connect_to_mongodb(&mongodb_uri, &mongodb_db).await?;
    Ok((client, mongodb_db))
}

/// Insert a new user into MongoDB
pub async fn insert_user(user: &User, client: Option<&Client>, db_name: Option<&str>) -> Result<(), String> {
    let db = if let Some(client) = client {
        get_database(client, db_name.unwrap_or("activitywatch"))
    } else {
        let (client, db_name) = get_mongodb_client_or_connect().await?;
        get_database(&client, &db_name)
    };
    
    let users = db.collection::<Document>("users");

    // Check if user already exists
    let existing = users
        .find_one(doc! { "user_id": &user.user_id }, None)
        .await
        .map_err(|e| format!("Failed to query users: {}", e))?;

    if existing.is_some() {
        return Err("User already exists".to_string());
    }

    // Convert User to BSON document
    let user_doc = doc! {
        "user_id": &user.user_id,
        "name": &user.name,
        "email": &user.email,
        "department": &user.department,
        "employee_id": &user.employee_id,
        "manager": &user.manager,
        "registration_date": user.registration_date.to_rfc3339(),
        "last_active": user.last_active.map(|d| d.to_rfc3339()),
        "ip_address": &user.ip_address,
        "is_active": user.is_active,
        "user_token": &user.user_token,
        "hashed_password": &user.hashed_password,
    };

    users
        .insert_one(user_doc, None)
        .await
        .map_err(|e| format!("Failed to insert user: {}", e))?;

    info!("User inserted into MongoDB: {}", user.user_id);
    Ok(())
}

/// Get a user by user_id
pub async fn get_user_by_id(user_id: &str, client: Option<&Client>, db_name: Option<&str>) -> Result<Option<User>, String> {
    let db = if let Some(client) = client {
        get_database(client, db_name.unwrap_or("activitywatch"))
    } else {
        let (client, db_name) = get_mongodb_client_or_connect().await?;
        get_database(&client, &db_name)
    };
    
    let users = db.collection::<Document>("users");

    let user_doc = users
        .find_one(doc! { "user_id": user_id }, None)
        .await
        .map_err(|e| format!("Failed to query user: {}", e))?;

    match user_doc {
        Some(doc) => {
            let user = document_to_user(doc)?;
            Ok(Some(user))
        }
        None => Ok(None),
    }
}

/// Get a user by email
pub async fn get_user_by_email(email: &str, client: Option<&Client>, db_name: Option<&str>) -> Result<Option<User>, String> {
    let db = if let Some(client) = client {
        get_database(client, db_name.unwrap_or("activitywatch"))
    } else {
        let (client, db_name) = get_mongodb_client_or_connect().await?;
        get_database(&client, &db_name)
    };
    
    let users = db.collection::<Document>("users");

    let user_doc = users
        .find_one(doc! { "email": email }, None)
        .await
        .map_err(|e| format!("Failed to query user by email: {}", e))?;

    match user_doc {
        Some(doc) => {
            let user = document_to_user(doc)?;
            Ok(Some(user))
        }
        None => Ok(None),
    }
}

/// Update user's token (for login - generates new token)
pub async fn update_user_token(user_id: &str, new_hashed_token: &str, client: Option<&Client>, db_name: Option<&str>) -> Result<(), String> {
    let db = if let Some(client) = client {
        get_database(client, db_name.unwrap_or("activitywatch"))
    } else {
        let (client, db_name) = get_mongodb_client_or_connect().await?;
        get_database(&client, &db_name)
    };
    
    let users = db.collection::<Document>("users");

    let update_doc = doc! {
        "$set": {
            "user_token": new_hashed_token,
            "last_active": Utc::now().to_rfc3339(),
        }
    };

    users
        .update_one(doc! { "user_id": user_id }, update_doc, None)
        .await
        .map_err(|e| format!("Failed to update user token: {}", e))?;

    Ok(())
}

/// Verify user credentials (user_id and token)
pub async fn verify_user_credentials(user_id: &str, token: &str, client: Option<&Client>, db_name: Option<&str>) -> Result<bool, String> {
    match get_user_by_id(user_id, client, db_name).await? {
        Some(user) => {
            verify_password(token, &user.user_token)
                .map_err(|e| format!("Failed to verify token: {}", e))
        }
        None => Ok(false),
    }
}

/// Get all users
pub async fn get_all_users(client: Option<&Client>, db_name: Option<&str>) -> Result<Vec<User>, String> {
    let db = if let Some(client) = client {
        get_database(client, db_name.unwrap_or("activitywatch"))
    } else {
        let (client, db_name) = get_mongodb_client_or_connect().await?;
        get_database(&client, &db_name)
    };
    
    let users = db.collection::<Document>("users");

    let mut cursor = users
        .find(None, None)
        .await
        .map_err(|e| format!("Failed to query users: {}", e))?;

    let mut user_list = Vec::new();
    use futures::stream::StreamExt;
    
    while let Some(result) = cursor.next().await {
        match result {
            Ok(doc) => {
                if let Ok(user) = document_to_user(doc) {
                    user_list.push(user);
                }
            }
            Err(e) => warn!("Error reading user document: {}", e),
        }
    }

    Ok(user_list)
}

/// Update user's last active timestamp and IP
pub async fn update_user_activity(user_id: &str, ip_address: Option<String>, client: Option<&Client>, db_name: Option<&str>) -> Result<(), String> {
    let db = if let Some(client) = client {
        get_database(client, db_name.unwrap_or("activitywatch"))
    } else {
        let (client, db_name) = get_mongodb_client_or_connect().await?;
        get_database(&client, &db_name)
    };
    
    let users = db.collection::<Document>("users");

    let mut update_doc = doc! {
        "$set": {
            "last_active": Utc::now().to_rfc3339(),
        }
    };

    if let Some(ip) = ip_address {
        update_doc.get_document_mut("$set").unwrap().insert("ip_address", ip);
    }

    users
        .update_one(doc! { "user_id": user_id }, update_doc, None)
        .await
        .map_err(|e| format!("Failed to update user activity: {}", e))?;

    Ok(())
}

/// Helper function to convert MongoDB document to User struct
fn document_to_user(doc: Document) -> Result<User, String> {
    use chrono::DateTime;
    
    let user_id = doc.get_str("user_id")
        .map_err(|_| "Missing user_id")?
        .to_string();
    let name = doc.get_str("name")
        .map_err(|_| "Missing name")?
        .to_string();
    let email = doc.get_str("email")
        .map_err(|_| "Missing email")?
        .to_string();
    let department = doc.get_str("department").ok().map(|s| s.to_string());
    let employee_id = doc.get_str("employee_id").ok().map(|s| s.to_string());
    let manager = doc.get_str("manager").ok().map(|s| s.to_string());
    let registration_date = doc.get_str("registration_date")
        .ok()
        .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
        .map(|dt| dt.with_timezone(&Utc))
        .unwrap_or_else(Utc::now);
    let last_active = doc.get_str("last_active")
        .ok()
        .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
        .map(|dt| dt.with_timezone(&Utc));
    let ip_address = doc.get_str("ip_address").ok().map(|s| s.to_string());
    let is_active = doc.get_bool("is_active").unwrap_or(true);
    let user_token = doc.get_str("user_token")
        .map_err(|_| "Missing user_token")?
        .to_string();
    let hashed_password = doc.get_str("hashed_password")
        .ok()
        .map(|s| s.to_string())
        .unwrap_or_else(|| String::new()); // Default empty for backward compatibility

    Ok(User {
        id: None,
        user_id,
        name,
        email,
        department,
        employee_id,
        manager,
        registration_date,
        last_active,
        ip_address,
        is_active,
        user_token,
        hashed_password,
    })
}

