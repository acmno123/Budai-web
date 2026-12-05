use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    net::SocketAddr,
    path::PathBuf,
    sync::Arc,
};
use tokio::sync::RwLock;
use tower_http::{
    cors::{Any, CorsLayer},
    services::{ServeDir, ServeFile},
};
use tracing::info;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ChangelogEntry {
    pub version: String,
    pub date: String,
    pub tag: String,
    pub title: String,
    pub items: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UpdateRequest {
    pub id: u64,
    pub name: String,
    pub req_type: String,
    pub text: String,
    pub votes: u32,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct NewUpdateRequest {
    pub name: String,
    pub req_type: String,
    pub text: String,
}

#[derive(Debug, Deserialize)]
pub struct NewChangelogPayload {
    pub version: String,
    pub date: Option<String>,
    pub tag: Option<String>,
    pub title: String,
    pub items: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: &'static str,
    pub game_url: &'static str,
    pub latest_version: String,
    pub total_requests: usize,
}

#[derive(Clone)]
struct AppState {
    changelog_path: PathBuf,
    requests_path: PathBuf,
    changelog: Arc<RwLock<Vec<ChangelogEntry>>>,
    requests: Arc<RwLock<Vec<UpdateRequest>>>,
}

fn load_json_or_default<T: for<'de> Deserialize<'de>>(path: &PathBuf) -> Vec<T> {
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str::<Vec<T>>(&s).ok())
        .unwrap_or_default()
}

fn save_json<T: Serialize>(path: &PathBuf, data: &[T]) {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(data) {
        let _ = fs::write(path, json);
    }
}

async fn health(State(state): State<AppState>) -> impl IntoResponse {
    let logs = state.changelog.read().await;
    let reqs = state.requests.read().await;
    let latest_version = logs
        .first()
        .map(|l| l.version.clone())
        .unwrap_or_else(|| "v4.6".to_string());

    Json(HealthResponse {
        status: "ok",
        game_url: "https://budai-gta.ai.studio",
        latest_version,
        total_requests: reqs.len(),
    })
}

async fn get_changelog(State(state): State<AppState>) -> impl IntoResponse {
    let logs = state.changelog.read().await;
    Json(logs.clone())
}

async fn add_changelog(
    State(state): State<AppState>,
    Json(payload): Json<NewChangelogPayload>,
) -> impl IntoResponse {
    let version = payload.version.trim().to_string();
    let title = payload.title.trim().to_string();
    if version.is_empty() || title.is_empty() {
        return (StatusCode::BAD_REQUEST, Json(serde_json::json!({ "error": "版本與標題不得為空" }))).into_response();
    }

    let entry = ChangelogEntry {
        version,
        date: payload
            .date
            .filter(|d| !d.trim().is_empty())
            .unwrap_or_else(|| Local::now().format("%Y-%m-%d").to_string()),
        tag: payload.tag.unwrap_or_else(|| "gameplay".to_string()),
        title,
        items: payload.items,
    };

    let mut logs = state.changelog.write().await;
    logs.insert(0, entry.clone());
    save_json(&state.changelog_path, &logs);

    (StatusCode::CREATED, Json(entry)).into_response()
}

async fn get_requests(State(state): State<AppState>) -> impl IntoResponse {
    let reqs = state.requests.read().await;
    Json(reqs.clone())
}

async fn create_request(
    State(state): State<AppState>,
    Json(payload): Json<NewUpdateRequest>,
) -> impl IntoResponse {
    let name = payload.name.trim().to_string();
    let text = payload.text.trim().to_string();
    if name.is_empty() || text.is_empty() {
        return (StatusCode::BAD_REQUEST, Json(serde_json::json!({ "error": "暱稱與請求內容不得為空" }))).into_response();
    }

    let mut reqs = state.requests.write().await;
    let next_id = reqs.iter().map(|r| r.id).max().unwrap_or(0) + 1;
    let new_req = UpdateRequest {
        id: next_id,
        name,
        req_type: payload.req_type,
        text,
        votes: 1,
        created_at: Local::now().format("%Y-%m-%d %H:%M").to_string(),
    };
    reqs.insert(0, new_req.clone());
    save_json(&state.requests_path, &reqs);

    (StatusCode::CREATED, Json(new_req)).into_response()
}

async fn upvote_request(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> impl IntoResponse {
    let mut reqs = state.requests.write().await;
    if let Some(item) = reqs.iter_mut().find(|r| r.id == id) {
        item.votes += 1;
        let updated = item.clone();
        save_json(&state.requests_path, &reqs);
        (StatusCode::OK, Json(updated)).into_response()
    } else {
        (StatusCode::NOT_FOUND, Json(serde_json::json!({ "error": "找不到該請求項目" }))).into_response()
    }
}

fn build_router(state: AppState) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let dist_dir = PathBuf::from("frontend/dist");
    let index_file = dist_dir.join("index.html");

    Router::new()
        .route("/api/health", get(health))
        .route("/api/changelog", get(get_changelog).post(add_changelog))
        .route("/api/requests", get(get_requests).post(create_request))
        .route("/api/requests/:id/upvote", post(upvote_request))
        .fallback_service(ServeDir::new(dist_dir).not_found_service(ServeFile::new(index_file)))
        .layer(cors)
        .with_state(state)
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "budai_backend=info,tower_http=info".into()),
        )
        .init();

    let changelog_path = PathBuf::from("data/changelog.json");
    let requests_path = PathBuf::from("data/requests.json");

    let state = AppState {
        changelog: Arc::new(RwLock::new(load_json_or_default(&changelog_path))),
        requests: Arc::new(RwLock::new(load_json_or_default(&requests_path))),
        changelog_path,
        requests_path,
    };

    let app = build_router(state);
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);
    let addr = SocketAddr::from(([0, 0, 0, 0], port));

    info!("Budai Coast Axum 後端已啟動：http://{}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changelog_deserializes_cleanly() {
        let raw = r#"[{"version":"v4.6","date":"2026-12-04","tag":"physics","title":"測試","items":["項目一"]}]"#;
        let parsed: Vec<ChangelogEntry> = serde_json::from_str(raw).unwrap();
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].version, "v4.6");
    }
}
