//! The window for connecting to a new computer.
//!
//! It asks for what every connection needs: an address, a user name and a
//! password. The connection type is found from the address, and everything
//! else waits under "More options". The status line below the address keeps its
//! height in every state, so the fields under it never move.

use enzui_iced_core::identity::OwnerId;
use enzui_iced_theme::SpaceToken;
use enzui_iced_widgets::button::{ButtonKind, ButtonSize, enz_button};
use enzui_iced_widgets::combo_box::enz_combo_box;
use enzui_iced_widgets::enz_text::{TextSize, TextTone, enz_text};
use enzui_iced_widgets::icon::{IconTone, enz_icon};
use enzui_iced_widgets::list_row_surface::enz_list_row_surface;
use enzui_iced_widgets::popover::enz_popover;
use enzui_iced_widgets::preferences_group::enz_preferences_group;
use enzui_iced_widgets::preferences_row::enz_preferences_row;
use enzui_iced_widgets::secure_field::enz_secure_field;
use enzui_iced_widgets::spinner::enz_spinner;
use enzui_iced_widgets::stack::{CrossAlign, enz_hstack, enz_vstack};
use enzui_iced_widgets::text_field::{TextFieldSize, enz_text_field_owned};
use enzui_iced_widgets::toolbar_icon::enz_toolbar_icon;
use enzui_iced_widgets::toolbar_row::enz_toolbar_row;
use iced::advanced::widget::Id;
use iced::{Alignment, Element, Length};

use crate::form::{ConnectionForm, NewConnection, TypeSearch};
use crate::form_view::{
    cancel_button_id, compact_row, dialog_width, name_row, optional_sections, port_hint_for,
    protocol_rows, save_button_id, surface_padding,
};
use crate::l10n::{text, with};
use crate::model::Protocol;
use crate::quick_connect::RecentConnection;
use crate::{App, Message};

pub(crate) fn address_id() -> Id {
    Id::from("remote-app-connect-address")
}

/// Widget id of the Connect action.
pub(crate) fn connect_button_id() -> Id {
    Id::from("remote-app-form-connect")
}

pub(crate) fn recents_button_id() -> Id {
    Id::from("remote-app-connect-recents")
}

/// Scope of the list of recent connections.
pub(crate) fn recents_id() -> Id {
    Id::from("remote-app-connect-recent-list")
}

/// Widget id of `action` on the recent identified by `key`.
///
/// Keyed by [`RecentConnection::key`], not row position, because every
/// connect re-sorts the list.
fn recent_action_id(key: &str, action: &str) -> Id {
    OwnerId::of_kind("remote-app-recent", key).id(action)
}

pub(crate) fn body<'a>(
    app: &'a App,
    form: &'a ConnectionForm,
    new: &'a NewConnection,
) -> Element<'a, Message> {
    let enz = &app.enz_theme;
    let known = form.type_known();
    let address = enz_vstack(vec![address(app, form, new), status(app, form, new)])
        .gap(SpaceToken::Xs)
        .cross(CrossAlign::Stretch)
        .spacing_scale(enz.spacing)
        .into_element();
    let mut parts = vec![
        address,
        username(form, known),
        password(form, known),
        options(app, form, new, known),
    ];
    if new.more {
        let mut rows = vec![name_row(form), port_row(form, known)];
        if known {
            rows.extend(protocol_rows(form));
        }
        parts.push(
            enz_preferences_group(
                enz_vstack(rows)
                    .gap(SpaceToken::Xs)
                    .cross(CrossAlign::Stretch)
                    .spacing_scale(enz.spacing)
                    .into_element(),
            )
            .id("remote-app-connect-details")
            .spacing_scale(enz.spacing)
            .into_element(),
        );
        parts.extend(optional_sections(app, form));
    }
    enz_vstack(parts)
        .gap(SpaceToken::Md)
        .cross(CrossAlign::Stretch)
        .spacing_scale(enz.spacing)
        .into_element()
}

fn address<'a>(
    app: &'a App,
    form: &'a ConnectionForm,
    new: &'a NewConnection,
) -> Element<'a, Message> {
    let field = enz_text_field_owned(
        text("remote-address"),
        text("remote-address-placeholder"),
        form.host.as_str(),
        Message::FormHostChanged,
    )
    .size(TextFieldSize::Md)
    .on_submit(Message::FormConnect)
    .on_blur(Message::FormAddressLeft)
    .id(address_id())
    .into_element();
    if app.recents.is_empty() {
        return field;
    }
    let open = enz_toolbar_icon("history", Message::FormRecentsOpen(!new.recents))
        .tooltip(text("remote-recent-header"))
        .aria_label(text("remote-recent-header"))
        .id(recents_button_id())
        .into_element();
    let row = enz_hstack(vec![
        iced::widget::container(field).width(Length::Fill).into(),
        iced::widget::container(open)
            .height(TextFieldSize::Md.tokens().height)
            .align_y(Alignment::Center)
            .into(),
    ])
    .gap(SpaceToken::Xs)
    .cross(CrossAlign::End)
    .hug_content(false)
    .spacing_scale(app.enz_theme.spacing)
    .into_element();
    let width = dialog_width(app.window_width) - 2.0 * surface_padding(&app.enz_theme);
    enz_popover(row, new.recents.then(|| recents(app)), || {
        Message::FormRecentsOpen(false)
    })
    .width(width)
    .padding(app.enz_theme.spacing.xs())
    .label(text("remote-recent-header"))
    .scope(recents_id())
    .into_element()
}

/// What the app knows about the typed address, in one line.
fn status<'a>(app: &'a App, form: &ConnectionForm, new: &NewConnection) -> Element<'a, Message> {
    let size = app.enz_theme.sizing.icon_xs;
    let mark = |name: &str, tone| {
        enz_icon(name)
            .size(size)
            .tint_theme_tone(tone)
            .into_element()
    };
    let label = protocol_label(form.protocol);
    let blank = form.host.trim().is_empty();
    let (icon, tone, line) = match &new.search {
        TypeSearch::Looking(_) => (
            Some(enz_spinner().size(size).into_element()),
            TextTone::Muted,
            text("remote-type-looking"),
        ),
        TypeSearch::Found => (
            Some(mark("circle-check", IconTone::Success)),
            TextTone::Muted,
            with("remote-type-found", "type", label),
        ),
        TypeSearch::Nothing if !new.picked => (
            Some(mark("status.warning", IconTone::Warning)),
            TextTone::Default,
            text("remote-type-nothing"),
        ),
        TypeSearch::Invalid(error) => (
            Some(mark("status.error", IconTone::Danger)),
            TextTone::Danger,
            error.inline_error(),
        ),
        _ if new.picked && !blank => (
            None,
            TextTone::Muted,
            with(
                "remote-type-port",
                "port",
                form.address_port()
                    .or(form.port_value())
                    .unwrap_or_else(|| form.protocol.default_port())
                    .to_string(),
            ),
        ),
        _ if form.has_tunnel() => (None, TextTone::Muted, text("remote-type-tunnel")),
        _ => (
            None,
            TextTone::Muted,
            with(
                "remote-type-hint",
                "types",
                app.backends
                    .choices()
                    .iter()
                    .map(|protocol| protocol.label())
                    .collect::<Vec<_>>()
                    .join(", "),
            ),
        ),
    };
    let mut parts = Vec::from_iter(icon);
    parts.push(
        enz_text(line)
            .size(TextSize::Footnote)
            .tone(tone)
            .wrap(true)
            .full_width()
            .into_element(),
    );
    iced::widget::container(
        enz_hstack(parts)
            .gap(SpaceToken::Xs)
            .cross(CrossAlign::Center)
            .hug_content(false)
            .spacing_scale(app.enz_theme.spacing)
            .into_element(),
    )
    .into()
}

fn username(form: &ConnectionForm, known: bool) -> Element<'_, Message> {
    // Types without user names keep the field in place, so the window does not
    // jump when the computer answers.
    let unused = known && matches!(form.protocol, Protocol::Spice | Protocol::Moonlight);
    let missing = known
        && form.protocol == Protocol::Rdp
        && form.new.as_ref().is_some_and(|new| new.username_missing);
    let label = text(match form.protocol {
        Protocol::RustDesk if known => "remote-rustdesk-peer-id",
        _ => "remote-username",
    });
    let hint = if unused {
        text("remote-not-needed")
    } else if known && form.protocol == Protocol::Rdp {
        "DOMAIN\\user".to_owned()
    } else {
        text("remote-optional")
    };
    enz_text_field_owned(
        label,
        hint,
        if unused { "" } else { form.username.as_str() },
        Message::FormUsernameChanged,
    )
    .size(TextFieldSize::Md)
    .enabled(!unused)
    .error(if missing {
        text("remote-username-needed")
    } else {
        String::new()
    })
    .on_submit(Message::FormConnect)
    .id_prefix("remote-app-connect-username")
    .into_element()
}

fn password(form: &ConnectionForm, known: bool) -> Element<'_, Message> {
    let pin = known && form.protocol == Protocol::Moonlight;
    enz_secure_field(
        &form.password,
        Message::FormPasswordChanged,
        form.password_revealed,
        Message::FormPasswordRevealToggled,
    )
    .label(text(if pin {
        "remote-moonlight-pin"
    } else {
        "remote-password"
    }))
    .placeholder(text(if pin {
        "remote-moonlight-pin-hint"
    } else {
        "remote-optional"
    }))
    .on_submit(Message::FormConnect)
    .id_prefix("remote-app-connect-password")
    .into_element()
}

fn options<'a>(
    app: &'a App,
    form: &'a ConnectionForm,
    new: &NewConnection,
    known: bool,
) -> Element<'a, Message> {
    let mut rows = vec![
        enz_preferences_row(text("remote-keep"))
            .icon("bookmark")
            .subtitle(text(if new.save {
                "remote-keep-on"
            } else {
                "remote-keep-off"
            }))
            .subtitle_wrap(true)
            .switch(new.save, Message::FormKeepChanged)
            .into_element(),
        type_row(app, form, new),
    ];
    if known && form.plaintext_ack_offered() {
        rows.push(
            enz_preferences_row(text("remote-unencrypted"))
                .icon("lock-open")
                .subtitle(text("remote-unencrypted-hint"))
                .subtitle_wrap(true)
                .switch(
                    form.plaintext_acknowledged(),
                    Message::FormPlaintextAckToggled,
                )
                .into_element(),
        );
    }
    rows.push(
        enz_preferences_row(text("remote-more-options"))
            .icon("sliders-horizontal")
            .subtitle(text("remote-more-options-hint"))
            .subtitle_wrap(true)
            .disclosure(new.more, Message::FormMoreToggled)
            .into_element(),
    );
    enz_preferences_group(
        enz_vstack(rows)
            .gap(SpaceToken::None)
            .cross(CrossAlign::Stretch)
            .spacing_scale(app.enz_theme.spacing)
            .into_element(),
    )
    .bordered(true)
    .id("remote-app-connect-options")
    .spacing_scale(app.enz_theme.spacing)
    .into_element()
}

fn type_row<'a>(
    app: &'a App,
    form: &'a ConnectionForm,
    new: &NewConnection,
) -> Element<'a, Message> {
    let choices = app.backends.choices();
    let names = std::iter::once(text("remote-type-automatic"))
        .chain(choices.iter().map(|protocol| protocol_label(*protocol)))
        .collect();
    let selected = if new.picked {
        choices
            .iter()
            .position(|protocol| *protocol == form.protocol)
            .map(|index| index + 1)
    } else {
        Some(0)
    };
    let width = (dialog_width(app.window_width) * 0.42).floor();
    let list = enz_combo_box("", names, None, |_| Message::NoOp)
        .aria_label(text("remote-type"))
        .selected_index(selected)
        .on_select_index(move |index| match index.checked_sub(1) {
            None => Message::FormTypeAutomatic,
            Some(index) => choices
                .get(index)
                .copied()
                .map_or(Message::NoOp, Message::FormProtocolPicked),
        })
        .size(TextFieldSize::Sm)
        .width(Length::Fixed(width))
        .id("remote-app-form-protocol".into())
        .into_element();
    enz_preferences_row(text("remote-type"))
        .icon("monitor-cog")
        .control(list)
        .accessory_width(width)
        // The icon and the label's longest word.
        .label_min_width(44.0 + enzui_iced_theme::text_scale::effective().apply_px(72.0))
        .into_element()
}

fn port_row(form: &ConnectionForm, known: bool) -> Element<'_, Message> {
    let row = compact_row(text("remote-port"));
    if let Some(port) = form.address_port() {
        return row
            .subtitle(text("remote-port-in-address"))
            .control(
                enz_text(port.to_string())
                    .tone(TextTone::Muted)
                    .into_element(),
            )
            .into_element();
    }
    if known {
        return row
            .subtitle(port_hint_for(form))
            .entry(&form.port, "", Message::FormPortChanged)
            .error(form.port_error().unwrap_or_default())
            .into_element();
    }
    row.subtitle(text("remote-port-usual"))
        .entry(
            if form.port_touched { &form.port } else { "" },
            "",
            Message::FormPortChanged,
        )
        .error(form.port_error().unwrap_or_default())
        .into_element()
}

/// Recent connections, newest first. A row fills in the form.
fn recents(app: &App) -> Element<'_, Message> {
    // One clock read, so rows in one frame agree on "now".
    let now = chrono::Utc::now();
    let mut rows: Vec<Element<'_, Message>> = app
        .recents
        .iter()
        .map(|recent| recent_row(app, recent, now))
        .collect();
    rows.push(
        enz_toolbar_row()
            .end(
                enz_button(text("remote-clear-recents"), Message::RecentsClear)
                    .kind(ButtonKind::Quiet)
                    .size(ButtonSize::Sm)
                    .id(Id::from("remote-app-connect-recents-clear"))
                    .into_element(),
            )
            .inset(SpaceToken::Xs)
            .spacing_scale(app.enz_theme.spacing)
            .sizing_scale(app.enz_theme.sizing)
            .into_element(),
    );
    enz_vstack(rows)
        .gap(SpaceToken::Xxs)
        .cross(CrossAlign::Stretch)
        .spacing_scale(app.enz_theme.spacing)
        .into_element()
}

fn recent_row<'a>(
    app: &'a App,
    recent: &'a RecentConnection,
    now: chrono::DateTime<chrono::Utc>,
) -> Element<'a, Message> {
    let key = recent.key();
    // Store durability is a separate fact from the connection, and only this
    // row can disclose it before the entry vanishes at next launch.
    let unsaved = app.unsaved_recents.contains(&key);
    let mut detail = recent.detail(now);
    if !app.backends.available(recent.protocol) {
        detail = format!("{detail} · {}", text("remote-not-in-build"));
    }
    if unsaved {
        detail = format!("{detail} · {}", text("remote-not-saved"));
    }
    let lines = enz_vstack(vec![
        enz_text(recent.endpoint())
            .size(TextSize::Body)
            .single_line_elided()
            .full_width()
            .into_element(),
        enz_text(detail)
            .size(TextSize::Caption)
            .tone(if unsaved {
                TextTone::Warning
            } else {
                TextTone::Muted
            })
            .single_line_elided()
            .full_width()
            .into_element(),
    ])
    .gap(SpaceToken::Xxs)
    .spacing_scale(app.enz_theme.spacing)
    .into_element();
    let mut trailing = Vec::new();
    if unsaved {
        let label = with("remote-retry-endpoint", "endpoint", recent.endpoint());
        trailing.push(
            enz_toolbar_icon("refresh-cw", Message::RecentRetrySave(key.clone()))
                .tooltip(label.clone())
                .aria_label(label)
                .id(recent_action_id(&key, "retry"))
                .into_element(),
        );
    }
    let forget = with("remote-forget-endpoint", "endpoint", recent.endpoint());
    trailing.push(
        enz_toolbar_icon("x", Message::RecentForget(key.clone()))
            .tooltip("")
            .aria_label(forget)
            .id(recent_action_id(&key, "forget"))
            .into_element(),
    );
    enz_list_row_surface(lines, Message::RecentPicked(key.clone()))
        .selectable(false)
        .content_height(true)
        .label(recent.endpoint())
        .id(recent_action_id(&key, "use"))
        .trailing(
            enz_hstack(trailing)
                .gap(SpaceToken::Xxs)
                .spacing_scale(app.enz_theme.spacing)
                .into_element(),
        )
        .tokens_resolved(crate::theme::list_row_tokens)
        .into()
}

pub(crate) fn actions<'a>(
    app: &'a App,
    form: &ConnectionForm,
    new: &NewConnection,
) -> Element<'a, Message> {
    let enz = &app.enz_theme;
    let ready = form.settled().is_some();
    // Pressing Connect then looks for the type, or shows the wrong port.
    let answers = !form.type_known() || form.port_error().is_some();
    let cancel = enz_button(text("remote-cancel"), Message::FormCancel)
        .kind(ButtonKind::Quiet)
        .size(ButtonSize::Md)
        .id(cancel_button_id())
        .into_element();
    let connect = enz_button(text("remote-connect"), Message::FormConnect)
        .kind(ButtonKind::Accent)
        .size(ButtonSize::Md)
        .enabled(ready || (answers && !form.host.trim().is_empty()))
        .id(connect_button_id())
        .into_element();
    let mut row = enz_toolbar_row()
        .end(
            enz_hstack(vec![cancel, connect])
                .gap(SpaceToken::Sm)
                .cross(CrossAlign::Center)
                .spacing_scale(enz.spacing)
                .into_element(),
        )
        .inset(SpaceToken::None)
        .zone_spacing(SpaceToken::Sm)
        .center_absolute(false)
        .spacing_scale(enz.spacing)
        .sizing_scale(enz.sizing);
    if new.save {
        row = row.start(
            enz_button(text("remote-save-only"), Message::FormSave)
                .kind(ButtonKind::Quiet)
                .size(ButtonSize::Md)
                .enabled(ready)
                .id(save_button_id())
                .into_element(),
        );
    }
    row.into_element()
}

/// A connection type by what it reaches, with its technical name.
fn protocol_label(protocol: Protocol) -> String {
    match protocol {
        Protocol::Rdp => text("remote-type-rdp"),
        Protocol::Vnc => text("remote-type-vnc"),
        Protocol::Spice => text("remote-type-spice"),
        Protocol::Moonlight => text("remote-type-moonlight"),
        Protocol::RustDesk | Protocol::Ssh => protocol.label().to_owned(),
    }
}
