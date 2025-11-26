use serde::Deserialize;
use dotenvy::dotenv;
use std::env;

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub database_url: String,
    pub redis_url: String,
    pub jwt_secret: String,
    pub cloudinary_url: String,
}

impl Config {
    pub fn init() -> Self {
        dotenv().ok();
        
        let host = env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
        let port = env::var("PORT").unwrap_or_else(|_| "8080".to_string()).parse().expect("PORT must be a number");
        let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
        let redis_url = env::var("REDIS_URL").expect("REDIS_URL must be set");
        let jwt_secret = env::var("JWT_SECRET").expect("JWT_SECRET must be set");
        let cloudinary_url = env::var("CLOUDINARY_URL").expect("CLOUDINARY_URL must be set");

        Config {
            host,
            port,
            database_url,
            redis_url,
            jwt_secret,
            cloudinary_url,
        }
    }
}
