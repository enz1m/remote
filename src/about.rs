use enzui_iced_widgets::about_dialog::AppAbout;

pub(crate) const INFO: AppAbout = AppAbout {
    name: "Remote",
    icon: include_bytes!("../assets/dev.enzim.Remote.svg"),
    description: "Connect to and manage remote desktops.",
    version: env!("CARGO_PKG_VERSION"),
    license: env!("CARGO_PKG_LICENSE"),
    repository: env!("CARGO_PKG_REPOSITORY"),
};
