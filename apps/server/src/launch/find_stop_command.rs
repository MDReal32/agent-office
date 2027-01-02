use super::system_command::SystemCommand;

/// How each system asks a process to end. Windows has no way to ask one without a window, so its
/// office is ended at once; the database survives that.
pub fn find_stop_command(platform: &str, process_id: u32) -> SystemCommand {
    match platform {
        "windows" => SystemCommand {
            command: "taskkill",
            args: vec![
                "/PID".to_owned(),
                process_id.to_string(),
                "/T".to_owned(),
                "/F".to_owned(),
            ],
        },
        _ => SystemCommand {
            command: "kill",
            args: vec!["-TERM".to_owned(), process_id.to_string()],
        },
    }
}

#[cfg(test)]
mod tests {
    use super::find_stop_command;

    #[test]
    fn ends_the_process_with_each_system_own_program() {
        assert_eq!(find_stop_command("macos", 42).command, "kill");
        assert_eq!(find_stop_command("linux", 42).args, ["-TERM", "42"]);
        assert_eq!(find_stop_command("windows", 42).args, ["/PID", "42", "/T", "/F"]);
    }
}
