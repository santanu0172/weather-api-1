// src/middlewares/logging.rs
use actix_web::middleware::Logger;

pub fn logger() -> Logger {
    Logger::default()
}
