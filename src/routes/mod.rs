// src/routes/mod.rs
use actix_web::web;

pub fn init_routes(cfg: &mut web::ServiceConfig) {
    cfg.configure(weather::configure);
}

mod weather;
