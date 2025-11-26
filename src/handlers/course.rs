use actix_web::{web, HttpResponse, Responder, HttpMessage};
use sqlx::query_as;
use uuid::Uuid;
use validator::Validate;
use crate::models::course::{Course, CreateCourseRequest, UpdateCourseRequest};
use crate::services::auth::Claims;
use crate::db::DbPool;
use crate::errors::AppError;

#[utoipa::path(
    post,
    path = "/courses",
    request_body = CreateCourseRequest,
    responses(
        (status = 201, description = "Course created successfully", body = Course),
        (status = 400, description = "Bad Request"),
        (status = 401, description = "Unauthorized"),
        (status = 500, description = "Internal Server Error")
    ),
    security(
        ("jwt" = [])
    ),
    tag = "Courses"
)]
pub async fn create_course(
    pool: web::Data<DbPool>,
    http_req: actix_web::HttpRequest,
    req: web::Json<CreateCourseRequest>,
) -> Result<HttpResponse, AppError> {
    req.validate().map_err(|e| AppError::BadRequest(e.to_string()))?;

    let claims = http_req.extensions().get::<Claims>().cloned().ok_or(AppError::Unauthorized)?;
    let instructor_id = claims.sub;

    let course_id = Uuid::new_v4().to_string();
    let slug = req.title.to_lowercase().replace(" ", "-") + "-" + &Uuid::new_v4().to_string()[..8];

    sqlx::query(
        "INSERT INTO courses (id, instructor_id, title, slug, description, price, level, language, thumbnail_url, category_id) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)"
    )
    .bind(&course_id)
    .bind(&instructor_id)
    .bind(&req.title)
    .bind(&slug)
    .bind(&req.description)
    .bind(&req.price)
    .bind(&req.level)
    .bind(&req.language)
    .bind(&req.thumbnail_url)
    .bind(&req.category_id)
    .execute(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    let course = query_as::<_, Course>(
        "SELECT * FROM courses WHERE id = $1"
    )
    .bind(&course_id)
    .fetch_one(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    Ok(HttpResponse::Created().json(course))
}

#[utoipa::path(
    get,
    path = "/courses",
    responses(
        (status = 200, description = "List of courses", body = Vec<Course>),
        (status = 500, description = "Internal Server Error")
    ),
    tag = "Courses"
)]
pub async fn get_courses(
    pool: web::Data<DbPool>,
) -> Result<HttpResponse, AppError> {
    let courses = query_as::<_, Course>(
        "SELECT * FROM courses WHERE is_published = TRUE"
    )
    .fetch_all(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    Ok(HttpResponse::Ok().json(courses))
}

#[utoipa::path(
    get,
    path = "/courses/{id}",
    params(
        ("id" = String, Path, description = "Course ID")
    ),
    responses(
        (status = 200, description = "Course details", body = Course),
        (status = 400, description = "Course not found"),
        (status = 500, description = "Internal Server Error")
    ),
    tag = "Courses"
)]
pub async fn get_course(
    pool: web::Data<DbPool>,
    path: web::Path<String>,
) -> Result<HttpResponse, AppError> {
    let course_id = path.into_inner();

    let course = query_as::<_, Course>(
        "SELECT * FROM courses WHERE id = $1"
    )
    .bind(&course_id)
    .fetch_optional(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    match course {
        Some(course) => Ok(HttpResponse::Ok().json(course)),
        None => Err(AppError::BadRequest("Course not found".to_string())),
    }
}

#[utoipa::path(
    put,
    path = "/courses/{id}",
    params(
        ("id" = String, Path, description = "Course ID")
    ),
    request_body = UpdateCourseRequest,
    responses(
        (status = 200, description = "Course updated successfully", body = Course),
        (status = 400, description = "Bad Request"),
        (status = 401, description = "Unauthorized"),
        (status = 500, description = "Internal Server Error")
    ),
    security(
        ("jwt" = [])
    ),
    tag = "Courses"
)]
pub async fn update_course(
    path: web::Path<String>,
    pool: web::Data<DbPool>,
    http_req: actix_web::HttpRequest,
    req: web::Json<UpdateCourseRequest>,
) -> Result<HttpResponse, AppError> {
    req.validate().map_err(|e| AppError::BadRequest(e.to_string()))?;
    let course_id = path.into_inner();
    
    let claims = http_req.extensions().get::<Claims>().cloned().ok_or(AppError::Unauthorized)?;

    // Verify ownership
    let course = query_as::<_, Course>(
        "SELECT * FROM courses WHERE id = $1"
    )
    .bind(&course_id)
    .fetch_optional(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    let course = course.ok_or(AppError::BadRequest("Course not found".to_string()))?;

    if course.instructor_id != claims.sub && claims.role != "admin" {
        return Err(AppError::Unauthorized);
    }

    // Dynamic update query construction could be better, but for now simple updates
    // Note: In a real app, use a query builder or handle fields individually if needed.
    // For simplicity, we'll update fields if they are present, or keep old ones.
    // Actually, SQLx doesn't support dynamic queries easily without a builder.
    // We will assume all fields are sent or handle it simply.
    // Let's use COALESCE in SQL to keep existing values if NULL is passed, 
    // BUT our Request struct has Option, so if it's None, we want to keep existing.
    
    sqlx::query(
        "UPDATE courses SET 
        title = COALESCE($1, title),
        description = COALESCE($2, description),
        price = COALESCE($3, price),
        level = COALESCE($4, level),
        language = COALESCE($5, language),
        thumbnail_url = COALESCE($6, thumbnail_url),
        is_published = COALESCE($7, is_published),
        category_id = COALESCE($8, category_id),
        updated_at = CURRENT_TIMESTAMP
        WHERE id = $9"
    )
    .bind(&req.title)
    .bind(&req.description)
    .bind(&req.price)
    .bind(&req.level)
    .bind(&req.language)
    .bind(&req.thumbnail_url)
    .bind(&req.is_published)
    .bind(&req.category_id)
    .bind(&course_id)
    .execute(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    let updated_course = query_as::<_, Course>(
        "SELECT * FROM courses WHERE id = $1"
    )
    .bind(&course_id)
    .fetch_one(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    Ok(HttpResponse::Ok().json(updated_course))
}
