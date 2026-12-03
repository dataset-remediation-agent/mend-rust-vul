use actix_web::{post, web, HttpResponse};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

const BASE_DIRECTORY: &str = "./src/test/resources/testfiles";

#[post("/deleteFile10")]
pub async fn delete_file(query: web::Query<HashMap<String, String>>) -> HttpResponse {
    let filename = match query.get("filename") {
        Some(f) => f,
        None => return HttpResponse::BadRequest().body("Error: could not delete file."),
    };
    let dictionary_file = get_dictionary_file(filename);
    let normalized_path = match fs::canonicalize(&dictionary_file) {
        Ok(p) => p,
        Err(_) => return HttpResponse::BadRequest().body("Error: could not delete file."),
    };
    let base_canonical = match fs::canonicalize(BASE_DIRECTORY) {
        Ok(p) => p,
        Err(_) => return HttpResponse::BadRequest().body("Error: could not delete file."),
    };
    if !normalized_path.starts_with(&base_canonical) {
        return HttpResponse::BadRequest().body("Error: could not delete file.");
    }

    match fs::remove_file(dictionary_file) {
        Ok(_) => HttpResponse::Ok().body(""),
        Err(_) => HttpResponse::BadRequest().body("Error: could not delete file."),
    }
}

fn get_dictionary_file(filename: &str) -> PathBuf {
    Path::new(BASE_DIRECTORY).join(filename)
}
