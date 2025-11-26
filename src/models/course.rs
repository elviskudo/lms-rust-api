use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use chrono::{DateTime, Utc};
use validator::Validate;
use utoipa::ToSchema;

#[derive(Debug, Serialize, Deserialize, FromRow, ToSchema)]
pub struct Category {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub parent_id: Option<String>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateCategoryRequest {
    #[validate(length(min = 1))]
    pub name: String,
    pub parent_id: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, FromRow, ToSchema)]
pub struct Course {
    pub id: String,
    pub instructor_id: String,
    pub category_id: Option<String>,
    pub title: String,
    pub slug: String,
    pub description: Option<String>,
    pub price: Option<f64>,
    pub level: Option<String>,
    pub language: Option<String>,
    pub thumbnail_url: Option<String>,
    pub is_published: bool,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateCourseRequest {
    #[validate(length(min = 5))]
    pub title: String,
    pub category_id: Option<String>,
    pub description: Option<String>,
    pub price: Option<f64>,
    pub level: Option<String>,
    pub language: Option<String>,
    pub thumbnail_url: Option<String>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateCourseRequest {
    pub title: Option<String>,
    pub category_id: Option<String>,
    pub description: Option<String>,
    pub price: Option<f64>,
    pub level: Option<String>,
    pub language: Option<String>,
    pub thumbnail_url: Option<String>,
    pub is_published: Option<bool>,
}
