use actix_web::web;
use crate::handlers::review;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("")
            .route("/courses/{id}/reviews", web::post().to(review::create_review))
            .route("/public/courses/{id}/reviews", web::get().to(review::get_course_reviews))
    );
}
