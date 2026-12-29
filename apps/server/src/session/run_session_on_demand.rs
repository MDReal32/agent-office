use std::sync::Arc;

use serde_json::Value;
use tokio::sync::{mpsc, watch};

use super::build_session_options::build_session_options;
use super::describe_session_failure::describe_session_failure;
use super::drive_session::drive_session;
use super::lead_seat::LeadSeat;
use super::remembered_session::RememberedSession;
use super::session_host::SessionHost;
use super::session_stage::SessionStage;
use super::session_tools::SessionTools;
use super::settle_session_models::settle_session_models;
use super::wait_for_new_seat::wait_for_new_seat;
use crate::claude::backup_model::BackupModel;

/// Runs a lead's session while there is something to say in it. A prompt starts Claude Code, resuming
/// the lead's last session, and the process ends once the session has been idle for a while, so a
/// quiet office keeps none in memory. After a failure, the next prompt starts it again. `host` decides
/// which tool calls that need a person's OK may run, and gives the session its own tools. A lead that gets
/// another of the `seats` finishes what it is doing first, and takes the conversation along.
pub async fn run_session_on_demand(
    tools: SessionTools,
    mut seats: watch::Receiver<Arc<LeadSeat>>,
    host: SessionHost,
    stage: SessionStage,
    mut prompts: mpsc::UnboundedReceiver<Value>,
) {
    let host = Arc::new(host);
    let mut remembered = RememberedSession::read(tools.history.clone(), stage.lead.clone());
    while let Some(prompt) = prompts.recv().await {
        let seat = seats.borrow_and_update().clone();
        if let Some(earlier_root) = &seat.earlier_root {
            remembered.take_along(earlier_root, &seat.root, &tools.agent_environment);
        }
        let role = settle_session_models(&seat.role, &tools.agent_files);
        let backup_model = BackupModel::new(role.backup_model.clone());
        let options = build_session_options(
            &seat.root,
            &tools.agent_environment,
            remembered.find_resumable(&seat.root, &tools.agent_environment),
            role,
            &host,
        );
        let outcome = match tools.claude.start(options, host.clone()).await {
            Ok(connection) => {
                tools.running.note(&connection.session);
                drive_session(
                    connection,
                    prompt,
                    &mut prompts,
                    &stage,
                    backup_model,
                    wait_for_new_seat(&mut seats),
                    |session_id| remembered.remember(session_id),
                )
                .await
            }
            Err(error) => Err(error),
        };
        if let Err(error) = outcome {
            tracing::error!(%error, lead = stage.lead.actor_id, "the session stopped");
            for event in describe_session_failure(&stage, remembered.session_id()) {
                stage.events.publish(event);
            }
            if let Some(turns) = &stage.turns {
                turns.end(Err(error.to_string()));
            }
        }
    }
}
