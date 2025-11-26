use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use validator::Validate;
use utoipa::ToSchema;

#[derive(Debug, Serialize, Deserialize, FromRow, ToSchema)]
pub struct Section {
    pub id: String,
    pub course_id: String,
    pub title: String,
    pub order_index: i32,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateSectionRequest {
    pub course_id: String,
    #[validate(length(min = 1))]
    pub title: String,
    pub order_index: i32,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateSectionRequest {
    pub title: Option<String>,
    pub order_index: Option<i32>,
}

#[derive(Debug, Serialize, Deserialize, FromRow, ToSchema)]
pub struct Lecture {
    pub id: String,
    pub section_id: String,
    pub title: String,
    pub video_url: Option<String>,
    pub duration: Option<i32>,
    pub is_preview: bool,
    pub order_index: i32,
    pub content: Option<String>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateLectureRequest {
    pub section_id: String,
    #[validate(length(min = 1))]
    pub title: String,
    pub video_url: Option<String>,
    pub duration: Option<i32>,
    pub is_preview: Option<bool>,
    pub order_index: i32,
    pub content: Option<String>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateLectureRequest {
    pub title: Option<String>,
    pub video_url: Option<String>,
    pub duration: Option<i32>,
    pub is_preview: Option<bool>,
    pub order_index: Option<i32>,
    pub content: Option<String>,
}
