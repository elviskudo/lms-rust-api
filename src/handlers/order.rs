use actix_web::{web, HttpResponse, Responder, HttpMessage};
use sqlx::query_as;
use uuid::Uuid;
use validator::Validate;
use crate::models::order::{Order, CreateOrderRequest};
use crate::models::course::Course;
use crate::services::auth::Claims;
use crate::db::DbPool;
use crate::errors::AppError;

#[utoipa::path(
    post,
    path = "/orders",
    request_body = CreateOrderRequest,
    responses(
        (status = 201, description = "Order created successfully", body = Order),
        (status = 400, description = "Bad Request"),
        (status = 401, description = "Unauthorized"),
        (status = 500, description = "Internal Server Error")
    ),
    security(
        ("jwt" = [])
    ),
    tag = "Orders"
)]
pub async fn create_order(
    pool: web::Data<DbPool>,
    http_req: actix_web::HttpRequest,
    req: web::Json<CreateOrderRequest>,
) -> Result<HttpResponse, AppError> {
    req.validate().map_err(|e| AppError::BadRequest(e.to_string()))?;
    let claims = http_req.extensions().get::<Claims>().cloned().ok_or(AppError::Unauthorized)?;
    let user_id = claims.sub;

    // Verify course exists and get price
    let course = query_as::<_, Course>(
        "SELECT * FROM courses WHERE id = $1 AND is_published = TRUE"
    )
    .bind(&req.course_id)
    .fetch_optional(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    let course = course.ok_or(AppError::BadRequest("Course not found".to_string()))?;
    let price = course.price.unwrap_or(0.0);

    // Check if already enrolled
    let enrollment_exists = sqlx::query(
        "SELECT user_id FROM enrollments WHERE user_id = $1 AND course_id = $2"
    )
    .bind(&user_id)
    .bind(&req.course_id)
    .fetch_optional(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    if enrollment_exists.is_some() {
        return Err(AppError::BadRequest("Already enrolled".to_string()));
    }

    let order_id = Uuid::new_v4().to_string();

    sqlx::query(
        "INSERT INTO orders (id, user_id, course_id, amount, status, payment_provider) VALUES ($1, $2, $3, $4, 'pending', 'mock')"
    )
    .bind(&order_id)
    .bind(&user_id)
    .bind(&req.course_id)
    .bind(price)
    .execute(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    let order = query_as::<_, Order>(
        "SELECT * FROM orders WHERE id = $1"
    )
    .bind(&order_id)
    .fetch_one(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    Ok(HttpResponse::Created().json(order))
}

#[utoipa::path(
    post,
    path = "/orders/{id}/pay",
    params(
        ("id" = String, Path, description = "Order ID")
    ),
    responses(
        (status = 200, description = "Order paid and enrolled", body = Order),
        (status = 400, description = "Bad Request"),
        (status = 401, description = "Unauthorized"),
        (status = 500, description = "Internal Server Error")
    ),
    security(
        ("jwt" = [])
    ),
    tag = "Orders"
)]
pub async fn complete_order(
    pool: web::Data<DbPool>,
    path: web::Path<String>,
    http_req: actix_web::HttpRequest,
) -> Result<HttpResponse, AppError> {
    let order_id = path.into_inner();
    let claims = http_req.extensions().get::<Claims>().cloned().ok_or(AppError::Unauthorized)?;
    let user_id = claims.sub;

    // Get order
    let order = query_as::<_, Order>(
        "SELECT * FROM orders WHERE id = $1"
    )
    .bind(&order_id)
    .fetch_optional(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    let order = order.ok_or(AppError::BadRequest("Order not found".to_string()))?;

    if order.user_id != user_id {
        return Err(AppError::Unauthorized);
    }

    if order.status == "completed" {
        return Err(AppError::BadRequest("Order already completed".to_string()));
    }

    // Simulate payment processing... success!

    // Update order status
    sqlx::query(
        "UPDATE orders SET status = 'completed', updated_at = CURRENT_TIMESTAMP WHERE id = $1"
    )
    .bind(&order_id)
    .execute(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    // Enroll user
    sqlx::query(
        "INSERT OR IGNORE INTO enrollments (user_id, course_id) VALUES ($1, $2)"
    )
    .bind(&user_id)
    .bind(&order.course_id)
    .execute(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    let updated_order = query_as::<_, Order>(
        "SELECT * FROM orders WHERE id = $1"
    )
    .bind(&order_id)
    .fetch_one(pool.get_ref())
    .await
    .map_err(|_| AppError::InternalServerError)?;

    Ok(HttpResponse::Ok().json(updated_order))
}
