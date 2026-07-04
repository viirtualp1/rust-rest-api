use axum::{Router, extract::Path, response::Json, routing::get};
use serde::Serialize;

#[derive(Serialize)]
struct User {
    id: String,
    name: String,
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(root))
        .route("/users", get(users))
        .route("/user/{id}", get(user));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn root() -> String {
    "Hello, World!".to_string()
}

async fn users() -> Json<Vec<User>> {
    Json(vec![User {
        id: "1".to_string(),
        name: "John Doe".to_string(),
    }])
}

async fn user(Path(id): Path<String>) -> String {
    format!("User ID: {}", id)
}
