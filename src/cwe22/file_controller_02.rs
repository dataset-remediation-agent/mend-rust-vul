use actix_web::{post, web, HttpResponse};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

const BASE_DIRECTORY: &str = "./src/test/resources/testfiles";

#[post("/deleteFile2")]
pub async fn delete_file(query: web::Query<HashMap<String, String>>) -> HttpResponse {
    let path = match query.get("path") {
        Some(p) => p,
        None => return HttpResponse::BadRequest().body("Error: could not delete file."),
    };
    let full_path = Path::new(BASE_DIRECTORY).join("abc").join(path);
    match fs::remove_file(full_path) {
        Ok(_) => HttpResponse::Ok().body(""),
        Err(_) => HttpResponse::BadRequest().body("Error: could not delete file."),
    }
}
