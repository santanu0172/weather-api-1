// src/middlewares/auth.rs
use actix_web::{dev::ServiceRequest, Error, HttpResponse};
use actix_web_httpauth::extractors::api_key::{ApiKey, Config as ApiKeyConfig};
use actix_web_httpauth::extractors::AuthenticationError;

pub async fn api_key_validator(
    req: ServiceRequest,
    key: ApiKey,
) -> Result<ServiceRequest, (Error, ServiceRequest)> {
    let expected_key = crate::config::get_api_key();
    if key.key() == expected_key {
        Ok(req)
    } else {
        let config = req
            .app_data::<ApiKeyConfig>()
            .cloned()
            .unwrap_or_else(ApiKeyConfig::default);
        Err((AuthenticationError::from(config).into(), req))
    }
}   
