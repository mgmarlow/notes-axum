use axum::{Router, extract::State, http::StatusCode, routing::get};
use deadpool_diesel::sqlite::{Manager, Pool};
use diesel::prelude::*;
use dotenvy::dotenv;
use maud::{DOCTYPE, Markup, html};
use std::env;

mod models;
mod schema;

#[derive(Clone)]
struct AppState {
    pool: Pool,
}

fn page(title: &str, content: Markup) -> Markup {
    html! {
        (DOCTYPE)
        meta charset="utf-8";
        link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/@picocss/pico@2/css/pico.min.css";
        title { (title) }
        main.container {
            h1 { (title) }
            (content)
        }
    }
}

fn create_pool() -> Pool {
    dotenv().ok();
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let manager = Manager::new(database_url, deadpool_diesel::Runtime::Tokio1);
    Pool::builder(manager).build().unwrap()
}

async fn hello_world() -> Markup {
    page(
        "Hello world",
        html! {
            div { "Greetings" }
        },
    )
}

async fn list_notes(State(state): State<AppState>) -> Result<Markup, (StatusCode, &'static str)> {
    use self::models::Note;
    use self::schema::notes::dsl::*;

    let conn = state.pool.get().await.map_err(|e| {
        eprintln!("Failed to get database connection: {}", e);
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Database connection failed",
        )
    })?;

    let results = conn
        .interact(|conn| notes.load::<Note>(conn))
        .await
        .map_err(|e| {
            eprintln!("Database interaction failed: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Database interaction failed",
            )
        })?
        .map_err(|e| {
            eprintln!("Failed to load notes: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Failed to load notes")
        })?;

    Ok(page(
        "Notes",
        html! {
            ul {
                @for note in results {
                    li {
                        strong { (note.title) }
                        p { (note.body) }
                    }
                }
            }
        },
    ))
}

#[tokio::main]
async fn main() {
    let pool = create_pool();
    let state = AppState { pool };

    let app = Router::new()
        .route("/", get(hello_world))
        .route("/notes", get(list_notes))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Serving on http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}
