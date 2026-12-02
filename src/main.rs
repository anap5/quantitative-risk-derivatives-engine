mod actuarial;
mod api;
mod models;
mod pricing;
mod risk;

#[tokio::main]
async fn main() {
    let app = api::create_router();

    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080")
        .await
        .unwrap();

    println!("Server running on http://127.0.0.1:8080");

    axum::serve(listener, app).await.unwrap();
}
