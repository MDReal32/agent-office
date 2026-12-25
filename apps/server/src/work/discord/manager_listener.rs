use serde_json::Value;

use super::gateway_listener::GatewayListener;

/// The manager only shows that it is there: it asks for no events and answers nobody.
#[derive(Debug, Clone, Copy)]
pub struct ManagerListener;

impl GatewayListener for ManagerListener {
    fn intents(&self) -> u64 {
        0
    }

    async fn begin(&self) -> Result<(), String> {
        Ok(())
    }

    fn connect(&self) {}

    fn disconnect(&self) {}

    async fn take(&self, _name: &str, _event: Value) -> Result<(), String> {
        Ok(())
    }
}
