use actix_web::web;
use crate::handlers::curriculum;
use crate::middleware::auth::AuthMiddleware;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/sections")
            .route("", web::post().to(curriculum::create_section).wrap(AuthMiddleware { required_role: Some("instructor".to_string()) }))
    );

    cfg.service(
        web::scope("/lectures")
            .route("", web::post().to(curriculum::create_lecture).wrap(AuthMiddleware { required_role: Some("instructor".to_string()) }))
    );

    cfg.service(
        web::scope("/courses/{id}/curriculum")
            .route("", web::get().to(curriculum::get_course_curriculum))
    );
}
