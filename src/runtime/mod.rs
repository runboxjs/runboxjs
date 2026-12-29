pub mod bun;
pub mod deno;
pub mod git;
pub mod js_engine;
pub mod npm;
pub mod python;
pub mod shell_builtins;

use crate::error::Result;
use crate::process::ProcessManager;
use crate::shell::Command;
use crate::vfs::Vfs;

#[derive(Debug, Clone)]
pub struct ExecOutput {
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    pub exit_code: i32,
}

impl ExecOutput {
    pub fn stdout_str(&self) -> &str {
        std::str::from_utf8(&self.stdout).unwrap_or("[binary output]")
    }

    pub fn stderr_str(&self) -> &str {
        std::str::from_utf8(&self.stderr).unwrap_or("[binary output]")
    }
}

pub trait Runtime {
    fn name(&self) -> &'static str;
    fn exec(&self, cmd: &Command, vfs: &mut Vfs, pm: &mut ProcessManager) -> Result<ExecOutput>;
}

/// Shared dispatch after each frontend has handled its own parsing and builtins.
pub(crate) fn dispatch(
    cmd: &Command,
    vfs: &mut Vfs,
    pm: &mut ProcessManager,
    state: Option<&mut crate::shell::ShellState>,
) -> Result<ExecOutput> {
    use crate::shell::RuntimeTarget;
    use npm::PackageManagerRuntime;
    match RuntimeTarget::detect(cmd) {
        RuntimeTarget::Shell => match state {
            Some(state) => shell_builtins::ShellBuiltins.exec_with_state(cmd, vfs, pm, state),
            None => shell_builtins::ShellBuiltins.exec(cmd, vfs, pm),
        },
        RuntimeTarget::Bun => bun::BunRuntime.exec(cmd, vfs, pm),
        RuntimeTarget::Git => git::GitRuntime.exec(cmd, vfs, pm),
        RuntimeTarget::Python => python::PythonRuntime.exec(cmd, vfs, pm),
        RuntimeTarget::Npm => PackageManagerRuntime::npm().exec(cmd, vfs, pm),
        RuntimeTarget::Pnpm => PackageManagerRuntime::pnpm().exec(cmd, vfs, pm),
        RuntimeTarget::Yarn => PackageManagerRuntime::yarn().exec(cmd, vfs, pm),
        RuntimeTarget::Curl | RuntimeTarget::Unknown => Err(crate::error::RunboxError::Shell(
            format!("{}: command not found", cmd.program),
        )),
    }
}
