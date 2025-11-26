use actix_web::{web, HttpResponse, Responder, HttpMessage};
use sqlx::query_as;
use crate::models::progress::{CourseProgress, LectureCompletion};
use crate::services::auth::Claims;
use crate::db::DbPool;
use crate::errors::AppError;

#[utoipa::path(
    post,
    path = "/courses/{id}/lectures/{lecture_id}/complete",
    params(
        ("id" = String, Path, description = "Course ID"),
        ("lecture_id" = String, Path, description = "Lecture ID")
    ),
    responses(
        (status = 200, description = "Lecture marked as complete"),
        (status = 400, description = "Bad Request"),
        (status = 401, description = "Unauthorized"),
        (status = 500, description = "Internal Server Error")
    ),
    security(
        ("jwt" = [])
    ),
    tag = "Progress"
)]
pub async fn mark_lecture_complete(
    pool: web::Data<DbPool>,
    path: web::Path<(String, String)>,
    http_req: actix_web::HttpRequest,
) -> Result<HttpResponse, AppError> {
    let (course_id, lecture_id) = path.into_inner();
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
        return Err(AppError::BadRequest("Not enrolled in this course".to_string()));
    }

    // Mark complete (idempotent)
    sqlx::query(
        "INSERT OR IGNORE INTO lecture_completions (user_id, lecture_id, course_id) VALUES ($1, $2, $3)"
    )
    .bind(&user_id)
    .bind(&lecture_id)
    .bind(&course_id)
    .execute(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    // Update course progress percentage
    // 1. Get total lectures count
    let total_lectures: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM lectures l JOIN sections s ON l.section_id = s.id WHERE s.course_id = $1"
    )
    .bind(&course_id)
    .fetch_one(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    // 2. Get completed lectures count
    let completed_lectures: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM lecture_completions WHERE user_id = $1 AND course_id = $2"
    )
    .bind(&user_id)
    .bind(&course_id)
    .fetch_one(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    // 3. Calculate percentage
    let progress = if total_lectures > 0 {
        (completed_lectures as f64 / total_lectures as f64) * 100.0
    } else {
        0.0
    };

    // 4. Update enrollment
    sqlx::query(
        "UPDATE enrollments SET progress_percent = $1 WHERE user_id = $2 AND course_id = $3"
    )
    .bind(progress)
    .bind(&user_id)
    .bind(&course_id)
    .execute(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    Ok(HttpResponse::Ok().finish())
}

#[utoipa::path(
    get,
    path = "/courses/{id}/progress",
    params(
        ("id" = String, Path, description = "Course ID")
    ),
    responses(
        (status = 200, description = "Course progress", body = CourseProgress),
        (status = 401, description = "Unauthorized"),
        (status = 500, description = "Internal Server Error")
    ),
    security(
        ("jwt" = [])
    ),
    tag = "Progress"
)]
pub async fn get_course_progress(
    pool: web::Data<DbPool>,
    path: web::Path<String>,
    http_req: actix_web::HttpRequest,
) -> Result<HttpResponse, AppError> {
    let course_id = path.into_inner();
    let claims = http_req.extensions().get::<Claims>().cloned().ok_or(AppError::Unauthorized)?;
    let user_id = claims.sub;

    // Get progress percent
    let progress_percent: Option<f64> = sqlx::query_scalar(
        "SELECT progress_percent FROM enrollments WHERE user_id = $1 AND course_id = $2"
    )
    .bind(&user_id)
    .bind(&course_id)
    .fetch_optional(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    let progress_percent = progress_percent.ok_or(AppError::BadRequest("Not enrolled".to_string()))?;

    // Get completed lecture IDs
    let completed_lectures: Vec<String> = sqlx::query_scalar(
        "SELECT lecture_id FROM lecture_completions WHERE user_id = $1 AND course_id = $2"
    )
    .bind(&user_id)
    .bind(&course_id)
    .fetch_all(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    Ok(HttpResponse::Ok().json(CourseProgress {
        course_id,
        progress_percent,
        completed_lectures,
    }))
}
