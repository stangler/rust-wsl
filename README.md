# Laravel Rust 学習リポジトリ（WSL環境）

Laravel Rust（ベータ版）を WSL 上で動かして学ぶためのリポジトリです。環境構築手順と、学習で進めた内容のメモをここに残します。あとから見直して復習するための記録です。

- 対象：Laravel Rust 0.1（ベータ。v1.0 までは API や設定に互換性のない変更がありうる）
- 参考：[Laravel Rust ドキュメント](https://laravel.com/rust/docs)
- 進捗サマリ：**5 / 14 モジュール完了**（フェーズ1 進行中）

---

## セットアップ手順（モジュール1の詳細記録）

### 1. 前提

- WSL2 と Ubuntu がセットアップ済みであること
- mise がインストール済みであること
- 必要なバージョン：Rust 1.99 以上、Node.js、Git

### 2. ビルド用パッケージ

```bash
sudo apt update && sudo apt install -y build-essential pkg-config libssl-dev curl git
```

### 3. Rust（mise 経由）

```bash
mise use -g rust@latest && mise exec -- rustc --version
which -a rustc && rustc --version
```

動作確認時のバージョン：rustc 1.100.1

### 4. Node.js（mise 経由）

```bash
mise use -g node@lts && node --version && npm --version
```

動作確認時のバージョン：Node.js v26.14.0 / npm 11.21.3

### 5. Laravel CLI

```bash
curl -fsSL https://laravel.com/install.sh | sh
source $HOME/.config/laravel-cli/env.sh && which -a laravel && laravel --version
```

動作確認時のバージョン：Laravel CLI 0.4.0

### 6. プロジェクト作成

```bash
laravel new rust-wsl --rust
cd rust-wsl
```

### 7. DB を SQLite に切り替える

既定は PostgreSQL。ローカルに DB サーバーを立てない場合は SQLite に切り替える。

`Cargo.toml` の `laravel-rust` の features に `database-sqlite` を追加する。

```toml
laravel-rust = { version = "0.1", features = ["database-postgres", "database-sqlite", "redis", "sqs"] }
```

`.env` の接続設定を変更する。

```
DB_CONNECTION=sqlite
DATABASE_URL=sqlite://database/database.sqlite?mode=rwc
```

`database` ディレクトリを用意しておく（`mode=rwc` によりファイルは自動作成される）。

```bash
mkdir -p database
```

### 8. マイグレーションと起動

```bash
laravel migrate
laravel dev
```

ブラウザで http://localhost:8000 を開き、ウルカムページが表示されれば完了。

---

## 学習メモ

セクションごとに「ったこと」「Laravel PHP 版との違い」「つまずいた点」を残します。新しいセクションが終わるたびに、下に追記していきます。

### 1. 環境構築と全体像 — 2026-12-03 ✅ 完了

**やったこと**

- WSL2 上で、mise を使って Rust と Node.js を導入
- Laravel CLI（0.4.0）を導入し、`laravel new rust-wsl --rust` でプロジェクトを作成
- DB を PostgreSQL から SQLite に切り替えて `laravel migrate` を実行
- `laravel dev` で開発サーバーを起動し、ウェルカムページの表示を確認
- laravel-wsl の課題「tinker で User モデルを1件作って取得する」を Rust 版で実施
- Laravel Rust には tinker のような対話環境がないため、同じ流れをコンソールコマンド `user:tinker` として書いて実行した
- 作成 → 取得 → 全件取得 → 削除 → 件数0の確認まで成功
- コマンド追加は `src/console/user_tinker.rs` を作るだけで自動登録される（`mod` 宣言は `src/console/mod.rs` に追加）

**Laravel PHP 版との違いメモ**

- `php artisan` に相当する作は `laravel` コマンド（`laravel migrate` / `laravel dev`）
- `laravel dev` でアプリ・キューワーカー・フロントエンドの開発サーバーがまとめて起動する
- Rust なのでコンパイルが必要（初回は `laravel new` 中に約70秒、DB feature 追加後は再コンパイルが走る）
- 使用する DB の種類は `Cargo.toml` の features で決まる
- 新規アプリは Inertia + React + TypeScript + Tailwind 構成で作成される
- tinker に相当する対話環境はない。同じ操作はコンソールコマンドを自作して `laravel user:tinker` で実行する

| 操作 | Laravel PHP（tinker） | Laravel Rust |
| --- | --- | --- |
| 作成 | `User::create([...])` | `create!(User { name, email, password }).await?` |
| 1件取得 | `User::find($id)` | `User::find(id).await?`（`Option<User>`） |
| 全件取得 | `User::all()` | `User::all().await?` |
| 削除 | `$user->delete()` | `user.delete().await?` |
| 件数 | `User::count()` | `User::query().count().await?` |
| 実行方法 | `php artisan tinker` | `laravel user:tinker`（コマンドを自作して実行） |

**つまずいた点・注意点**

- `laravel migrate` が `127.0.0.1:5432` に接続できずに失敗した。既定の DB が PostgreSQL でサーバー未起動だったため、学習用に SQLite へ切り替えた
- mise で Rust を入れる際、`/usr/bin` に既存の Rust があるという警告が出た。`which -a rustc` で `~/.cargo/bin` 側が先に解決されていれば問題なし
- パスワードに平文を渡すと、`create!` が自動でハッシュ化して保存する（`password: "password"`）
- 詳しい API は、プロジェクト同梱の `.agents/skills/` と、フレームワーク同梱ドキュメント（`.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh` でパスが分かる）に載っている

#### 手を動かす課題：tinker で User モデルを1件作って取得する

**実行したコード（src/console/user_tinker.rs）**

```rust
use laravel::console::{Console, command};
use laravel::model::create;

use crate::models::User;

/// Create, fetch and delete a User (tinker-style exercise).
#[command("user:tinker")]
pub async fn user_tinker(console: &mut Console) -> laravel::Result<()> {
    // Clean up leftovers from a previous run.
    User::query()
        .filter(User::email.eq("test@example.com"))
        .delete()
        .await?;

    // 1. Create one User.
    let user = create!(User {
        name: "Test User",
        email: "test@example.com",
        password: "password",
    })
    .await?;
    console.info(format!(
        "[create] id={} name={} email={}",
        user.id, user.name, user.email
    ));

    // 2. Fetch it back.
    if let Some(found) = User::find(user.id).await? {
        console.info(format!("[find] id={} email={}", found.id, found.email));
    }
    let all = User::all().await?;
    console.info(format!("[all] count={}", all.len()));

    // 3. Delete it.
    user.delete().await?;
    console.info("[delete] done");

    // 4. Confirm it is gone.
    let count = User::query().count().await?;
    console.info(format!("[count] {}", count));

    Ok(())
}
```

実行結果：

```
[create] id=1 name=Test User email=test@example.com
[find] id=1 email=test@example.com
[all] count=1
[delete] done
[count] 0
```

---

### 2. ルーティングとコントローラ（resource 課題）— 2026-12-04 ✅ 完了

**やったこと**

- laravel-wsl の課題「`Route::resource` で記事の CRUD 7 ルートを定義して `route:list` で確認する」を Rust 版で実施
- ハンドラのモジュール `articles` を作り、`resource!(articles)` の 1 行で 7 ルートを登録
- 各ハンドラは固定文字列を返すだけの最小実装（`articles.index` など）
- `laravel route:list` で 7 ルートが登録されていることを確認

**Laravel PHP との対応**

| 項目 | Laravel PHP | Laravel Rust |
| --- | --- | --- |
| 登録 | `Route::resource('articles', ArticleController::class)` | `resource!(articles)` |
| 置き場所 | `app/Http/Controllers/ArticleController.php` | `src/http/handlers/articles.rs`（関数の集まり） |
| コントローラ | クラスのメソッド | モジュール内の公開関数（`index` / `create` / `store` / `show` / `edit` / `update` / `destroy`） |
| 確認 | `php artisan route:list` | `laravel route:list` |

- コントローラというクラスはなく、アクション名の関数を置いたモジュールを `resource!` に渡す
- 関数を書いたアクションだけルートが作られる（`create` や `edit` を省略した API 向けの構成も可能）
- URI のパラメータ名は、モジュール名から自動で単数形になる（`articles` → `{article}`）
- `route:list` にルト名の列は表示されない

**route:list の結果**

```
Method         URI                       Handler
GET|HEAD       /                         welcome::show
GET|HEAD       /articles                 articles::index
GET|HEAD       /articles/create          articles::create
POST           /articles                 articles::store
GET|HEAD       /articles/{article}       articles::show
GET|HEAD       /articles/{article}/edit    articles::edit
PUT|PATCH      /articles/{article}       articles::update
DELETE         /articles/{article}       articles::destroy
```

（フームワークが持つ `/api/version` などのルートは省略）

**実行したコード**

`src/http/handlers/articles.rs`：

```rust
pub async fn index() -> &'static str {
    "articles.index"
}

pub async fn create() -> &'static str {
    "articles.create"
}

pub async fn store() -> &'static str {
    "articles.store"
}

pub async fn show() -> &'static str {
    "articles.show"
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
```

`src/http/handlers/mod.rs`：

```rust
pub mod articles;
pub mod welcome;
```

`src/routes/web.rs`：

```rust
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{articles, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    resource!(articles);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
```

---

### 3. ビュー・テンプレート（Blade 課題）— 2026-12-04 ✅ 完了

**やったこと**

- laravel-wsl の課題「記事一覧・詳細画面を共通レイアウト付きで作る」を Rust 版で実施
- Rust 版のテンプレートは **Jinja 構文**（`resources/views/*.html`）。`{{ }}` は自動エスケープ
- レイアウト `layouts/app.html`、コンポーネント `components.html`（マクロ）、一覧 `articles/index.html`、詳細 `articles/show.html` を作成
- ハンドラ `articles.rs` に記事データを配列で固定し、存在しない ID は 404
- ブラウザで `/articles`、`/articles/1`、`/articles/99`（404）を確認

**Laravel PHP（Blade）との対応**

| 項目 | Blade | Laravel Rust（Jinja） |
| --- | --- | --- |
| レイアウト継承 | `@extends('layouts.app')` | `{% extends "layouts.app" %}` |
| 差し込み位置 | `@yield('content')` / `@section` | `{% block content %}{% endblock %}` |
| 部分テプレート | `@include` | `{% include "partials.nav" %}` |
| 出力（エスケープあり） | `{{ $x }}` | `{{ x }}` |
| 出力（エスケープなし） | `{!! $x !!}` | `{{ x\|safe }}` |
| 繰り返し | `@foreach` / `@forelse` | `{% for %}` ... `{% else %}` ... `{% endfor %}` |
| 条件分岐 | `@if` | `{% if %}` |
| コンポーネント | `<x-card>` + `$slot` | マクロ `{% macro card(title) %}` + `{{ caller() }}` |
| ルートURL | `route('articles.show', $id)` | `route("articles::show", article)` |
| ハンドラでの描画 | `view('articles.index', [...])` | `view("articles.index", data! { articles => articles() })` |

**つまずいた点・注意点**

- ビューのパスはドット記法（`layouts/app.html` → `layouts.app`）
- `route()` はルート名ではなく**ハンドラのパス**（`articles::show`）を渡す。`route:list` の Handler 列と同じ
- テンプレートは文字列なので Rust のコンパイルでは検査されない。ハンドラ名を変えるとテンプレートが壊れる（ドキュメントの注意書き）。`cargo build` が通っても起動して確認が必要
- `safe` フィルタは信頼できる HTML にだけ使う

**実行したコード**

`resources/views/layouts/app.html`：

```html
<!DOCTYPE html>
<html lang="ja">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1">
    <title>{% block title %}{% endblock %} | {{ app_name }}</title>
    <style>
        body { font-family: sans-serif; margin: 0; color: #222; }
        header { background: #f74c00; padding: 12px 24px; }
        header a { color: #fff; font-weight: bold; text-decoration: none; }
        main { max-width: 720px; margin: 24px auto; padding: 0 16px; }
        footer { text-align: center; color: #888; padding: 24px; }
        .card { border: 1px solid #ddd; border-radius: 8px; padding: 16px; }
    </style>
</head>
<body>
    <header><a href="{{ route("articles::index") }}">Articles</a></header>
    <main>
        {% block content %}{% endblock %}
    </main>
    <footer>rust-wsl</footer>
</body>
</html>
```

`resources/views/components.html`（マクロ = コンポーネント）：

```html
{% macro card(title) %}
    <section class="card">
        <h2>{{ title }}</h2>
        <div>{{ caller() }}</div>
    </section>
{% endmacro %}
```

`resources/views/articles/index.html`：

```html
{% extends "layouts.app" %}

{% block title %}記事一覧{% endblock %}

{% block content %}
    <h1>記事一覧</h1>

    <ul>
        {% for article in articles %}
            <li>
                <a href="{{ route("articles::show", article) }}">{{ article.title }}</a>
            </li>
        {% else %}
            <li>記事なし</li>
        {% endfor %}
    </ul>
{% endblock %}
```

`resources/views/articles/show.html`：

```html
{% extends "layouts.app" %}
{% import "components" as ui %}

{% block title %}{{ article.title }}{% endblock %}

{% block content %}
    {% call ui.card(article.title) %}
        <p>{{ article.body|safe }}</p>
        <p>エスケープ表示: {{ article.body }}</p>
    {% endcall %}

    <p><a href="{{ route("articles::index") }}">一覧へ戻る</a></p>
{% endblock %}
```

`src/http/handlers/articles.rs`：

```rust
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
```

---

### 4. バリデーションとフォーム — 2026-12-06 ✅ 完了

**やったこと**

- **フレームワークのバリデーション機能（`Valid<T>` + `#[validate(...)]`）を使った**（自作しない）。Laravel Rust には FormRequest 相当の仕組みが組み込まれている。ドキュメントは `.agents/skills/validation-and-input` スキル経由でインストール済み crate の `docs/validation.md` を参照した
- `articles.rs` に `StoreArticle` を定義。`title` に `required` + `max_length(100)`、`body` に `required`。エラーメッセージは `required.message("タイトルは必須です")` の形で日本語を直書きし、項目名は `label = "タイトル"` で設定
- `store` ハンドラの引数を `Valid(form): Valid<StoreArticle>` に変更。検証NGのときはハンドラが呼ばれず、フレームワークがフォームへリダイレクトする
- `create` ハンドラを `view("articles.create", data!())` に変更し、`resources/views/articles/create.html` に投稿フォームを作成
- テンプレートでは `old("title", "")` で入力値を復元、`error("title")` で項目ごとのエラー、`errors` マップで全体の一覧を表示。`csrf_field()` を追加
- 空送信・title 101文字（ASCII・日本語）・title 100文字ちょうど・正常値の4パターンを curl で確認。さらに同じ4パターンを feature test（`tests/articles.rs`）として残した
- `cargo test`（8テスト）・`cargo clippy --all-targets`・`cargo fmt --check` が通ることを確認

**Laravel PHP 版との対応**

| 項目 | Laravel PHP | Laravel Rust |
| --- | --- | --- |
| FormRequest 相当 | `StoreArticleRequest` クラス（`rules()` / `authorize()`） | `#[laravel::input]` を付けた構造体 `StoreArticle` |
| ルールの定義 | `rules()` の戻り値の配列 | フィールドごとの `#[validate(required, max_length(100))]` |
| 必須 | `'required'` | `required` |
| 最大文字数 | `'max:100'` | `max_length(100)` |
| 認可 | `authorize()` の戻り値 | `#[validate(anyone)]` / `#[validate(authenticated)]`（無いとコンパイルエラー） |
| 検証の受け取り | `store(StoreArticleRequest $request)` | `store(Valid(form): Valid<StoreArticle>)` |
| 検証NG時 | 302 でフォームへリダイレクト | 同じく 302 でリダイレクト（ハンドラは呼ばれない） |
| エラー表示（Blade/Jinja） | `@error('title')` / `$message` | `error("title")` |
| 入力値の復元 | `old('title')` | `old("title", "")` |
| エラー一覧 | `$errors->all()` | `errors` マップ（`{% for field, messages in errors|items %}`） |
| メッセージの日本語化 | `lang/ja/validation.php` + `APP_LOCALE=ja` | ルールに `.message("...")` を直書き。言語ファイルの仕組みはドキュメントに見当たらない |
| CSRF | `@csrf` | `{{ csrf_field() }}` |

**つまずいた点・注意点**

- `#[validate(...)]` のついた構造体には、**誰が送れるかの指定が必須**（`anyone` / `authenticated` / `authorize` 関数）。無いとコンパイルエラーになる。PHP 版の `authorize()` に相当する
- ルール引数は `max:100` ではなく **`max_length(100)`** とカッコ書き。型ルル（`string` など）は Rust のフィールド型が担うので書かない
- `max_length` は**文字数で数え、上限を含む**（「Lengths count characters, not bytes, and limits are inclusive」）。日本語100文字はOK、101文字はNGになることを確認した
- 検証NGのときは**ハンドラが一切呼ばれない**。`store` の中身は「検証が通ったときだけ走る」という点が PHP 版と同じ。エラーと入力値はセッション経由でフォームページに渡る
- テンプレートの `errors` マップは「フィールド名 → その項目のメッセージのリスト」。件数は `errors|length`（エラーのある項目数）
- feature test では `.from("/articles/create")` で Referer を渡すと、`assert_redirect_back_with_errors(&["title"])` と `assert_session_has_input("title", ...)` で検証NGの挙動をそのまま確認できる。`.form([...])` に渡す値は `&str` と `String` が混ざると型エラーになるので統一する
- `cargo run -- serve` はフォアグラウンドで動く。検証を挟むときはビルド済みバナリ（`./target/debug/rust-wsl serve --port 8128`）をバックグラウンドで動かすと楽

#### 手を動かす課題：投稿フォームに Valid<T> でバリデーションを入れ、エラー時に入力値を残す

1. ハンドラに入力構造体を定義（`src/http/handlers/articles.rs`）

```rust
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
```

2. ハンドラを変更（同じファイル）

```rust
pub async fn create() -> View {
    view("articles.create", data!())
}

pub async fn store(Valid(_form): Valid<StoreArticle>) -> &'static str {
    "記事を保存しました"
}
```

3. 投稿フォーム（`resources/views/articles/create.html`）

```html
{% extends "layouts.app" %}

{% block title %}記事作成{% endblock %}

{% block content %}
    <h1>記事作成</h1>

    {% if errors %}
        <div class="alert-error">
            <p>入力内容に {{ errors|length }} 件のエラーがあります。</p>
            <ul>
                {% for field, messages in errors|items %}
                    {% for message in messages %}
                        <li>{{ message }}</li>
                    {% endfor %}
                {% endfor %}
            </ul>
        </div>
    {% endif %}

    <form method="POST" action="{{ route("articles::store") }}">
        {{ csrf_field() }}

        <div class="field">
            <label for="title">タイトル</label>
            <input
                type="text"
                id="title"
                name="title"
                value="{{ old("title", "") }}"
                class="{{ "is-invalid" if error("title") }}"
            >
            {% if error("title") %}
                <p class="error-message">{{ error("title") }}</p>
            {% endif %}
        </div>

        <div class="field">
            <label for="body">本文</label>
            <textarea
                id="body"
                name="body"
                rows="6"
                class="{{ "is-invalid" if error("body") }}"
            >{{ old("body", "") }}</textarea>
            {% if error("body") %}
                <p class="error-message">{{ error("body") }}</p>
            {% endif %}
        </div>

        <button type="submit">保存する</button>
    </form>

    <p><a href="{{ route("articles::index") }}">一覧へ戻る</a></p>
{% endblock %}
```

4. レイアウトにエラー表示用のスタイルを追記（`resources/views/layouts/app.html` の `<style>` 内）

```css
.field { margin-bottom: 16px; }
.field label { display: block; font-weight: bold; margin-bottom: 4px; }
.field input[type="text"], .field textarea { width: 100%; box-sizing: border-box; padding: 8px; border: 1px solid #ccc; border-radius: 4px; font: inherit; }
.is-invalid { border-color: #d32f2f; }
.error-message { color: #d32f2f; font-size: 0.9rem; margin: 4px 0 0; }
.alert-error { border: 1px solid #d32f2f; background: #fdecea; color: #d32f2f; border-radius: 8px; padding: 12px 16px; margin-bottom: 16px; }
.alert-error ul { margin: 8px 0 0; padding-left: 20px; }
```

5. 動作確認

```bash
cargo run -- serve --port 8128
```

- `http://127.0.0.1:8128/articles/create` → フォームが表示される
- 空のまま送信 → 「タイトルは必須です」「本文は必須です」（2件）
- タイトルに101文字（日本語）を入れて送信 → 「タイトルは100文字以内で入力してください」。入力した101文字と本文がフォームに残る
- タイトル100文字ちょうど（日本語）→ 「記事を保存しました」
- 正常な値 → 「記事を保存しました」

6. feature test（`tests/articles.rs`）

```rust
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
```

```bash
cargo test --test articles
```

---

### 5. Eloquent 基礎 — 2026-12-07 ✅ 完了

**やったこと**

- `articles` テーブルのマイグレーションを作成（`title`, `body`, `published_at` を nullable、`published_at` に index）
- `#[model]` マクロで `Article` モデルを定義。`Article::query()` でクエリビルダ、`Article::find()` で1件取得、`create!` / `update!` で作成・更新
- マスアサインメント保護は `#[laravel::input(fills = Article)]` で実現。入力構造体に宣言した `title` / `body` / `published_at` のみがモデルに渡され、`id` や `is_admin` などの余分なフィールドはフレームワークが無視する
- 公開スコープ `published(now: Timestamp)` をモデルの inherent メソッドとして定義。`published_at` が存在し、かつ `published_at <= now` の記事だけを `laravel::db::Builder<Article>` で絞り込む
- `/articles`（公開済みのみ）、`/articles/all`（すべて）、`/articles/create`, `/articles/{id}`, `/articles/{id}/edit` のルートを実装
- `tests/articles.rs` は12テスト（モジュール4の5テスト + モジュール5の7テスト）。`cargo test` 全体では14テスト。`refresh_database()` により各テストは独立したDBで実行
- `cargo fmt --check`, `cargo clippy`, `cargo build`, `pnpm run build`, `pnpm run check` が通ることを確認

**他フレームワークとの違いメモ**

| 項目 | Laravel PHP | Laravel Rust |
| --- | --- | --- |
| モデル定義 | `class Article extends Model` | `#[model] struct Article { ... }` |
| マスアサインメント保護 | `$fillable` | `#[laravel::input(fills = Article)]` |
| クエリスコープ | `scopePublished($query)` | `pub fn published(now) -> Builder<Article>` |
| 作成 | `Article::create([...])` | `create!(Article { ..form }).await?` |
| 更新 | `$article->update([...])` | `update!(article { ..form }).await?` |
| 削除 | `$article->delete()` | `article.delete().await?` |
| 1件取得 | `Article::find($id)` | `Article::find(id).await?` |
| マイグレーション | `Schema::create(...)` | `tx.schema().create(...)` |

| 項目 | Rails | Django | Next.js (Prisma + Zod) |
| --- | --- | --- | --- |
| マスアサインメント保護 | ストロングパラメータ `permit` | `Meta.fields` | Zod スキーマで項目を取り出す（スキーマに無いキーは捨てられる） |
| スコープ | `scope :published, ->(now) { ... }` | カスタム `QuerySet` メソッド | Prisma の `where` + Zod 検証 |

リクエスト全体をそのまま DB 用の構造体へ渡す書き方（例: `create!(Article { ..request })`）には保護がない。必ず `#[laravel::input]` で型付けした入力構造体を介し、`fills = Model` を指定して、宣言したフィールド以外を無視させること。

**つまずいた点・注意点**

- `Article::query()` は `laravel::db::Builder<Article>` を返す。戻り値の型を `Query` と書くとコンパイルエラーになる
- `published_at` の比較演算子は `le`（`<=`）が正しい。`le` は上限を含む比較なので、ちょうど現在時刻の記事は公開スコープに含まれる
- `Timestamp` 型に `.timestamp()` メソッドはない。`laravel::now().timestamp()` で現在時刻の `Timestamp` を取得する
- DB に保存された `published_at` の文字列表現は RFC 3339 形式（`2026-12-06T12:00:00+00:00`）。テストの `assert_database_has` ではこの形式で比較する必要がある
- `cargo fmt` は `Builder` のメソッドチェーンを1行にまとめることがある。手動で改行してもフォーマット時に元に戻る
- `Sometimes<T>` は更新時に「送信されたフィールドのみ更新」「送信されなかったフィールドはそのまま保持」という動作を実現する。`Option<T>` とは役割が異なる

#### 手を動かす課題：Article モデルとマイグレーション、CRUD、公開スコープ、マスアサインメントを実装する

1. マイグレーション（`database/migrations/2026_12_06_000000_create_articles_table.rs`）

```rust
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("articles", |table| {
            table.id();
            table.string("title");
            table.text("body");
            table.timestamp("published_at").nullable().index();
            table.timestamps();
        })
        .await
}
```

2. モデル（`src/models/article.rs`）

```rust
use laravel::model::{create, factory, Faker, IntoCreate, model};
use laravel::time::Timestamp;

#[model]
pub struct Article {
    pub id: i64,
    pub title: String,
    pub body: String,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Article {
    /// 公開済みスコープ。現在時刻を引数で受け取る。
    pub fn published(now: Timestamp) -> laravel::db::Builder<Article> {
        Article::query()
            .filter(Article::published_at.is_not_null() & Article::published_at.le(now))
    }
}

#[factory(Article)]
pub struct ArticleFactory;

impl ArticleFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Article> {
        create!(Article {
            title: fake.words(3),
            body: fake.paragraph(),
            published_at: None::<Timestamp>,
        })
    }

    pub fn published(self) -> Self {
        self.state(|article, _| article.published_at(Some(laravel::now().timestamp())))
    }
}
```

3. `src/models/mod.rs` に `article` モジュールを追加

```rust
mod article;
mod user;

pub use article::{Article, ArticleFactory};
pub use user::{User, UserFactory};
```

4. ハンドラ（`src/http/handlers/articles.rs`）— 主要部分のみ

```rust
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::view::View;

use crate::models::Article;

#[laravel::input(fills = Article)]
#[validate(anyone)]
pub struct StoreArticle {
    #[validate(
        required.message("タイトルは必須です"),
        max_length(100).message("タイトルは100文字以内で入力してください"),
        label = "タイトル",
    )]
    pub title: String,
    #[validate(required.message("本文は必須です"), label = "本文")]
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
    #[validate(required.message("本文は必須です"), label = "本文")]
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
    let articles = Article::query()
        .order_by(Article::created_at.desc())
        .get()
        .await?;
    Ok(view("articles.index", data! { articles }))
}

pub async fn store(Valid(form): Valid<StoreArticle>) -> laravel::Result<Redirect> {
    let article = create!(Article { ..form }).await?;
    Ok(redirect!(show, article.id))
}

pub async fn update(
    Params(id): Params<i64>,
    Valid(form): Valid<UpdateArticle>,
) -> laravel::Result<Redirect> {
    let mut article = Article::find(id).await?.ok_or_else(|| laravel::abort(404))?;
    update!(article { ..form }).await?;
    Ok(redirect!(show, article.id))
}
```

5. ルート（`src/routes/web.rs`）に `/articles/all` を追加

```rust
route.get("/articles/all", articles::all);
resource!(articles);
```

6. テンプレート（`resources/views/articles/index.html`, `show.html`, `create.html`, `edit.html`）— `published_at` の表示とフォームを追加

7. テスト（`tests/articles.rs`）— 主要な3グループ

```rust
// 作成・更新・削除
#[laravel::test]
async fn an_article_can_be_created(app: Application) -> laravel::Result<()> {
    app.post("/articles")
        .from("/articles/create")
        .form([("title", "Test"), ("body", "Body")])
        .await
        .assert_redirect();

    app.assert_database_has("articles", json!({
        "title": "Test", "body": "Body", "published_at": null,
    })).await;
    Ok(())
}

// 公開スコープ — ちょうど現在時刻は含み、1秒後は含まない
#[laravel::test]
async fn published_scope_includes_now_and_excludes_future(
    _app: Application,
) -> laravel::Result<()> {
    let now = laravel::now();
    let now_ts = now.timestamp();

    create!(Article {
        title: "Now", body: "B", published_at: Some(now_ts),
    }).await?;

    create!(Article {
        title: "Later", body: "B", published_at: Some(now.plus(1.second()).timestamp()),
    }).await?;

    let articles = Article::published(now_ts).get().await?;
    assert_eq!(articles.len(), 1);
    assert_eq!(articles[0].title, "Now");
    Ok(())
}

// マスアサインメント — extra_field は無視される
#[laravel::test]
async fn mass_assignment_ignores_extra_fields(app: Application) -> laravel::Result<()> {
    app.post("/articles")
        .from("/articles/create")
        .form([("title", "T"), ("body", "B"), ("extra_field", "ignored"), ("id", "999")])
        .await
        .assert_redirect();

    let articles = Article::all().await?;
    assert_eq!(articles.len(), 1);
    assert_eq!(articles[0].id, 1); // auto-increment, not 999
    Ok(())
}
```
