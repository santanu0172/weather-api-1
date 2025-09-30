// src/services/weather_service.rs
use crate::cache::weather_cache::{get_cached_weather, set_cached_weather};
use crate::errors::AppError;
use crate::models::weather::WeatherResponse;
use crate::utils::http_client::get_weather_data;

pub async fn fetch_weather(city: &str) -> Result<WeatherResponse, AppError> {
    if let Some(cached) = get_cached_weather(city).await {
        return Ok(cached);
    }

    let data = get_weather_data(city).await?;
    let weather = WeatherResponse {
        city: city.to_string(),
        temperature: data.main.temp,
        description: data.weather[0].description.clone(),
    };

    set_cached_weather(city, weather.clone()).await;
    Ok(weather)
}
