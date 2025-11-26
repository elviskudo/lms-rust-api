use actix_web::web;
use crate::handlers::{category, course};
use crate::middleware::auth::AuthMiddleware;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/categories")
            .route("", web::get().to(category::get_categories))
            .service(
                web::resource("")
                    .route(web::post().to(category::create_category))
                    .wrap(AuthMiddleware { required_role: Some("admin".to_string()) })
            )
    );

    cfg.service(
        web::scope("/courses")
            .route("", web::get().to(course::get_courses))
            .route("/{id}", web::get().to(course::get_course))
            .service(
                web::resource("")
                    .route(web::post().to(course::create_course))
                    .wrap(AuthMiddleware { required_role: Some("instructor".to_string()) })
            )
            .service(
                web::resource("/{id}")
                    .route(web::put().to(course::update_course))
                    .wrap(AuthMiddleware { required_role: Some("instructor".to_string()) })
            )
    );
}
