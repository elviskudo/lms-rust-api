use actix_web::{
    dev::{Service, ServiceRequest, ServiceResponse, Transform},
    Error, HttpMessage,
};
use futures::future::{ok, Ready, LocalBoxFuture};
use std::rc::Rc;
use crate::services::auth::AuthService;
use crate::config::Config;
use actix_web::web;

pub struct AuthMiddleware {
    pub required_role: Option<String>,
}

impl<S, B> Transform<S, ServiceRequest> for AuthMiddleware
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Transform = AuthMiddlewareMiddleware<S>;
    type InitError = ();
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ok(AuthMiddlewareMiddleware {
            service: Rc::new(service),
            required_role: self.required_role.clone(),
        })
    }
}

pub struct AuthMiddlewareMiddleware<S> {
    service: Rc<S>,
    required_role: Option<String>,
}

impl<S, B> Service<ServiceRequest> for AuthMiddlewareMiddleware<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    fn poll_ready(&self, ctx: &mut core::task::Context<'_>) -> core::task::Poll<Result<(), Self::Error>> {
        self.service.poll_ready(ctx)
    }

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let srv = self.service.clone();
        let required_role = self.required_role.clone();

        Box::pin(async move {
            let auth_header = req.headers().get("Authorization");

            if let Some(auth_header) = auth_header {
                if let Ok(auth_str) = auth_header.to_str() {
                    if auth_str.starts_with("Bearer ") {
                        let token = &auth_str[7..];
                        
                        // Access Config from app_data
                        let config = req.app_data::<web::Data<Config>>().unwrap();
                        
                        match AuthService::validate_jwt(token, &config.jwt_secret) {
                            Ok(claims) => {
                                // Check role if required
                                if let Some(role) = &required_role {
                                    if &claims.role != role && &claims.role != "admin" { // Admin can access everything
                                        return Err(actix_web::error::ErrorForbidden("Insufficient permissions"));
                                    }
                                }
                                
                                // Insert claims into extensions for handlers to use
                                req.extensions_mut().insert(claims);
                                return srv.call(req).await;
                            }
                            Err(_) => return Err(actix_web::error::ErrorUnauthorized("Invalid token")),
                        }
                    }
                }
            }

            Err(actix_web::error::ErrorUnauthorized("Missing or invalid Authorization header"))
        })
    }
}
