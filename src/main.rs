use axum::{
    response::Html,
    routing::get,
    Router,
};

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(|| async { 
            Html(
                r#"
                <!DOCTYPE html>
                <html>
                <head>
                    <title>My app</title>
                </head>
                <body>
                    <h1>Hello from front!</h1>
                    <button onclick="alert('hello world')">
                        tap
                    </button>
                    <input type="text" placeholder="your text"/>
                </body>
                </html>
                "#,
            )
        }));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .unwrap();

    println!("Server running on http://localhost:3000");

    axum::serve(listener, app)
        .await
        .unwrap();
}
    

