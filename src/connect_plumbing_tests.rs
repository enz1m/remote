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

#[test]
fn a_wrong_port_is_shown_and_nothing_is_dialled() {
    for picked in [true, false] {
        let (mut app, _) = App::boot_with_db(Some(":memory:"));
        app.backends.register(Arc::new(RecordingBackend::new()));
        let _ = app.update(Message::FormOpenAdd);
        let _ = app.update(Message::FormHostChanged("127.0.0.1".into()));
        if picked {
            let _ = app.update(Message::FormProtocolPicked(Protocol::Vnc));
        }
        for (port, wrong) in [
            ("notaport", true),
            ("70000", true),
            ("0", true),
            ("1", false),
        ] {
            let _ = app.update(Message::FormPortChanged(port.into()));
            let form = app.form.as_ref().unwrap();
            assert_eq!(form.port_error().is_some(), wrong, "{port}");
            if wrong {
                let _ = app.update(Message::FormConnect);
                let new = app.form.as_ref().unwrap().new.as_ref().unwrap();
                assert!(new.more && matches!(new.search, crate::form::TypeSearch::Idle));
                assert!(app.dispatched_connects.is_empty());
            }
        }
    }
}
