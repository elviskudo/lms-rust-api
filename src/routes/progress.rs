use actix_web::web;
use crate::handlers::progress;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("")
            .route("/courses/{id}/lectures/{lecture_id}/complete", web::post().to(progress::mark_lecture_complete))
            .route("/courses/{id}/progress", web::get().to(progress::get_course_progress))
    );
}
