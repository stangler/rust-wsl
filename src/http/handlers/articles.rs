use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::view::View;

use crate::models::Article;

// fills = Article は以下と対応するマスアサインメント保護です:
// - Laravel PHP の $fillable
// - Rails のストロングパラメータ (permit)
// - Django の Meta.fields
// - Next.js/Zod の schema.pick / strict
// 入力構造体に宣言した title / body / published_at 以外は
// DB 用の構造体へ渡されず、無視されます。
#[laravel::input(fills = Article)]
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
    pub published_at: Option<Timestamp>,
}

#[laravel::input(fills = Article)]
#[validate(anyone)]
pub struct UpdateArticle {
    #[validate(
        required.message("タイトルは必須です"),
        max_length(100).message("タイトルは100文字以内で入力してください"),
        label = "タイトル",
    )]
    pub title: laravel::validation::Sometimes<String>,
    #[validate(
        required.message("本文は必須です"),
        label = "本文",
    )]
    pub body: laravel::validation::Sometimes<String>,
    pub published_at: laravel::validation::Sometimes<Option<Timestamp>>,
}

pub async fn index() -> laravel::Result<View> {
    let articles = Article::published(laravel::now().timestamp())
        .order_by(Article::created_at.desc())
        .get()
        .await?;

    Ok(view("articles.index", data! { articles }))
}

pub async fn all() -> laravel::Result<View> {
    let articles = Article::query().order_by(Article::created_at.desc()).get().await?;

    Ok(view("articles.index", data! { articles }))
}

pub async fn create() -> View {
    view("articles.create", data!())
}

pub async fn store(Valid(form): Valid<StoreArticle>) -> laravel::Result<Redirect> {
    let article = create!(Article { ..form }).await?;
    Ok(redirect!(show, article.id))
}

pub async fn show(Params(id): Params<i64>) -> laravel::Result<View> {
    let article = Article::find(id).await?.ok_or_else(|| laravel::abort(404))?;

    Ok(view("articles.show", data! { article }))
}

pub async fn edit(Params(id): Params<i64>) -> laravel::Result<View> {
    let article = Article::find(id).await?.ok_or_else(|| laravel::abort(404))?;

    Ok(view("articles.edit", data! { article }))
}

pub async fn update(Params(id): Params<i64>, Valid(form): Valid<UpdateArticle>) -> laravel::Result<Redirect> {
    let mut article = Article::find(id).await?.ok_or_else(|| laravel::abort(404))?;

    update!(article { ..form }).await?;

    Ok(redirect!(show, article.id))
}

pub async fn destroy(Params(id): Params<i64>) -> laravel::Result<Redirect> {
    let article = Article::find(id).await?.ok_or_else(|| laravel::abort(404))?;

    article.delete().await?;

    Ok(redirect!(index))
}
