use super::*;
use std::io::Read;
use std::net::TcpListener;
use std::time::Instant;

#[test]
fn cancelled_dials_close_the_socket_and_reject_stale_and_view_only_input() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let mut profile = ConnectionProfile::new("RDP fixture", Protocol::Rdp, "127.0.0.1");
    profile.username = "qa".into();
    profile.view_only = true;
    profile.port = listener.local_addr().unwrap().port();
    let (accepted_tx, accepted_rx) = mpsc::channel();
    let server = std::thread::spawn(move || {
        let (mut socket, _) = listener.accept().unwrap();
        socket
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        let mut header = [0; 4];
        socket.read_exact(&mut header).unwrap();
        assert_eq!(&header[..2], &[3, 0]);
        let length = usize::from(u16::from_be_bytes([header[2], header[3]]));
        let mut request = vec![0; length - 4];
        socket.read_exact(&mut request).unwrap();
        accepted_tx.send(()).unwrap();
        match socket.read(&mut [0]) {
            Ok(0) => {}
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::ConnectionReset | std::io::ErrorKind::ConnectionAborted
                ) => {}
            other => panic!("cancelled RDP socket remained open: {other:?}"),
        }
    });
    let backend = Arc::new(RdpBackend::default());
    let dial_backend = Arc::clone(&backend);
    let dial_profile = profile.clone();
    let (done_tx, done_rx) = mpsc::channel();
    let dial = std::thread::spawn(move || {
        done_tx
            .send(dial_backend.connect(&dial_profile, None).is_err())
            .unwrap();
    });
    accepted_rx.recv_timeout(Duration::from_secs(3)).unwrap();
    assert!(
        backend
            .send_input_for(profile.id, RemoteInput::KeyDown(0x61))
            .is_err()
    );
    assert!(
        backend
            .send_input_for(Uuid::nil(), RemoteInput::KeyDown(0x61))
            .is_err()
    );
    backend.stop();
    backend.resume();
    assert!(done_rx.recv_timeout(Duration::from_secs(3)).unwrap());
    dial.join().unwrap();
    server.join().unwrap();
    let deadline = Instant::now() + Duration::from_secs(3);
    while !backend.closing().is_empty() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(backend.closing().is_empty());
    assert!(!lock(&backend.state).stopped);
}
