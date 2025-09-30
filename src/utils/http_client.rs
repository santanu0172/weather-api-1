use crate::config;
use crate::errors::AppError;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct WeatherApiResponse {
    pub weather: Vec<WeatherInfo>,
    pub main: MainInfo,
}

#[derive(Debug, Deserialize)]
pub struct WeatherInfo {
    pub description: String,
}

#[derive(Debug, Deserialize)]
pub struct MainInfo {
    pub temp: f64,
}

pub async fn get_weather_data(city: &str) -> Result<WeatherApiResponse, AppError> {
    let api_key = config::get_weather_api_key();
    let url = format!(
        "https://api.openweathermap.org/data/2.5/weather?q={}&appid={}&units=metric",
        city, api_key
    );

    let resp = reqwest::get(&url).await?;
    let data = resp.json().await?;
    Ok(data)
}
