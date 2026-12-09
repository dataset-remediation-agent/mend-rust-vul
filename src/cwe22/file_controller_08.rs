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
    let requested_path = Path::new(&filename);
    let name = match requested_path.file_name() {
        Some(name) if name == requested_path.as_os_str() => name,
        _ => return HttpResponse::BadRequest().body("Error: could not delete file."),
    };
    let base = match fs::canonicalize(BASE_DIRECTORY) {
        Ok(base) => base,
        Err(_) => return HttpResponse::BadRequest().body("Error: could not delete file."),
    };
    // Resolve only the parent: remove_file deletes a symlink itself, not its target.
    let dictionary_file = base.join(name);
    if dictionary_file.parent() != Some(base.as_path()) {
        return HttpResponse::BadRequest().body("Error: could not delete file.");
    }
    match fs::remove_file(dictionary_file) {
        Ok(_) => HttpResponse::Ok().body(""),
        Err(_) => HttpResponse::BadRequest().body("Error: could not delete file."),
    }
}

fn get_filename(query: &HashMap<String, String>) -> Option<String> {
    query.get("filename").cloned()
}
