// src/cache/weather_cache.rs
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;
use crate::models::weather::WeatherResponse;

type Cache = Arc<RwLock<HashMap<String, (WeatherResponse, Instant)>>>;

lazy_static::lazy_static! {
    pub static ref WEATHER_CACHE: Cache = Arc::new(RwLock::new(HashMap::new()));
}

pub async fn get_cached_weather(city: &str) -> Option<WeatherResponse> {
    let cache = WEATHER_CACHE.read().await;
    if let Some((data, instant)) = cache.get(city) {
        let ttl = crate::config::get_cache_ttl_seconds();
        if instant.elapsed() < Duration::from_secs(ttl) {
            return Some(data.clone());
        }
    }
    None
}

pub async fn set_cached_weather(city: &str, data: WeatherResponse) {
    let mut cache = WEATHER_CACHE.write().await;
    cache.insert(city.to_string(), (data, Instant::now()));
}
