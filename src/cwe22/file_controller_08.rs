use actix_web::{post, web, HttpResponse};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

const BASE_DIRECTORY: &str = "./src/test/resources/testfiles";

#[post("/deleteFile8")]
pub async fn delete_file(query: web::Query<HashMap<String, String>>) -> HttpResponse {
    let filename = get_filename(&query);
    let filename = match filename {
        Some(f) => f,
        None => return HttpResponse::BadRequest().body("Error: could not delete file."),
    };
    let dictionary_file = Path::new(BASE_DIRECTORY).join(filename);
    let base = match fs::canonicalize(BASE_DIRECTORY) {
        Ok(p) => p,
        Err(_) => return HttpResponse::BadRequest().body("Error: could not delete file."),
    };
    let canonical_path = match fs::canonicalize(&dictionary_file) {
        Ok(p) => p,
        Err(_) => return HttpResponse::BadRequest().body("Error: could not delete file."),
    };
    if !canonical_path.starts_with(&base) {
        return HttpResponse::BadRequest().body("Error: could not delete file.");
    }
    match fs::remove_file(canonical_path) {
        Ok(_) => HttpResponse::Ok().body(""),
        Err(_) => HttpResponse::BadRequest().body("Error: could not delete file."),
    }
}

fn get_filename(query: &HashMap<String, String>) -> Option<String> {
    query.get("filename").cloned()
}
