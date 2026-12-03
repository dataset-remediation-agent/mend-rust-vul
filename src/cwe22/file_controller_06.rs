use actix_web::{post, web, HttpResponse};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

const BASE_DIRECTORY: &str = "./src/test/resources/testfiles";

#[post("/deleteFile6")]
pub async fn delete_file(query: web::Query<HashMap<String, String>>) -> HttpResponse {
    let file = match query.get("file") {
        Some(f) => f,
        None => return HttpResponse::BadRequest().body("Error: could not delete file."),
    };
    let file_with_extension = format!("{}.abc", file);
    match inner_delete(&file_with_extension) {
        true => HttpResponse::Ok().body(""),
        false => HttpResponse::BadRequest().body("Error: could not delete file."),
    }
}

fn inner_delete(filename: &str) -> bool {
    let base_directory = match fs::canonicalize(BASE_DIRECTORY) {
        Ok(base) => base,
        Err(_) => return false,
    };

    let dictionary_file = Path::new(BASE_DIRECTORY).join(filename);
    let canonical_path = match fs::canonicalize(&dictionary_file) {
        Ok(path) => path,
        Err(_) => return false,
    };

    if !canonical_path.starts_with(&base_directory) {
        return false;
    }

    fs::remove_file(canonical_path).is_ok()
}
