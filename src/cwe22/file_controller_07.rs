use actix_web::{post, web, HttpResponse};
use std::collections::HashMap;
use std::env;
use std::fs;

#[post("/deleteFile7")]
pub async fn delete_file(query: web::Query<HashMap<String, String>>) -> HttpResponse {
    let filename = match query.get("filename") {
        Some(f) => f,
        None => return HttpResponse::BadRequest().body("Error: could not delete file."),
    };
    let tmp_dir = env::temp_dir();
    let dictionary_file = tmp_dir.join(filename);

    let canonical_tmp_dir = match fs::canonicalize(&tmp_dir) {
        Ok(path) => path,
        Err(_) => return HttpResponse::BadRequest().body("Error: could not delete file."),
    };

    let canonical_dictionary_file = match fs::canonicalize(&dictionary_file) {
        Ok(path) => path,
        Err(_) => return HttpResponse::BadRequest().body("Error: could not delete file."),
    };

    if !canonical_dictionary_file.starts_with(&canonical_tmp_dir) {
        return HttpResponse::BadRequest().body("Error: could not delete file.");
    }

    match fs::remove_file(canonical_dictionary_file) {
        Ok(_) => HttpResponse::Ok().body(""),
        Err(_) => HttpResponse::BadRequest().body("Error: could not delete file."),
    }
}
