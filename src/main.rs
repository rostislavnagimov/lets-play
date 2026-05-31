use askama::Template;
use axum::response::IntoResponse;
use axum::{Router, extract::State, routing::get};
use bincode::{deserialize, serialize};
use redb::{Database, TableDefinition};
use serde;
use std::sync::Arc;
use tokio::net::TcpListener;
mod data;
use axum::response::Response;
use axum::http::{header, StatusCode};
use axum::body::Body;

#[derive(Template)]
#[template(path = "index.html")]
struct Index {
    cells: Vec<Cell>,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Orgnizations {
    id: u64,
    name: String,
    image: String,
    description: String,
    link: String,
    wallet: String,
    balance: u64,
}

struct Cell {
    id: usize,
    value: String,
    open: bool,
}

const TABLE: TableDefinition<u64, &[u8]> = TableDefinition::new("organizations");

fn write(id: u64, data: &[u8], db: &Database) {
    let write_txn = db.begin_write().unwrap();
    {
        let mut table = write_txn.open_table(TABLE).unwrap();

        table.insert(id, data).unwrap();
    }

    write_txn.commit().unwrap();
}

fn read(id: u64, db: &Database) -> Option<Orgnizations> {
    let read_txn = db.begin_read().unwrap();
    let table = read_txn.open_table(TABLE).unwrap();

    table.get(id).unwrap().map(|v| from_bytes(v.value()))
}

fn to_bytes(orgs: &Orgnizations) -> Vec<u8> {
    serialize(orgs).unwrap()
}

fn from_bytes(bytes: &[u8]) -> Orgnizations {
    deserialize(bytes).unwrap()
}

async fn serve_css() -> Response {
    let css = include_str!("../templates/main.css");
    
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "text/css")
        .body(Body::from(css))
        .unwrap()
}

async fn serve_islands_js() -> Response {
    let js = include_str!("../templates/islands.js");
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "application/javascript")
        .body(Body::from(js))
        .unwrap()
}

async fn serve_islands_css() -> Response {
    let css = include_str!("../templates/islands.css");
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "text/css")
        .body(Body::from(css))
        .unwrap()
}

#[tokio::main]
async fn main() {
    let db = Arc::new(Database::create("data").unwrap());
    let app = Router::new()
    .route("/", get(index))
    .route("/main.css", get(serve_css))
    .route("/islands.js", get(serve_islands_js))
    .route("/islands.css", get(serve_islands_css))
    .route("/data", get(data::data_handler))
    .with_state(db);

    let listener = TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn index(State(db): State<Arc<Database>>) -> impl IntoResponse {
    let wwf = Orgnizations {
        id: 1,
        name: "WWF".to_string(),
        image: "https//wwf.com/image.png".to_string(),
        description: "String".to_string(),
        link: "String".to_string(),
        wallet: "String".to_string(),
        balance: 1000,
    };

    write(1, &to_bytes(&wwf), &db);

    let data = read(1, &db);

    let cells: Vec<Cell> = (1..=81)
        .map(|i| Cell {
            id: i,
            value: i.to_string(),
            open: true,
        })
        .collect();

    Index {
            cells,
        }
}
