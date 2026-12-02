use actix_web::{post, web, HttpResponse};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

const BASE_DIRECTORY: &str = "./src/test/resources/testfiles";

#[post("/deleteFile1")]
pub async fn delete_file(query: web::Query<HashMap<String, String>>) -> HttpResponse {
    let filename = match query.get("filename") {
        Some(f) => f,
        None => return HttpResponse::BadRequest().body("Error: could not delete file."),
    };
    let dictionary_file = Path::new(BASE_DIRECTORY).join(filename);

    let canonical_base = match fs::canonicalize(BASE_DIRECTORY) {
        Ok(path) => path,
        Err(_) => {
            return HttpResponse::BadRequest().body("Error: could not delete file.");
        }
    };

    let canonical_path = match fs::canonicalize(&dictionary_file) {
        Ok(path) => path,
        Err(_) => {
            return HttpResponse::BadRequest().body("Error: could not delete file.");
        }
    };

    if !canonical_path.starts_with(&canonical_base) {
        return HttpResponse::BadRequest().body("Error: could not delete file.");
    }

    match fs::remove_file(canonical_path) {
        Ok(_) => HttpResponse::Ok().body(""),
        Err(_) => HttpResponse::BadRequest().body("Error: could not delete file."),
    }
}
