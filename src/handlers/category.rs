use actix_web::{web, HttpResponse, Responder, HttpMessage};
use sqlx::query_as;
use uuid::Uuid;
use validator::Validate;
use crate::models::course::{Category, CreateCategoryRequest};
use crate::db::DbPool;
use crate::errors::AppError;
use crate::services::auth::Claims;

#[utoipa::path(
    post,
    path = "/categories",
    request_body = CreateCategoryRequest,
    responses(
        (status = 201, description = "Category created successfully", body = Category),
        (status = 400, description = "Bad Request"),
        (status = 401, description = "Unauthorized"),
        (status = 500, description = "Internal Server Error")
    ),
    security(
        ("jwt" = [])
    ),
    tag = "Categories"
)]
pub async fn create_category(
    pool: web::Data<DbPool>,
    http_req: actix_web::HttpRequest,
    req: web::Json<CreateCategoryRequest>,
) -> Result<impl Responder, AppError> {
    req.validate().map_err(|e| AppError::BadRequest(e.to_string()))?;

    let claims = http_req.extensions().get::<Claims>().cloned().ok_or(AppError::Unauthorized)?;

    if claims.role != "admin" {
        return Err(AppError::Unauthorized);
    }

    let category_id = Uuid::new_v4().to_string();
    let slug = req.name.to_lowercase().replace(" ", "-");

    sqlx::query(
        "INSERT INTO categories (id, name, slug, parent_id) VALUES ($1, $2, $3, $4)"
    )
    .bind(&category_id)
    .bind(&req.name)
    .bind(&slug)
    .bind(&req.parent_id)
    .execute(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    let category = query_as::<_, Category>(
        "SELECT * FROM categories WHERE id = $1"
    )
    .bind(&category_id)
    .fetch_one(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    Ok(HttpResponse::Created().json(category))
}

#[utoipa::path(
    get,
    path = "/categories",
    responses(
        (status = 200, description = "List of categories", body = Vec<Category>),
        (status = 500, description = "Internal Server Error")
    ),
    tag = "Categories"
)]
pub async fn get_categories(
    pool: web::Data<DbPool>,
) -> Result<impl Responder, AppError> {
    let categories = query_as::<_, Category>(
        "SELECT * FROM categories"
    )
    .fetch_all(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    Ok(HttpResponse::Ok().json(categories))
}
