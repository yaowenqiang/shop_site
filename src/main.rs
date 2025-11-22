use actix_web::{get, post, web, App, HttpResponse, HttpServer, Responder};
use actix_files::NamedFile;
use actix_web::HttpRequest;
use std::path::PathBuf;
use actix_files as fs;


#[get("/")]
async fn hello() -> impl Responder {
    HttpResponse::Ok().body("Hello world!")
}

#[get("/db")]
async fn db() -> impl Responder {
    HttpResponse::Ok().body("This is the Database side of the app")
}

#[post("/echo")]
async fn echo(req_body: String) -> impl Responder {
    HttpResponse::Ok().body(req_body)
}

async fn manual_hello() -> impl Responder {
    HttpResponse::Ok().body("Hey there!")
}
async fn index(req: HttpRequest) -> actix_web::Result<NamedFile> {
    let path: PathBuf = req.match_info().query("filename").parse().unwrap();
    Ok(NamedFile::open(path)?)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new()
            .service(hello)
            .service(echo)
            .service(db)
            .service(fs::Files::new("/static",".").show_files_listing())
            .route("/hey", web::get().to(manual_hello))
            .route("/{filename:.*}", web::get().to(index))
    })

    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
