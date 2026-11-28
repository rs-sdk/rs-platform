use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
};
use starter_application::notes::{self, NoteRepository, NoteServiceError};
use starter_contracts::{CreateNoteRequest, HealthResponse, NoteDto};
use starter_infrastructure::init_tracing;
use starter_storage::SqliteNoteRepository;
use std::{env, net::SocketAddr, path::Path, sync::Arc};

#[derive(Clone)]
struct AppState {
    notes: Arc<dyn NoteRepository>,
}

#[derive(Debug)]
struct ApiError(StatusCode, String);

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.0, Json(serde_json::json!({ "error": self.1 }))).into_response()
    }
}

impl From<NoteServiceError> for ApiError {
    fn from(err: NoteServiceError) -> Self {
        let status = match err {
            NoteServiceError::Validation(_) => StatusCode::BAD_REQUEST,
            NoteServiceError::Repository(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };
        Self(status, err.to_string())
    }
}

fn router(notes: Arc<dyn NoteRepository>) -> Router {
    Router::new()
        .route("/api/health", get(health_route))
        .route("/api/notes", get(list_notes).post(create_note))
        .with_state(AppState { notes })
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    init_tracing();

    let address: SocketAddr = env::var("BIND_ADDR")
        .unwrap_or_else(|_| "127.0.0.1:8787".to_owned())
        .parse()?;

    let database_url =
        env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite://data/app.db".to_owned());
    if let Some(path) = database_url
        .strip_prefix("sqlite://")
        .or_else(|| database_url.strip_prefix("sqlite:"))
        && let Some(parent) = Path::new(path).parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)?;
    }
    let notes = Arc::new(SqliteNoteRepository::connect(&database_url).await?);

    let listener = tokio::net::TcpListener::bind(address).await?;
    tracing::info!(%address, "web API listening");
    axum::serve(listener, router(notes)).await?;
    Ok(())
}

async fn health_route() -> Json<HealthResponse> {
    Json(starter_application::health())
}

async fn list_notes(State(state): State<AppState>) -> Result<Json<Vec<NoteDto>>, ApiError> {
    notes::list_notes(state.notes.as_ref())
        .await
        .map(Json)
        .map_err(ApiError::from)
}

async fn create_note(
    State(state): State<AppState>,
    Json(request): Json<CreateNoteRequest>,
) -> Result<(StatusCode, Json<NoteDto>), ApiError> {
    notes::create_note(
        state.notes.as_ref(),
        &request.title,
        &request.body,
        notes::unix_now(),
    )
    .await
    .map(|note| (StatusCode::CREATED, Json(note)))
    .map_err(ApiError::from)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use starter_application::notes::MemoryNoteRepository;
    use tower::ServiceExt;

    fn test_router() -> Router {
        router(Arc::new(MemoryNoteRepository::new()))
    }

    #[tokio::test]
    async fn notes_endpoints_round_trip() {
        let app = test_router();

        let response = app
            .clone()
            .oneshot(
                Request::post("/api/notes")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"title":"hello","body":"world"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::CREATED);
        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let note: NoteDto = serde_json::from_slice(&body).unwrap();
        assert_eq!(note.title, "hello");
        assert_eq!(note.id, 1);

        let response = app
            .oneshot(Request::get("/api/notes").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let notes: Vec<NoteDto> = serde_json::from_slice(&body).unwrap();
        assert_eq!(notes.len(), 1);
        assert_eq!(notes[0].body, "world");
    }

    #[tokio::test]
    async fn create_note_rejects_invalid_input() {
        let app = test_router();
        let response = app
            .oneshot(
                Request::post("/api/notes")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"title":"  ","body":"x"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }
}
