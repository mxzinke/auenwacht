//! HTTP-Schicht: Routen, Schutzprüfungen und die eingebettete Webseite.

use std::borrow::Cow;
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::extract::rejection::StringRejection;
use axum::extract::{ConnectInfo, DefaultBodyLimit, Path, Request, State};
use axum::http::uri::Authority;
use axum::http::{HeaderMap, HeaderName, HeaderValue, Method, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use rust_embed::RustEmbed;
use serde::Deserialize;
use tower_http::timeout::TimeoutLayer;

use crate::error::ApiError;
use crate::network;
use crate::room::{JoinReply, MAX_REQUEST_BYTES, Room};

const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);

pub type SharedRoom = Arc<Mutex<Room>>;

/// Die gebaute Webseite. Ohne `dist/` bleibt sie leer und der Build läuft durch.
#[derive(RustEmbed)]
#[folder = "../../dist/"]
#[allow_missing = true]
struct Website;

/// Eine Datei der eingebetteten Webseite, benannt ab ihrer Wurzel.
pub fn website_file(path: &str) -> Option<Cow<'static, [u8]>> {
    Website::get(path).map(|file| file.data)
}

pub fn website_paths() -> impl Iterator<Item = Cow<'static, str>> {
    Website::iter()
}

pub fn has_website() -> bool {
    Website::get("index.html").is_some()
}

pub fn router(room: SharedRoom) -> Router {
    Router::new()
        .route("/api/room", get(room_info))
        .route("/api/join", post(join))
        .route("/api/frame", post(frame))
        .route("/api/{*rest}", get(unknown_api).post(unknown_api))
        .route("/", get(index))
        .route("/{*path}", get(file))
        .with_state(room)
        .layer(DefaultBodyLimit::max(MAX_REQUEST_BYTES))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            REQUEST_TIMEOUT,
        ))
        .layer(middleware::from_fn(guard))
}

/// Führt `action` auf der Sitzung aus. Ein Absturz der Engine vergiftet die
/// Sperre, danach bekommt jeder Spieler diese Meldung statt eines Hängers.
pub fn with_room<T>(
    room: &Mutex<Room>,
    action: impl FnOnce(&mut Room) -> Result<T, ApiError>,
) -> Result<T, ApiError> {
    let mut room = room.lock().map_err(|_| {
        ApiError::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Der Bote ist ausgeblieben. Ladet Euren Gast erneut ein.",
        )
    })?;
    action(&mut room)
}

async fn room_info() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "lan": true }))
}

#[derive(Deserialize)]
struct JoinRequest {
    code: String,
}

async fn join(
    State(room): State<SharedRoom>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    body: Result<String, StringRejection>,
) -> Result<Json<JoinReply>, ApiError> {
    let request: JoinRequest = serde_json::from_str(&body.map_err(unreadable)?)
        .map_err(|_| ApiError::new(StatusCode::BAD_REQUEST, "Nennt die Losung."))?;
    with_room(&room, |room| {
        room.join(&request.code, peer.ip(), Instant::now())
    })
    .map(Json)
}

async fn frame(
    State(room): State<SharedRoom>,
    body: Result<String, StringRejection>,
) -> Result<Response, ApiError> {
    let body = body.map_err(unreadable)?;
    let reply = with_room(&room, |room| room.frame(&body, Instant::now()))?;
    Ok(([(header::CONTENT_TYPE, "application/json")], reply).into_response())
}

fn unreadable(rejection: StringRejection) -> ApiError {
    let status = rejection.status();
    let message = if status == StatusCode::PAYLOAD_TOO_LARGE {
        "Der Brief ist zu lang."
    } else {
        "Der Brief war nicht lesbar."
    };
    ApiError::new(status, message)
}

async fn unknown_api() -> ApiError {
    ApiError::new(StatusCode::NOT_FOUND, "Dieser Weg ist unbekannt.")
}

async fn index() -> Response {
    if has_website() {
        return serve("index.html");
    }
    let hint = "<!doctype html><html lang=\"de\"><meta charset=\"utf-8\"><title>Auenwacht</title>\
        <p>Dieses Programm wurde ohne die Webseite gebaut. Führe zuerst <code>npm run build</code> \
        aus und baue es dann neu.</p></html>";
    (StatusCode::SERVICE_UNAVAILABLE, Html(hint)).into_response()
}

async fn file(Path(path): Path<String>) -> Response {
    serve(&path)
}

/// Sucht nur in der eingebetteten Dateiliste. Das Dateisystem ist nie beteiligt,
/// also führt auch `..` nirgendwohin.
fn serve(path: &str) -> Response {
    let Some(file) = Website::get(path) else {
        return ApiError::new(StatusCode::NOT_FOUND, "Diese Schrift fehlt.").into_response();
    };
    // Vite schreibt einen Inhalts-Hash in die Namen unter `assets/`.
    let caching = if path.starts_with("assets/") {
        "public, max-age=31536000, immutable"
    } else {
        "no-cache"
    };
    let headers = [
        (header::CONTENT_TYPE, file.metadata.mimetype()),
        (header::CACHE_CONTROL, caching),
    ];
    (headers, file.data).into_response()
}

/// Lässt nur Geräte aus lokalen Netzen und Anfragen der eigenen Seite durch.
async fn guard(
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    request: Request,
    next: Next,
) -> Response {
    let is_api = request.uri().path().starts_with("/api/");
    let mut response = match check_request(peer.ip(), request.method(), request.headers()) {
        Ok(()) => next.run(request).await,
        Err(error) => error.into_response(),
    };
    let headers = response.headers_mut();
    for (name, value) in [
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (header::X_FRAME_OPTIONS, "DENY"),
        (header::REFERRER_POLICY, "no-referrer"),
        (
            HeaderName::from_static("cross-origin-resource-policy"),
            "same-origin",
        ),
    ] {
        headers.insert(name, HeaderValue::from_static(value));
    }
    if is_api {
        headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    }
    response
}

fn check_request(peer: IpAddr, method: &Method, headers: &HeaderMap) -> Result<(), ApiError> {
    let forbidden = |message: &str| Err(ApiError::new(StatusCode::FORBIDDEN, message));
    if !matches!(peer, IpAddr::V4(ip) if network::is_local(ip)) {
        return forbidden("Der Zweikampf ist Gästen im eigenen Haus vorbehalten.");
    }
    // Eine fremde Domain, die auf diesen Rechner zeigt, wäre DNS-Rebinding.
    let host = text(headers, header::HOST).unwrap_or_default();
    if !is_ip_or_localhost(host) {
        return forbidden("Folgt der Anschrift im Brief.");
    }
    if headers.contains_key(header::ORIGIN)
        && text(headers, header::ORIGIN) != Some(&format!("http://{host}"))
    {
        return forbidden("Fremde Boten bleiben vor dem Tor.");
    }
    // JSON zwingt fremde Seiten zu einer CORS-Vorabfrage, die hier scheitert.
    if method == Method::POST && !is_json(headers) {
        return Err(ApiError::new(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "Diese Schrift versteht der Torwächter nicht.",
        ));
    }
    Ok(())
}

fn is_ip_or_localhost(host: &str) -> bool {
    host.parse::<Authority>().is_ok_and(|authority| {
        let name = authority.host();
        name.eq_ignore_ascii_case("localhost") || name.parse::<IpAddr>().is_ok()
    })
}

fn is_json(headers: &HeaderMap) -> bool {
    text(headers, header::CONTENT_TYPE).is_some_and(|value| {
        let media_type = value.split(';').next().unwrap_or_default();
        media_type.trim().eq_ignore_ascii_case("application/json")
    })
}

fn text(headers: &HeaderMap, name: HeaderName) -> Option<&str> {
    headers.get(name)?.to_str().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn public_peers_are_refused() {
        let mut headers = HeaderMap::new();
        headers.insert(header::HOST, HeaderValue::from_static("192.168.0.2:28470"));
        let check = |peer: &str| check_request(peer.parse().unwrap(), &Method::GET, &headers);
        assert!(check("192.168.0.7").is_ok());
        assert_eq!(check("8.8.8.8").unwrap_err().status, StatusCode::FORBIDDEN);
    }
}
