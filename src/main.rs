use actix_web::http::StatusCode;
use actix_web::http::header::{HeaderMap, X_FORWARDED_FOR};
use actix_web::{App, HttpRequest, HttpResponse, HttpServer, get};
use std::env;
use std::net::{IpAddr, Ipv6Addr};

#[get("/health")]
async fn health() -> HttpResponse {
    HttpResponse::new(StatusCode::OK)
}

fn forwarded_ip(headers: &HeaderMap) -> Option<IpAddr> {
    let value = headers.get(X_FORWARDED_FOR)?.to_str().ok()?;
    value.split(',').next()?.trim_ascii().parse().ok()
}

#[get("/")]
async fn get_client_ip(req: HttpRequest) -> (String, StatusCode) {
    if let Some(ip) = forwarded_ip(req.headers()) {
        return (ip.to_string(), StatusCode::OK);
    }

    let peer = req.peer_addr().map_or_default(|addr| addr.ip().to_canonical().to_string());
    (peer, StatusCode::INTERNAL_SERVER_ERROR)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let port = env::var("RSIP_PORT_NUMBER").ok().and_then(|p| p.parse().ok()).unwrap_or(80);

    HttpServer::new(|| App::new().service(health).service(get_client_ip)).bind((Ipv6Addr::UNSPECIFIED, port))?.run().await
}

#[cfg(test)]
mod tests;
