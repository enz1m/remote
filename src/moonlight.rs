//! Paired Sunshine/Moonlight desktop streams with a private per-profile identity.

mod gamepad;
mod http;
pub(crate) mod identity;
mod transport;

use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

pub(crate) use crate::desktop_worker::Control;
pub(crate) type MoonlightBackend = crate::desktop_worker::DesktopBackend<Transport>;
pub(crate) const PAIR_REQUEST: &str = "remote.moonlight.pair-request";
pub(crate) const RESUME: &str = "remote.moonlight.resume";
pub(crate) const GAMEPADS: &str = "remote.moonlight.gamepads";
pub(crate) const APP_ID: &str = "remote.moonlight.app-id";

fn interrupt() {
    if let Ok(instance) = moonlight_common::stream::c::MoonlightInstance::global() {
        instance.interrupt_connection();
    }
}

#[derive(Debug)]
pub(crate) struct Transport;
impl crate::desktop_worker::Transport for Transport {
    const PROTOCOL: crate::model::Protocol = crate::model::Protocol::Moonlight;
    const MAX_SESSIONS: usize = 1;
    const CONNECT_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(120);
    fn interrupt(control: &std::sync::Arc<Control>) {
        if !control.settling.load(Ordering::SeqCst) {
            interrupt();
            return;
        }
        // An unresponsive host must not hold up closing for long. Starting the native
        // connection clears an earlier interrupt, so repeat it until the launch settles.
        let control = std::sync::Arc::clone(control);
        std::thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(3);
            while control.settling.load(Ordering::SeqCst) {
                if Instant::now() >= deadline {
                    interrupt();
                }
                std::thread::sleep(Duration::from_millis(20));
            }
        });
    }
    fn run(
        profile: &crate::model::ConnectionProfile,
        password: &str,
        control: &std::sync::Arc<Control>,
        inputs: std::sync::mpsc::Receiver<Vec<crate::protocol::RemoteInput>>,
        ready: std::sync::mpsc::SyncSender<Result<(), crate::protocol::ProtocolError>>,
    ) {
        transport::run(profile, password, control, inputs, ready);
    }
}
