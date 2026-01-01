# Project Documentation (agents.md)

このドキュメントは、本プロジェクトの技術的な概要、構造、そして将来の開発のための指針をまとめたものです。開発者やAIエージェントがシステムを迅速に理解し、一貫性を保ちながら新しい機能を実装することを目的としています。

## 1. プロジェクト概要

このwebアプリケーションは、基本的にRust,html,cssなどを用いた堅実なレビューアプリケーションです。静的で、動作が快適で安全なサイトを目指します。
## 2. 技術スタック

- **backend**: Rust
- **frontend**: HTML,css,javascript
## 3. プロジェクトのファイル構造

```
/Users/endoushougo/Python_pjs/Rustfirst/
├───.gitignore
├───agents.md
├───Cargo.lock
├───Cargo.toml
├───src/
│   ├───main.rs
│   ├───practice.rs
│   └───Rust_test.rs
└───templates/
    └───index.html
```

## 5. 最後に絶対のルール
- AIエージェントは、必ずファイル編集中なども日本語で話してください
- AIエージェントは、ユーザーの要求に対し、必ず複数の、どう編集するのか明記した案を出し、ユーザーのキーボード入力による正式な許可、選択を待ってください。
