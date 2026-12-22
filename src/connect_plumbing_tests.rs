use super::*;
use std::sync::{Arc, Mutex};

use crate::protocol::{ProtocolError, RemoteInput, RemoteProtocol};
use crate::state_machine::SessionEvent;
use enzui_services::credential_store::CredentialStore;

/// A backend that records the password the reducer fetched and passed in.
#[derive(Debug)]
struct RecordingBackend {
    recorded_password: Mutex<Option<String>>,
}

impl RecordingBackend {
    fn new() -> Self {
        Self {
            recorded_password: Mutex::new(None),
        }
    }
}

impl RemoteProtocol for RecordingBackend {
    fn protocol(&self) -> Protocol {
        Protocol::Vnc
    }

    fn connect(
        &self,
        _profile: &ConnectionProfile,
        password: Option<&str>,
    ) -> Result<(Vec<SessionEvent>, Option<crate::protocol::SessionStream>), ProtocolError> {
        *self.recorded_password.lock().unwrap() = password.map(str::to_owned);
        Ok((
            vec![SessionEvent::Fail("recording-only backend".into())],
            None,
        ))
    }

    fn send_input(&self, _input: RemoteInput) -> Result<(), ProtocolError> {
        Err(ProtocolError::NotSupported(self.protocol()))
    }

    fn resize_for(&self, _profile_id: uuid::Uuid, _size: (u32, u32)) -> Result<(), ProtocolError> {
        Err(ProtocolError::NotSupported(self.protocol()))
    }
}

#[test]
fn the_connect_path_does_not_block_on_the_credential_fetch() {
    use enzui_services::credential_store::{Gate, MemoryCredentialStore};
    let recording = Arc::new(RecordingBackend::new());
    let (mut app, _) = App::boot_with_db(Some(":memory:"));

    let gate = Gate::new_closed();
    app.credentials =
        Arc::new(MemoryCredentialStore::with_gate(Arc::clone(&gate))) as Arc<dyn CredentialStore>;

    let profile = app
        .profiles
        .iter_mut()
        .find(|p| p.protocol == Protocol::Vnc)
        .expect("a VNC profile");
    profile.has_keyring_password = true;
    let pid = profile.id;
    app.backends
        .register(Arc::clone(&recording) as Arc<dyn RemoteProtocol>);

    let _task = app.update(Message::SessionAction(pid));

    assert_eq!(
        app.session_status_for(pid),
        SessionStatus::Connecting,
        "the reducer must apply Connect immediately and return, leaving a \
         visible pending state"
    );
    assert!(
        recording.recorded_password.lock().unwrap().is_none(),
        "the backend must NOT run until the credential fetch resolves"
    );
    assert!(
        app.pending_connects.contains_key(&pid),
        "a pending connect must register its cancel handle so the user can \
         abort a slow unlock prompt"
    );
}

#[test]
fn retry_after_editing_a_failed_certificate_pin_reaches_connected() {
    use crate::rfb::policy::FINGERPRINT_KEY;

    let (mut app, _) = App::boot_with_db(Some(":memory:"));
    app.backends.register(Arc::new(RecordingBackend::new()));
    let mut profile = ConnectionProfile::new("Pinned VNC", Protocol::Vnc, "127.0.0.1");
    profile
        .extra
        .insert(FINGERPRINT_KEY.to_owned(), "00".repeat(32));
    let pid = profile.id;
    app.profiles.push(profile);

    let stream = Arc::new(Mutex::new(None));
    let _ = app.update(Message::SessionAction(pid));
    let refused = app.dispatched_connects[&pid].generation;
    let _ = app.update(Message::ConnectResult(
        pid,
        refused,
        Err(ProtocolError::Refused(
            "Certificate fingerprint mismatch".into(),
        )),
        Arc::clone(&stream),
    ));
    assert_eq!(app.session_status_for(pid), SessionStatus::Error);

    let _ = app.update(Message::FormOpenEdit(pid));
    let corrected_pin = "12".repeat(32);
    let _ = app.update(Message::FormVncFingerprintChanged(corrected_pin.clone()));
    let _ = app.update(Message::FormSave);
    let _ = app.update(Message::SessionAction(pid));
    assert_eq!(app.session_status_for(pid), SessionStatus::Connecting);
    let session = app.sessions.iter().find(|s| s.profile_id == pid).unwrap();
    assert_eq!(
        session.profile_snapshot.extra[FINGERPRINT_KEY],
        corrected_pin
    );

    let retry = app.dispatched_connects[&pid].generation;
    let _ = app.update(Message::ConnectResult(
        pid,
        retry,
        Ok(vec![SessionEvent::Ready]),
        stream,
    ));
    assert_eq!(app.session_status_for(pid), SessionStatus::Connected);
}

#[test]
fn a_connection_that_is_not_kept_reaches_no_store_and_ends_with_its_session() {
    let (mut app, _) = App::boot_with_db(Some(":memory:"));
    app.backends.register(Arc::new(RecordingBackend::new()));
    let library = app.profiles.len();
    let stored = app.db.count().unwrap();

    let _ = app.update(Message::FormOpenAdd);
    let _ = app.update(Message::FormHostChanged("alice@127.0.0.1:1".into()));
    let _ = app.update(Message::FormPasswordChanged("typed".into()));
    let _ = app.update(Message::FormKeepChanged(false));
    let _ = app.update(Message::FormConnect);
    assert!(
        app.form.is_some() && app.dispatched_connects.is_empty(),
        "nothing is dialled while the connection type is unknown"
    );

    let _ = app.update(Message::FormProtocolPicked(Protocol::Vnc));
    let _ = app.update(Message::FormConnect);
    let profile = app.profiles.last().unwrap().clone();
    assert_eq!(
        (
            profile.host.as_str(),
            profile.port,
            profile.username.as_str()
        ),
        ("127.0.0.1", 1, "alice")
    );
    assert_eq!(app.session_passwords[&profile.id].as_str(), "typed");
    assert_eq!(app.db.count().unwrap(), stored);

    let _ = app.update(Message::SessionAction(profile.id));
    assert_eq!(app.profiles.len(), library);
    assert!(app.session_passwords.is_empty() && app.temporary_profiles.is_empty());
}

#[test]
fn connecting_without_a_needed_user_name_asks_for_it_whether_or_not_it_is_saved() {
    for keep in [true, false] {
        let (mut app, _) = App::boot_with_db(Some(":memory:"));
        app.backends.register(Arc::new(RecordingBackend::new()));
        let asks = |app: &App| {
            let form = app.form.as_ref().expect("the window stays open");
            form.new.as_ref().unwrap().username_missing
        };
        let _ = app.update(Message::FormOpenAdd);
        let _ = app.update(Message::FormHostChanged("127.0.0.1:1".into()));
        let _ = app.update(Message::FormProtocolPicked(Protocol::Rdp));
        let _ = app.update(Message::FormKeepChanged(keep));
        assert!(!asks(&app));
        let _ = app.update(Message::FormConnect);
        assert!(asks(&app) && app.dispatched_connects.is_empty());

        let _ = app.update(Message::FormUsernameChanged("a".into()));
        let _ = app.update(Message::FormUsernameChanged(String::new()));
        assert!(
            !asks(&app),
            "editing the field is not an attempt to connect"
        );
    }
}

type Dialled = (
    Option<String>,
    Result<(Vec<SessionEvent>, Option<crate::protocol::SessionStream>), ProtocolError>,
);

/// Runs the real VNC backend on the reducer's dial worker and hands its answer
/// to the test, which replays it as the `ConnectResult` the task would deliver.
#[derive(Debug)]
struct HandOffBackend {
    inner: Arc<dyn RemoteProtocol>,
    answers: Mutex<std::sync::mpsc::Sender<Dialled>>,
}

impl HandOffBackend {
    fn wrap(inner: Arc<dyn RemoteProtocol>) -> (Arc<Self>, std::sync::mpsc::Receiver<Dialled>) {
        let (tx, rx) = std::sync::mpsc::channel();
        let backend = Arc::new(Self {
            inner,
            answers: Mutex::new(tx),
        });
        (backend, rx)
    }
}

impl RemoteProtocol for HandOffBackend {
    fn protocol(&self) -> Protocol {
        self.inner.protocol()
    }

    fn connect(
        &self,
        profile: &ConnectionProfile,
        password: Option<&str>,
    ) -> Result<(Vec<SessionEvent>, Option<crate::protocol::SessionStream>), ProtocolError> {
        let answer = self.inner.connect(profile, password);
        let _ = self
            .answers
            .lock()
            .unwrap()
            .send((password.map(str::to_owned), answer));
        Err(ProtocolError::Refused("handed to the test".into()))
    }

    fn send_input(&self, input: RemoteInput) -> Result<(), ProtocolError> {
        self.inner.send_input(input)
    }

    fn resize_for(&self, profile_id: uuid::Uuid, size: (u32, u32)) -> Result<(), ProtocolError> {
        self.inner.resize_for(profile_id, size)
    }
}

fn replay(
    app: &mut App,
    pid: uuid::Uuid,
    answers: &std::sync::mpsc::Receiver<Dialled>,
    task: iced::Task<Message>,
) -> Option<String> {
    drive_dial(task);
    let generation = app.dispatched_connects[&pid].generation;
    let (password, answer) = answers
        .recv_timeout(std::time::Duration::from_secs(20))
        .expect("the dial ran");
    let (result, stream) = match answer {
        Ok((events, stream)) => (Ok(events), stream),
        Err(error) => (Err(error), None),
    };
    let _ = app.update(Message::ConnectResult(
        pid,
        generation,
        result,
        Arc::new(Mutex::new(stream)),
    ));
    password
}

fn drive_dial(task: iced::Task<Message>) {
    use iced::futures::StreamExt;
    let stream = iced_test::runtime::task::into_stream(task).expect("a dial task");
    iced_test::futures::futures::executor::block_on(stream.for_each(|_| async {}));
}

const BROKEN_KEYRING: &str = "secret-service error: org.freedesktop.DBus.Error.UnknownObject";

fn session(app: &App, pid: uuid::Uuid) -> &Session {
    app.sessions.iter().find(|s| s.profile_id == pid).unwrap()
}

#[test]
fn a_passwordless_vnc_connection_reaches_the_desktop_without_the_keyring() {
    use crate::rfb::server_fixture::{ScriptedServer, handshake_steps};
    use enzui_services::credential_store::FailingCredentialStore;

    let (mut app, _) = App::boot_with_db(Some(":memory:"));
    app.credentials = Arc::new(FailingCredentialStore::new(BROKEN_KEYRING));
    let (backend, answers) = HandOffBackend::wrap(
        crate::protocol::BackendRegistry::production()
            .get(Protocol::Vnc)
            .expect("VNC backend"),
    );
    app.backends.register(backend);
    let server = ScriptedServer::start(handshake_steps(64, 48));
    let pid = server.profile().id;
    app.profiles.push(server.profile());

    let task = app.update(Message::SessionAction(pid));
    assert!(!app.pending_connects.contains_key(&pid));
    assert_eq!(replay(&mut app, pid, &answers, task), None);
    assert_eq!(app.session_status_for(pid), SessionStatus::Connected);
    let _ = app.update(Message::SessionAction(pid));
}

#[test]
fn a_host_that_asks_for_a_password_gets_a_one_time_prompt() {
    use crate::connect_failure::ConnectFailure;
    use crate::rfb::server_fixture::{ScriptedServer, Step};
    use crate::rfb::wire::SecurityType;

    let (mut app, _) = App::boot_with_db(Some(":memory:"));
    let (backend, answers) = HandOffBackend::wrap(
        crate::protocol::BackendRegistry::production()
            .get(Protocol::Vnc)
            .expect("VNC backend"),
    );
    app.backends.register(backend);
    let server = ScriptedServer::start(vec![
        Step::Version,
        Step::ExpectVersion,
        Step::Security(vec![SecurityType::VncAuth.number()]),
    ]);
    let pid = server.profile().id;
    app.profiles.push(server.profile());

    let task = app.update(Message::SessionAction(pid));
    let first = app.dispatched_connects[&pid].generation;
    assert_eq!(replay(&mut app, pid, &answers, task), None);
    assert_eq!(app.session_status_for(pid), SessionStatus::Error);
    assert_eq!(
        session(&app, pid).failure,
        Some(ConnectFailure::PasswordNeeded)
    );
    drop(server);

    let _ = app.update(Message::SessionPasswordSubmit(pid));
    assert_eq!(app.session_status_for(pid), SessionStatus::Error);
    let _ = app.update(Message::SessionPasswordChanged(pid, "typed".into()));
    let task = app.update(Message::SessionPasswordSubmit(pid));
    assert_eq!(app.session_status_for(pid), SessionStatus::Connecting);
    assert!(session(&app, pid).password_entry.is_empty());
    assert!(!app.pending_connects.contains_key(&pid));
    assert!(app.dispatched_connects[&pid].generation > first);
    assert_eq!(app.session_passwords[&pid].as_str(), "typed");
    assert_eq!(
        replay(&mut app, pid, &answers, task).as_deref(),
        Some("typed")
    );
    assert!(app.session_passwords.contains_key(&pid));

    let _ = app.update(Message::SessionPasswordChanged(pid, "typed".into()));
    let task = app.update(Message::SessionPasswordSubmit(pid));
    let generation = app.dispatched_connects[&pid].generation;
    drive_dial(task);
    let _ = answers
        .recv_timeout(std::time::Duration::from_secs(1))
        .expect("the retry ran");
    let _ = app.update(Message::ConnectResult(
        pid,
        generation,
        Err(ProtocolError::Auth("authentication failure".into())),
        Arc::new(Mutex::new(None)),
    ));
    assert_eq!(
        session(&app, pid).failure,
        Some(ConnectFailure::PasswordRejected)
    );
    assert!(!app.session_passwords.contains_key(&pid));
}

#[test]
fn an_unreadable_saved_password_explains_itself_and_offers_a_prompt() {
    use crate::connect_failure::ConnectFailure;
    use enzui_services::credential_store::FailingCredentialStore;

    let (mut app, _) = App::boot_with_db(Some(":memory:"));
    app.credentials = Arc::new(FailingCredentialStore::new(BROKEN_KEYRING));
    let recording = Arc::new(RecordingBackend::new());
    app.backends
        .register(Arc::clone(&recording) as Arc<dyn RemoteProtocol>);
    let mut profile = ConnectionProfile::new("Saved VNC", Protocol::Vnc, "127.0.0.1");
    profile.has_keyring_password = true;
    let pid = profile.id;
    app.profiles.push(profile);

    let _ = app.update(Message::SessionAction(pid));
    let generation = app.pending_connects[&pid].0;
    let _ = app.update(Message::PasswordFetched(
        pid,
        generation,
        CredResult::Failed(BROKEN_KEYRING.into()),
    ));
    assert_eq!(app.session_status_for(pid), SessionStatus::Error);
    let failure = session(&app, pid).failure.expect("classified failure");
    assert_eq!(failure, ConnectFailure::KeyringUnavailable);
    assert!(failure.offers_password());
    for prose in [failure.title(), failure.body("127.0.0.1")] {
        assert!(!prose.contains("org.freedesktop"), "{prose}");
        assert!(!prose.contains("secret-service"), "{prose}");
    }
    assert!(session(&app, pid).last_message.contains("UnknownObject"));

    let _ = app.update(Message::SessionPasswordChanged(pid, "typed".into()));
    let _ = app.update(Message::SessionPasswordSubmit(pid));
    assert!(
        !app.pending_connects.contains_key(&pid),
        "a typed password bypasses the keyring"
    );
    assert!(app.dispatched_connects.contains_key(&pid));
}
