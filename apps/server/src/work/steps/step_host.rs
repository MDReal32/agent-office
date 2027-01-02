use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use futures_util::FutureExt;
use futures_util::future::BoxFuture;
use serde_json::{Map, Value, json};
use url::Url;

use super::constants::{
    BROWSER_ACTIONS, BROWSER_TOOL_PREFIX, BROWSER_TOOLS_WITH_AN_ADDRESS, PHONE_ACTIONS, PHONE_TOOL_PREFIX,
    REFUSED_BROWSER_TOOLS,
};
use super::is_host_allowed::is_host_allowed;
use super::refuse_tool::refuse_tool;
use super::step_access::StepAccess;
use super::write_scope::WriteScope;
use crate::claude::claude_host::ClaudeHost;
use crate::claude::tool_use_decision::ToolUseDecision;
use crate::claude::tool_use_request::ToolUseRequest;
use crate::mcp::answer_mcp_message::answer_mcp_message;
use crate::mcp::mcp_server::McpServer;
use crate::session::writers::follow_links::follow_links;
use crate::session::writers::resolve_path::resolve_path;
use crate::work::repository::is_under::is_under;
use crate::work::talk::constants::THREAD_TOOL_PREFIX;
use crate::work::talk::thread_server::ThreadServer;

type Decision = Result<Value, String>;

/// Decides what a step's agent may do beyond reading its clone and running commands, which Claude
/// Code's sandbox holds in. Nobody is there to ask, so what isn't allowed here is refused.
#[derive(Debug)]
pub struct StepHost {
    access: StepAccess,
    thread: Option<ThreadServer>,
    actions: AtomicUsize,
    has_opened: AtomicBool,
}

impl StepHost {
    pub fn new(access: StepAccess, thread: Option<ThreadServer>) -> Self {
        Self {
            access,
            thread,
            actions: AtomicUsize::new(0),
            has_opened: AtomicBool::new(false),
        }
    }

    /// Whether the agent worked the app itself, as a person would.
    pub fn has_used_the_app(&self) -> bool {
        self.actions.load(Ordering::Relaxed) > 0
    }

    /// Whether the agent opened a page of the app in the browser.
    pub fn has_opened_the_app(&self) -> bool {
        self.has_opened.load(Ordering::Relaxed)
    }

    /// Whether the agent asked something in the thread and hasn't closed it.
    pub fn has_open_question(&self) -> bool {
        self.thread.as_ref().is_some_and(ThreadServer::has_open_question)
    }

    fn decide(&self, tool: &str, input: Value, reason: Option<&str>) -> Decision {
        if let Some(browser_tool) = tool.strip_prefix(BROWSER_TOOL_PREFIX) {
            return self.decide_browser(browser_tool, input);
        }
        if let Some(phone_tool) = tool.strip_prefix(PHONE_TOOL_PREFIX) {
            return self.decide_phone(phone_tool, input);
        }

        if tool.starts_with(THREAD_TOOL_PREFIX) && self.thread.is_some() {
            return Ok(input);
        }

        match tool {
            "Edit" | "Write" | "MultiEdit" => {
                self.check_write(input["file_path"].as_str().unwrap_or_default())?;
                Ok(input)
            }
            "WebFetch" => {
                self.check_address(&input["url"], &self.access.domains)?;
                Ok(input)
            }
            "Read" | "Grep" | "Glob" => {
                let path = input["file_path"].as_str().or_else(|| input["path"].as_str());
                self.check_inside(path.unwrap_or("."))?;
                Ok(input)
            }
            _ => Err(refuse_tool(tool, reason)),
        }
    }

    fn decide_browser(&self, tool: &str, mut input: Value) -> Decision {
        if REFUSED_BROWSER_TOOLS.contains(&tool) {
            return Err("This browser tool isn't available. Work the page as a person would.".to_owned());
        }
        if BROWSER_TOOLS_WITH_AN_ADDRESS.contains(&tool) && !input["url"].is_null() {
            self.check_address(&input["url"], &self.access.sites)?;
            self.has_opened.store(true, Ordering::Relaxed);
        }
        for path in input["paths"].as_array().into_iter().flatten() {
            self.check_inside(path.as_str().unwrap_or_default())?;
        }
        if let Some(fields) = input.as_object_mut() {
            fields.remove("filename");
        }
        if BROWSER_ACTIONS.contains(&tool) {
            self.actions.fetch_add(1, Ordering::Relaxed);
        }

        Ok(input)
    }

    fn decide_phone(&self, tool: &str, input: Value) -> Decision {
        let fields = input.as_object().cloned().unwrap_or_else(Map::new);
        for (name, value) in &fields {
            let is_file = matches!(name.as_str(), "saveTo" | "output" | "path" | "filename");
            if is_file && let Some(path) = value.as_str() {
                self.check_inside(path)?;
            }
        }
        if PHONE_ACTIONS.contains(&tool) {
            self.actions.fetch_add(1, Ordering::Relaxed);
        }

        Ok(input)
    }

    fn check_write(&self, file_path: &str) -> Result<(), String> {
        let path = self
            .path_in_clone(file_path)
            .ok_or_else(|| "You can change files only in your own folder.".to_owned())?;
        if path.is_empty() || is_under(&path, &[".git".to_owned()]) {
            return Err("You can't change git's own files.".to_owned());
        }
        match &self.access.writes {
            WriteScope::Nothing => Err("Your work is to read, not to change files.".to_owned()),
            WriteScope::AllBut(paths) if is_under(&path, paths) => Err(format!(
                "{path} isn't yours to change: it is the tester's or the office's. If it is wrong, say so in your note."
            )),
            WriteScope::Only(paths) if !is_under(&path, paths) => Err(format!(
                "You can change only {}. What is wrong elsewhere is a bug to report.",
                paths.join(", ")
            )),
            WriteScope::AllBut(_) | WriteScope::Only(_) => Ok(()),
        }
    }

    fn check_inside(&self, path: &str) -> Result<(), String> {
        let file = follow_links(&resolve_path(&self.access.clone, path));
        if file.starts_with(&self.access.clone) || file.starts_with(&self.access.evidence) {
            return Ok(());
        }

        Err("That is outside your folder.".to_owned())
    }

    /// The path in the clone that a tool's path really leads to, or None when it leads out of it.
    fn path_in_clone(&self, file_path: &str) -> Option<String> {
        if file_path.is_empty() {
            return None;
        }
        let file: PathBuf = follow_links(&resolve_path(&self.access.clone, file_path));

        file.strip_prefix(&self.access.clone)
            .ok()
            .map(|path: &Path| path.to_string_lossy().into_owned())
    }

    fn check_address(&self, address: &Value, hosts: &[String]) -> Result<(), String> {
        let url = address.as_str().and_then(|address| Url::parse(address).ok());
        let is_allowed = url.is_some_and(|url| {
            matches!(url.scheme(), "http" | "https") && url.host_str().is_some_and(|host| is_host_allowed(host, hosts))
        });
        if is_allowed {
            return Ok(());
        }

        Err(format!("You can open only {}.", hosts.join(", ")))
    }
}

impl ClaudeHost for StepHost {
    fn decide_tool_use(&self, request: ToolUseRequest) -> BoxFuture<'static, ToolUseDecision> {
        let decision = match self.decide(&request.tool_name, request.input, request.decision_reason.as_deref()) {
            Ok(updated_input) => ToolUseDecision::Allow { updated_input },
            Err(message) => ToolUseDecision::Deny { message },
        };

        Box::pin(async move { decision })
    }

    fn answer_mcp_message<'a>(
        &'a self,
        server_name: &'a str,
        message: &'a Value,
    ) -> BoxFuture<'a, Result<Value, String>> {
        if let Some(thread) = self.thread.as_ref().filter(|thread| thread.name() == server_name) {
            return async move { Ok(answer_mcp_message(thread, message).await) }.boxed();
        }
        let refusal = json!({ "server": server_name, "unexpected": message["method"] }).to_string();

        Box::pin(async move { Err(refusal) })
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};
    use tempfile::TempDir;

    use super::StepHost;
    use crate::work::steps::step_access::StepAccess;
    use crate::work::steps::write_scope::WriteScope;

    fn host(folder: &TempDir, writes: WriteScope) -> StepHost {
        let root = folder.path().canonicalize().unwrap();
        for name in ["clone/e2e", "clone/src", "evidence", "elsewhere"] {
            std::fs::create_dir_all(root.join(name)).unwrap();
        }
        let access = StepAccess {
            clone: root.join("clone"),
            evidence: root.join("evidence"),
            writes,
            domains: vec!["registry.example.com".to_owned()],
            sites: vec!["localhost".to_owned(), "*.example.org".to_owned()],
        };

        StepHost::new(access, None)
    }

    fn is_allowed(host: &StepHost, tool: &str, input: Value) -> bool {
        host.decide(tool, input, None).is_ok()
    }

    #[test]
    fn keeps_a_builder_off_the_testers_tests_however_it_names_them() {
        let folder = tempfile::tempdir().unwrap();
        let host = host(&folder, WriteScope::AllBut(vec!["e2e".to_owned()]));
        #[cfg(unix)]
        std::os::unix::fs::symlink("e2e", folder.path().join("clone/link")).unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink("../elsewhere", folder.path().join("clone/out")).unwrap();
        let writes = |path: &str| is_allowed(&host, "Edit", json!({ "file_path": path }));

        assert!(writes("src/app.ts"));
        assert!(writes("e2e-notes.md"));
        for path in [
            "e2e/a.spec.ts",
            "E2E/a.spec.ts",
            "src/../e2e/a.spec.ts",
            "link/a.spec.ts",
            "out/a.ts",
            "../elsewhere/a.ts",
            ".git/config",
            "",
        ] {
            assert!(!writes(path), "{path}");
        }
        assert!(!is_allowed(
            &host,
            "NotebookEdit",
            json!({ "notebook_path": "e2e/a.ipynb" })
        ));
    }

    #[test]
    fn lets_a_tester_write_only_tests_and_a_reviewer_nothing() {
        let folder = tempfile::tempdir().unwrap();
        let tester = host(&folder, WriteScope::Only(vec!["e2e".to_owned()]));
        assert!(is_allowed(&tester, "Write", json!({ "file_path": "e2e/new.spec.ts" })));
        assert!(!is_allowed(&tester, "Write", json!({ "file_path": "src/app.ts" })));

        let reviewer = host(&folder, WriteScope::Nothing);
        assert!(!is_allowed(&reviewer, "Write", json!({ "file_path": "src/app.ts" })));
        assert!(is_allowed(&reviewer, "Read", json!({ "file_path": "src/app.ts" })));
        assert!(!is_allowed(
            &reviewer,
            "Read",
            json!({ "file_path": "../elsewhere/key" })
        ));
    }

    #[test]
    fn opens_only_the_projects_sites_and_notes_when_the_app_is_used() {
        let folder = tempfile::tempdir().unwrap();
        let host = host(&folder, WriteScope::Nothing);
        let open = |url: &str| is_allowed(&host, "mcp__browser__browser_navigate", json!({ "url": url }));

        assert!(!open("https://example.com"));
        assert!(!host.has_opened_the_app());
        assert!(open("http://localhost:4000/list"));
        assert!(host.has_opened_the_app());
        assert!(open("https://alpha.example.org"));
        for url in [
            "https://example.com",
            "https://example.org.example.com",
            "file:///etc/passwd",
            "javascript:alert(1)",
        ] {
            assert!(!open(url), "{url}");
        }
        assert!(!host.has_used_the_app());
        assert!(!is_allowed(
            &host,
            "mcp__browser__browser_run_code_unsafe",
            json!({ "code": "1" })
        ));
        assert!(is_allowed(&host, "mcp__browser__browser_click", json!({ "ref": "e1" })));
        assert!(host.has_used_the_app());
        assert_eq!(
            host.decide(
                "mcp__browser__browser_take_screenshot",
                json!({ "filename": "../../a.png", "fullPage": true }),
                None
            ),
            Ok(json!({ "fullPage": true }))
        );
    }

    #[test]
    fn refuses_a_command_outside_the_sandbox_and_other_ways_out() {
        let folder = tempfile::tempdir().unwrap();
        let host = host(&folder, WriteScope::AllBut(vec![]));

        assert!(!is_allowed(
            &host,
            "Bash",
            json!({ "command": "git push", "dangerouslyDisableSandbox": true })
        ));
        assert!(!is_allowed(&host, "WebFetch", json!({ "url": "https://example.com" })));
        assert!(is_allowed(
            &host,
            "WebFetch",
            json!({ "url": "https://registry.example.com/a" })
        ));
        assert!(!is_allowed(
            &host,
            "mcp__phone__mobile_save_screenshot",
            json!({ "saveTo": "/etc/a.png" })
        ));
    }
}
