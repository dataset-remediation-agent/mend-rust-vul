use actix_web::{post, web, HttpResponse};
use std::collections::HashMap;
use std::fs;
use std::path::MAIN_SEPARATOR;

const BASE_DIRECTORY: &str = "./src/test/resources/testfiles";

#[post("/deleteFile4")]
pub async fn delete_file(query: web::Query<HashMap<String, String>>) -> HttpResponse {
    let filename = match query.get("filename") {
        Some(f) => f,
        None => return HttpResponse::BadRequest().body("Error: could not delete file."),
    };
    let full_path = create_path(BASE_DIRECTORY, filename);
    match fs::remove_file(&full_path) {
        Ok(_) => HttpResponse::Ok().body(""),
        Err(_) => HttpResponse::BadRequest().body("Error: could not delete file."),
    }
}

pub fn create_path(base: &str, filename: &str) -> String {
    format!("{}{}{}", base, MAIN_SEPARATOR, filename)
}
