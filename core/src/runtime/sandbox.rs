//! One container per session (adr/0002-container-per-session.md). Core drives the engine (`docker`, or `podman`
//! with the same arguments) through its CLI as the service account; agents never get the engine's socket.
//!
//! A session's container starts on its first launch (`ensure`), runs `sleep infinity` under the engine's init, and
//! receives the agent through `exec`. It stops when the session sleeps, starts again on the next prompt, and is
//! removed on close. Core reads the container's processes from its cgroup on the host, read-only, and signals them
//! by host PID (CAP_KILL), so freeze, process counts and the disk guard work as for any other workload.
//!
//! Contract (wave 0): signatures only. Bodies land in wave 1; nothing calls them while `sandbox` is unset.
#![allow(dead_code, unused_variables)] // Removed when wave 1 wires every function.

use crate::{
    config::Config,
    workspace::storage::{Policy, Sandbox},
};
use std::{io, path::PathBuf};
use tokio::process::Command;

/// Every container Core starts carries this label, set to its session ID. `clear` finds them by it.
pub const LABEL: &str = "cloudroom.session";

/// A session's container as `ensure` left it: running, with its cgroup found.
#[derive(Clone, Debug, PartialEq)]
pub struct Container {
    pub session: String,
    /// `name(session)`.
    pub name: String,
    /// The session's working directory, mounted at the same path.
    pub directory: PathBuf,
    /// The container's cgroup directory on the host, read-only to Core: `cgroup.procs` and `cgroup.events`.
    pub cgroup: PathBuf,
    /// Host PIDs of the engine's init and its `sleep infinity`: never counted, frozen apart or killed as work.
    pub init: Vec<i32>,
}

/// The container's name: `cloudroom-<session>`, with every character outside `[A-Za-z0-9_.-]` replaced by `-`.
pub fn name(session: &str) -> String {
    todo!()
}

/// The full `run` arguments (after the engine binary) for a session's container: `run -d --init --name ... --label
/// cloudroom.session=<id>`, the limits, the network, the mounts, the image and `sleep infinity`. Separate from
/// `ensure` so tests check them exactly.
pub fn run_args(sandbox: &Sandbox, policy: &Policy, config: &Config, session: &str) -> Vec<String> {
    todo!()
}

/// Creates the session's container, or starts it when it exists stopped, and returns it running. Called by the session
/// manager before it takes its lock for a launch; slow when the engine is.
pub async fn ensure(sandbox: &Sandbox, config: &Config, session: &str) -> io::Result<Container> {
    todo!()
}

/// `command`, rewritten to run inside the container: the engine with `exec -i [-t] -u <agent_uid>:<agent_gid> -w
/// <cwd> -e NAME... <container> <program> <args>`. Variables are passed by name only and set on the engine's own
/// process, so no secret appears on a command line. Stdio is piped and `kill_on_drop` set as `runtime::command` does;
/// a terminal sets its own after. `tty` adds `-t`.
pub fn exec(
    sandbox: &Sandbox,
    policy: &Policy,
    container: &Container,
    command: &Command,
    tty: bool,
) -> io::Result<Command> {
    todo!()
}

/// Host PIDs of the container's processes, without `init`.
pub fn pids(container: &Container) -> io::Result<Vec<i32>> {
    todo!()
}

/// Freezes (`pause`) or thaws (`unpause`) the whole container through the engine.
pub async fn pause(sandbox: &Sandbox, container: &Container, paused: bool) -> io::Result<()> {
    todo!()
}

/// SIGKILLs every process but `init` by host PID. Synchronous, for `Workload::terminate` and `Drop`.
pub fn kill(container: &Container) -> io::Result<()> {
    todo!()
}

/// Stops the session's container (`stop`), when it exists: the session sleeps. Its files stay.
pub async fn stop(sandbox: &Sandbox, session: &str) -> io::Result<()> {
    todo!()
}

/// Removes the session's container (`rm -f`), when it exists: the session closed or was archived.
pub async fn remove(sandbox: &Sandbox, session: &str) -> io::Result<()> {
    todo!()
}

/// At Core's start: stops every labelled container, and removes those whose session is not in `keep`.
pub async fn clear(sandbox: &Sandbox, keep: &[String]) -> io::Result<()> {
    todo!()
}
