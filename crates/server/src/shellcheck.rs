//! `stellarator-server shell-check`: whether this machine (or this container) can run the shell
//! commands of runs in the `repl` format, printed as a report. It asks `crates/shell` which
//! sandbox it has, then runs two commands as a run would: in a workspace, through the sandbox.
//! The check passes only when both ran.
//!
//! In a container this is the way to learn whether the host and the container's settings let the
//! sandbox work (docs/docker.md, "The shell of REPL runs").

use std::time::Duration;

use stellarator_core::schemas::ShellSupportOut;
use stellarator_shell::{Mechanism, RunOptions, Support, WorkspaceOptions, Workspaces};

/// What `GET /api/settings` says about the shell: the sandbox this computer has and whether the
/// settings allow runs to use it (`allowed`) and to give commands the network (`network_allowed`).
/// A sandbox that is there but failed its self-test is reported as `none`: commands cannot run.
pub fn support_out(support: &Support, allowed: bool, network_allowed: bool) -> ShellSupportOut {
    let mechanism = match support.mechanism {
        _ if !support.available => "none",
        Mechanism::Landlock { .. } => "landlock",
        Mechanism::Seatbelt => "seatbelt",
        Mechanism::None => "none",
    };
    ShellSupportOut {
        available: support.available,
        mechanism: mechanism.to_string(),
        reason: support.reason.clone(),
        notes: support.notes.clone(),
        allowed,
        network_allowed: allowed && network_allowed,
    }
}

/// The sandbox's rules that hold here, by name.
fn enforced(support: &Support) -> Vec<&'static str> {
    let e = &support.enforces;
    [
        (e.writes_confined, "writes confined to the workspace"),
        (e.reads_confined, "reads confined to the workspace and the system's programs"),
        (e.network_blocked, "no network unless a run turns it on"),
        (e.signals_confined, "signals reach the command's own processes only"),
        (e.process_tree_killed, "every process of a command ends with it"),
        (e.system_v_closed, "System V shared memory closed"),
        (e.cpu_time, "processor time limited"),
        (e.memory, "memory limited"),
        (e.processes, "number of processes limited"),
        (e.threads, "number of threads limited"),
        (e.file_size, "file size limited"),
        (e.open_files, "open files limited"),
    ]
    .into_iter()
    .filter_map(|(on, name)| on.then_some(name))
    .collect()
}

/// The report, and whether commands can run here. `allowed` and `network_allowed` are the
/// operator's switches (STELLARATOR_ALLOW_SHELL, STELLARATOR_ALLOW_SHELL_NETWORK).
pub async fn report(allowed: bool, network_allowed: bool) -> (String, bool) {
    let support = tokio::task::spawn_blocking(|| stellarator_shell::support().clone())
        .await
        .unwrap_or_else(|e| Support {
            available: false,
            mechanism: Mechanism::None,
            reason: Some(format!("the check stopped: {e}")),
            enforces: Default::default(),
            notes: Vec::new(),
        });
    let mut lines = vec!["Stellarator shell check".to_string(), String::new()];
    lines.push(format!("Commands can run here: {}", if support.available { "yes" } else { "no" }));
    lines.push(format!(
        "Sandbox: {}",
        match support.mechanism {
            Mechanism::Landlock { abi } => format!("Landlock (ABI {abi}), seccomp and a supervisor thread"),
            Mechanism::Seatbelt => "Seatbelt (sandbox-exec)".to_string(),
            Mechanism::None => "none".to_string(),
        }
    ));
    if let Some(reason) = &support.reason {
        lines.push(format!("Reason: {reason}"));
    }
    let rules = enforced(&support);
    if !rules.is_empty() {
        lines.push("Enforced:".to_string());
        lines.extend(rules.iter().map(|r| format!("- {r}")));
    }
    if !support.notes.is_empty() {
        lines.push("Notes:".to_string());
        lines.extend(support.notes.iter().map(|n| format!("- {n}")));
    }
    let mut ok = support.available;
    if support.available {
        // As a run does it: a workspace, then commands through the sandbox.
        match try_commands().await {
            Ok(seen) => lines.extend(seen),
            Err(why) => {
                ok = false;
                lines.push(format!("A command in a workspace: failed ({why})"));
            }
        }
    }
    lines.push(String::new());
    lines.push(format!(
        "Runs may use the shell (STELLARATOR_ALLOW_SHELL=1 in server mode): {}",
        if allowed { "yes" } else { "no, the operator has not allowed it" }
    ));
    lines.push(format!(
        "Runs may give commands the network (STELLARATOR_ALLOW_SHELL_NETWORK=1 as well): {}",
        if allowed && network_allowed {
            "yes; such a command also reaches this machine's own services"
        } else {
            "no, the operator has not allowed it"
        }
    ));
    lines.push(if ok {
        "Result: the sandbox works here.".to_string()
    } else {
        "Result: commands cannot run here. Runs in the repl format need the shell turned off.".to_string()
    });
    (lines.join("\n") + "\n", ok)
}

/// Runs commands in a workspace and says what they saw; Err is why one did not run as it should.
async fn try_commands() -> Result<Vec<String>, String> {
    let workspaces = tokio::task::spawn_blocking(Workspaces::open_default).await.map_err(|e| e.to_string())?.map_err(|e| e.to_string())?;
    let workspace = {
        let workspaces = workspaces.clone();
        tokio::task::spawn_blocking(move || workspaces.create(&WorkspaceOptions::default())).await.map_err(|e| e.to_string())?.map_err(|e| e.to_string())?
    };
    let options = RunOptions { timeout: Duration::from_secs(20), ..RunOptions::default() };
    let inside = workspace.run("echo inside > probe.txt && cat probe.txt && pwd", &options).await.map_err(|e| e.to_string())?;
    let expected = format!("inside\n{}\n", workspace.path().display());
    if inside.exit_code != Some(0) || inside.stdout.text != expected {
        return Err(format!("it exited with {:?} and printed {:?} and {:?}", inside.exit_code, inside.stdout.text, inside.stderr.text));
    }
    // What must fail: a write outside the workspace.
    let outside = workspace
        .run("echo x > /var/tmp/stellarator-shell-check-outside.txt; echo write:$?", &options)
        .await
        .map_err(|e| e.to_string())?;
    let _ = std::fs::remove_file("/var/tmp/stellarator-shell-check-outside.txt");
    let wrote = outside.stdout.text.contains("write:0");
    let mut lines = vec![
        format!("A command in a workspace: ran ({})", workspace.path().display()),
        format!("A write outside the workspace: {}", if wrote { "NOT refused" } else { "refused" }),
    ];
    if wrote {
        return Err("a command wrote outside its workspace".into());
    }
    lines.push(format!("Workspaces are in: {}", workspaces.base().display()));
    Ok(lines)
}
