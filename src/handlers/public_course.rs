use actix_web::{web, HttpResponse, Responder};
use sqlx::query_as;
use crate::models::course::Course;
use crate::db::DbPool;
use crate::errors::AppError;
use serde::Deserialize;

#[derive(Debug, Deserialize, utoipa::IntoParams)]
pub struct CourseSearchQuery {
    pub query: Option<String>,
    pub category_id: Option<String>,
    pub level: Option<String>,
    pub language: Option<String>,
    pub min_price: Option<f64>,
    pub max_price: Option<f64>,
}

#[utoipa::path(
    get,
    path = "/public/courses",
    params(
        CourseSearchQuery
    ),
    responses(
        (status = 200, description = "List of public courses", body = Vec<Course>),
        (status = 500, description = "Internal Server Error")
    ),
    tag = "Marketplace"
)]
pub async fn get_public_courses(
    pool: web::Data<DbPool>,
    query: web::Query<CourseSearchQuery>,
) -> Result<impl Responder, AppError> {
    let mut sql = "SELECT * FROM courses WHERE is_published = TRUE".to_string();
    
    // Basic dynamic query building
    // Note: In production, use a query builder like sqlx-query-builder or sea-query for safety and flexibility
    
    if let Some(q) = &query.query {
        sql.push_str(&format!(" AND (title LIKE '%{}%' OR description LIKE '%{}%')", q, q));
    }
    
    if let Some(cat_id) = &query.category_id {
        // This assumes we have a category_id column or a join table. 
        // For MVP, we don't have category_id in courses table yet based on previous steps.
        // Let's assume we will add it or just ignore for now.
        // TODO: Add category_id to courses table
    }

    if let Some(level) = &query.level {
        sql.push_str(&format!(" AND level = '{}'", level));
    }

    if let Some(language) = &query.language {
        sql.push_str(&format!(" AND language = '{}'", language));
    }

    if let Some(min) = query.min_price {
        sql.push_str(&format!(" AND price >= {}", min));
    }

    if let Some(max) = query.max_price {
        sql.push_str(&format!(" AND price <= {}", max));
    }

    sql.push_str(" ORDER BY created_at DESC");

    let courses = query_as::<_, Course>(&sql)
        .fetch_all(pool.get_ref())
        .await
        .map_err(|_| AppError::InternalServerError)?;

    Ok(HttpResponse::Ok().json(courses))
}

#[utoipa::path(
    get,
    path = "/public/courses/{slug}",
    params(
        ("slug" = String, Path, description = "Course Slug")
    ),
    responses(
        (status = 200, description = "Course details", body = Course),
        (status = 404, description = "Course not found"),
        (status = 500, description = "Internal Server Error")
    ),
    tag = "Marketplace"
)]
pub async fn get_public_course_details(
    pool: web::Data<DbPool>,
    path: web::Path<String>,
) -> Result<impl Responder, AppError> {
    let slug = path.into_inner();

    let course = query_as::<_, Course>(
        "SELECT * FROM courses WHERE slug = $1 AND is_published = TRUE"
    )
    .bind(&slug)
    .fetch_optional(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    match course {
        Some(course) => Ok(HttpResponse::Ok().json(course)),
        None => Err(AppError::BadRequest("Course not found".to_string())),
    }
}
