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
        Ok(base) => base,
        Err(_) => return HttpResponse::BadRequest().body("Error: could not delete file."),
    };
    let resolved_file = match fs::canonicalize(&dictionary_file) {
        Ok(path) if path != base && path.starts_with(&base) => path,
        _ => return HttpResponse::BadRequest().body("Error: could not delete file."),
    };
    // Do not turn a request to unlink a symlink into deletion of its target.
    match fs::symlink_metadata(&dictionary_file) {
        Ok(metadata) if metadata.is_file() => (),
        _ => return HttpResponse::BadRequest().body("Error: could not delete file."),
    }
    match fs::remove_file(resolved_file) {
        Ok(_) => HttpResponse::Ok().body(""),
        Err(_) => HttpResponse::BadRequest().body("Error: could not delete file."),
    }
}

fn get_filename(query: &HashMap<String, String>) -> Option<String> {
    query.get("filename").cloned()
}
