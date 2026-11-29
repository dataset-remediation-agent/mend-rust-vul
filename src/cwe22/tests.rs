use actix_web::{test, web, App};
use std::env;
use std::fs;
use std::path::Path;

use super::file_controller_01;
use super::file_controller_02;
use super::file_controller_03;
use super::file_controller_04;
use super::file_controller_05;
use super::file_controller_06;
use super::file_controller_07;
use super::file_controller_08;
use super::file_controller_09;
use super::file_controller_10;
use super::file_controller_11;
use super::file_controller_12;
use super::file_controller_13;
use super::file_controller_14;
use super::file_controller_15;

fn ensure_file_exists(path: &Path) {
    if !path.exists() {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::File::create(path).unwrap();
    }
}

#[actix_rt::test]
async fn test_file_controller_01() {
    let file_path = Path::new("src/test/resources/testfiles/file1.txt");
    ensure_file_exists(file_path);

    let app = test::init_service(App::new().service(file_controller_01::delete_file)).await;
    let req = test::TestRequest::post()
        .uri("/deleteFile1?filename=file1.txt")
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status().as_u16(), 200);
}

#[actix_rt::test]
async fn test_file_controller_02() {
    let file_path = Path::new("src/test/resources/testfiles/abc/file2.txt");
    ensure_file_exists(file_path);

    let app = test::init_service(App::new().service(file_controller_02::delete_file)).await;
    let req = test::TestRequest::post()
        .uri("/deleteFile2?path=file2.txt")
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status().as_u16(), 200);
}

#[actix_rt::test]
async fn test_file_controller_03() {
    let file_path = Path::new("src/test/resources/testfiles/file3.txt");
    ensure_file_exists(file_path);

    let app = test::init_service(App::new().service(file_controller_03::delete_file)).await;
    let req = test::TestRequest::post()
        .uri("/deleteFile3?filename=file3.txt")
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status().as_u16(), 200);
}

#[actix_rt::test]
async fn test_file_controller_04() {
    let file_path = Path::new("src/test/resources/testfiles/file4.txt");
    ensure_file_exists(file_path);

    let app = test::init_service(App::new().service(file_controller_04::delete_file)).await;
    let req = test::TestRequest::post()
        .uri("/deleteFile4?filename=file4.txt")
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status().as_u16(), 200);
}

#[actix_rt::test]
async fn test_file_controller_05() {
    let file_path = Path::new("src/test/resources/testfiles/file5.txt");
    ensure_file_exists(file_path);

    let app = test::init_service(App::new().service(file_controller_05::delete_file)).await;
    let req = test::TestRequest::post()
        .uri("/deleteFile5?filename=file5.txt")
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status().as_u16(), 200);
}

#[actix_rt::test]
async fn test_file_controller_06() {
    let file_path = Path::new("src/test/resources/testfiles/file6.abc");
    ensure_file_exists(file_path);

    let app = test::init_service(App::new().service(file_controller_06::delete_file)).await;
    let req = test::TestRequest::post()
        .uri("/deleteFile6?file=file6")
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status().as_u16(), 200);
}

#[actix_rt::test]
async fn test_file_controller_07() {
    let tmp_dir = env::temp_dir();
    let file_path = tmp_dir.join("file7.txt");
    ensure_file_exists(&file_path);

    let app = test::init_service(App::new().service(file_controller_07::delete_file)).await;
    let req = test::TestRequest::post()
        .uri("/deleteFile7?filename=file7.txt")
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status().as_u16(), 200);
}

#[actix_rt::test]
async fn test_file_controller_08() {
    let file_path = Path::new("src/test/resources/testfiles/file8.txt");
    ensure_file_exists(file_path);

    let app = test::init_service(App::new().service(file_controller_08::delete_file)).await;
    let req = test::TestRequest::post()
        .uri("/deleteFile8?filename=file8.txt")
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status().as_u16(), 200);
}

#[actix_rt::test]
async fn test_file_controller_09() {
    let file_path = Path::new("src/test/resources/testfiles/file9.a.txt");
    ensure_file_exists(file_path);

    let app = test::init_service(App::new().service(file_controller_09::delete_file)).await;
    let req = test::TestRequest::post()
        .uri("/deleteFile9?filename=file9-a.txt")
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status().as_u16(), 200);
}

#[actix_rt::test]
async fn test_file_controller_10() {
    let file_path = Path::new("src/test/resources/testfiles/file10.txt");
    ensure_file_exists(file_path);

    let app = test::init_service(App::new().service(file_controller_10::delete_file)).await;
    let req = test::TestRequest::post()
        .uri("/deleteFile10?filename=file10.txt")
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status().as_u16(), 200);
}

#[actix_rt::test]
async fn test_file_controller_11() {
    let tmp_dir = env::temp_dir();
    let pdf_dir = tmp_dir.join("pdf");
    let file_path = pdf_dir.join("file11.pdf");
    ensure_file_exists(&file_path);

    let app_path = tmp_dir.to_string_lossy().to_string();
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(app_path))
            .service(file_controller_11::delete_file),
    )
    .await;
    let req = test::TestRequest::post()
        .uri("/deleteFile11?filename=file11")
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status().as_u16(), 200);
}

#[actix_rt::test]
async fn test_file_controller_12() {
    let tmp_dir = env::temp_dir();
    let pdf_dir = tmp_dir.join("pdf");
    let file_path = pdf_dir.join("file12.pdf");
    ensure_file_exists(&file_path);

    let app_path = tmp_dir.to_string_lossy().to_string();
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(app_path))
            .service(file_controller_12::delete_file),
    )
    .await;
    let req = test::TestRequest::post()
        .uri("/deleteFile12?filename=file12")
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status().as_u16(), 200);
}

#[actix_rt::test]
async fn test_file_controller_13() {
    let tmp_dir = env::temp_dir();
    let pdf_dir = tmp_dir.join("pdf");
    let file_path = pdf_dir.join("file13.pdf");
    ensure_file_exists(&file_path);

    let app_path = tmp_dir.to_string_lossy().to_string();
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(app_path))
            .service(file_controller_13::delete_file),
    )
    .await;
    let req = test::TestRequest::post()
        .uri("/deleteFile13?filename=file13")
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status().as_u16(), 200);
}

#[actix_rt::test]
async fn test_file_controller_14() {
    let tmp_dir = env::temp_dir();
    let pdf_dir = tmp_dir.join("pdf");
    let file_path = pdf_dir.join("file14.pdf");
    ensure_file_exists(&file_path);

    let app_path = tmp_dir.to_string_lossy().to_string();
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(app_path))
            .service(file_controller_14::delete_file),
    )
    .await;
    let req = test::TestRequest::post()
        .uri("/deleteFile14?filename=file14")
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status().as_u16(), 200);
}

#[actix_rt::test]
async fn test_file_controller_15() {
    let tmp_dir = env::temp_dir();
    let file_path = tmp_dir.join("file15.txt");
    ensure_file_exists(&file_path);

    let app = test::init_service(App::new().service(file_controller_15::delete_file)).await;
    let req = test::TestRequest::post()
        .uri("/deleteFile15?filename=file15.txt")
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status().as_u16(), 200);
}
