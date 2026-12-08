use std::process::ExitCode;

use laravel::axum::{
    http::HeaderMap,
    response::{IntoResponse, Response},
};
use laravel_link_header::Link;

async fn list_items() -> Response {
    let mut headers = HeaderMap::new();

    Link::new("/items?page=2", "next")
        .expect("the route URI and relation are valid")
        .append_to(&mut headers);
    Link::new("/docs/items", "related")
        .expect("the documentation URI and relation are valid")
        .append_to(&mut headers);

    (headers, "Item list").into_response()
}

fn main() -> ExitCode {
    laravel::Application::configure()
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/", list_items);
            });
        })
        .run()
}
