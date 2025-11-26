use actix_web::web;
use crate::handlers::public_course;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/public/courses")
            .route("", web::get().to(public_course::get_public_courses))
            .route("/{slug}", web::get().to(public_course::get_public_course_details))
    );
}
