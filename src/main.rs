use actix_web::{web, App, HttpServer, Responder, HttpResponse, get, post};
use tera::{Tera, Context};
use std::sync::Mutex;
use serde::{Serialize, Deserialize};
use chrono::{DateTime, Utc};

// アプリケーションの状態を保持する構造体
// Mutexを使って複数のリクエスト間で安全にレビューリストを共有します
struct AppState {
    reviews: Mutex<Vec<Review>>,
}

// レビューのデータを表現する構造体
#[derive(Serialize, Deserialize, Clone)]
struct Review {
    id: u32,
    author: String,
    comment: String,
    created_at: DateTime<Utc>,
}

// HTMLフォームから受け取るデータを表現する構造体
#[derive(Deserialize)]
struct ReviewForm {
    author: String,
    comment: String,
}

// トップページを表示するハンドラ (GET /)
#[get("/")]
async fn index(
    tmpl: web::Data<Tera>,
    data: web::Data<AppState>,
) -> impl Responder {
    let reviews = data.reviews.lock().unwrap();
    let mut context = Context::new();
    context.insert("reviews", &*reviews);
    
    let rendered = tmpl.render("index.html", &context).unwrap();
    HttpResponse::Ok().body(rendered)
}

// フォームからの投稿を処理するハンドラ (POST /submit)
#[post("/submit")]
async fn submit_review(
    form: web::Form<ReviewForm>,
    data: web::Data<AppState>,
) -> impl Responder {
    let mut reviews = data.reviews.lock().unwrap();
    
    // 新しいIDを決定 (単純に現在のレビュー数+1)
    let new_id = reviews.len() as u32 + 1;

    let new_review = Review {
        id: new_id,
        author: form.author.clone(),
        comment: form.comment.clone(),
        created_at: Utc::now(),
    };

    reviews.push(new_review);

    // 投稿後はトップページにリダイレクト
    HttpResponse::SeeOther()
        .append_header(("Location", "/"))
        .finish()
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // アプリケーションの状態を初期化
    let app_state = web::Data::new(AppState {
        reviews: Mutex::new(Vec::new()),
    });

    // Teraテンプレートをロード
    let tera = Tera::new("templates/**/*").unwrap();

    println!("サーバーを http://127.0.0.1:8080 で起動します");

    HttpServer::new(move || {
        App::new()
            .app_data(app_state.clone())
            .app_data(web::Data::new(tera.clone()))
            .service(index)
            .service(submit_review)
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}