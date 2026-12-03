# Laravel Rust 学習リポジトリ（WSL環境）

Laravel Rust（ベータ版）を WSL 上で動かして学ぶためのリポジトリです。環境構築手順と、学習で進めた内容のメモをここに残します。あとから見直して復習するための記録です。

- 対象：Laravel Rust 0.1（ベータ。v1.0 までは API や設定に互換性のない変更がありうる）
- 参考：[Laravel Rust ドキュメント](https://laravel.com/rust/docs)

---

## 学習メモ

セクションごとに「やったこと」「Laravel PHP 版との違い」「つまずいた点」を残します。新しいセクションが終わるたびに、上に追記していきます。

### 1. 環境構築と全体像 — 2026-12-03 ✅ 完了

**やったこと**

- WSL2 上で、mise を使って Rust と Node.js を導入
- Laravel CLI（0.4.0）を導入し、`laravel new rust-wsl --rust` でプロジェクトを作成
- DB を PostgreSQL から SQLite に切り替えて `laravel migrate` を実行
- `laravel dev` で開発サーバーを起動し、ウェルカムページの表示を確認

**Laravel PHP 版との違いメモ**

- `php artisan` に相当する操作は `laravel` コマンド（`laravel migrate` / `laravel dev`）
- `laravel dev` でアプリ・キューワーカー・フロントエンドの開発サーバーがまとめて起動する
- Rust なのでコンパイルが必要（初回は `laravel new` 中に約70秒、DB feature 追加後は再コンパイルが走る）
- 使用する DB の種類は `Cargo.toml` の features で決まる
- 新規アプリは Inertia + React + TypeScript + Tailwind 構成で作成される

**つまずいた点・注意点**

- `laravel migrate` が `127.0.0.1:5432` に接続できずに失敗した。既定の DB が PostgreSQL でサーバー未起動だったため、学習用に SQLite へ切り替えた
- mise で Rust を入れる際、`/usr/bin` に既存の Rust があるという警告が出た。`which -a rustc` で `~/.cargo/bin` 側が先に解決されていれば問題なし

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
