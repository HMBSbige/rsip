use actix_web::test::{self, TestRequest};

use super::*;

#[actix_web::test]
async fn health_returns_empty_ok() {
    let app = test::init_service(App::new().service(health)).await;
    let req = TestRequest::with_uri("/health").to_request();
    let resp = test::call_service(&app, req).await;

    assert_eq!(resp.status(), StatusCode::OK);
    assert!(resp.headers().is_empty());
    assert!(test::read_body(resp).await.is_empty());
}

#[actix_web::test]
async fn returns_first_forwarded_ip() {
    let app = test::init_service(App::new().service(get_client_ip)).await;

    for (xff, expected) in [("192.0.2.1", "192.0.2.1"), (" 2001:0db8::2 , 192.0.2.1", "2001:db8::2")] {
        let req = TestRequest::default().insert_header((X_FORWARDED_FOR, xff)).to_request();
        let resp = test::call_service(&app, req).await;

        assert_eq!(resp.status(), StatusCode::OK);
        assert_eq!(test::read_body(resp).await, expected);
    }
}

#[actix_web::test]
async fn falls_back_to_peer_when_first_forwarded_ip_is_missing_or_invalid() {
    let app = test::init_service(App::new().service(get_client_ip)).await;
    let peer = "[::ffff:192.0.2.1]:5678".parse().expect("valid socket address");

    for req in [TestRequest::default(), TestRequest::default().insert_header((X_FORWARDED_FOR, "unknown, 192.0.2.2"))] {
        let resp = test::call_service(&app, req.peer_addr(peer).to_request()).await;

        assert_eq!(resp.status(), StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(test::read_body(resp).await, "192.0.2.1");
    }
}
