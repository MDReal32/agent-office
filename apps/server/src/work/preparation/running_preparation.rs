use tokio::task::JoinHandle;

#[derive(Debug)]
pub struct RunningPreparation {
    pub project: String,
    pub handle: JoinHandle<()>,
}
