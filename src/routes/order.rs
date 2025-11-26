use actix_web::web;
use crate::handlers::order;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("")
            .route("/orders", web::post().to(order::create_order))
            .route("/orders/{id}/pay", web::post().to(order::complete_order))
    );
}
