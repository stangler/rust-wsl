use app::models::Article;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

// ===== モジュール4の既存テスト =====

#[laravel::test]
async fn the_create_page_renders_a_form(app: Application) {
    app.get("/articles/create")
        .await
        .assert_ok()
        .assert_see("記事作成")
        .assert_see(r#"name="title""#);
}

#[laravel::test]
async fn the_title_and_body_are_required(app: Application) {
    app.post("/articles")
        .from("/articles/create")
        .form([("title", ""), ("body", "")])
        .await
        .assert_redirect_back_with_errors(&["title", "body"])
        .assert_invalid_messages(&[("title", "タイトルは必須です"), ("body", "本文は必須です")]);
}

#[laravel::test]
async fn the_title_may_not_exceed_100_characters(app: Application) {
    let title = "a".repeat(101);

    app.post("/articles")
        .from("/articles/create")
        .form([("title", title.as_str()), ("body", "本文です")])
        .await
        .assert_redirect_back_with_errors(&["title"])
        .assert_invalid_messages(&[("title", "タイトルは100文字以内で入力してください")])
        .assert_session_has_input("title", title.as_str());
}

#[laravel::test]
async fn the_title_counts_multibyte_characters_one_by_one(app: Application) {
    let hundred = "あ".repeat(100);
    let hundred_and_one = "あ".repeat(101);

    app.post("/articles")
        .from("/articles/create")
        .form([("title", hundred.as_str()), ("body", "本文です")])
        .await
        .assert_redirect();

    app.post("/articles")
        .from("/articles/create")
        .form([("title", hundred_and_one.as_str()), ("body", "本文です")])
        .await
        .assert_redirect_back_with_errors(&["title"])
        .assert_session_has_input("title", hundred_and_one.as_str());
}

#[laravel::test]
async fn a_valid_article_is_saved(app: Application) {
    app.post("/articles")
        .from("/articles/create")
        .form([("title", "Rustのバリデーション"), ("body", "Valid<T> で検証する")])
        .await
        .assert_redirect();
}

// ===== モジュール5: 作成・更新・削除 =====

#[laravel::test]
async fn an_article_can_be_created(app: Application) -> laravel::Result<()> {
    app.post("/articles")
        .from("/articles/create")
        .form([("title", "Test Article"), ("body", "This is the body.")])
        .await
        .assert_redirect();

    app.assert_database_has(
        "articles",
        json!({
            "title": "Test Article",
            "body": "This is the body.",
            "published_at": null,
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn an_article_can_be_created_with_published_at(app: Application) -> laravel::Result<()> {
    app.post("/articles")
        .from("/articles/create")
        .form([
            ("title", "Published Article"),
            ("body", "Body"),
            ("published_at", "2026-12-06T12:00:00Z"),
        ])
        .await
        .assert_redirect();

    app.assert_database_has(
        "articles",
        json!({
            "title": "Published Article",
            "published_at": "2026-12-06T12:00:00+00:00",
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn an_article_can_be_updated(app: Application) -> laravel::Result<()> {
    let article = create!(Article {
        title: "Original",
        body: "Original body",
        published_at: None::<Timestamp>,
    })
    .await?;

    app.put(format!("/articles/{}", article.id))
        .from(&format!("/articles/{}/edit", article.id))
        .form([
            ("title", "Updated"),
            ("body", "Updated body"),
            ("published_at", "2026-12-07T00:00:00Z"),
        ])
        .await
        .assert_redirect();

    app.assert_database_has(
        "articles",
        json!({
            "id": article.id,
            "title": "Updated",
            "body": "Updated body",
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn an_article_can_be_deleted(app: Application) -> laravel::Result<()> {
    let article = create!(Article {
        title: "To Delete",
        body: "Delete me",
        published_at: None::<Timestamp>,
    })
    .await?;

    app.delete(format!("/articles/{}", article.id)).await.assert_redirect();

    app.assert_database_missing("articles", json!({ "id": article.id }))
        .await;

    Ok(())
}

// ===== モジュール5: 公開スコープ =====

#[laravel::test]
async fn published_scope_includes_now_and_excludes_future(_app: Application) -> laravel::Result<()> {
    let now = laravel::now();
    let now_ts = now.timestamp();

    let _published_now = create!(Article {
        title: "Published Now",
        body: "Body",
        published_at: Some(now_ts),
    })
    .await?;

    let _published_later = create!(Article {
        title: "Published Later",
        body: "Body",
        published_at: Some(now.plus(1.second()).timestamp()),
    })
    .await?;

    let _unpublished = create!(Article {
        title: "Unpublished",
        body: "Body",
        published_at: None::<Timestamp>,
    })
    .await?;

    let articles = Article::published(now_ts).get().await?;
    assert_eq!(articles.len(), 1);
    assert_eq!(articles[0].title, "Published Now");

    Ok(())
}

#[laravel::test]
async fn published_scope_excludes_one_second_before(_app: Application) -> laravel::Result<()> {
    let now = laravel::now();
    let now_ts = now.timestamp();

    let _published_now = create!(Article {
        title: "Published Now",
        body: "Body",
        published_at: Some(now_ts),
    })
    .await?;

    let articles = Article::published(now.minus(1.second()).timestamp()).get().await?;
    assert_eq!(articles.len(), 0);

    Ok(())
}

// ===== モジュール5: マスアサインメント =====

#[laravel::test]
async fn mass_assignment_ignores_extra_fields(app: Application) -> laravel::Result<()> {
    app.post("/articles")
        .from("/articles/create")
        .form([
            ("title", "Test Title"),
            ("body", "Test Body"),
            ("extra_field", "ignored"),
            ("id", "999"),
        ])
        .await
        .assert_redirect();

    let articles = Article::all().await?;
    assert_eq!(articles.len(), 1);
    assert_eq!(articles[0].id, 1); // auto-increment, not 999
    assert_eq!(articles[0].title, "Test Title");

    Ok(())
}
