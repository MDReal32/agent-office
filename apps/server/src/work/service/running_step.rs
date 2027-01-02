use tokio::sync::watch;
use tokio::task::JoinHandle;

use crate::work::steps::step_order::StepOrder;

#[derive(Debug)]
pub struct RunningStep {
    pub project: String,
    pub orders: watch::Sender<StepOrder>,
    pub handle: JoinHandle<()>,
}
