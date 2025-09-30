use actix_web::{test, web, App};
use weather_api::routes;

#[actix_web::test]
async fn test_weather_endpoint_200() {
    let app = test::init_service(App::new().configure(routes::init_routes)).await;

    let req = test::TestRequest::get()
        .uri("/api/weather?city=Jakarta")
        .insert_header(("X-API-Key", "default_key"))
        .to_request();

    let resp = test::call_service(&app, req).await;
    assert!(resp.status().is_success());
}

#[actix_web::test]
async fn test_weather_endpoint_401() {
    let app = test::init_service(App::new().configure(routes::init_routes)).await;

    let req = test::TestRequest::get()
        .uri("/api/weather?city=Jakarta")
        .to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 401);
}
