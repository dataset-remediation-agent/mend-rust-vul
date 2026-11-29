use actix_web::{App, HttpServer};
use log::info;

mod cwe22;
mod cwe78;
mod cwe89;
mod cwe90;
mod cwe643;


#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init();

    info!("Starting server at http://127.0.0.1:8080");

    HttpServer::new(|| {
        App::new()
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}
