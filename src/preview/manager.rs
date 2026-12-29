use super::{PreviewConfig, PreviewSession, PreviewStatus};
use crate::error::{Result, RunboxError};

// ── Preview manager ──────────────────────────────────────────────────────────

/// Manages preview sessions. Supports one active session at a time.
#[derive(Debug)]
pub struct PreviewManager {
    /// The current active session (if any).
    pub session: Option<PreviewSession>,
    /// History of past sessions (limited).
    history: Vec<PreviewSession>,
    /// Maximum history entries.
    max_history: usize,
}

impl PreviewManager {
    pub fn new() -> Self {
        Self {
            session: None,
            history: Vec::new(),
            max_history: 10,
        }
    }

    /// Start a new preview session with the given config.
    /// Stops the current session if one is active.
    pub fn start(&mut self, config: PreviewConfig, now_ms: u64) -> &PreviewSession {
        // Stop current session if active
        if let Some(mut old) = self.session.take() {
            old.stop();
            if self.history.len() >= self.max_history {
                self.history.remove(0);
            }
            self.history.push(old);
        }

        let mut session = PreviewSession::new(config);
        session.start(now_ms);
        self.session.insert(session)
    }

    /// Stop the current session.
    pub fn stop(&mut self) -> Result<()> {
        match self.session.as_mut() {
            Some(s) => {
                s.stop();
                Ok(())
            }
            None => Err(RunboxError::Runtime("no active preview session".into())),
        }
    }

    /// Get the current session (if any).
    pub fn current(&self) -> Option<&PreviewSession> {
        self.session.as_ref()
    }

    /// Get a mutable reference to the current session.
    pub fn current_mut(&mut self) -> Option<&mut PreviewSession> {
        self.session.as_mut()
    }

    /// Check if a preview is currently running.
    pub fn is_running(&self) -> bool {
        matches!(
            self.session.as_ref().map(|s| &s.status),
            Some(PreviewStatus::Running)
        )
    }

    /// Update the configuration of the current session.
    pub fn update_config(&mut self, config: PreviewConfig) -> Result<()> {
        match self.session.as_mut() {
            Some(s) => {
                s.config = config;
                Ok(())
            }
            None => Err(RunboxError::Runtime("no active preview session".into())),
        }
    }

    /// Set the custom domain for the current session.
    pub fn set_domain(&mut self, domain: &str) -> Result<()> {
        match self.session.as_mut() {
            Some(s) => {
                s.config.domain = Some(domain.to_string());
                Ok(())
            }
            None => Err(RunboxError::Runtime("no active preview session".into())),
        }
    }

    /// Generate a share URL for the current session.
    pub fn share(&mut self) -> Result<String> {
        match self.session.as_mut() {
            Some(s) => {
                s.generate_share_token();
                Ok(s.share_url())
            }
            None => Err(RunboxError::Runtime("no active preview session".into())),
        }
    }

    /// Get session history.
    pub fn history(&self) -> &[PreviewSession] {
        &self.history
    }

    /// Status as JSON.
    pub fn status_json(&self) -> String {
        match &self.session {
            Some(s) => s.to_json(),
            None => serde_json::json!({ "status": "idle", "session": null }).to_string(),
        }
    }
}

impl Default for PreviewManager {
    fn default() -> Self {
        Self::new()
    }
}
