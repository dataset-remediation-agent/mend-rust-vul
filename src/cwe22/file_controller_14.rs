use actix_web::{post, web, HttpResponse};
use std::collections::HashMap;
use std::fs;
use std::path::{PathBuf, MAIN_SEPARATOR};

pub struct FileController14 {
    pub app_path: String,
}

impl FileController14 {
    pub fn new(app_path: &str) -> Self {
        Self {
            app_path: app_path.to_string(),
        }
    }

    pub fn delete_file(&self, params: &HashMap<String, String>) -> HttpResponse {
        let filename = match params.get("filename") {
            Some(f) if !f.trim().is_empty() => format!("{}.pdf", f),
            Some(_) => return HttpResponse::BadRequest().body("Error: filename is empty."),
            None => return HttpResponse::BadRequest().body("Error: filename is empty."),
        };

        let dictionary_file = get_dictionary_file(&filename, &self.app_path);
        let canonical_base = match fs::canonicalize(&self.app_path) {
            Ok(p) => p,
            Err(_) => return HttpResponse::BadRequest().body("Error: invalid base path."),
        };
        let canonical_path = match fs::canonicalize(&dictionary_file) {
            Ok(p) => p,
            Err(_) => return HttpResponse::BadRequest().body("Error: could not delete file."),
        };
        if !canonical_path.starts_with(&canonical_base) {
            return HttpResponse::BadRequest().body("Error: could not delete file.");
        }
        match fs::remove_file(canonical_path) {
            Ok(_) => HttpResponse::Ok().body(""),
            Err(_) => HttpResponse::BadRequest().body("Error: could not delete file."),
        }
    }
}

fn get_dictionary_file(filename: &str, app_path: &str) -> PathBuf {
    PathBuf::from(format!(
        "{}{}pdf{}{}",
        app_path, MAIN_SEPARATOR, MAIN_SEPARATOR, filename
    ))
}

#[post("/deleteFile14")]
pub async fn delete_file(
    query: web::Query<HashMap<String, String>>,
    app_path: web::Data<String>,
) -> HttpResponse {
    let controller = FileController14::new(&app_path);
    controller.delete_file(&query)
}
