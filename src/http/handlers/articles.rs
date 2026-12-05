use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

#[laravel::input]
#[validate(anyone)]
pub struct StoreArticle {
    #[validate(
        required.message("タイトルは必須です"),
        max_length(100).message("タイトルは100文字以内で入力してください"),
        label = "タイトル",
    )]
    pub title: String,
    #[validate(
        required.message("本文は必須です"),
        label = "本文",
    )]
    pub body: String,
}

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

pub async fn create() -> View {
    view("articles.create", data!())
}

pub async fn store(Valid(_form): Valid<StoreArticle>) -> &'static str {
    "記事を保存しました"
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
