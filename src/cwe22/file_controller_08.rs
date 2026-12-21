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
    let requested = Path::new(&filename);
    let Some(name) = requested.file_name().filter(|&name| name == requested.as_os_str()) else {
        return HttpResponse::BadRequest().body("Error: could not delete file.");
    };
    let Ok(base) = fs::canonicalize(BASE_DIRECTORY) else {
        return HttpResponse::BadRequest().body("Error: could not delete file.");
    };
    let candidate = base.join(name);
    // Reject symlinks so deleting a name cannot delete its referent instead.
    if !matches!(fs::symlink_metadata(&candidate), Ok(metadata) if metadata.is_file()) {
        return HttpResponse::BadRequest().body("Error: could not delete file.");
    }
    let resolved = match fs::canonicalize(&candidate) {
        Ok(path) if path == candidate && path.starts_with(&base) => path,
        _ => return HttpResponse::BadRequest().body("Error: could not delete file."),
    };
    match fs::remove_file(resolved) {
        Ok(_) => HttpResponse::Ok().body(""),
        Err(_) => HttpResponse::BadRequest().body("Error: could not delete file."),
    }
}

fn get_filename(query: &HashMap<String, String>) -> Option<String> {
    query.get("filename").cloned()
}
