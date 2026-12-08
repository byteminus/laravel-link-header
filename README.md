# Laravel Link Header

Build HTTP Link header fields for pagination and related resources in Laravel
Rust. The crate validates URI reference characters and registered relation names
and escapes quoted titles.

## Install

```toml
[dependencies]
laravel-link-header = { git = "https://github.com/byteminus/laravel-link-header", tag = "v1.0.0" }
```

## Use in a Laravel Rust handler

```rust,ignore
use laravel::axum::{http::HeaderMap, response::{IntoResponse, Response}};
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
```

The complete [Laravel example](examples/laravel) includes a runnable route.
Check it with `cargo check --manifest-path examples/laravel/Cargo.toml`.

Use your application's URL builder to encode query values before passing them
to `Link::new`. The constructor accepts absolute HTTP(S) URLs without userinfo
and absolute paths such as `/items?page=2`. It also accepts fragments. Titles
are optional, ASCII, and at most 256 bytes. Each append preserves other Link
fields.

```rust
use http::{header::LINK, HeaderMap};
use laravel_link_header::Link;

let mut headers = HeaderMap::new();
Link::new("/items?page=2", "next")?.append_to(&mut headers);
assert_eq!(headers[LINK], "</items?page=2>; rel=\"next\"");
# Ok::<(), laravel_link_header::LinkError>(())
```

See [RFC 8288](https://www.rfc-editor.org/rfc/rfc8288.html) for the Link header
format. Run `cargo test` to exercise the supported inputs and rejection cases.

MIT licensed.


See the package documentation for Laravel Rust integration. This release documents compatibility with the Laravel Rust 0.2 API.
