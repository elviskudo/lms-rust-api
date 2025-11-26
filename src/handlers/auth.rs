use actix_web::{web, HttpResponse, Responder};
use sqlx::query_as;
use uuid::Uuid;
use validator::Validate;
use crate::models::user::{RegisterRequest, LoginRequest, User, AuthResponse};
use crate::services::auth::AuthService;
use crate::db::DbPool;
use crate::errors::AppError;
use crate::config::Config;

#[utoipa::path(
    post,
    path = "/auth/register",
    request_body = RegisterRequest,
    responses(
        (status = 200, description = "User registered successfully", body = AuthResponse),
        (status = 400, description = "Bad Request"),
        (status = 500, description = "Internal Server Error")
    ),
    tag = "Auth"
)]
pub async fn register(
    pool: web::Data<DbPool>,
    req: web::Json<RegisterRequest>,
) -> Result<impl Responder, AppError> {
    req.validate().map_err(|e| AppError::BadRequest(e.to_string()))?;

    // Check if email exists
    let user_exists: Option<User> = query_as::<_, User>(
        "SELECT * FROM users WHERE email = $1"
    )
    .bind(&req.email)
    .fetch_optional(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    if user_exists.is_some() {
        return Err(AppError::BadRequest("User already exists".to_string()));
    }

    let password_hash = AuthService::hash_password(&req.password).map_err(|_| AppError::InternalServerError)?;
    let user_id = Uuid::new_v4().to_string();

    // Insert user
    sqlx::query(
        "INSERT INTO users (id, email, password_hash, full_name, role) VALUES ($1, $2, $3, $4, $5)"
    )
    .bind(&user_id)
    .bind(&req.email)
    .bind(&password_hash)
    .bind(&req.full_name)
    .bind(&req.role)
    .execute(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    // Retrieve created user
    let user = query_as::<_, User>(
        "SELECT * FROM users WHERE id = $1"
    )
    .bind(&user_id)
    .fetch_one(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    // Generate token
    let secret = std::env::var("JWT_SECRET").expect("JWT_SECRET must be set");
    let token = AuthService::generate_jwt(&user, &secret).map_err(|_| AppError::InternalServerError)?;

    Ok(HttpResponse::Ok().json(AuthResponse { token, user }))
}

#[utoipa::path(
    post,
    path = "/auth/login",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "User logged in successfully", body = AuthResponse),
        (status = 401, description = "Invalid credentials"),
        (status = 500, description = "Internal Server Error")
    ),
    tag = "Auth"
)]
pub async fn login(
    pool: web::Data<DbPool>,
    req: web::Json<LoginRequest>,
) -> Result<impl Responder, AppError> {
    req.validate().map_err(|e| AppError::BadRequest(e.to_string()))?;

    let user: Option<User> = query_as::<_, User>(
        "SELECT * FROM users WHERE email = $1"
    )
    .bind(&req.email)
    .fetch_optional(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    let user = user.ok_or(AppError::Unauthorized)?;

    if !AuthService::verify_password(&req.password, &user.password_hash).map_err(|_| AppError::InternalServerError)? {
        return Err(AppError::Unauthorized);
    }
    // Generate token
    let secret = std::env::var("JWT_SECRET").expect("JWT_SECRET must be set");
    let token = AuthService::generate_jwt(&user, &secret).map_err(|_| AppError::InternalServerError)?;

    Ok(HttpResponse::Ok().json(AuthResponse { token, user }))
}
