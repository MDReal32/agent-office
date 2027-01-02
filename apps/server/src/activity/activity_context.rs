use super::activity_memory::ActivityMemory;
use crate::exceptions::http_exception::HttpException;
use crate::floor_plan::seating::Seating;
use crate::messages::message_image::MessageImage;

/// `seat_agent` seats a subagent by its type and `seat_session` a session at its own desk, which
/// `clear_session` takes away again, saying whether there was one. `save_image` keeps an image the
/// founder sent with a prompt and gives its id.
pub struct ActivityContext<'a> {
    pub seat_agent: &'a dyn Fn(&str) -> Seating,
    pub seat_session: &'a dyn Fn(&str) -> Seating,
    pub clear_session: &'a dyn Fn(&str) -> bool,
    pub save_image: &'a dyn Fn(&MessageImage) -> Result<String, HttpException>,
    pub memory: &'a mut ActivityMemory,
}
