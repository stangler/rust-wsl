use laravel::testing::prelude::*;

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
        .assert_ok()
        .assert_see("記事を保存しました");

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
        .assert_ok()
        .assert_see("記事を保存しました");
}
