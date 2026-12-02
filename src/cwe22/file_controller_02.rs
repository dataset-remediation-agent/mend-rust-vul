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
    let normalized_path = match fs::canonicalize(&full_path) {
        Ok(p) => p,
        Err(_) => return HttpResponse::BadRequest().body("Error: could not delete file."),
    };
    let base_canonical = match fs::canonicalize(Path::new(BASE_DIRECTORY).join("abc")) {
        Ok(p) => p,
        Err(_) => return HttpResponse::BadRequest().body("Error: could not delete file."),
    };
    if !normalized_path.starts_with(&base_canonical) {
        return HttpResponse::BadRequest().body("Error: could not delete file.");
    }
    match fs::remove_file(normalized_path) {
        Ok(_) => HttpResponse::Ok().body(""),
        Err(_) => HttpResponse::BadRequest().body("Error: could not delete file."),
    }
}
