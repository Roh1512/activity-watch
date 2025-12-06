use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use rocket::http::Status;
use rocket::request::{self, FromRequest, Request};
use rocket::outcome::Outcome;

use aw_models::{AdminClaims, AdminRole};

const JWT_SECRET_ENV: &str = "AW_JWT_SECRET";
const JWT_EXPIRY_HOURS: i64 = 1; // Token expires in 1 hour

#[derive(Debug)]
pub enum AuthError {
    Missing,
    Invalid,
    Expired,
}

// Request guard for admin authentication
pub struct AdminAuth {
    pub username: String,
    pub role: AdminRole,
}

#[rocket::async_trait]
impl<'r> FromRequest<'r> for AdminAuth {
    type Error = AuthError;

    async fn from_request(request: &'r Request<'_>) -> request::Outcome<Self, Self::Error> {
        let token = request
            .headers()
            .get_one("Authorization")
            .and_then(|header| {
                if header.starts_with("Bearer ") {
                    Some(&header[7..])
                } else {
                    None
                }
            });

        match token {
            Some(token) => {
                match verify_jwt(token) {
                    Ok(claims) => Outcome::Success(AdminAuth {
                        username: claims.sub,
                        role: claims.role,
                    }),
                    Err(_) => Outcome::Error((Status::Unauthorized, AuthError::Invalid)),
                }
            }
            None => Outcome::Error((Status::Unauthorized, AuthError::Missing)),
        }
    }
}

// Generate JWT token for admin
pub fn generate_jwt(username: &str, role: AdminRole) -> Result<String, jsonwebtoken::errors::Error> {
    let secret = get_jwt_secret();
    let expiration = Utc::now()
        .checked_add_signed(Duration::hours(JWT_EXPIRY_HOURS))
        .expect("Failed to create expiration time")
        .timestamp();

    let claims = AdminClaims {
        sub: username.to_string(),
        role,
        exp: expiration,
        iat: Utc::now().timestamp(),
    };

    let header = Header::new(Algorithm::HS256);
    encode(&header, &claims, &EncodingKey::from_secret(secret.as_bytes()))
}

// Verify JWT token
pub fn verify_jwt(token: &str) -> Result<AdminClaims, jsonwebtoken::errors::Error> {
    let secret = get_jwt_secret();
    let validation = Validation::new(Algorithm::HS256);

    let token_data = decode::<AdminClaims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &validation,
    )?;

    Ok(token_data.claims)
}

// Get JWT secret from environment or use default (should be set in production)
fn get_jwt_secret() -> String {
    std::env::var(JWT_SECRET_ENV).unwrap_or_else(|_| {
        warn!("JWT secret not set in environment, using default (NOT SECURE FOR PRODUCTION)");
        "activitywatch_default_secret_change_in_production".to_string()
    })
}

// Hash password using bcrypt (for admin passwords - high security)
pub fn hash_password(password: &str) -> Result<String, bcrypt::BcryptError> {
    bcrypt::hash(password, bcrypt::DEFAULT_COST)
}

// Verify password against hash (for admin passwords)
pub fn verify_password(password: &str, hash: &str) -> Result<bool, bcrypt::BcryptError> {
    bcrypt::verify(password, hash)
}

// Hash password for user accounts (balanced security/speed - cost=8)
pub fn hash_password_for_user(password: &str) -> Result<String, bcrypt::BcryptError> {
    bcrypt::hash(password, 8)
}

// Verify user password against hash
pub fn verify_user_password(password: &str, hash: &str) -> Result<bool, bcrypt::BcryptError> {
    bcrypt::verify(password, hash)
}

// Async wrapper for hashing user password (runs on blocking thread pool)
pub async fn hash_password_for_user_async(password: &str) -> Result<String, bcrypt::BcryptError> {
    let password = password.to_string();
    tokio::task::spawn_blocking(move || bcrypt::hash(&password, 8))
        .await
        .map_err(|_| bcrypt::BcryptError::InvalidCost("Task join error".to_string()))?
}

// Async wrapper for verifying user password (runs on blocking thread pool)
pub async fn verify_user_password_async(password: &str, hash: &str) -> Result<bool, bcrypt::BcryptError> {
    let password = password.to_string();
    let hash = hash.to_string();
    tokio::task::spawn_blocking(move || bcrypt::verify(&password, &hash))
        .await
        .map_err(|_| bcrypt::BcryptError::InvalidCost("Task join error".to_string()))?
}

// Async wrapper for hashing user token (runs on blocking thread pool)
pub async fn hash_user_token_async(token: &str) -> Result<String, bcrypt::BcryptError> {
    let token = token.to_string();
    tokio::task::spawn_blocking(move || bcrypt::hash(&token, 4))
        .await
        .map_err(|_| bcrypt::BcryptError::InvalidCost("Task join error".to_string()))?
}

// Generate a random user token (for watcher authentication)
pub fn generate_user_token() -> String {
    use uuid::Uuid;
    Uuid::new_v4().to_string()
}

// Hash user token for storage
pub fn hash_user_token(token: &str) -> Result<String, bcrypt::BcryptError> {
    bcrypt::hash(token, 4)
}

// Verify user token against hash
pub fn verify_user_token(token: &str, hash: &str) -> Result<bool, bcrypt::BcryptError> {
    bcrypt::verify(token, hash)
}

// Request guard for user authentication (from watchers)
pub struct UserAuth {
    pub user_id: String,
}

#[rocket::async_trait]
impl<'r> FromRequest<'r> for UserAuth {
    type Error = AuthError;

    async fn from_request(request: &'r Request<'_>) -> request::Outcome<Self, Self::Error> {
        let auth_header = request.headers().get_one("X-User-Auth");

        match auth_header {
            Some(header) => {
                // Header format: "user_id:token"
                let parts: Vec<&str> = header.split(':').collect();
                if parts.len() == 2 {
                    let user_id = parts[0].to_string();
                    let _token = parts[1];

                    // In a real implementation, you would verify the token against the database
                    // For now, we just pass the user_id
                    // TODO: Implement actual token verification with database lookup
                    Outcome::Success(UserAuth { user_id })
                } else {
                    Outcome::Error((Status::Unauthorized, AuthError::Invalid))
                }
            }
            None => {
                // If no auth header, allow request but with no user_id
                // This maintains backwards compatibility
                Outcome::Success(UserAuth {
                    user_id: String::new(),
                })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_password_hashing() {
        let password = "test_password_123";
        let hash = hash_password(password).unwrap();
        
        assert!(verify_password(password, &hash).unwrap());
        assert!(!verify_password("wrong_password", &hash).unwrap());
    }

    #[test]
    fn test_jwt_generation_and_verification() {
        let username = "testadmin";
        let role = AdminRole::Admin;

        let token = generate_jwt(username, role.clone()).unwrap();
        let claims = verify_jwt(&token).unwrap();

        assert_eq!(claims.sub, username);
        assert_eq!(claims.role, role);
    }

    #[test]
    fn test_user_token_generation() {
        let token1 = generate_user_token();
        let token2 = generate_user_token();
        
        assert_ne!(token1, token2);
        assert_eq!(token1.len(), 36); // UUID v4 format
    }
}

