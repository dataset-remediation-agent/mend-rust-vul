use actix_web::{post, web, HttpResponse};
use std::collections::HashMap;
use std::env;
use std::fs;

#[post("/deleteFile15")]
pub async fn delete_file(query: web::Query<HashMap<String, String>>) -> HttpResponse {
    let filename = match query.get("filename") {
        Some(f) => f,
        None => return HttpResponse::BadRequest().body("Error: could not delete file."),
    };
    let tmp_dir = env::temp_dir();
    let dictionary_file = tmp_dir.join(filename);
    match fs::remove_file(dictionary_file) {
        Ok(_) => HttpResponse::Ok().body(""),
        Err(_) => HttpResponse::BadRequest().body("Error: could not delete file."),
    }
}
