//! The file storage, against a small local server.

use std::{
    collections::HashMap,
    path::Path,
    sync::{Arc, Mutex},
};

use axum::{
    Router,
    body::Bytes,
    http::{Method, StatusCode, Uri},
};
use backend_domain::{
    error::ErrorKind,
    imports::{course::MediaFile, ports::MediaStore},
    storage::{ports::FileStorage, upload::UploadPlan},
};
use backend_infra::s3::{Bucket, S3Storage};
use tokio::net::TcpListener;
use url::Url;

fn storage(endpoint: Option<&str>) -> S3Storage {
    S3Storage::new(Bucket {
        name: "media".to_owned(),
        region: "auto".to_owned(),
        endpoint: endpoint.map(|url| Url::parse(url).unwrap()),
        access_key_id: "fake-id".to_owned(),
        secret_access_key: "fake-secret".into(),
    })
}

/// Answers every request with `status` and keeps the method and address of each.
async fn serve(status: StatusCode) -> (String, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let seen = Arc::new(Mutex::new(Vec::new()));
    let lines = seen.clone();
    let answer = async move |method: Method, uri: Uri, _: Bytes| {
        lines.lock().unwrap().push(format!("{method} {uri}"));
        status
    };
    let router = Router::new().fallback(answer);
    tokio::spawn(async move { axum::serve(listener, router).await });
    (address, seen)
}

#[tokio::test]
async fn an_upload_address_fixes_the_type_and_the_size() {
    let plan = UploadPlan {
        key: "avatars/u1/a.png".to_owned(),
        content_type: "image/png",
        size: 1234,
    };
    let url = storage(Some("https://files.example/"))
        .sign_upload(&plan)
        .await
        .unwrap();
    assert_eq!(url.host_str(), Some("media.files.example"));
    assert_eq!(url.path(), "/avatars/u1/a.png");
    let query: HashMap<_, _> = url.query_pairs().into_owned().collect();
    assert_eq!(
        query["X-Amz-SignedHeaders"],
        "content-length;content-type;host"
    );
    assert_eq!(query["X-Amz-Expires"], "3600");
    assert!(!url.as_str().contains("fake-secret") && !url.as_str().contains("checksum"));
    let aws = storage(None).sign_upload(&plan).await.unwrap();
    assert!(aws.host_str().unwrap().ends_with("amazonaws.com"));
}

#[tokio::test]
async fn deleting_names_the_file() {
    let (address, seen) = serve(StatusCode::NO_CONTENT).await;
    storage(Some(&address))
        .delete("uploads/my photo.png")
        .await
        .unwrap();
    let requests = seen.lock().unwrap();
    assert_eq!(requests.len(), 1);
    assert!(
        requests[0].starts_with("DELETE /media/uploads/my%20photo.png"),
        "{requests:?}"
    );
}

#[tokio::test]
async fn a_missing_file_is_not_a_failure() {
    for (status, expected) in [
        (StatusCode::OK, Ok(true)),
        (StatusCode::NOT_FOUND, Ok(false)),
        (StatusCode::BAD_REQUEST, Err("STORAGE_UNAVAILABLE")),
    ] {
        let (address, seen) = serve(status).await;
        let found = storage(Some(&address)).exists("courses/a.png").await;
        assert_eq!(found.map_err(|error| error.code), expected);
        assert!(seen.lock().unwrap()[0].starts_with("HEAD /media/courses/a.png"));
    }
}

#[tokio::test]
async fn a_refusal_is_not_our_fault() {
    let (address, _) = serve(StatusCode::FORBIDDEN).await;
    let error = storage(Some(&address)).delete("a").await.unwrap_err();
    assert_eq!(
        (error.kind, error.code),
        (ErrorKind::Unavailable, "STORAGE_UNAVAILABLE")
    );
}

#[tokio::test]
async fn a_file_is_uploaded_unless_it_is_there() {
    let videos = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/all/fixtures/prepared/ai-fast");
    let file = |name: &str| MediaFile {
        path: videos.join(name),
        key: "courses/a/1 b.mp4".to_owned(),
        content_type: "video/mp4",
    };
    let (address, seen) = serve(StatusCode::OK).await;
    let storage = storage(Some(&address));
    // The server says that it has an empty file, which this one is not.
    storage.upload(&file("videos/001-intro.mp4")).await.unwrap();
    storage.upload(&file("videos/empty.mp4")).await.unwrap();
    let error = storage.upload(&file("missing.mp4")).await.unwrap_err();
    assert_eq!(error.code, "INVALID_COURSE");
    let requests = seen.lock().unwrap();
    let methods: Vec<_> = requests
        .iter()
        .map(|line| line.split(' ').next().unwrap())
        .collect();
    assert_eq!(methods, ["HEAD", "PUT", "HEAD"], "{requests:?}");
    assert!(requests[1].starts_with("PUT /media/courses/a/1%20b.mp4"));
}
