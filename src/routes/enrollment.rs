use actix_web::web;
use crate::handlers::enrollment;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("")
            .route("/courses/{id}/enroll", web::post().to(enrollment::enroll_course))
            .route("/my-courses", web::get().to(enrollment::get_my_courses))
    );
}
