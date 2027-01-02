use std::borrow::Cow;

/// One of the page's files and its media type.
#[derive(Debug, Clone)]
pub struct PageFile {
    pub bytes: Cow<'static, [u8]>,
    pub media_type: String,
}
