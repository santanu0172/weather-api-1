// src/middlewares/rate_limit.rs
use actix_governor::{Governor, GovernorConfigBuilder, PeerIpKeyExtractor};

pub fn rate_limit() -> Governor<PeerIpKeyExtractor> {
    let config = GovernorConfigBuilder::default()
        .per_second(2)
        .burst_size(5)
        .finish()
        .unwrap();
    Governor::new(&config)
}
