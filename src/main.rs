mod config;
mod db;
mod errors;
mod handlers;
mod models;
mod routes;
mod middleware;
mod services;

use actix_web::{web, App, HttpServer, HttpResponse, Responder};
use actix_cors::Cors;
use config::Config;
use db::init_db;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

#[derive(OpenApi)]
#[openapi(
    paths(
        health_check,
        handlers::auth::register,
        handlers::auth::login,
        handlers::category::create_category,
        handlers::category::get_categories,
        handlers::course::create_course,
        handlers::course::get_courses,
        handlers::course::get_course,
        handlers::course::update_course,
        handlers::curriculum::create_section,
        handlers::curriculum::create_lecture,
        handlers::curriculum::get_course_curriculum,
        handlers::public_course::get_public_courses,
        handlers::public_course::get_public_course_details,
        handlers::enrollment::enroll_course,
        handlers::enrollment::get_my_courses,
        handlers::progress::mark_lecture_complete,
        handlers::progress::get_course_progress,
        handlers::review::create_review,
        handlers::review::get_course_reviews,
        handlers::order::create_order,
        handlers::order::complete_order
    ),
    components(
        schemas(
            models::user::RegisterRequest,
            models::user::LoginRequest,
            models::user::AuthResponse,
            models::user::User,
            models::course::Category,
            models::course::CreateCategoryRequest,
            models::course::Course,
            models::course::CreateCourseRequest,
            models::course::UpdateCourseRequest,
            models::curriculum::Section,
            models::curriculum::CreateSectionRequest,
            models::curriculum::UpdateSectionRequest,
            models::curriculum::Lecture,
            models::curriculum::CreateLectureRequest,
            models::curriculum::UpdateLectureRequest,
            models::enrollment::Enrollment,
            models::enrollment::EnrollmentResponse,
            models::progress::LectureCompletion,
            models::progress::CourseProgress,
            models::review::Review,
            models::review::CreateReviewRequest,
            models::review::CourseListing,
            models::review::PagedResponse<models::review::CourseListing>,
            models::order::Order,
            models::order::CreateOrderRequest
        )
    ),
    tags(
        (name = "Health", description = "Health check endpoint"),
        (name = "Auth", description = "Authentication endpoints"),
        (name = "Categories", description = "Category management endpoints"),
        (name = "Courses", description = "Course management endpoints"),
        (name = "Curriculum", description = "Curriculum management endpoints"),
        (name = "Marketplace", description = "Public marketplace endpoints"),
        (name = "Enrollment", description = "Enrollment endpoints"),
        (name = "Progress", description = "Progress tracking endpoints"),
        (name = "Orders", description = "Order management endpoints")
    ),
    security(
        ("jwt" = [])
    )
)]
struct ApiDoc;

#[utoipa::path(
    get,
    path = "/health",
    responses(
        (status = 200, description = "API is healthy", body = String)
    )
)]
async fn health_check() -> impl Responder {
    HttpResponse::Ok().body("LMS API is running")
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let config = Config::init();
    let config_data = web::Data::new(config.clone());
    
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));

    let pool = init_db(&config.database_url).await.expect("Failed to initialize database");
    
    log::info!("Starting server at http://{}:{}", config.host, config.port);

    HttpServer::new(move || {
        let cors = Cors::default()
            .allow_any_origin()
            .allow_any_method()
            .allow_any_header();

        App::new()
            .wrap(cors)
            .wrap(actix_web::middleware::Logger::default())
            .app_data(web::Data::new(pool.clone()))
            .app_data(config_data.clone())
            .configure(routes::auth::config)
            .configure(routes::course::config)
            .configure(routes::curriculum::config)
            .configure(routes::public_course::config)
            .configure(routes::enrollment::config)
            .configure(routes::progress::config)
            .configure(routes::review::config)
            .configure(routes::order::config)
            .service(
                SwaggerUi::new("/swagger-ui/{_:.*}")
                    .url("/api-docs/openapi.json", ApiDoc::openapi()),
            )
            .service(
                web::resource("/health").route(web::get().to(health_check))
            )
    })
    .bind((config.host.as_str(), config.port))?
    .run()
    .await
}
