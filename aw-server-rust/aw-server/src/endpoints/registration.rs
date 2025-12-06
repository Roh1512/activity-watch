use rocket::http::Status;
use rocket::serde::json::Json;
use rocket::State;

use crate::auth::{generate_user_token, hash_user_token_async, hash_password_for_user_async, verify_user_password_async};
use crate::admin_init::{insert_user, get_user_by_id, get_user_by_email, verify_user_credentials, update_user_token};
use aw_models::{User, UserRegistration, UserRegistrationResponse, UserVerification, UserLogin, UserLoginResponse};

use super::ServerState;

// Register a new user
#[post("/register", data = "<registration>")]
pub async fn register_user(
    registration: Json<UserRegistration>,
    state: &State<ServerState>,
) -> Result<Json<UserRegistrationResponse>, Status> {
    // Generate unique user_id
    let user_id = uuid::Uuid::new_v4().to_string();
    
    // Generate user token (plain)
    let user_token = generate_user_token();
    
    // Hash the token for storage (async)
    let hashed_token = hash_user_token_async(&user_token).await
        .map_err(|e| {
            error!("Failed to hash token: {:?}", e);
            Status::InternalServerError
        })?;

    // Hash the password for storage (async)
    let hashed_password = hash_password_for_user_async(&registration.password).await
        .map_err(|e| {
            error!("Failed to hash password: {:?}", e);
            Status::InternalServerError
        })?;

    // Create user object
    let user = User::new(
        user_id.clone(),
        registration.name.clone(),
        registration.email.clone(),
        registration.department.clone(),
        registration.employee_id.clone(),
        registration.manager.clone(),
        hashed_token,
        hashed_password,
    );

    // Insert user into MongoDB
    let client = state.mongodb_client.as_ref().map(|c| c.as_ref());
    let db_name = Some(state.mongodb_db_name.as_str());
    insert_user(&user, client, db_name).await.map_err(|e| {
        error!("Failed to insert user: {}", e);
        Status::InternalServerError
    })?;

    info!("User registered: {} ({})", user.name, user.email);

    // Return response with clear token (only sent once)
    Ok(Json(UserRegistrationResponse {
        user_id,
        user_token,
        message: "Registration successful. Please save your user token securely.".to_string(),
    }))
}

// Verify user credentials
#[post("/register/verify", data = "<verification>")]
pub async fn verify_user(
    verification: Json<UserVerification>,
    state: &State<ServerState>,
) -> Result<Status, Status> {
    info!("Verifying user: {}", verification.user_id);
    
    let client = state.mongodb_client.as_ref().map(|c| c.as_ref());
    let db_name = Some(state.mongodb_db_name.as_str());
    match verify_user_credentials(&verification.user_id, &verification.user_token, client, db_name).await {
        Ok(true) => {
            info!("User verification successful: {}", verification.user_id);
            Ok(Status::Ok)
        }
        Ok(false) => {
            warn!("User verification failed - invalid credentials: {}", verification.user_id);
            Err(Status::Unauthorized)
        }
        Err(e) => {
            error!("User verification error: {}", e);
            Err(Status::InternalServerError)
        }
    }
}

// Login user with email and password
#[post("/login", data = "<login>")]
pub async fn login_user(
    login: Json<UserLogin>,
    state: &State<ServerState>,
) -> Result<Json<UserLoginResponse>, Status> {
    info!("User login attempt: {}", login.email);
    
    // Find user by email
    let client = state.mongodb_client.as_ref().map(|c| c.as_ref());
    let db_name = Some(state.mongodb_db_name.as_str());
    let user = match get_user_by_email(&login.email, client, db_name).await {
        Ok(Some(u)) => u,
        Ok(None) => {
            warn!("Login failed - user not found: {}", login.email);
            return Err(Status::Unauthorized);
        }
        Err(e) => {
            error!("Failed to query user: {}", e);
            return Err(Status::InternalServerError);
        }
    };
    
    // Verify password (async)
    match verify_user_password_async(&login.password, &user.hashed_password).await {
        Ok(true) => {
            // Password is correct, generate new token
            let new_user_token = generate_user_token();
            let new_hashed_token = hash_user_token_async(&new_user_token).await
                .map_err(|e| {
                    error!("Failed to hash new token: {:?}", e);
                    Status::InternalServerError
                })?;
            
            // Update token in database
            update_user_token(&user.user_id, &new_hashed_token, client, db_name).await
                .map_err(|e| {
                    error!("Failed to update user token: {}", e);
                    Status::InternalServerError
                })?;
            
            info!("User login successful: {} ({})", user.name, user.email);
            
            Ok(Json(UserLoginResponse {
                user_id: user.user_id,
                user_token: new_user_token,
                message: "Login successful. Your credentials have been updated.".to_string(),
            }))
        }
        Ok(false) => {
            warn!("Login failed - invalid password for: {}", login.email);
            Err(Status::Unauthorized)
        }
        Err(e) => {
            error!("Password verification error: {:?}", e);
            Err(Status::InternalServerError)
        }
    }
}

// Get user info (for debugging/admin purposes)
#[get("/register/info/<user_id>")]
pub async fn get_user_info(
    user_id: String,
    state: &State<ServerState>,
) -> Result<Json<User>, Status> {
    info!("Getting info for user: {}", user_id);
    
    let client = state.mongodb_client.as_ref().map(|c| c.as_ref());
    let db_name = Some(state.mongodb_db_name.as_str());
    match get_user_by_id(&user_id, client, db_name).await {
        Ok(Some(user)) => Ok(Json(user)),
        Ok(None) => Err(Status::NotFound),
        Err(e) => {
            error!("Failed to get user info: {}", e);
            Err(Status::InternalServerError)
        }
    }
}

