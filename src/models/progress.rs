use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use chrono::{DateTime, Utc};
use utoipa::ToSchema;

#[derive(Debug, Serialize, Deserialize, FromRow, ToSchema)]
pub struct LectureCompletion {
    pub user_id: String,
    pub lecture_id: String,
    pub course_id: String,
    pub completed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct CourseProgress {
    pub course_id: String,
    pub progress_percent: f64,
    pub completed_lectures: Vec<String>, // List of completed lecture IDs
}
