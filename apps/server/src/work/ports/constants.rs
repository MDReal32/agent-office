/// The ports the office gives out. Operating systems hand out higher ones by themselves.
pub const FIRST_PORT: u16 = 20_000;

pub const PORT_BLOCKS: u16 = 1_000;

/// How many ports a step gets: an app is often more than one server.
pub const PORTS_PER_STEP: u16 = 10;

/// Where most servers read the port they listen on.
pub const PORT_VARIABLE: &str = "PORT";
