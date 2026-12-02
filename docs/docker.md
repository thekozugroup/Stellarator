# Running Stellarator in Docker

Stellarator ships as one image (`stellarator:latest`): a single Rust binary that serves the web UI
and the API on container port 8080, on a Debian slim base, running as a non-root user. The web UI
is the desktop app's interface compiled to WebAssembly (`app/`, `nsh package --target web`),
embedded in the binary. It has no sign-in. Do not expose it to the internet.

## Quick start

```sh
git clone <repo-url> Stellarator && cd Stellarator
docker compose up -d --build
```

Open http://localhost:8080. Set `STELLARATOR_PORT` to use another host port:

```sh
STELLARATOR_PORT=8108 docker compose up -d
```

Check it: `curl localhost:8080/api/health` returns `{"ok":true,"version":"..."}`.

To try it without a GPU, start the mock model server too and add an endpoint with base URL
`http://mock:9100/v1`:

```sh
docker compose --profile mock up -d
```

The mock also serves a small MCP server at `http://mock:9100/mcp`, for trying runs with tools (see
[tools.md](tools.md#try-it-with-the-mock)).

## DGX Spark and other model servers on the same machine

The container reaches the host as `host.docker.internal` (compose maps it to the host gateway).
Use these base URLs when you add an endpoint:

| Server | Base URL |
| --- | --- |
| vLLM (`--port 8000`) | `http://host.docker.internal:8000/v1` |
| SGLang (`--port 30000`) | `http://host.docker.internal:30000/v1` |
| llama.cpp `llama-server` (`--port 8080`) | `http://host.docker.internal:8080/v1` |
| Ollama | `http://host.docker.internal:11434/v1` |
| NVIDIA NIM, TensorRT-LLM `trtllm-serve` | OpenAI-compatible; use the port you published, same pattern |

The model server must listen on `0.0.0.0` (vLLM and SGLang: `--host 0.0.0.0`). A server bound to
`127.0.0.1` is not reachable through `host.docker.internal`. If you cannot rebind it, use host
networking (below). A model server in another container: put both on one Docker network and use
its service name, for example `http://vllm:8000/v1`.

The image is multi-arch. The DGX Spark is linux/arm64 and builds natively with
`docker compose build`; no flags are needed.

## Network modes

- **Bridge (default).** Stellarator is published on `STELLARATOR_PORT`. Model servers on the host
  are reached at `host.docker.internal`.
- **Host network.** In `docker-compose.yml`, remove `ports` and `extra_hosts` from the
  `stellarator` service and uncomment `network_mode: host`. The app then listens on host port
  8080 (`STELLARATOR_PORT` is ignored) and reaches a server bound to `127.0.0.1` at
  `http://127.0.0.1:8000/v1`. Use this only when the model server cannot listen on `0.0.0.0`.
  Host networking works on Linux only.

## Environment variables

| Variable | Default | Meaning |
| --- | --- | --- |
| `STELLARATOR_PORT` | `8080` | Host port (compose only). Container port is always 8080. |
| `HF_TOKEN` | empty | Hugging Face token for gated or private datasets and for Hub export. Read from your shell or a `.env` file next to `docker-compose.yml`. A token saved in the app settings is used only when this is empty. |
| `STELLARATOR_DATA_DIR` | `/data` | Where the SQLite database and uploads live. Declared as a volume. |
| `STELLARATOR_BIND` | `0.0.0.0:8080` | Address the server listens on inside the container. |
| `RUST_LOG` | `info` | Log level (`warn` for quieter logs, `debug` to trace requests). |
| `STELLARATOR_ALLOW_STDIO_MCP` | unset | `1` allows stdio MCP servers, which run commands inside the container. Unset, only HTTP MCP servers can be added. See below. |
| `STELLARATOR_ALLOW_SHELL` | unset | `1` allows runs in the REPL format to run shell commands inside the container, in a sandbox, and to copy a workspace template. Unset, such runs are refused. See below. |
| `STELLARATOR_ALLOW_SHELL_NETWORK` | unset | With `STELLARATOR_ALLOW_SHELL=1`: `1` also allows such commands the network (`network: true`), which reaches Stellarator's own API in the container. Unset, runs with the network on are refused. See below. |
| `STELLARATOR_MAX_COMMANDS` | 4 per processor, at least 8 | The most shell commands of REPL runs that run at once in the container, over all runs (1 to 4096). One run has at most 2 per processor, at least 4. |

## MCP servers (tools)

Runs can call tools from MCP servers ([tools.md](tools.md)). In the container:

- **HTTP MCP servers** work as they are. A server on the host is at
  `http://host.docker.internal:<port>/mcp`, like a model server.
- **Stdio MCP servers** start a command, and the container has no sign-in, so they are refused
  unless you set `STELLARATOR_ALLOW_STDIO_MCP=1` (in `docker-compose.yml` under `environment`, or
  `-e` with `docker run`). Do this only on a trusted network. The command runs inside the container,
  which has no Node.js, Python or Docker client: `npx` and `uvx` servers need an image that adds
  them. Running the MCP server outside the container and adding it over HTTP is usually simpler.

## The shell of REPL runs

A run in the REPL format ([tools.md](tools.md#the-repl-format)) lets the model run shell commands.
In the container they run as in any Stellarator: each sample in a folder of its own under
`/var/tmp/stellarator`, inside the Linux sandbox of [shell-sandbox.md](shell-sandbox.md) (Landlock
and seccomp), with no network unless the run turns it on. The container has no sign-in, so the
shell needs the operator's opt-in:

```sh
STELLARATOR_ALLOW_SHELL=1 docker compose up -d
```

Do this only on a trusted network. Without it, runs with the shell or a workspace template are
refused with an explanation, and REPL runs with the file helpers and MCP tools alone work.

A run whose commands have the network (`network: true`) needs a second opt-in:

```sh
STELLARATOR_ALLOW_SHELL=1 STELLARATOR_ALLOW_SHELL_NETWORK=1 docker compose up -d
```

The sandbox does not filter where a command connects. With the network on, a command in the
container reaches:

| Address | What is there |
| --- | --- |
| `127.0.0.1:8080`, the container's own loopback | Stellarator's API, which has no sign-in: a command can read the settings and every run's samples (which then go into this run's data) and call the endpoints that change things |
| `host.docker.internal` and the bridge's gateway (`172.17.0.1` by default) | The host's services that listen on the bridge or on all addresses, model servers among them |
| Other containers on the same Docker network | Their services, by name (`mock` in `docker-compose.yml`) |
| The host's local network, and on a cloud machine its metadata service (`169.254.169.254`) | Other computers and devices; the metadata service can hand out the machine's credentials |
| The internet | As the container reaches it |

With `network_mode: host` the container's loopback is the host's, so a command reaches every
service of the host that listens on `127.0.0.1`. Without `STELLARATOR_ALLOW_SHELL_NETWORK=1`, a
run with the network on is refused with 403 and the reason; `GET /api/settings` reports the
switch as `shell.network_allowed`. A token for the API in server mode would close the first row;
Stellarator does not have one yet ([tools.md](tools.md#what-a-command-with-the-network-reaches)).

Whether the sandbox works depends on the host's kernel and the container's settings, not on the
image. Ask the image:

```sh
docker run --rm stellarator:latest stellarator-server shell-check
```

It prints which sandbox it found, runs two commands through it in a workspace, and exits 0 only if
they ran. `GET /api/settings` reports the same under `shell`; a sandbox that is there but did not
pass the startup check (the `--read-only` row below) is `available: false` with `mechanism: none`
and the check's reason.

| Container | Commands run |
| --- | --- |
| Default settings (default seccomp profile, the image's user, no added capabilities) | yes, on a host with Linux 6.2 or later and Landlock |
| `--cap-drop ALL --security-opt no-new-privileges` | yes: the sandbox needs no capability |
| `--read-only` | no: workspaces need `/var/tmp`, and the startup check `/tmp`. Add `--tmpfs /tmp --tmpfs /var/tmp:mode=1777` (or a volume at `/var/tmp`) and they run |
| A seccomp profile that refuses `landlock_create_ruleset`, `landlock_add_rule` or `landlock_restrict_self` (a custom profile, or an old Docker's default) | no: "Landlock cannot be used: Operation not permitted". Use a profile that allows the three calls |
| A host kernel before Linux 6.2, or without Landlock in its `lsm=` list | no: the reason names the kernel |
| Docker Desktop on macOS or Windows | as its Linux virtual machine's kernel allows; `shell-check` says |

Measured with Docker 29.9.2 on Linux 6.18, and in CI on GitHub's `ubuntu-latest` runner
(`.github/workflows/docker.yml` builds the image and runs `shell-check` in it with the first
three rows' settings). Nothing in the sandbox is loosened for containers: where it cannot be set
up, commands do not run.

The commands a model can run are the ones the image has: bash and Debian's base tools. There is no
git, Python, Node.js or compiler. For runs that need them, build an image that adds them:

```dockerfile
FROM stellarator:latest
USER root
RUN apt-get update && apt-get install -y --no-install-recommends git python3 ripgrep && rm -rf /var/lib/apt/lists/*
USER stellarator
```

A workspace template is a folder inside the container: mount it (`-v /path/on/host:/templates/demo:ro`)
and give `/templates/demo` as the run's `workspace_template`. Workspaces live in the container's
own file system and are deleted with their samples; they are not in the data volume.

## Data, backup and restore

All state is in the named volume `stellarator-data`, mounted at `/data`. Stop the app first so the
database is not written during the copy.

```sh
docker compose stop stellarator

# back up
docker run --rm -v stellarator-data:/data -v "$PWD":/backup alpine \
  tar czf /backup/stellarator-data.tgz -C /data .

# restore (into an empty volume)
docker run --rm -v stellarator-data:/data -v "$PWD":/backup alpine \
  sh -c 'tar xzf /backup/stellarator-data.tgz -C /data && chown -R 10001:10001 /data'

docker compose start stellarator
```

Compose prefixes volume names with the project name, so the volume may be called
`stellarator_stellarator-data`; check with `docker volume ls`. `docker compose down` keeps the
volume. `docker compose down -v` deletes it and all runs.

The container runs as UID 10001. When you bind-mount a host directory at `/data` instead of the
volume, make it writable by that UID.

## Upgrading

```sh
git pull
docker compose up -d --build
```

The volume is kept and the database is migrated on start. Back up first if the run data matters.
Runs that were in progress when the container stopped are recovered on start.

## Notes

- Run one container per data volume. The run engine and import jobs keep live state in the
  process, so do not scale the service. A second process on the same volume stops at start with
  "Another Stellarator is already using the data folder".
- Building the image compiles the app's interface twice: natively, to describe its screens, and to
  WebAssembly. The first build takes longer than the server alone; later builds reuse BuildKit's
  cache.
- The health check is the binary itself (`stellarator-server healthcheck`); the image has no curl.
- Third-party notices: the licenses of the code in the image's binaries and in the web UI are in
  `/usr/share/doc/stellarator/THIRD-PARTY-NOTICES.md`, and in the web UI under Settings > About >
  Licenses. `docker run --rm stellarator:latest stellarator-server notices` prints them. The
  Debian packages of the base image keep theirs in `/usr/share/doc/<package>/copyright`.
  [desktop.md](desktop.md#third-party-notices) says how the file is made.
- A data volume made by the earlier Python image opens as is: the database is upgraded in place.
- Stopping the container pauses in-flight requests; check the run page after a restart.
- Behind a TLS-intercepting proxy, pass its CA bundle at build time:
  `docker buildx build --secret id=ca,src=/path/ca.pem -t stellarator:latest .`
- Cross-build for another architecture: `docker buildx build --platform linux/arm64 -t stellarator:latest .`
  (needs QEMU/binfmt on the build machine).
