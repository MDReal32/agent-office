//! The agents the workspace's `writers` let change it: what each may edit and run, and the requests
//! that wait until the office is free and the checkout clean and pushed.

pub mod build_writer_instructions;
pub mod constants;
pub mod describe_busy_actors;
pub mod describe_writer_wait;
pub mod follow_links;
pub mod heredoc;
pub mod is_writer_command_allowed;
pub mod is_writer_file_allowed;
pub mod read_heredoc_marker;
pub mod resolve_path;
pub mod run_writer_queue;
pub mod starts_shell_expansion;
pub mod strip_heredoc_bodies;
pub mod writer_approval;
pub mod writer_queue;
pub mod writer_queues;
