use actix_web::{web, HttpResponse, Responder, HttpMessage};
use sqlx::query_as;
use uuid::Uuid;
use validator::Validate;
use crate::models::curriculum::{Section, Lecture, CreateSectionRequest, CreateLectureRequest};
use crate::models::course::Course;
use crate::services::auth::Claims;
use crate::db::DbPool;
use crate::errors::AppError;

#[utoipa::path(
    post,
    path = "/sections",
    request_body = CreateSectionRequest,
    responses(
        (status = 201, description = "Section created successfully", body = Section),
        (status = 400, description = "Bad Request"),
        (status = 401, description = "Unauthorized"),
        (status = 500, description = "Internal Server Error")
    ),
    security(
        ("jwt" = [])
    ),
    tag = "Curriculum"
)]
pub async fn create_section(
    pool: web::Data<DbPool>,
    http_req: actix_web::HttpRequest,
    req: web::Json<CreateSectionRequest>,
) -> Result<HttpResponse, AppError> {
    req.validate().map_err(|e| AppError::BadRequest(e.to_string()))?;

    let claims = http_req.extensions().get::<Claims>().cloned().ok_or(AppError::Unauthorized)?;

    // Verify course ownership
    let course = query_as::<_, Course>(
        "SELECT * FROM courses WHERE id = $1"
    )
    .bind(&req.course_id)
    .fetch_optional(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    let course = course.ok_or(AppError::BadRequest("Course not found".to_string()))?;

    if course.instructor_id != claims.sub && claims.role != "admin" {
        return Err(AppError::Unauthorized);
    }

    let section_id = Uuid::new_v4().to_string();

    sqlx::query(
        "INSERT INTO sections (id, course_id, title, order_index) VALUES ($1, $2, $3, $4)"
    )
    .bind(&section_id)
    .bind(&req.course_id)
    .bind(&req.title)
    .bind(&req.order_index)
    .execute(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    let section = query_as::<_, Section>(
        "SELECT * FROM sections WHERE id = $1"
    )
    .bind(&section_id)
    .fetch_one(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    Ok(HttpResponse::Created().json(section))
}

#[utoipa::path(
    post,
    path = "/lectures",
    request_body = CreateLectureRequest,
    responses(
        (status = 201, description = "Lecture created successfully", body = Lecture),
        (status = 400, description = "Bad Request"),
        (status = 401, description = "Unauthorized"),
        (status = 500, description = "Internal Server Error")
    ),
    security(
        ("jwt" = [])
    ),
    tag = "Curriculum"
)]
pub async fn create_lecture(
    pool: web::Data<DbPool>,
    http_req: actix_web::HttpRequest,
    req: web::Json<CreateLectureRequest>,
) -> Result<HttpResponse, AppError> {
    req.validate().map_err(|e| AppError::BadRequest(e.to_string()))?;

    let claims = http_req.extensions().get::<Claims>().cloned().ok_or(AppError::Unauthorized)?;

    // Verify section and course ownership
    // 1. Get Section to get Course ID
    let section = query_as::<_, Section>(
        "SELECT * FROM sections WHERE id = $1"
    )
    .bind(&req.section_id)
    .fetch_optional(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    let section = section.ok_or(AppError::BadRequest("Section not found".to_string()))?;

    // 2. Get Course to check instructor
    let course = query_as::<_, Course>(
        "SELECT * FROM courses WHERE id = $1"
    )
    .bind(&section.course_id)
    .fetch_optional(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    let course = course.ok_or(AppError::BadRequest("Course not found".to_string()))?;

    if course.instructor_id != claims.sub && claims.role != "admin" {
        return Err(AppError::Unauthorized);
    }

    let lecture_id = Uuid::new_v4().to_string();

    sqlx::query(
        "INSERT INTO lectures (id, section_id, title, video_url, duration, is_preview, order_index, content) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)"
    )
    .bind(&lecture_id)
    .bind(&req.section_id)
    .bind(&req.title)
    .bind(&req.video_url)
    .bind(&req.duration)
    .bind(&req.is_preview)
    .bind(&req.order_index)
    .bind(&req.content)
    .execute(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    let lecture = query_as::<_, Lecture>(
        "SELECT * FROM lectures WHERE id = $1"
    )
    .bind(&lecture_id)
    .fetch_one(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    Ok(HttpResponse::Created().json(lecture))
}

#[utoipa::path(
    get,
    path = "/courses/{id}/curriculum",
    params(
        ("id" = String, Path, description = "Course ID")
    ),
    responses(
        (status = 200, description = "Course curriculum (sections)", body = Vec<Section>),
        (status = 500, description = "Internal Server Error")
    ),
    tag = "Curriculum"
)]
pub async fn get_course_curriculum(
    pool: web::Data<DbPool>,
    path: web::Path<String>,
) -> Result<HttpResponse, AppError> {
    let course_id = path.into_inner();

    // Fetch sections
    let sections = query_as::<_, Section>(
        "SELECT * FROM sections WHERE course_id = $1 ORDER BY order_index ASC"
    )
    .bind(&course_id)
    .fetch_all(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    // Ideally we would fetch lectures and nest them, but for now let's just return sections
    // Or we can fetch all lectures for the course and map them in application code.
    // For simplicity of this MVP, let's just return sections. 
    // A real implementation would return a nested structure.

    Ok(HttpResponse::Ok().json(sections))
}
