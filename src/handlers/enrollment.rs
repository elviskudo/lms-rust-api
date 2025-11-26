use actix_web::{web, HttpResponse, Responder, HttpMessage};
use sqlx::query_as;
use crate::models::enrollment::{Enrollment, EnrollmentResponse};
use crate::models::course::Course;
use crate::services::auth::Claims;
use crate::db::DbPool;
use crate::errors::AppError;

#[utoipa::path(
    post,
    path = "/courses/{id}/enroll",
    params(
        ("id" = String, Path, description = "Course ID")
    ),
    responses(
        (status = 200, description = "Enrolled successfully"),
        (status = 400, description = "Bad Request"),
        (status = 401, description = "Unauthorized"),
        (status = 500, description = "Internal Server Error")
    ),
    security(
        ("jwt" = [])
    ),
    tag = "Enrollment"
)]
pub async fn enroll_course(
    pool: web::Data<DbPool>,
    path: web::Path<String>,
    http_req: actix_web::HttpRequest,
) -> Result<HttpResponse, AppError> {
    let course_id = path.into_inner();
    let claims = http_req.extensions().get::<Claims>().cloned().ok_or(AppError::Unauthorized)?;
    let user_id = claims.sub;

    // Check if course exists and is published
    let course_exists = sqlx::query(
        "SELECT id FROM courses WHERE id = $1 AND is_published = TRUE"
    )
    .bind(&course_id)
    .fetch_optional(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    if course_exists.is_none() {
        return Err(AppError::BadRequest("Course not found or not published".to_string()));
    }

    // Check if already enrolled
    let enrollment_exists = sqlx::query(
        "SELECT user_id FROM enrollments WHERE user_id = $1 AND course_id = $2"
    )
    .bind(&user_id)
    .bind(&course_id)
    .fetch_optional(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    if enrollment_exists.is_some() {
        return Err(AppError::BadRequest("Already enrolled".to_string()));
    }

    // Enroll
    sqlx::query(
        "INSERT INTO enrollments (user_id, course_id) VALUES ($1, $2)"
    )
    .bind(&user_id)
    .bind(&course_id)
    .execute(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    Ok(HttpResponse::Ok().finish())
}

#[utoipa::path(
    get,
    path = "/my-courses",
    responses(
        (status = 200, description = "List of enrolled courses", body = Vec<EnrollmentResponse>),
        (status = 401, description = "Unauthorized"),
        (status = 500, description = "Internal Server Error")
    ),
    security(
        ("jwt" = [])
    ),
    tag = "Enrollment"
)]
pub async fn get_my_courses(
    pool: web::Data<DbPool>,
    http_req: actix_web::HttpRequest,
) -> Result<HttpResponse, AppError> {
    let claims = http_req.extensions().get::<Claims>().cloned().ok_or(AppError::Unauthorized)?;
    let user_id = claims.sub;

    // Join enrollments with courses to get details
    // Note: This is a simplified query. In a real app, you might want to fetch progress too.
    let rows = sqlx::query_as::<_, (String, String, Option<chrono::DateTime<chrono::Utc>>, Option<f64>, String, String, String, String, Option<String>, Option<f64>, Option<String>, Option<String>, Option<String>, bool, Option<chrono::DateTime<chrono::Utc>>, Option<chrono::DateTime<chrono::Utc>>)>(
        "SELECT 
            e.user_id, e.course_id, e.enrolled_at, e.progress_percent,
            c.id, c.instructor_id, c.title, c.slug, c.description, c.price, c.level, c.language, c.thumbnail_url, c.is_published, c.created_at, c.updated_at
         FROM enrollments e
         JOIN courses c ON e.course_id = c.id
         WHERE e.user_id = $1
         ORDER BY e.enrolled_at DESC"
    )
    .bind(&user_id)
    .fetch_all(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    // Map result to EnrollmentResponse
    // This manual mapping is a bit tedious because sqlx doesn't map to nested structs automatically easily without macros or flattening.
    // For simplicity, let's just return a custom struct or use the EnrollmentResponse with manual mapping.
    
    let mut response = Vec::new();
    for row in rows {
        response.push(EnrollmentResponse {
            enrollment: Enrollment {
                user_id: row.0,
                course_id: row.1,
                enrolled_at: row.2,
                progress_percent: row.3,
            },
            course: Course {
                id: row.4,
                instructor_id: row.5,
                title: row.6,
                slug: row.7,
                description: row.8,
                price: row.9,
                level: row.10,
                language: row.11,
                thumbnail_url: row.12,
                is_published: row.13,
                created_at: row.14,
                updated_at: row.15,
                category_id: None, // We didn't select this in the join above, need to add it if we want it.
            },
        });
    }

    Ok(HttpResponse::Ok().json(response))
}
