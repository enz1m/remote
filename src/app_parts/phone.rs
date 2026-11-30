//! Phone-only message handling: the system Back.

use super::*;

impl App {
    // Phone Back: the top thing closes first (file chooser, menus, a dialog or form, the
    // sidebar drawer); with nothing open nothing redraws and the compositor leaves the app
    pub(super) fn phone_back(&mut self) -> Task<Message> {
        use enzui_iced_widgets::modal_host::ModalHostEvent;
        let escape = enzui_iced_core::modal::DismissCause::Escape;
        if self.transfer_picker.fallback_is_open() {
            self.transfer_picker.cancel();
        } else if self.context_menu.menu.is_open() {
            self.context_menu.close();
        } else if self.pending_delete_profile.is_some() {
            // the delete-profile confirmation is cancelled, as its Cancel / Escape
            return self.update(Message::DeleteProfileConfirmEvent(
                enzui_iced_widgets::confirm_dialog::ConfirmDialogEvent::Resolved(escape),
            ));
        } else if self.titlebar_overflow_open {
            self.titlebar_overflow_open = false;
        } else if self.import_menu_open {
            return self.reduce1_toggle_import_menu_5();
        } else if let Some(key) = self.dialogs.topmost().cloned() {
            return self.dialogs.dismiss(&key, escape).1;
        } else if self.form.is_some() {
            return self.update(Message::FormModalEvent(ModalHostEvent::Dismissed(escape)));
        } else if self.quick_connect_open {
            return self.update(Message::QuickConnectModalEvent(
                ModalHostEvent::Dismissed(escape),
            ));
        } else if self.native_fullscreen
            && let Some(pid) = self.selected_profile
        {
            // a fullscreen session leaves fullscreen first
            return self.update(Message::ToggleSessionFullscreen(pid));
        } else {
            self.nav.dismiss_overlay();
        }
        Task::none()
    }
}
