use axum::Router;
use axum::http::{HeaderValue, Method};
use axum::routing::{get, post, put};
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::{ServeDir, ServeFile};
use tower_http::trace::TraceLayer;

use crate::api;
use crate::state::AppState;

/// Build the full HTTP router. Kept out of `main` so integration tests
/// exercise exactly the routes the server serves.
pub fn router(state: AppState, allowed_origins: &[String], front_dir: Option<&str>) -> Router {
    let origins: Vec<HeaderValue> = allowed_origins
        .iter()
        .filter_map(|o| o.parse().ok())
        .collect();
    let cors = CorsLayer::new()
        .allow_origin(origins)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers(Any);

    let api = Router::new()
        .route("/api/health", get(api::health::health))
        .route("/api/me", get(api::me::get).patch(api::me::rename))
        .route("/api/me/profile", get(api::me::profile))
        .route("/api/games", get(api::games::list))
        .route("/api/join", post(api::join::join))
        .route("/api/live", get(api::live::upgrade))
        .route("/api/sessions", post(api::sessions::create))
        .route("/api/sessions/{code}", get(api::sessions::get))
        .route("/api/sessions/{code}/join", post(api::sessions::join))
        .route("/api/sessions/{code}/leave", post(api::sessions::leave))
        .route(
            "/api/sessions/{code}/settings",
            put(api::sessions::settings),
        )
        .route("/api/sessions/{code}/start", post(api::sessions::start))
        .route("/api/sessions/{code}/actions", post(api::sessions::act))
        .route("/api/sessions/{code}/rematch", post(api::sessions::rematch))
        .route("/api/evenings", post(api::evenings::create))
        .route("/api/evenings/{code}", get(api::evenings::get))
        .route("/api/evenings/{code}/join", post(api::evenings::join))
        .route("/api/evenings/{code}/leave", post(api::evenings::leave))
        .route("/api/evenings/{code}/games", post(api::evenings::launch))
        .route("/api/evenings/{code}/end", post(api::evenings::end))
        .route("/api/tv/pair", post(api::tv::pair))
        .route("/api/tv", get(api::tv::get))
        .with_state(state);

    let app = match front_dir {
        // The built client, with every unknown path falling back to
        // index.html so client-side routes survive a reload.
        Some(dir) => {
            let index = format!("{dir}/index.html");
            api.fallback_service(ServeDir::new(dir).fallback(ServeFile::new(index)))
        }
        None => api,
    };
    app.layer(cors).layer(TraceLayer::new_for_http())
}
