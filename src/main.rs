mod tokens;
mod lexer;
mod ast;
mod parser;
mod eval;

use axum::{
    routing::post,
    Router,
    body::Bytes,
    response::IntoResponse,
};
use std::net::SocketAddr;

use lexer::lex;
use parser::Parser;
use eval::eval;

#[tokio::main]
async fn main() {
    // Build router with POST /run
    let app = Router::new().route("/run", post(run_handler));

    // Bind to 0.0.0.0:3000
    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    println!("Server running on http://{}", addr);

    // Axum 0.7 uses axum::serve + TcpListener
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

// POST /run handler
async fn run_handler(body: Bytes) -> impl IntoResponse {
    // Convert raw bytes → String
    let input = match String::from_utf8(body.to_vec()) {
        Ok(s) => s,
        Err(e) => return format!("Invalid UTF-8: {e}"),
    };

    // Run your interpreter
    let tokens = lex(&input);
    let mut parser = Parser::new(tokens);
    let expr = parser.parse_expr();
    let result = eval(&expr);

    // Return result as plain text
    result.to_string()
}
