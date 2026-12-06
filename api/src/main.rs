use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use std::path::{Path, PathBuf};

#[derive(Debug, Serialize, sqlx::FromRow)]
struct Scan {
    pub uuid: String,
    pub product: String,
    pub dlc: String,
    pub created_at: i64,
}

async fn connect_database(path: PathBuf) -> SqlitePool {
    let options = sqlx::sqlite::SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(true);
    let pool = SqlitePool::connect_with(options).await.expect("");
    sqlx::migrate!().run(&pool).await.expect("");
    pool
}

#[tokio::main]
async fn main() {
    let path = Path::new("data/database.db").to_path_buf();
    let pool = connect_database(path).await;
    let app = Router::new()
        .route("/", get(|| async { "Hello World !" }))
        .route("/scan", post(handle_scan))
        .route("/scans", get(list_scans))
        .with_state(pool);
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

#[derive(Debug, Serialize, Deserialize)]
struct RawScan {
    raw: String,
}

async fn handle_scan(
    State(pool): State<SqlitePool>,
    Json(input): Json<RawScan>,
) -> impl IntoResponse {
    let scan = parse_raw_scan(&input.raw);
    match scan {
        Ok(StructuredScan { product, dlc }) => {
            let result = sqlx::query_as::<_, Scan>(
                "INSERT INTO scans (uuid, product, dlc) VALUES (?1, ?2, ?3) RETURNING *",
            )
            .bind(uuid::Uuid::new_v4().to_string())
            .bind(product)
            .bind(dlc)
            .fetch_one(&pool)
            .await
            .map_err(|e| e.to_string());
            (StatusCode::CREATED, Json(result.unwrap())).into_response()
        }
        Err(err) => (StatusCode::BAD_REQUEST, err).into_response(),
    }
}

async fn list_scans(State(pool): State<SqlitePool>) -> impl IntoResponse {
    let result = sqlx::query_as::<_, Scan>("SELECT * FROM scans ORDER BY scans.dlc ASC")
        .fetch_all(&pool)
        .await
        .map_err(|e| e.to_string());
    (StatusCode::OK, Json(result.unwrap())).into_response()
}

#[derive(Debug, Serialize, Deserialize)]
struct StructuredScan {
    product: String,
    dlc: String,
}

fn parse_raw_scan(raw: &str) -> Result<StructuredScan, String> {
    let mut product: Option<String> = None;
    let mut dlc: Option<String> = None;
    let parts: Vec<&str> = raw.trim().split(";").map(|p| p.trim()).collect();
    for part in parts {
        if part.is_empty() {
            continue;
        };
        if let Some((key, value)) = part.split_once(":") {
            if key.trim().to_lowercase() == "produit" {
                product = Some(value.trim().to_string())
            } else if key.trim().to_lowercase() == "dlc" {
                dlc = Some(value.trim().to_string())
            }
        };
    }
    let structured_scan = StructuredScan {
        product: product.ok_or_else(|| "missing product".to_string())?,
        dlc: dlc.ok_or_else(|| "missing dlc".to_string())?,
    };
    Ok(structured_scan)
}
