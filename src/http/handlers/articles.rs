use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

#[derive(Clone, Serialize)]
struct Article {
    id: i64,
    title: &'static str,
    body: &'static str,
}

fn articles() -> Vec<Article> {
    vec![
        Article {
            id: 1,
            title: "テンプレートの基本",
            body: "レイアウトは <strong>extends</strong> と block を使う",
        },
        Article {
            id: 2,
            title: "マクロ",
            body: "<em>macro</em> と call で部品化",
        },
        Article {
            id: 3,
            title: "制御構文",
            body: "for と if で繰り返しと分岐",
        },
    ]
}

pub async fn index() -> View {
    view("articles.index", data! { articles => articles() })
}

pub async fn create() -> &'static str {
    "articles.create"
}

pub async fn store() -> &'static str {
    "articles.store"
}

pub async fn show(Params(id): Params<i64>) -> laravel::Result<View> {
    let found = articles().into_iter().find(|article| article.id == id);

    laravel::abort_if(found.is_none(), 404)?;

    Ok(view("articles.show", data! { article => found }))
}

pub async fn edit() -> &'static str {
    "articles.edit"
}

pub async fn update() -> &'static str {
    "articles.update"
}

pub async fn destroy() -> &'static str {
    "articles.destroy"
}
