//! Starting threads: the one home of `std::thread`.
//!
//! A thread that builds or loads things while the game plays must give way to
//! the frame: start it with `engine::parallel::spawn_background` (or `Job`),
//! which lowers its priority first. Every other thread (a server, the
//! network, sound, saving, a worker something waits for) starts with
//! [`service`], at normal priority. The build refuses `std::thread::spawn`
//! and `std::thread::Builder` anywhere else, so each new thread makes that
//! choice in the open.

use std::thread::JoinHandle;

/// Starts `work` on a new thread named `name`, at normal priority.
///
/// # Errors
/// When the system has no thread to give.
pub fn service<T: Send + 'static>(
    name: impl Into<String>,
    work: impl FnOnce() -> T + Send + 'static,
) -> std::io::Result<JoinHandle<T>> {
    std::thread::Builder::new().name(name.into()).spawn(work)
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_service_thread_has_its_name_and_gives_its_result() {
        let t = super::service("teller", || std::thread::current().name().map(String::from));
        assert_eq!(t.unwrap().join().unwrap().as_deref(), Some("teller"));
    }
}
