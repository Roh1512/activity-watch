use rocket::http::Status;
use rocket::serde::json::Json;
use rocket::State;

use crate::auth::{generate_jwt, AdminAuth};
use crate::admin_init::{verify_admin_credentials, get_all_users as get_users_from_db, get_user_by_id};
use aw_models::{AdminLogin, AdminLoginResponse, AdminRole, UserActivitySummary, DashboardStats, Event, User};

use super::{ServerState, HttpErrorJson};

use chrono::{Duration, Utc, DateTime};

// Admin login endpoint
#[post("/admin/login", data = "<login>")]
pub async fn admin_login(
    login: Json<AdminLogin>,
    _state: &State<ServerState>,
) -> Result<Json<AdminLoginResponse>, Status> {
    info!("Admin login attempt: {}", login.username);

    // Verify credentials against MongoDB
    match verify_admin_credentials(&login.username, &login.password).await {
        Ok(Some(role_str)) => {
            // Parse role from string
            let role = match role_str.as_str() {
                "SuperAdmin" => AdminRole::SuperAdmin,
                "Admin" => AdminRole::Admin,
                "Viewer" => AdminRole::Viewer,
                _ => AdminRole::Admin,
            };

            // Generate JWT token
            let token = generate_jwt(&login.username, role.clone())
                .map_err(|e| {
                    error!("Failed to generate JWT: {:?}", e);
                    Status::InternalServerError
                })?;

            let expires_at = Utc::now()
                .checked_add_signed(Duration::hours(1))
                .expect("Failed to create expiration time");

            info!("Admin login successful: {}", login.username);

            Ok(Json(AdminLoginResponse {
                token,
                username: login.username.clone(),
                role,
                expires_at,
            }))
        }
        Ok(None) => {
            warn!("Admin login failed - invalid credentials: {}", login.username);
            Err(Status::Unauthorized)
        }
        Err(e) => {
            error!("Admin login error: {}", e);
            Err(Status::InternalServerError)
        }
    }
}

// Get all users (admin only)
#[get("/admin/users")]
pub async fn get_all_users(
    _admin: AdminAuth,
    state: &State<ServerState>,
) -> Result<Json<Vec<UserActivitySummary>>, HttpErrorJson> {
    info!("Admin fetching all users");

    let client = state.mongodb_client.as_ref().map(|c| c.as_ref());
    let db_name = Some(state.mongodb_db_name.as_str());
    match get_users_from_db(client, db_name).await {
        Ok(users) => {
            // Get all buckets from SQLite datastore
            let datastore = endpoints_get_lock!(state.datastore);
            let all_buckets = match datastore.get_buckets() {
                Ok(buckets) => buckets,
                Err(e) => {
                    error!("Failed to get buckets from datastore: {:?}", e);
                    return Err(HttpErrorJson::new(Status::InternalServerError, format!("Failed to get buckets: {:?}", e)));
                }
            };
            
            // Convert User to UserActivitySummary with bucket data
            let summaries: Vec<UserActivitySummary> = users
                .into_iter()
                .map(|user| {
                    // Find buckets for this user (pattern: *_{user_id}_*)
                    let user_buckets: Vec<String> = all_buckets
                        .keys()
                        .filter(|bucket_id| bucket_id.contains(&user.user_id))
                        .cloned()
                        .collect();
                    
                    // Count total events across all user buckets
                    let total_events: i64 = user_buckets
                        .iter()
                        .map(|bucket_id| {
                            match datastore.get_event_count(bucket_id, None, None) {
                                Ok(count) => count,
                                Err(e) => {
                                    warn!("Failed to get event count for bucket {}: {:?}", bucket_id, e);
                                    0
                                }
                            }
                        })
                        .sum();
                    
                    UserActivitySummary {
                        user_id: user.user_id,
                        name: user.name,
                        email: user.email,
                        department: user.department,
                        last_active: user.last_active,
                        ip_address: user.ip_address,
                        is_active: user.is_active,
                        total_events,
                        buckets: user_buckets,
                    }
                })
                .collect();
            
            info!("Found {} users", summaries.len());
            Ok(Json(summaries))
        }
        Err(e) => {
            error!("Failed to fetch users: {}", e);
            Err(HttpErrorJson::new(Status::InternalServerError, e))
        }
    }
}

// Get specific user's activity
#[get("/admin/users/<user_id>/activity?<start>&<end>")]
pub async fn get_user_activity(
    user_id: String,
    start: Option<String>,
    end: Option<String>,
    _admin: AdminAuth,
    state: &State<ServerState>,
) -> Result<Json<UserActivitySummary>, HttpErrorJson> {
    info!("Admin fetching activity for user: {} (start: {:?}, end: {:?})", user_id, start, end);

    use crate::admin_init::get_user_by_id;
    
    let client = state.mongodb_client.as_ref().map(|c| c.as_ref());
    let db_name = Some(state.mongodb_db_name.as_str());
    match get_user_by_id(&user_id, client, db_name).await {
        Ok(Some(user)) => {
            // Query buckets and events from SQLite datastore
            let datastore = endpoints_get_lock!(state.datastore);
            let all_buckets = match datastore.get_buckets() {
                Ok(buckets) => buckets,
                Err(e) => {
                    error!("Failed to get buckets from datastore: {:?}", e);
                    return Err(HttpErrorJson::new(Status::InternalServerError, format!("Failed to get buckets: {:?}", e)));
                }
            };
            
            // Find buckets for this user
            let user_buckets: Vec<String> = all_buckets
                .keys()
                .filter(|bucket_id| bucket_id.contains(&user_id))
                .cloned()
                .collect();
            
            // Parse date range if provided
            let start_time = start
                .and_then(|s| DateTime::parse_from_rfc3339(&s).ok())
                .map(|dt| dt.with_timezone(&Utc));
            let end_time = end
                .and_then(|s| DateTime::parse_from_rfc3339(&s).ok())
                .map(|dt| dt.with_timezone(&Utc));
            
            // Count events in user's buckets within date range
            let total_events: i64 = user_buckets
                .iter()
                .map(|bucket_id| {
                    match datastore.get_event_count(bucket_id, start_time, end_time) {
                        Ok(count) => count,
                        Err(e) => {
                            warn!("Failed to get event count for bucket {}: {:?}", bucket_id, e);
                            0
                        }
                    }
                })
                .sum();
            
            info!("Found {} buckets with {} events for user {}", user_buckets.len(), total_events, user_id);
            
            Ok(Json(UserActivitySummary {
                user_id: user.user_id,
                name: user.name,
                email: user.email,
                department: user.department,
                last_active: user.last_active,
                ip_address: user.ip_address,
                is_active: user.is_active,
                total_events,
                buckets: user_buckets,
            }))
        }
        Ok(None) => {
            warn!("User not found: {}", user_id);
            Err(HttpErrorJson::new(Status::NotFound, "User not found".to_string()))
        }
        Err(e) => {
            error!("Failed to fetch user activity: {}", e);
            Err(HttpErrorJson::new(Status::InternalServerError, e))
        }
    }
}

// Get user's events (AFK or window activity)
#[get("/admin/users/<user_id>/events?<start>&<end>&<event_type>&<limit>")]
pub async fn get_user_events(
    user_id: String,
    start: Option<String>,
    end: Option<String>,
    event_type: Option<String>,
    limit: Option<u64>,
    _admin: AdminAuth,
    state: &State<ServerState>,
) -> Result<Json<Vec<Event>>, HttpErrorJson> {
    info!("Admin fetching events for user: {} (type: {:?}, start: {:?}, end: {:?})", user_id, event_type, start, end);

    use crate::admin_init::get_user_by_id;
    
    let client = state.mongodb_client.as_ref().map(|c| c.as_ref());
    let db_name = Some(state.mongodb_db_name.as_str());
    
    // Verify user exists
    match get_user_by_id(&user_id, client, db_name).await {
        Ok(Some(_user)) => {
            // Query buckets from datastore
            let datastore = endpoints_get_lock!(state.datastore);
            let all_buckets = match datastore.get_buckets() {
                Ok(buckets) => buckets,
                Err(e) => {
                    error!("Failed to get buckets from datastore: {:?}", e);
                    return Err(HttpErrorJson::new(Status::InternalServerError, format!("Failed to get buckets: {:?}", e)));
                }
            };
            
            // Parse date range if provided
            let start_time = start
                .and_then(|s| DateTime::parse_from_rfc3339(&s).ok())
                .map(|dt| dt.with_timezone(&Utc));
            let end_time = end
                .and_then(|s| DateTime::parse_from_rfc3339(&s).ok())
                .map(|dt| dt.with_timezone(&Utc));
            
            // Filter buckets by user_id and event type
            let matching_buckets: Vec<String> = all_buckets
                .keys()
                .filter(|bucket_id| {
                    // Must contain user_id
                    if !bucket_id.contains(&user_id) {
                        return false;
                    }
                    
                    // Filter by event type if provided
                    if let Some(ref etype) = event_type {
                        match etype.as_str() {
                            "afk" => bucket_id.starts_with("aw-watcher-afk_"),
                            "window" => bucket_id.starts_with("aw-watcher-window_"),
                            _ => true, // Unknown type, include all
                        }
                    } else {
                        true // No type filter, include all
                    }
                })
                .cloned()
                .collect();
            
            if matching_buckets.is_empty() {
                info!("No matching buckets found for user {} with type {:?}", user_id, event_type);
                return Ok(Json(Vec::new()));
            }
            
            // Collect events from all matching buckets
            let mut all_events: Vec<Event> = Vec::new();
            for bucket_id in matching_buckets {
                match datastore.get_events(&bucket_id, start_time, end_time, limit) {
                    Ok(mut events) => {
                        all_events.append(&mut events);
                    }
                    Err(e) => {
                        warn!("Failed to get events from bucket {}: {:?}", bucket_id, e);
                        // Continue with other buckets
                    }
                }
            }
            
            // Sort events by timestamp
            all_events.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));
            
            // Apply limit if specified (across all buckets)
            if let Some(limit_val) = limit {
                all_events.truncate(limit_val as usize);
            }
            
            info!("Found {} events for user {} (type: {:?})", all_events.len(), user_id, event_type);
            Ok(Json(all_events))
        }
        Ok(None) => {
            warn!("User not found: {}", user_id);
            Err(HttpErrorJson::new(Status::NotFound, "User not found".to_string()))
        }
        Err(e) => {
            error!("Failed to fetch user events: {}", e);
            Err(HttpErrorJson::new(Status::InternalServerError, e))
        }
    }
}

// Get raw user data (admin only)
#[get("/admin/users/<user_id>/raw")]
pub async fn get_user_raw_data(
    user_id: String,
    _admin: AdminAuth,
    state: &State<ServerState>,
) -> Result<Json<User>, HttpErrorJson> {
    info!("Admin fetching raw data for user: {}", user_id);

    let client = state.mongodb_client.as_ref().map(|c| c.as_ref());
    let db_name = Some(state.mongodb_db_name.as_str());
    match get_user_by_id(&user_id, client, db_name).await {
        Ok(Some(user)) => {
            info!("Found user: {}", user_id);
            Ok(Json(user))
        }
        Ok(None) => {
            warn!("User not found: {}", user_id);
            Err(HttpErrorJson::new(Status::NotFound, "User not found".to_string()))
        }
        Err(e) => {
            error!("Failed to fetch user raw data: {}", e);
            Err(HttpErrorJson::new(Status::InternalServerError, e))
        }
    }
}

// Get dashboard statistics
#[get("/admin/dashboard")]
pub async fn get_dashboard_stats(
    _admin: AdminAuth,
    state: &State<ServerState>,
) -> Result<Json<DashboardStats>, HttpErrorJson> {
    info!("Admin fetching dashboard stats");

    let client = state.mongodb_client.as_ref().map(|c| c.as_ref());
    let db_name = Some(state.mongodb_db_name.as_str());
    match get_users_from_db(client, db_name).await {
        Ok(users) => {
            let now = Utc::now();
            let today_start = now.date_naive().and_hms_opt(0, 0, 0).unwrap().and_utc();
            let week_start = now - chrono::Duration::days(7);

            let total_users = users.len();
            let active_users_today = users
                .iter()
                .filter(|u| {
                    u.last_active
                        .map(|la| la >= today_start)
                        .unwrap_or(false)
                })
                .count();
            let active_users_this_week = users
                .iter()
                .filter(|u| {
                    u.last_active
                        .map(|la| la >= week_start)
                        .unwrap_or(false)
                })
                .count();

            // Get bucket and event counts from SQLite datastore
            let datastore = endpoints_get_lock!(state.datastore);
            let all_buckets = match datastore.get_buckets() {
                Ok(buckets) => buckets,
                Err(e) => {
                    error!("Failed to get buckets from datastore: {:?}", e);
                    return Err(HttpErrorJson::new(Status::InternalServerError, format!("Failed to get buckets: {:?}", e)));
                }
            };
            let total_buckets = all_buckets.len() as i64;
            
            // Count events today across all buckets
            let total_events_today: i64 = all_buckets
                .keys()
                .map(|bucket_id| {
                    match datastore.get_event_count(bucket_id, Some(today_start), None) {
                        Ok(count) => count,
                        Err(e) => {
                            warn!("Failed to get event count for bucket {}: {:?}", bucket_id, e);
                            0
                        }
                    }
                })
                .sum();

            Ok(Json(DashboardStats {
                total_users: total_users as i64,
                active_users_today: active_users_today as i64,
                active_users_this_week: active_users_this_week as i64,
                total_events_today,
                total_buckets,
            }))
        }
        Err(e) => {
            error!("Failed to fetch users for stats: {}", e);
            Err(HttpErrorJson::new(Status::InternalServerError, e))
        }
    }
}

// Disable/enable user
#[post("/admin/users/<user_id>/disable")]
pub async fn disable_user(
    user_id: String,
    _admin: AdminAuth,
    _state: &State<ServerState>,
) -> Result<Status, Status> {
    info!("Admin disabling user: {}", user_id);

    // TODO: Implement user disable functionality
    Err(Status::NotImplemented)
}

#[post("/admin/users/<user_id>/enable")]
pub async fn enable_user(
    user_id: String,
    _admin: AdminAuth,
    _state: &State<ServerState>,
) -> Result<Status, Status> {
    info!("Admin enabling user: {}", user_id);

    // TODO: Implement user enable functionality
    Err(Status::NotImplemented)
}

// Create initial admin account (deprecated - use env vars instead)
#[post("/admin/init", data = "<_login>")]
pub async fn init_admin(
    _login: Json<AdminLogin>,
    _state: &State<ServerState>,
) -> Result<Status, Status> {
    // Admin initialization is now handled automatically via environment variables
    // See admin_init module
    warn!("Manual admin init endpoint called - admin should be created via AW_ADMIN_USERNAME/AW_ADMIN_PASSWORD env vars");
    Err(Status::Gone) // 410 Gone - this endpoint is deprecated
}

// Download watcher installer
#[get("/admin/download-installer?<platform>")]
pub async fn download_installer(
    platform: Option<String>,
    _admin: AdminAuth,
    _state: &State<ServerState>,
) -> Result<rocket::fs::NamedFile, HttpErrorJson> {
    info!("Admin requesting installer download for platform: {:?}", platform);
    
    // For now, only support Windows installer
    let platform = platform.unwrap_or_else(|| "windows".to_string());
    if platform != "windows" {
        return Err(HttpErrorJson::new(
            Status::NotImplemented,
            format!("Platform '{}' is not yet supported. Only 'windows' is available.", platform)
        ));
    }
    
    // Look for installer in common locations
    let installer_paths = vec![
        std::path::Path::new("watcher-installers/activitywatch-watchers-setup.exe"),
        std::path::Path::new("../watcher-installers/activitywatch-watchers-setup.exe"),
        std::path::Path::new("installers/activitywatch-watchers-setup.exe"),
        std::path::Path::new("../installers/activitywatch-watchers-setup.exe"),
    ];
    
    for path in installer_paths {
        if path.exists() {
            info!("Found installer at: {:?}", path);
            match rocket::fs::NamedFile::open(path).await {
                Ok(file) => return Ok(file),
                Err(e) => {
                    warn!("Failed to open installer file: {:?}", e);
                }
            }
        }
    }
    
    error!("Installer file not found. Please build the installer first.");
    Err(HttpErrorJson::new(
        Status::NotFound,
        "Installer file not found. Please build the installer using scripts/build-watcher-installer.ps1".to_string()
    ))
}

