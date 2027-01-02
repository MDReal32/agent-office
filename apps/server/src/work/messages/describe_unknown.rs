/// The answer about a feature there is none of.
pub fn describe_unknown(id: i64) -> String {
    format!("I don't have a #{id}. Say “status” and I'll show you the list.")
}
