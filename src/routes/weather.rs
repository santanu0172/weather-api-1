// src/routes/weather.rs
use actix_web::web;
use actix_web_httpauth::middleware::HttpAuthentication;
use crate::handlers::weather_handler::get_weather;
use crate::middlewares::auth::api_key_validator;

pub fn configure(cfg: &mut web::ServiceConfig) {
    let auth = HttpAuthentication::api_key(api_key_validator);
    cfg.service(
        web::scope("/api")
            .wrap(auth)
            .route("/weather", web::get().to(get_weather))
    );
}
