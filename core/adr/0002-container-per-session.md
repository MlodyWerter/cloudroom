# 0002 — One container per session

Status: proposed (issue #202)

## Context

A self-hosted Core runs every session's agent as one account, `cloudroom-agent`. Sessions share processes, `/tmp`, the one virtual screen and every project folder. Hosted Cloudroom gives each thread its own sandbox, and a self-hoster who wants the same has no way to get it.

## Decision

With a `sandbox` entry in `storage.json`, Core runs each session's agent in its own Docker or Podman container, keyed by session ID. Off by default; without the entry nothing changes.

- Core drives the engine's CLI as its service account (`cloudroom`, in the `docker` group for Docker, or rootful Podman). Agents never get the engine's socket: it is never mounted, and the agent account is not in the group. Rootless Podman is refused: it remaps the agent's UID and hides containers from Core's cgroup.
- One container per session, named `cloudroom-<session ID>` and labelled `cloudroom.session`. It is created on the first launch, runs `sleep infinity` under the engine's init, and receives the agent with `exec` as the host's agent UID and GID. It stops when the session sleeps, starts on the next prompt, and is removed on close or archive. At Core start, labelled containers are stopped and those without a live session removed. At shutdown they keep running until that next start.
- Core, its queue, journal, API and the engine stay on the host. Core keeps the `exec` process's stdin and stdout as it keeps a harness's today.
- Killing `exec`'s client does not kill what runs inside. So Core tracks the container's processes on the host through its cgroup (world-readable `cgroup.procs`, `cgroup.events`) and signals them by host PID with the `CAP_KILL` it already has. Freeze uses the engine's `pause`, confirmed in `cgroup.events`. Core cannot read other accounts' `environ`, so each workload is told apart by a marker in its command line.
- Mounts keep the host's paths, so every path Core gives the agent stays true: the session folder, the whole agent home, `/run/cloudroom` (read-only), the Core binary as `room-cli` (read-only file), `cache_dir`, and harness homes and binaries outside the agent home.
- Agent variables reach `exec` by name, so no secret appears on a command line.

## Consequences

- **Isolated:** project files of other sessions, processes, `/tmp`, and the screen (each container has its own, so computer use gets one `:99` per session). Limits (`memory`, `cpus`, `pids`) apply per container.
- **Not isolated:** the agent home, with every login, is mounted into every container. A compromised thread can still read agent tokens, and can write the shared home, `cache_dir` and its own session folder. The container also gives the agent sudo inside it. This is not a boundary against a hostile thread's credentials; it is a boundary for files, processes, `/tmp` and the screen. It adds to [ADR 0001](0001-accept-privileged-core-service.md)'s accepted risk: `docker` group membership is root on the host, and Core holds it.
- **Previews:** a container on the default bridge network has its own loopback, so Core dials the container's IP. A server must listen on `0.0.0.0`; one on `127.0.0.1` is refused with a clear error. Only tunnel mode works; SSH-mode previews refuse container servers.
- **OpenClaw** is refused: its gateway runs every session's tools on the host.
- **Terminals** of a session run in its container; terminals without a session stay on the host. Core's own probes and logins also stay on the host.
- **Settings are set at creation** and labelled with their hash. A stopped container whose settings changed is made again on its next start, losing what the agent installed outside its folders; a running one keeps its own until it stops. `update.py` builds each release's image before the swap and points `storage.json` at it.
- **Unverified:** Chromium under Docker's default seccomp profile, and a run against a real engine.
