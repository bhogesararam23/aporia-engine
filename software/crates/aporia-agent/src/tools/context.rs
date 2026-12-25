//! Everything a tool may touch, handed to it by the host.
//!
//! A tool never reaches for global state: the workspace, the source, the approved scope and the
//! cancellation flag arrive here, so the same registry can serve a batch run, an interactive
//! session and a test with different permissions. The risk check is the host's first gate; a
//! tool whose permission depends on its arguments (which program, which path) checks those itself
//! and returns `Denied` when the scope does not cover them.

use super::result::{ErrorClass, ToolFailure};
use crate::dependencies::Dependencies;
use crate::isolation::{Comparison, IsolationSettings, Role};
use crate::scope::{Risk, Scope};
use aporia_sandbox::{ExecSpec, Sandbox};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

/// What a control tool may do to the investigation it belongs to.
///
/// The tools that propose a plan, record a finding, keep the backlog or close the delivery need
/// the session's own state. They get it through this seam rather than through a global, so the
/// same registry serves a session and a test.
pub trait Session {
    /// The investigation's working state.
    fn investigation(&mut self) -> &mut crate::investigation::Investigation;

    /// Write one event into the journal.
    fn journal(&mut self, kind: &str, payload: aporia_store::Json) -> Result<(), String>;

    /// Put a decision in front of the person and pause.
    fn request_approval(&mut self, request: crate::scope::ApprovalRequest);

    /// The ceiling the session was configured with.
    fn limits(&self) -> crate::scope::ScopeLimits;

    /// Whether programs the session runs get an empty `HOME` of their own instead of the user's.
    fn private_home(&self) -> bool {
        false
    }

    /// What installed dependencies programs of the project get, a sentence each.
    fn installed(&self) -> Vec<String> {
        Vec::new()
    }

    /// How programs the session runs are confined, in a sentence a person approving a plan reads.
    fn isolation_summary(&self) -> String {
        "no isolation requested".to_string()
    }

    /// Whether the model could still answer a refusal: there is a turn and a call left after this one.
    fn can_answer(&self) -> bool {
        true
    }

    /// Record the closing delivery. Returns whether the investigation may finish.
    fn deliver(&mut self, delivery: crate::orchestrator::Delivery) -> bool;

    /// Write a text artefact into the investigation record. The default refuses: a session
    /// without a record (a test harness, say) cannot hold one.
    fn write_record_text(&mut self, _name: &str, _text: &str) -> Result<(), String> {
        Err("this session has no investigation record to write into".to_string())
    }
}

/// The host-controlled context of one tool invocation.
pub struct ToolContext<'a> {
    sandbox: &'a Sandbox,
    source: &'a Path,
    instrument: &'a Path,
    scope: Option<&'a Scope>,
    cancel: &'a AtomicBool,
    session: Option<&'a mut dyn Session>,
    private_home: Option<PathBuf>,
    isolation: Option<IsolationSettings>,
    deadline: Option<Instant>,
    dependencies: Option<&'a Dependencies>,
}

impl std::fmt::Debug for ToolContext<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ToolContext")
            .field("source", &self.source)
            .field("scope", &self.scope)
            .field("has_session", &self.session.is_some())
            .finish()
    }
}

impl<'a> ToolContext<'a> {
    #[must_use]
    pub fn new(
        sandbox: &'a Sandbox,
        source: &'a Path,
        instrument: &'a Path,
        scope: Option<&'a Scope>,
        cancel: &'a AtomicBool,
    ) -> Self {
        Self {
            sandbox,
            source,
            instrument,
            scope,
            cancel,
            session: None,
            private_home: None,
            isolation: None,
            deadline: None,
            dependencies: None,
        }
    }

    /// What is installed for the project, for the programs this context starts.
    #[must_use]
    pub fn with_dependencies(mut self, found: &'a Dependencies) -> Self {
        self.dependencies = Some(found);
        self
    }

    /// The variables a project program is started with: the ones that let it find what is installed for the
    /// project, and `asked`, which the model named and which win. An import path the model adds goes before
    /// the project's own and does not replace it: without that, an editable install would import the
    /// original and not the copy.
    #[must_use]
    pub fn project_environment(&self, asked: Vec<(String, String)>) -> Vec<(String, String)> {
        self.environment_at(self.sandbox.root(), asked)
    }

    /// The same for a program that works on the project's files at `workspace`.
    pub(super) fn environment_at(
        &self,
        workspace: &Path,
        asked: Vec<(String, String)>,
    ) -> Vec<(String, String)> {
        let offline = self.isolation.as_ref().is_some_and(|settings| {
            let (config, scope) = (&settings.config, self.scope);
            config.network_for(Role::Project, scope) == aporia_sandbox::NetworkAccess::Denied
                && config.network_filter_for(Role::Project, scope).is_none()
        });
        let mut all = self.dependencies.map_or_else(Vec::new, |found| {
            found.environment(workspace, std::env::var_os("PATH").as_deref(), offline)
        });
        for (name, value) in asked {
            match all.iter_mut().find(|(known, _)| *known == name) {
                Some((_, ours)) if name == "PYTHONPATH" => {
                    let paths = std::env::split_paths(&value).chain(std::env::split_paths(ours));
                    if let Ok(joined) = std::env::join_paths(paths) {
                        *ours = joined.to_string_lossy().into_owned();
                    }
                }
                Some((_, ours)) => *ours = value,
                None => all.push((name, value)),
            }
        }
        all
    }

    /// The moment the session's own time is up. No program is given longer.
    #[must_use]
    pub fn with_deadline(mut self, deadline: Instant) -> Self {
        self.deadline = Some(deadline);
        self
    }

    /// `timeout_ms`, or what is left of the session's time when that is less.
    #[must_use]
    pub fn within_the_session(&self, timeout_ms: u64) -> u64 {
        self.deadline.map_or(timeout_ms, |deadline| {
            let left = deadline.saturating_duration_since(Instant::now());
            timeout_ms.min(u64::try_from(left.as_millis()).unwrap_or(u64::MAX).max(1))
        })
    }

    /// Run every program this context starts inside the view these settings describe. Without it a
    /// program runs as it always did, and its outcome says `not_requested`; the engine always sets it.
    #[must_use]
    pub fn with_isolation(mut self, settings: IsolationSettings) -> Self {
        self.isolation = Some(settings);
        self
    }

    /// Put `spec` inside the view for `role`, or leave it alone when this context has none. A view
    /// that cannot even be described (the record directory is gone) is a refusal, not a fallback.
    pub fn isolate(&self, role: Role, spec: ExecSpec) -> Result<ExecSpec, ToolFailure> {
        self.isolate_at(self.sandbox.root(), role, spec)
    }

    /// The same view with `workspace` in the place of the workspace.
    pub(super) fn isolate_at(
        &self,
        workspace: &Path,
        role: Role,
        spec: ExecSpec,
    ) -> Result<ExecSpec, ToolFailure> {
        let Some(settings) = &self.isolation else {
            return Ok(spec);
        };
        let policy = settings
            .policy(role, workspace, self.source, self.instrument, self.scope)
            .map_err(|reason| {
                ToolFailure::new(
                    ErrorClass::Unsupported,
                    format!("the execution view could not be prepared: {reason}"),
                )
            })?;
        Ok(spec.with_isolation(policy, self.instrument))
    }

    /// The project with its original files, when the workspace no longer has them all and a program may be
    /// run on both: only in the full box and without a network, where a second run has no effect outside.
    pub(super) fn original_copy(&mut self) -> Option<PathBuf> {
        let settings = self.isolation.as_ref()?;
        let config = &settings.config;
        if config.comparison == Comparison::Off
            || config.network_for(Role::Project, self.scope)
                != aporia_sandbox::NetworkAccess::Denied
            || config
                .network_filter_for(Role::Project, self.scope)
                .is_some()
        {
            return None;
        }
        let written: Vec<String> = self
            .session
            .as_deref_mut()
            .map(|session| {
                let changes = &session.investigation().changes;
                changes.iter().map(|change| change.path.clone()).collect()
            })
            .unwrap_or_default();
        let installed = self.dependencies.map_or(&[][..], Dependencies::to_copy);
        crate::before::prepare(self.sandbox.root(), self.source, &written, installed)
    }

    /// Give the programs this context runs an empty `HOME` at `directory` instead of the user's.
    #[must_use]
    pub fn with_private_home(mut self, directory: PathBuf) -> Self {
        self.private_home = Some(directory);
        self
    }

    /// The directory a program sees as `HOME` when the session asked for a private one.
    #[must_use]
    pub fn private_home(&self) -> Option<&Path> {
        self.private_home.as_deref()
    }

    /// The same context with the session attached, for the tools that act on it.
    #[must_use]
    pub fn with_session(mut self, session: &'a mut dyn Session) -> Self {
        self.session = Some(session);
        self
    }

    /// The session, when this context has one.
    pub fn session_mut(&mut self) -> Option<&mut (dyn Session + 'a)> {
        self.session.as_deref_mut()
    }

    /// The isolated copy. Tools read and write here, never in the source.
    #[must_use]
    pub fn sandbox(&self) -> &Sandbox {
        self.sandbox
    }

    /// The original project, read-only: source revision and history live here, not in the copy.
    #[must_use]
    pub fn source(&self) -> &Path {
        self.source
    }

    /// The `aporia` binary the instrument tool runs. A process boundary, not a linked crate.
    #[must_use]
    pub fn instrument(&self) -> &Path {
        self.instrument
    }

    /// The approved scope, or `None` while nothing has been approved.
    #[must_use]
    pub fn scope(&self) -> Option<&Scope> {
        self.scope
    }

    #[must_use]
    pub fn cancelled(&self) -> bool {
        self.cancel.load(Ordering::SeqCst)
    }

    /// The cancellation flag itself, so a long tool can pass it to the process boundary.
    #[must_use]
    pub fn cancel_flag(&self) -> &'a AtomicBool {
        self.cancel
    }

    /// The host's risk gate. Read-only tools always pass; writing needs approved write access;
    /// execution needs an approved scope at all (the specific program is checked by the tool,
    /// because only its arguments name it).
    pub fn check_risk(&self, risk: Risk) -> Result<(), ToolFailure> {
        match risk {
            Risk::ReadOnly => Ok(()),
            Risk::WorkspaceWrite => match self.scope {
                Some(scope) if scope.allow_write => Ok(()),
                _ => Err(ToolFailure::new(
                    ErrorClass::Denied,
                    "editing the workspace has not been approved in this session's scope",
                )),
            },
            Risk::Execute => {
                if self.scope.is_some() {
                    Ok(())
                } else {
                    Err(ToolFailure::new(
                        ErrorClass::Denied,
                        "no execution scope has been approved yet; propose a plan and get approval first",
                    ))
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicU64;

    static NEXT: AtomicU64 = AtomicU64::new(0);

    struct Temp(std::path::PathBuf);

    impl Temp {
        fn new(tag: &str) -> Self {
            let path = std::env::temp_dir().join(format!(
                "aporia-toolctx-{tag}-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            std::fs::create_dir_all(&path).expect("temp");
            Self(path)
        }
    }

    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn read_only_needs_no_approval_but_writing_and_execution_do() {
        let source = Temp::new("src");
        std::fs::write(source.0.join("a.txt"), b"a").expect("file");
        let workspace = Temp::new("ws");
        let target = workspace.0.join("copy");
        let (sandbox, _) = Sandbox::create(&source.0, &target).expect("sandbox");
        let instrument = std::env::current_exe().expect("exe");
        let cancel = AtomicBool::new(false);

        let unapproved = ToolContext::new(&sandbox, &source.0, &instrument, None, &cancel);
        assert!(unapproved.check_risk(Risk::ReadOnly).is_ok());
        assert!(unapproved.check_risk(Risk::WorkspaceWrite).is_err());
        assert!(unapproved.check_risk(Risk::Execute).is_err());

        let scope = Scope {
            allow_exec: vec!["python".to_string()],
            allow_write: true,
            allow_network: false,
            network_hosts: Vec::new(),
            max_turns: 8,
            max_tool_calls: 16,
            timeout_ms: 60_000,
        };
        let approved = ToolContext::new(&sandbox, &source.0, &instrument, Some(&scope), &cancel);
        assert!(approved.check_risk(Risk::WorkspaceWrite).is_ok());
        assert!(approved.check_risk(Risk::Execute).is_ok());

        let closed = Scope {
            allow_write: false,
            allow_network: false,
            ..scope.clone()
        };
        let no_write = ToolContext::new(&sandbox, &source.0, &instrument, Some(&closed), &cancel);
        assert!(no_write.check_risk(Risk::WorkspaceWrite).is_err());
        assert!(no_write.check_risk(Risk::Execute).is_ok());
    }

    #[test]
    fn the_cancel_flag_is_visible_to_tools() {
        let source = Temp::new("src2");
        std::fs::write(source.0.join("a.txt"), b"a").expect("file");
        let workspace = Temp::new("ws2");
        let (sandbox, _) = Sandbox::create(&source.0, &workspace.0.join("copy")).expect("sandbox");
        let instrument = std::env::current_exe().expect("exe");
        let cancel = AtomicBool::new(false);
        let context = ToolContext::new(&sandbox, &source.0, &instrument, None, &cancel);
        assert!(!context.cancelled());
        cancel.store(true, Ordering::SeqCst);
        assert!(context.cancelled());
    }
}
