# Laravel Rust 学習リポジトリ（WSL環境）

Laravel Rust（ベータ版）を WSL 上で動かして学ぶためのリポジトリです。環境構築手順と、学習で進めた内容のメモをここに残します。あとから見直して復習するための記録です。

- 対象：Laravel Rust 0.1（ベータ。v1.0 までは API や設定に互換性のない変更がありうる）
- 参考：[Laravel Rust ドキュメント](https://laravel.com/rust/docs)

---

## 学習メモ

セクションごとに「やったこと」「Laravel PHP 版との違い」「つまずいた点」を残します。新しいセクションが終わるたびに、下に追記していきます。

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

- `php artisan` に相当する操作は `laravel` コマンド（`laravel migrate` / `laravel dev`）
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
- `route:list` にルート名の列は表示されない

**route:list の結果**

```
Method         URI                       Handler
GET|HEAD       /                         welcome::show
GET|HEAD       /articles                 articles::index
GET|HEAD       /articles/create          articles::create
POST           /articles                 articles::store
GET|HEAD       /articles/{article}       articles::show
GET|HEAD       /articles/{article}/edit  articles::edit
PUT|PATCH      /articles/{article}       articles::update
DELETE         /articles/{article}       articles::destroy
```

（フレームワークが持つ `/api/version` などのルートは省略）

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
| 部分テンプレート | `@include` | `{% include "partials.nav" %}` |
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

## セットアップ手順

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

ブラウザで http://localhost:8000 を開き、ウェルカムページが表示されれば完了。
