use common::fluent_proxy::FluentProxy;
use std::sync::Arc;

/// Dependencies wired once at startup and shared by every command.
pub struct Dependencies {
    pub fluent_proxy: Arc<FluentProxy>,
}
