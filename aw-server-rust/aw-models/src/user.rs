use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct User {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub user_id: String, // Unique user identifier (UUID)
    pub name: String,
    pub email: String,
    pub department: Option<String>,
    pub employee_id: Option<String>,
    pub manager: Option<String>,
    pub registration_date: DateTime<Utc>,
    pub last_active: Option<DateTime<Utc>>,
    pub ip_address: Option<String>,
    pub is_active: bool, // Whether user tracking is enabled
    pub user_token: String, // Hashed token for watcher authentication
    pub hashed_password: String, // Hashed password for login
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UserRegistration {
    pub name: String,
    pub email: String,
    pub password: String,
    pub department: Option<String>,
    pub employee_id: Option<String>,
    pub manager: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UserRegistrationResponse {
    pub user_id: String,
    pub user_token: String, // Clear token, only sent once
    pub message: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UserVerification {
    pub user_id: String,
    pub user_token: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UserLogin {
    pub email: String,
    pub password: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UserLoginResponse {
    pub user_id: String,
    pub user_token: String, // New token generated on login
    pub message: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UserActivitySummary {
    pub user_id: String,
    pub name: String,
    pub email: String,
    pub department: Option<String>,
    pub last_active: Option<DateTime<Utc>>,
    pub ip_address: Option<String>,
    pub is_active: bool,
    pub total_events: i64,
    pub buckets: Vec<String>,
}

impl User {
    pub fn new(
        user_id: String,
        name: String,
        email: String,
        department: Option<String>,
        employee_id: Option<String>,
        manager: Option<String>,
        user_token: String,
        hashed_password: String,
    ) -> Self {
        User {
            id: None,
            user_id,
            name,
            email,
            department,
            employee_id,
            manager,
            registration_date: Utc::now(),
            last_active: None,
            ip_address: None,
            is_active: true,
            user_token,
            hashed_password,
        }
    }

    pub fn update_last_active(&mut self, ip: Option<String>) {
        self.last_active = Some(Utc::now());
        if ip.is_some() {
            self.ip_address = ip;
        }
    }
}

