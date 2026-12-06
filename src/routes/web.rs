use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{articles, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.get("/articles/all", articles::all);

    resource!(articles);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
