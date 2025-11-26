use actix_web::{web, HttpResponse, Responder, HttpMessage};
use sqlx::query_as;
use uuid::Uuid;
use validator::Validate;
use crate::models::review::{Review, CreateReviewRequest};
use crate::services::auth::Claims;
use crate::db::DbPool;
use crate::errors::AppError;

#[utoipa::path(
    post,
    path = "/courses/{id}/reviews",
    params(
        ("id" = String, Path, description = "Course ID")
    ),
    request_body = CreateReviewRequest,
    responses(
        (status = 201, description = "Review created successfully", body = Review),
        (status = 400, description = "Bad Request"),
        (status = 401, description = "Unauthorized"),
        (status = 500, description = "Internal Server Error")
    ),
    security(
        ("jwt" = [])
    ),
    tag = "Marketplace"
)]
pub async fn create_review(
    pool: web::Data<DbPool>,
    path: web::Path<String>,
    http_req: actix_web::HttpRequest,
    req: web::Json<CreateReviewRequest>,
) -> Result<HttpResponse, AppError> {
    req.validate().map_err(|e| AppError::BadRequest(e.to_string()))?;
    let course_id = path.into_inner();
    let claims = http_req.extensions().get::<Claims>().cloned().ok_or(AppError::Unauthorized)?;
    let user_id = claims.sub;

    // Verify enrollment
    let enrollment_exists = sqlx::query(
        "SELECT user_id FROM enrollments WHERE user_id = $1 AND course_id = $2"
    )
    .bind(&user_id)
    .bind(&course_id)
    .fetch_optional(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    if enrollment_exists.is_none() {
        return Err(AppError::BadRequest("Must be enrolled to review".to_string()));
    }

    // Check if already reviewed
    let review_exists = sqlx::query(
        "SELECT id FROM reviews WHERE user_id = $1 AND course_id = $2"
    )
    .bind(&user_id)
    .bind(&course_id)
    .fetch_optional(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    if review_exists.is_some() {
        return Err(AppError::BadRequest("Already reviewed this course".to_string()));
    }

    let review_id = Uuid::new_v4().to_string();

    sqlx::query(
        "INSERT INTO reviews (id, course_id, user_id, rating, comment) VALUES ($1, $2, $3, $4, $5)"
    )
    .bind(&review_id)
    .bind(&course_id)
    .bind(&user_id)
    .bind(req.rating)
    .bind(&req.comment)
    .execute(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    let review = query_as::<_, Review>(
        "SELECT * FROM reviews WHERE id = $1"
    )
    .bind(&review_id)
    .fetch_one(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    Ok(HttpResponse::Created().json(review))
}

#[utoipa::path(
    get,
    path = "/public/courses/{id}/reviews",
    params(
        ("id" = String, Path, description = "Course ID")
    ),
    responses(
        (status = 200, description = "List of reviews", body = Vec<Review>),
        (status = 500, description = "Internal Server Error")
    ),
    tag = "Marketplace"
)]
pub async fn get_course_reviews(
    pool: web::Data<DbPool>,
    path: web::Path<String>,
) -> Result<HttpResponse, AppError> {
    let course_id = path.into_inner();

    let reviews = query_as::<_, Review>(
        "SELECT * FROM reviews WHERE course_id = $1 ORDER BY created_at DESC"
    )
    .bind(&course_id)
    .fetch_all(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    Ok(HttpResponse::Ok().json(reviews))
}
