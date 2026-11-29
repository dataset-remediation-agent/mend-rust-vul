use actix_web::{test, App};

use super::command_controller_01;
use super::command_controller_02;
use super::command_controller_03;
use super::command_controller_04;
use super::command_controller_05;
use super::command_controller_06;
use super::command_controller_07;
use super::command_controller_08;
use super::command_controller_09;
use super::command_controller_10;

#[actix_rt::test]
async fn test_command_controller_01() {
    let app =
        test::init_service(App::new().service(command_controller_01::execute)).await;
    let req = test::TestRequest::get()
        .uri("/CommandController01?action=whoami")
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status().as_u16(), 200);
}

#[actix_rt::test]
async fn test_command_controller_02() {
    let app =
        test::init_service(App::new().service(command_controller_02::execute)).await;
    let req = test::TestRequest::post()
        .uri("/CommandController02?action=whoami")
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status().as_u16(), 200);
}

#[actix_rt::test]
async fn test_command_controller_03() {
    let app =
        test::init_service(App::new().service(command_controller_03::execute)).await;
    let req = test::TestRequest::post()
        .uri("/CommandController03?action=whoami")
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status().as_u16(), 200);
}

#[actix_rt::test]
async fn test_command_controller_04() {
    let app =
        test::init_service(App::new().service(command_controller_04::execute)).await;
    let req = test::TestRequest::post()
        .uri("/CommandController04?action=whoami")
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status().as_u16(), 200);
}

#[actix_rt::test]
async fn test_command_controller_05() {
    let app =
        test::init_service(App::new().service(command_controller_05::execute)).await;
    let req = test::TestRequest::post()
        .uri("/CommandController05?command=whoami")
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status().as_u16(), 200);
}

#[actix_rt::test]
async fn test_command_controller_06() {
    let app =
        test::init_service(App::new().service(command_controller_06::execute)).await;
    let req = test::TestRequest::post()
        .uri("/CommandController06?action=whoami")
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status().as_u16(), 200);
}

#[actix_rt::test]
async fn test_command_controller_07() {
    let app =
        test::init_service(App::new().service(command_controller_07::execute)).await;
    let req = test::TestRequest::post()
        .uri("/CommandController07?command=whoami")
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status().as_u16(), 200);
}

#[actix_rt::test]
async fn test_command_controller_08() {
    let app =
        test::init_service(App::new().service(command_controller_08::execute)).await;
    let req = test::TestRequest::post()
        .uri("/CommandController08?command=whoami")
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status().as_u16(), 200);
}

#[actix_rt::test]
async fn test_command_controller_09() {
    let app =
        test::init_service(App::new().service(command_controller_09::execute)).await;
    let req = test::TestRequest::post()
        .uri("/CommandController09?command=whoami")
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status().as_u16(), 200);
}

#[actix_rt::test]
async fn test_command_controller_10() {
    let app =
        test::init_service(App::new().service(command_controller_10::execute)).await;
    let req = test::TestRequest::post()
        .uri("/CommandController10?command=whoami")
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status().as_u16(), 200);
}
