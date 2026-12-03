use actix_web::{post, web, HttpResponse};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

const BASE_DIRECTORY: &str = "./src/test/resources/testfiles/";

#[post("/deleteFile5")]
pub async fn delete_file(query: web::Query<HashMap<String, String>>) -> HttpResponse {
    let filename = match query.get("filename") {
        Some(f) => f,
        None => return HttpResponse::BadRequest().body("Error: could not delete file."),
    };
    let my_file = PathBuf::from(format!("{}{}", BASE_DIRECTORY, filename));
    match inner_delete(&my_file) {
        true => HttpResponse::Ok().body(""),
        false => HttpResponse::BadRequest().body("Error: could not delete file."),
    }
}

fn inner_delete(f: &PathBuf) -> bool {
    let base = match fs::canonicalize(BASE_DIRECTORY) {
        Ok(b) => b,
        Err(_) => return false,
    };
    let path = match fs::canonicalize(f) {
        Ok(p) => p,
        Err(_) => return false,
    };
    if !path.starts_with(&base) {
        return false;
    }
    fs::remove_file(path).is_ok()
}
