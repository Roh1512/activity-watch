use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Admin {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub username: String,
    #[serde(skip_serializing)]
    pub password_hash: String, // Never serialize password hash in responses
    pub role: AdminRole,
    pub created_at: DateTime<Utc>,
    pub last_login: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum AdminRole {
    SuperAdmin,
    Admin,
    Viewer,
}

#[derive(Clone, Debug, Deserialize)]
pub struct AdminLogin {
    pub username: String,
    pub password: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct AdminLoginResponse {
    pub token: String,
    pub username: String,
    pub role: AdminRole,
    pub expires_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AdminClaims {
    pub sub: String, // username
    pub role: AdminRole,
    pub exp: i64, // Expiration time
    pub iat: i64, // Issued at
}

#[derive(Clone, Debug, Serialize)]
pub struct DashboardStats {
    pub total_users: i64,
    pub active_users_today: i64,
    pub active_users_this_week: i64,
    pub total_events_today: i64,
    pub total_buckets: i64,
}

impl Admin {
    pub fn new(username: String, password_hash: String, role: AdminRole) -> Self {
        Admin {
            id: None,
            username,
            password_hash,
            role,
            created_at: Utc::now(),
            last_login: None,
        }
    }

    pub fn update_last_login(&mut self) {
        self.last_login = Some(Utc::now());
    }

    pub fn can_manage_users(&self) -> bool {
        matches!(self.role, AdminRole::SuperAdmin | AdminRole::Admin)
    }

    pub fn can_view_data(&self) -> bool {
        // All admin roles can view data
        true
    }
}

impl AdminRole {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "superadmin" => Some(AdminRole::SuperAdmin),
            "admin" => Some(AdminRole::Admin),
            "viewer" => Some(AdminRole::Viewer),
            _ => None,
        }
    }
}

