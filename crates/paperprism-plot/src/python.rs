//! Python matplotlib sidecar. Pipes user-supplied plot code into a `python3
//! -` subprocess; the wrapper appends `plt.savefig(<out>, dpi=200)` and
//! reads the PNG back.
//!
//! Sandboxing is intentionally minimal — we run the user's own code on
//! their machine. We do enforce a wallclock timeout and write to a temp
//! file under the OS temp dir.

use std::path::PathBuf;
use std::time::Duration;

use tokio::io::AsyncWriteExt;
use tokio::process::Command;

use crate::PlotError;

const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Debug, Clone)]
pub struct PythonBackend {
    pub bin: String,
    pub timeout: Duration,
}

impl Default for PythonBackend {
    fn default() -> Self {
        Self {
            bin: std::env::var("PP_PYTHON").unwrap_or_else(|_| "python3".into()),
            timeout: DEFAULT_TIMEOUT,
        }
    }
}

impl PythonBackend {
    pub async fn render_code(&self, user_code: &str) -> Result<Vec<u8>, PlotError> {
        let dir = tempfile::tempdir().map_err(|e| PlotError::Render(e.to_string()))?;
        let out = dir.path().join("paperprism-plot.png");

        // Wrap user code: ensure non-interactive backend, override savefig.
        let wrapper = format!(
            r#"
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as _plt

# user code
{user_code}

# Force a save in case the user's code didn't (or saved to a different path).
import os
_target = {out:?}
if os.path.exists(_target):
    pass
else:
    _plt.gcf().savefig(_target, dpi=200, bbox_inches="tight")
"#,
            out = out.to_string_lossy()
        );

        let mut child = Command::new(&self.bin)
            .arg("-")
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .map_err(|e| PlotError::Render(format!("spawn python: {e}")))?;

        if let Some(mut stdin) = child.stdin.take() {
            stdin
                .write_all(wrapper.as_bytes())
                .await
                .map_err(|e| PlotError::Render(format!("write stdin: {e}")))?;
            stdin
                .shutdown()
                .await
                .map_err(|e| PlotError::Render(format!("close stdin: {e}")))?;
        }

        let result = tokio::time::timeout(self.timeout, child.wait_with_output()).await;
        let output = match result {
            Ok(Ok(o)) => o,
            Ok(Err(e)) => return Err(PlotError::Render(format!("python wait: {e}"))),
            Err(_) => return Err(PlotError::Render("python timeout".into())),
        };
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(PlotError::Render(format!(
                "python exit {:?}: {}",
                output.status.code(),
                stderr.lines().take(10).collect::<Vec<_>>().join(" / ")
            )));
        }

        let bytes = tokio::fs::read(&out)
            .await
            .map_err(|e| PlotError::Render(format!("read png: {e}")))?;
        Ok(bytes)
    }

    pub fn render_code_blocking(&self, user_code: &str) -> Result<Vec<u8>, PlotError> {
        // Convenience for sync callers (e.g. CLI). Uses the current tokio
        // runtime if present, otherwise spins up a single-thread one.
        match tokio::runtime::Handle::try_current() {
            Ok(handle) => handle.block_on(self.render_code(user_code)),
            Err(_) => tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(|e| PlotError::Render(e.to_string()))?
                .block_on(self.render_code(user_code)),
        }
    }
}

// Suppress unused warning when not used.
#[allow(dead_code)]
fn _suppress() {
    let _: Option<PathBuf> = None;
}
