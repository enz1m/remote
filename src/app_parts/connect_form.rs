//! Connecting to a new computer from the form.

use super::*;
use crate::form::TypeSearch;
use crate::quick_connect::{AddressParseError, parse_address};

impl App {
    /// The form's Connect action.
    ///
    /// With the type unknown this only looks for it. The user presses Connect
    /// again once the form says what it will connect with, so a typed password
    /// never goes to a server nobody named.
    pub(crate) fn connect_form(&mut self) -> Task<Message> {
        let Some(form) = self.form.as_mut() else {
            return Task::none();
        };
        let wrong_port = form.port_error().is_some();
        let Some(new) = form.new.as_mut() else {
            return Task::none();
        };
        if wrong_port {
            new.more = true;
            return Task::none();
        }
        let save = new.save;
        let form = &*form;
        if !form.type_known() {
            return self.find_connection_type(true);
        }
        if let Err(error) = parse_address(&form.host) {
            if let Some(new) = self.form.as_mut().and_then(|form| form.new.as_mut()) {
                new.search = TypeSearch::Invalid(error);
            }
            return Task::none();
        }
        // The address can carry the user name, so look at the settled form.
        let Some(draft) = form.settled() else {
            return Task::none();
        };
        if draft.protocol == crate::Protocol::Rdp && draft.username.trim().is_empty() {
            if let Some(new) = self.form.as_mut().and_then(|form| form.new.as_mut()) {
                new.username_missing = true;
            }
            return Task::none();
        }
        if save {
            return self.save_form(true);
        }
        let mut profile = ConnectionProfile::new("", draft.protocol, "");
        if !draft.apply_to(&mut profile) {
            return Task::none();
        }
        let id = profile.id;
        profile.has_keyring_password = false;
        if !draft.password.is_empty() {
            self.session_passwords.insert(
                id,
                crate::connect_failure::PromptPassword::new(draft.password),
            );
        }
        self.temporary_profiles.insert(id);
        self.profiles.push(profile);
        self.selected_profile = Some(id);
        let close = self.dismiss_form_focus(enzui_iced_core::modal::DismissCause::DefaultAction);
        Task::batch([close, self.drive_session(id)])
    }

    /// Ask the typed computer how it can be reached, unless that is known or
    /// already being asked. `insist` reports an empty field and asks again
    /// after nothing answered.
    pub(crate) fn find_connection_type(&mut self, insist: bool) -> Task<Message> {
        let available = self.backends.choices().to_vec();
        let Some(form) = self.form.as_mut() else {
            return Task::none();
        };
        if form.port_error().is_some() {
            return Task::none();
        }
        let known = form.type_known();
        let port_field = form.port_touched.then(|| form.port_value()).flatten();
        let through_tunnel = form.has_tunnel();
        let Some(new) = form.new.as_mut() else {
            return Task::none();
        };
        if known
            || matches!(new.search, TypeSearch::Looking(_))
            || (matches!(new.search, TypeSearch::Nothing) && !insist)
        {
            return Task::none();
        }
        match parse_address(&form.host) {
            Err(AddressParseError::EmptyHost) if !insist => Task::none(),
            Err(error) => {
                new.search = TypeSearch::Invalid(error);
                Task::none()
            }
            // The computer is only reachable from the jump host.
            Ok(_) if through_tunnel => Task::none(),
            Ok(address) => {
                let (lookup, answer) =
                    crate::lookup::start(address.host, address.port.or(port_field), available);
                let id = lookup.id;
                new.search = TypeSearch::Looking(Arc::new(lookup));
                Task::perform(answer, move |found| Message::FormTypeFound(id, found))
            }
        }
    }

    pub(crate) fn settle_connection_type(&mut self, lookup: Uuid, found: Option<Protocol>) {
        let Some(form) = self.form.as_mut() else {
            return;
        };
        let Some(new) = form.new.as_mut() else {
            return;
        };
        if !matches!(&new.search, TypeSearch::Looking(running) if running.id == lookup) {
            return;
        }
        match found {
            Some(protocol) => {
                new.search = TypeSearch::Found;
                form.pick_protocol(protocol);
            }
            None => new.search = TypeSearch::Nothing,
        }
    }

    /// Fill the form from a recent connection.
    pub(crate) fn pick_recent(&mut self, key: &str) -> Task<Message> {
        let Some(recent) = crate::quick_connect::find(&self.recents, key) else {
            return Task::none();
        };
        let available = self.backends.available(recent.protocol);
        let Some(form) = self.form.as_mut() else {
            return Task::none();
        };
        form.host = recent.typed_address();
        form.username = recent.username.clone();
        form.port_touched = false;
        form.pick_protocol(recent.protocol);
        if let Some(new) = form.new.as_mut() {
            new.recents = false;
            new.picked = available;
            new.search = TypeSearch::Idle;
        }
        operate(enzui_iced_core::focus::focus_and_reveal_id(
            crate::connect_view::address_id(),
        ))
    }

    /// An emptied list has nothing left to show.
    pub(crate) fn close_empty_recents(&mut self) {
        if self.recents.is_empty()
            && let Some(new) = self.form.as_mut().and_then(|form| form.new.as_mut())
        {
            new.recents = false;
        }
    }

    /// Forget connections that were never saved, once they have ended. One
    /// that failed stays, so it can be tried again.
    pub(crate) fn drop_ended_temporaries(&mut self) {
        let edited = self.form.as_ref().and_then(|form| form.editing);
        let ended: Vec<Uuid> = self
            .temporary_profiles
            .iter()
            .copied()
            .filter(|id| {
                Some(*id) != edited && self.session_status_for(*id) == SessionStatus::Disconnected
            })
            .collect();
        for id in ended {
            self.forget_profile(id);
        }
    }

    /// Take a profile, its session and everything kept in memory for it out of
    /// the app. The store is the caller's concern.
    pub(crate) fn forget_profile(&mut self, id: Uuid) {
        self.temporary_profiles.remove(&id);
        self.profile_ops.remove(&id);
        // A deleted profile has no policy, no schedule and no recency to
        // publish; retiring them here is what makes a deadline armed before
        // the deletion inert.
        self.reconnect.cancel(id);
        self.recency_debt.retain(|debt| debt.profile_id != id);
        self.profiles.retain(|profile| profile.id != id);
        self.session_passwords.remove(&id);
        self.sessions.retain(|session| session.profile_id != id);
        // Close the channel too, or an authenticated connection would outlive any
        // surface that could end it.
        self.retire_session_surface(id);
        if self.selected_profile == Some(id) {
            self.selected_profile = self.profiles.first().map(|profile| profile.id);
        }
    }
}
