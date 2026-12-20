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
    let requested_name = Path::new(&filename);
    if requested_name.file_name() != Some(requested_name.as_os_str()) {
        return HttpResponse::BadRequest().body("Error: could not delete file.");
    }

    let base = match fs::canonicalize(BASE_DIRECTORY) {
        Ok(base) => base,
        Err(_) => return HttpResponse::BadRequest().body("Error: could not delete file."),
    };
    let candidate = base.join(requested_name);
    // Do not turn a request to delete a link into deletion of its target.
    let dictionary_file = match fs::canonicalize(&candidate) {
        Ok(path) if path.starts_with(&base) && path == candidate => path,
        _ => return HttpResponse::BadRequest().body("Error: could not delete file."),
    };
    match fs::remove_file(dictionary_file) {
        Ok(_) => HttpResponse::Ok().body(""),
        Err(_) => HttpResponse::BadRequest().body("Error: could not delete file."),
    }
}

fn get_filename(query: &HashMap<String, String>) -> Option<String> {
    query.get("filename").cloned()
}
