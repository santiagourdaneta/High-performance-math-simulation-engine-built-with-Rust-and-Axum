use axum::{
    extract::ws::{Message, WebSocket, WebSocketUpgrade},
    response::{Html, IntoResponse},
    routing::{get, post},
    Router, Form,
};
use askama::Template;
use std::net::SocketAddr;
use serde::Deserialize;
use futures_util::{sink::SinkExt, stream::StreamExt};

mod model;
mod security;

#[derive(Deserialize)]
pub struct SimulationInput {
    pub angle_value: f64,
}

#[derive(Template)]
#[template(path = "dashboard.html")]
struct DashboardTemplate {
    calculation_result: f64,
}

// Handler de la UI
async fn index() -> Html<String> {
    let template = DashboardTemplate { calculation_result: 0.0 };
    Html(template.render().unwrap())
}

// Handler del WebSocket
async fn ws_handler(ws: WebSocketUpgrade) -> impl IntoResponse {
    ws.on_upgrade(handle_socket)
}

async fn handle_socket(mut socket: WebSocket) {
    let mut step = 0.0_f64;
    loop {
        // Usamos una función senoidal para la danza matemática
        let math_res = step.sin(); 
        
        let data = serde_json::json!({
            "step": step,
            "val": math_res
        });

        if socket.send(Message::Text(data.to_string())).await.is_err() {
            break;
        }
        
        step += 0.05; // Velocidad del incremento
        tokio::time::sleep(std::time::Duration::from_millis(16)).await; // ~60 FPS
    }
}

#[tokio::main]
async fn main() {
    // Definimos las rutas SIN middleware global para probar conexión pura
    let app = Router::new()
        .route("/", get(index))
        .route("/ws", get(ws_handler))
        .route("/simulate", post(|Form(input): Form<SimulationInput>| async move {
            let res = model::math_engine::PhysicsEngine::calculate_state(input.angle_value);
            format!("Resultado: {}", res)
        }));

    let addr = SocketAddr::from(([127, 0, 0, 1], 8080));
    println!("--- NEXUS ZERO ENGINE ONLINE ---");
    println!("Abriendo en: http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}