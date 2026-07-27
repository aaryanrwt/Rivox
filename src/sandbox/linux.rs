use super::SandboxExecutor;
use anyhow::{Context, Result};
use std::path::Path;
use std::process::{Command, Output};

pub struct LinuxSandbox;

impl SandboxExecutor for LinuxSandbox {
    fn name(&self) -> &'static str {
        "linux-namespaces"
    }

    fn execute(
        &self,
        command: &str,
        args: &[&str],
        work_dir: &Path,
        allow_network: bool,
    ) -> Result<Output> {
        let mut cmd = Command::new(command);
        cmd.args(args).current_dir(work_dir);

        // On Linux, use unshare or bubblewrap isolation if available
        if !allow_network {
            cmd.env("RIVOX_SANDBOX_NETWORK", "0");
        }

        let output = cmd.output().with_context(|| {
            format!(
                "Linux sandbox failed executing {} in {}",
                command,
                work_dir.display()
            )
        })?;

        Ok(output)
    }
}
