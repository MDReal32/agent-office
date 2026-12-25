use std::future::Future;

use serde_json::Value;

/// What a bot does with what its connection to Discord's gateway brings.
pub trait GatewayListener: Send + Sync {
    /// The events Discord should tell of, as a sum of bits.
    fn intents(&self) -> u64;

    /// A new session began, which missed everything before it. An error ends it, to try anew.
    fn begin(&self) -> impl Future<Output = Result<(), String>> + Send;

    /// The connection is ready to be used, for the first time or again.
    fn connect(&self);

    fn disconnect(&self);

    fn take(&self, name: &str, event: Value) -> impl Future<Output = Result<(), String>> + Send;
}
