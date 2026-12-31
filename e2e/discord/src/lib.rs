//! The tests of this crate have the owner write in a Discord server, which the built office can't be
//! pointed at: Discord's address is compiled in. They run the office's own bot and its reading of
//! the owner's messages against the server's stand-in for Discord, taken from `apps/server/tests/support`.
