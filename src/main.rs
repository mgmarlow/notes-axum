use axum::{Router, routing::get};
use maud::{DOCTYPE, Markup, html};

fn page(title: &str, content: Markup) -> Markup {
    html! {
        (DOCTYPE)
        meta charset="utf-8";
        link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/@picocss/pico@2/css/pico.min.css";
        title { (title) }
        h1 { (title) }
        (content)
    }
}

async fn hello_world() -> Markup {
    page(
        "Hello world",
        html! {
            div { "Greetings" }
        },
    )
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(hello_world));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Serving on http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}
