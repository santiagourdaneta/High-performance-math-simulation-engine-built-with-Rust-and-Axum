use axum::{
    middleware::Next,
    response::Response,
    http::{Request, StatusCode, Method},
    body::Body,
};

pub async fn anti_csrf_middleware(req: Request<Body>, next: Next) -> Response {
    let is_get = req.method() == Method::GET;
    let is_upgrade = req.headers().get("upgrade").is_some();

    // Si es un GET o una conexión de WebSocket (Upgrade), dejamos pasar siempre.
    if is_get || is_upgrade {
        return next.run(req).await;
    }

    // Solo validamos POST de forma estricta
    if req.method() == Method::POST {
        if req.headers().contains_key("X-CSRF-TOKEN") {
            return next.run(req).await;
        }
    }

    Response::builder()
        .status(StatusCode::FORBIDDEN)
        .body(Body::from("Seguridad: Acceso restringido"))
        .unwrap()
}