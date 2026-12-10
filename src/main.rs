use actix_web::http::{StatusCode, header::X_FORWARDED_FOR};
use actix_web::{App, HttpRequest, HttpResponse, HttpServer, Responder, get};
use std::env;
use std::net::{IpAddr, Ipv6Addr};

#[get("/health")]
async fn health() -> impl Responder {
    HttpResponse::Ok()
}

#[get("/")]
async fn get_client_ip(req: HttpRequest) -> (String, StatusCode) {
    let xff = req.headers().get(X_FORWARDED_FOR).and_then(|v| v.to_str().ok()?.split(',').next()?.trim().parse::<IpAddr>().ok());
    if let Some(ip) = xff {
        return (ip.to_string(), StatusCode::OK);
    }

    // unreachable!()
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
