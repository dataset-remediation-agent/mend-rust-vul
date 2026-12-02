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
    let dictionary_file = Path::new(BASE_DIRECTORY).join(filename);
    match (fs::canonicalize(BASE_DIRECTORY), fs::canonicalize(&dictionary_file)) {
        (Ok(base_canonical), Ok(normalized_path)) if normalized_path.starts_with(&base_canonical) => {}
        _ => return false,
    }
    fs::remove_file(&dictionary_file).is_ok()
}
