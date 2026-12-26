//! Owned focus for the connection form.

use enzui_iced_core::modal::DismissCause;
use enzui_iced_widgets::modal_host::{ModalFocusLifecycle, ModalHostEvent};
use iced::Task;

use crate::{App, Message, form_restore_id};

impl App {
    /// Reconcile the form with its focus owner after every turn.
    ///
    /// A model that appeared captures its exact invoker (the per-row Edit
    /// button, the New connection button) and runs
    /// initial focus; a model that vanished retires its owner without
    /// restoring anything, because no user input dismissed it.
    pub(crate) fn sync_standard_modal_focus(&mut self) -> Task<Message> {
        let mut tasks = Vec::new();
        if self.form.is_some() && self.form_focus.is_none() {
            let invoker = form_restore_id(self.form.as_ref());
            let (lifecycle, op) =
                ModalFocusLifecycle::open::<Message>(crate::form_view::FORM_SCOPE_KEY, invoker);
            self.form_focus = Some(lifecycle);
            tasks.push(iced::advanced::widget::operate(op));
        } else if self.form.is_none()
            && let Some(lifecycle) = self.form_focus.take()
        {
            tasks.push(lifecycle.close_for_host::<Message>().into_task());
        }
        Task::batch(tasks)
    }

    /// A logical form dismissal (Cancel, a committed Save): restore the exact
    /// invoker this showing captured and drop the owner in lockstep.
    pub(crate) fn dismiss_form_focus(&mut self, cause: DismissCause) -> Task<Message> {
        self.form = None;
        self.form_focus.take().map_or_else(Task::none, |lifecycle| {
            lifecycle
                .reduce::<Message>(ModalHostEvent::Dismissed(cause))
                .into_task()
        })
    }

    /// Reduce a connection-form host event through its owner.
    pub(crate) fn reduce_form_host(&mut self, event: ModalHostEvent) -> Task<Message> {
        let Some(lifecycle) = self.form_focus.as_ref() else {
            return Task::none();
        };
        let outcome = lifecycle.reduce::<Message>(event);
        if outcome.dismissed().is_some() {
            self.form = None;
            self.form_focus = None;
        }
        outcome.into_task()
    }

    /// A host-driven form close (the edited profile was deleted underneath it):
    /// the modal is gone but focus stays exactly where it is.
    pub(crate) fn close_form_for_host(&mut self) -> Task<Message> {
        self.form = None;
        self.form_focus.take().map_or_else(Task::none, |lifecycle| {
            lifecycle.close_for_host::<Message>().into_task()
        })
    }
}
