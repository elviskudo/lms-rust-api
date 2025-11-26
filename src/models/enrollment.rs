use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use chrono::{DateTime, Utc};
use utoipa::ToSchema;
use crate::models::course::Course;

#[derive(Debug, Serialize, Deserialize, FromRow, ToSchema)]
pub struct Enrollment {
    pub user_id: String,
    pub course_id: String,
    pub enrolled_at: Option<DateTime<Utc>>,
    pub progress_percent: Option<f64>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct EnrollmentResponse {
    pub enrollment: Enrollment,
    pub course: Course,
}
