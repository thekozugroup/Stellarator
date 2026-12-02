//! The thread that forks every command.
//!
//! The shell gets `PR_SET_PDEATHSIG`, so that it dies with Stellarator. The kernel sends that
//! signal when the *thread* that forked the child ends, not when the process does. A runtime's
//! worker thread can end long before the runtime: `block_in_place` hands the worker's place to a
//! new thread and sends the old one to the blocking pool, which ends it after its keep-alive (10 s
//! by default). A command forked on such a thread was killed then. So every command is forked
//! here, on one thread that never ends while the process lives.

use std::io;
use std::sync::mpsc::Sender;
use std::sync::OnceLock;

type Job = Box<dyn FnOnce() + Send>;

/// The thread's queue; `None` when the thread could not be started.
fn queue() -> Option<&'static Sender<Job>> {
    static QUEUE: OnceLock<Option<Sender<Job>>> = OnceLock::new();
    QUEUE
        .get_or_init(|| {
            let (sender, receiver) = std::sync::mpsc::channel::<Job>();
            std::thread::Builder::new()
                .name("shell-spawner".into())
                .stack_size(512 * 1024)
                // The sender is kept in a static, so `recv` never fails and the loop never ends.
                .spawn(move || {
                    while let Ok(job) = receiver.recv() {
                        job();
                    }
                })
                .ok()?;
            Some(sender)
        })
        .as_ref()
}

fn unavailable() -> io::Error {
    io::Error::other("the thread that starts commands could not be started")
}

/// Runs `work` on the spawner thread and returns what it returned.
fn on_spawner<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> io::Result<std::sync::mpsc::Receiver<T>> {
    let (sender, receiver) = std::sync::mpsc::sync_channel(1);
    let job: Job = Box::new(move || {
        let _ = sender.send(work());
    });
    queue().ok_or_else(unavailable)?.send(job).map_err(|_| unavailable())?;
    Ok(receiver)
}

/// Starts `command` on the spawner thread, registered with the caller's runtime.
pub(crate) async fn spawn(mut command: tokio::process::Command) -> io::Result<tokio::process::Child> {
    let runtime = tokio::runtime::Handle::current();
    let (sender, receiver) = tokio::sync::oneshot::channel();
    let job: Job = Box::new(move || {
        let _entered = runtime.enter();
        let spawned = command.spawn();
        drop(command);
        if let Err(Ok(child)) = sender.send(spawned) {
            // The caller is gone (its run was dropped meanwhile): the shell goes with its group.
            if let Some(pid) = child.id() {
                super::kill_group(pid);
            }
        }
    });
    queue().ok_or_else(unavailable)?.send(job).map_err(|_| unavailable())?;
    receiver.await.map_err(|_| unavailable())?
}

/// [`spawn`] without a runtime, for the self-test.
pub(crate) fn spawn_blocking(mut command: std::process::Command) -> io::Result<std::process::Child> {
    on_spawner(move || command.spawn())?.recv().map_err(|_| unavailable())?
}
