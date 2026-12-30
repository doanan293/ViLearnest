//! The file storage, against a small local server.

use std::{collections::HashMap, sync::Arc};

use backend_domain::{
    error::ErrorKind,
    storage::{ports::FileStorage, upload::UploadPlan},
};
use backend_infra::s3::{Bucket, S3Storage};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    sync::Mutex,
};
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

/// Answers every request with `status` and keeps the first line of each.
async fn serve(status: &'static str) -> (String, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let seen = Arc::new(Mutex::new(Vec::new()));
    let lines = seen.clone();
    tokio::spawn(async move {
        loop {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut buffer = [0; 4096];
            let length = stream.read(&mut buffer).await.unwrap();
            let request = String::from_utf8_lossy(&buffer[..length]).into_owned();
            lines
                .lock()
                .await
                .push(request.lines().next().unwrap_or_default().to_owned());
            let answer =
                format!("HTTP/1.1 {status}\r\ncontent-length: 0\r\nconnection: close\r\n\r\n");
            stream.write_all(answer.as_bytes()).await.unwrap();
        }
    });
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
    let (address, seen) = serve("204 No Content").await;
    storage(Some(&address))
        .delete("uploads/my photo.png")
        .await
        .unwrap();
    let requests = seen.lock().await;
    assert_eq!(requests.len(), 1);
    assert!(
        requests[0].starts_with("DELETE /media/uploads/my%20photo.png"),
        "{requests:?}"
    );
}

#[tokio::test]
async fn a_refusal_is_not_our_fault() {
    let (address, _) = serve("403 Forbidden").await;
    let error = storage(Some(&address)).delete("a").await.unwrap_err();
    assert_eq!(
        (error.kind, error.code),
        (ErrorKind::Unavailable, "STORAGE_UNAVAILABLE")
    );
}
