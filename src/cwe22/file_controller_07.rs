use actix_web::{post, web, HttpResponse};
use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::PathBuf;

#[post("/deleteFile7")]
pub async fn delete_file(query: web::Query<HashMap<String, String>>) -> HttpResponse {
    let filename = match query.get("filename") {
        Some(f) => f,
        None => return HttpResponse::BadRequest().body("Error: could not delete file."),
    };
    let tmp_dir = env::temp_dir();
    let dictionary_file = tmp_dir.join(filename);
    let base_canonical = match fs::canonicalize(&tmp_dir) {
        Ok(p) => p,
        Err(_) => return HttpResponse::BadRequest().body("Error: could not delete file."),
    };
    let normalized_path = match fs::canonicalize(&dictionary_file) {
        Ok(p) => p,
        Err(_) => return HttpResponse::BadRequest().body("Error: could not delete file."),
    };
    if !normalized_path.starts_with(&base_canonical) {
        return HttpResponse::BadRequest().body("Error: could not delete file.");
    }
    match fs::remove_file(&dictionary_file) {
        Ok(_) => HttpResponse::Ok().body(""),
        Err(_) => HttpResponse::BadRequest().body("Error: could not delete file."),
    }
}
