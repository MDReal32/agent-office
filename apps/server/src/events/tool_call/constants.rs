/// The argument that says in words what a call is for, shown first and without its name.
pub const PURPOSE: &str = "description";

/// Arguments that hold a file's text, of which only the length is told.
pub const FILE_TEXTS: [&str; 4] = ["content", "old_string", "new_string", "new_source"];

/// How much of one argument is shown.
pub const ARGUMENT_LENGTH: usize = 400;

/// How many arguments are shown.
pub const SHOWN_ARGUMENTS: usize = 8;

/// The arguments that name the field a text is typed into.
pub const FIELD_NAMES: [&str; 4] = ["element", "name", "label", "selector"];

/// The argument that points at a field without saying what it asks for.
pub const FIELD_TARGET: &str = "target";

/// The arguments that hold a typed text.
pub const TYPED_TEXTS: [&str; 2] = ["text", "value"];
