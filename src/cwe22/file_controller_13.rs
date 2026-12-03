use actix_web::{post, web, HttpResponse};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, MAIN_SEPARATOR};

pub struct FileController13 {
    pub app_path: String,
}

impl FileController13 {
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

        let full_path = format!(
            "{}{}pdf{}{}",
            self.app_path, MAIN_SEPARATOR, MAIN_SEPARATOR, filename
        );
        let dictionary_file = Path::new(&full_path);
        let pdf_dir = Path::new(&self.app_path).join("pdf");
        match (fs::canonicalize(&pdf_dir), fs::canonicalize(&dictionary_file)) {
            (Ok(base_canonical), Ok(normalized_path)) if normalized_path.starts_with(&base_canonical) => {}
            _ => return HttpResponse::BadRequest().body("Error: Attempt to delete file outside of the base directory."),
        }
        match fs::remove_file(dictionary_file) {
            Ok(_) => HttpResponse::Ok().body(""),
            Err(_) => HttpResponse::BadRequest().body("Error: could not delete file."),
        }
    }
}

#[post("/deleteFile13")]
pub async fn delete_file(
    query: web::Query<HashMap<String, String>>,
    app_path: web::Data<String>,
) -> HttpResponse {
    let controller = FileController13::new(app_path.as_str());
    controller.delete_file(&query)
}
