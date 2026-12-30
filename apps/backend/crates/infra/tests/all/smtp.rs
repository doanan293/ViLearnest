//! Mail to a small local mail server.

use backend_domain::{
    accounts::{
        code::{CodePurpose, EmailMessage},
        email::Email,
        ports::EmailSender,
    },
    error::ErrorKind,
};
use backend_infra::email::smtp_sender::{SmtpSender, SmtpTransport};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::TcpListener,
    task::JoinHandle,
};

fn sender(port: u16) -> SmtpSender {
    let transport = SmtpTransport::builder_dangerous("127.0.0.1")
        .port(port)
        .build();
    SmtpSender::new(transport, "ViLearnest <hello@vilearnest.test>").unwrap()
}

fn message() -> EmailMessage {
    EmailMessage::with_code(CodePurpose::ResetPassword, &"123456".into())
}

/// Accepts one mail and returns everything the client said.
fn mail_server(listener: TcpListener) -> JoinHandle<String> {
    tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.unwrap();
        let (reader, mut writer) = stream.split();
        let mut lines = BufReader::new(reader).lines();
        let mut heard = String::new();
        let mut is_body = false;
        writer.write_all(b"220 ready\r\n").await.unwrap();
        while let Some(line) = lines.next_line().await.unwrap() {
            heard += &line;
            heard.push('\n');
            let answer: &[u8] = match (is_body, line.as_str()) {
                (true, ".") => b"250 taken\r\n",
                (true, _) => continue,
                (false, "DATA") => b"354 go on\r\n",
                (false, _) => b"250 ok\r\n",
            };
            is_body = line == "DATA";
            writer.write_all(answer).await.unwrap();
            if line == "." {
                break;
            }
        }
        heard
    })
}

#[tokio::test]
async fn a_code_arrives_as_text_and_html() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = mail_server(listener);
    sender(port)
        .send(&Email::parse("an@vilearnest.test").unwrap(), &message())
        .await
        .unwrap();
    let mail = server.await.unwrap();
    for part in [
        "RCPT TO:<an@vilearnest.test>",
        "From: ViLearnest <hello@vilearnest.test>",
        "Subject: Reset your password - ViLearnest",
        "Your verification code is: 123456",
        "text/html",
    ] {
        assert!(mail.contains(part), "{part} is missing in {mail}");
    }
}

#[tokio::test]
async fn a_dead_mail_server_is_reported() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    drop(listener);
    let to = Email::parse("an@vilearnest.test").unwrap();
    let error = sender(port).send(&to, &message()).await.unwrap_err();
    assert_eq!(
        (error.kind, error.code),
        (ErrorKind::Unavailable, "EMAIL_NOT_SENT")
    );
    let example = Email::parse("an@example.com").unwrap();
    assert!(
        sender(port).send(&example, &message()).await.is_ok(),
        "example.com gets no mail"
    );
}
