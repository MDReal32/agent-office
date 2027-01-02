use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use tokio::sync::mpsc;

use super::run_writer_queue::run_writer_queue;
use super::writer_queue::WriterQueue;
use crate::programs::program_runner::ProgramRunner;
use crate::session::agent_message::AgentMessage;
use crate::session::agent_message_delivery::AgentMessageDelivery;

/// The queue of each writer whose `writers` entry asks for a clean checkout, opened on its first
/// message.
#[derive(Debug)]
pub struct WriterQueues {
    delivery: AgentMessageDelivery,
    programs: ProgramRunner,
    turn: Arc<tokio::sync::Mutex<()>>,
    queues: Mutex<HashMap<String, mpsc::UnboundedSender<AgentMessage>>>,
}

impl WriterQueues {
    pub fn new(delivery: AgentMessageDelivery, programs: ProgramRunner) -> Self {
        Self {
            delivery,
            programs,
            turn: Arc::default(),
            queues: Mutex::default(),
        }
    }

    pub fn has_queue(&self, agent_id: &str) -> bool {
        self.delivery
            .tools
            .writers
            .get(agent_id)
            .is_some_and(|writer| writer.clean_checkout)
    }

    pub fn submit(&self, writer_id: &str, message: AgentMessage) {
        let mut queues = self.queues.lock().unwrap_or_else(PoisonError::into_inner);
        let queue = queues
            .entry(writer_id.to_owned())
            .or_insert_with(|| self.open(writer_id));
        if queue.send(message).is_err() {
            tracing::error!(writer_id, "the writer's queue has ended, so its message is lost");
        }
    }

    fn open(&self, writer_id: &str) -> mpsc::UnboundedSender<AgentMessage> {
        let (queue, messages) = mpsc::unbounded_channel();
        let writer_queue = WriterQueue {
            writer_id: writer_id.to_owned(),
            delivery: self.delivery.clone(),
            programs: self.programs.clone(),
            turn: self.turn.clone(),
        };
        tokio::spawn(run_writer_queue(writer_queue, messages));

        queue
    }
}
