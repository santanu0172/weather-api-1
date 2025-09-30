// src/handlers/weather_handler.rs
use actix_web::{web, HttpResponse};
use crate::models::weather::WeatherQuery;
use crate::services::weather_service::fetch_weather;

pub async fn get_weather(query: web::Query<WeatherQuery>) -> HttpResponse {
    match fetch_weather(&query.city).await {
        Ok(data) => HttpResponse::Ok().json(data),
        Err(e) => e.error_response(),
    }
}
