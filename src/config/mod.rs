use std::env;

pub fn get_weather_api_key() -> String {
    env::var("WEATHER_API_KEY").expect("WEATHER_API_KEY must be set")
}

pub fn get_api_key() -> String {
    env::var("API_KEY").unwrap_or_else(|_| "default_key".to_string())
}

pub fn get_server_port() -> u16 {
    env::var("PORT")
        .unwrap_or_else(|_| "8080".to_string())
        .parse()
        .expect("PORT must be a valid number")
}

pub fn get_cache_ttl_seconds() -> u64 {
    env::var("CACHE_TTL_SECONDS")
        .unwrap_or_else(|_| "300".to_string())
        .parse()
        .expect("CACHE_TTL_SECONDS must be a valid number")
}
