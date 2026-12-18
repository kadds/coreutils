// This file is part of the uutils coreutils package.
//
// For the full copyright and license information, please view the LICENSE
// file that was distributed with this source code.

#[cfg(unix)]
pub use self::unix::{
    //stdin_is_bad_fd, stdin_is_pipe_or_fifo, supports_pid_checks, Pid, ProcessChecker,
    supports_pid_checks,
    Pid,
    ProcessChecker,
};

#[cfg(windows)]
pub use self::windows::{supports_pid_checks, Pid, ProcessChecker};

#[cfg(unix)]
mod unix;

#[cfg(windows)]
mod windows;

#[cfg(target_os = "naos")]
pub type Pid = i32;

#[cfg(target_os = "naos")]
pub struct ProcessChecker;
#[cfg(target_os = "naos")]
impl ProcessChecker {
    pub fn new(_: Pid) -> Self { Self }
    pub fn is_dead(&mut self) -> bool { false }
}
#[cfg(target_os = "naos")]
pub fn supports_pid_checks(_: Pid) -> bool { false }
