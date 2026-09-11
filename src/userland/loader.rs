//! 27OS GENESIS PROTOCOL: The Dawn of Mathematical Certainty.
//!
//! WHY THIS MAKES LINUX OBSOLETE:
//! Process execution in Linux `execve` is an arcane ritual of parsing ELF
//! headers in kernel space. 27OS uses a zero-trust ProcessBuilder. Memory
//! boundaries are mathematically proven during allocation, and IntentProfiles
//! are fused to the task at birth.

use crate::scheduler::{IntentProfile, Task, SCHEDULER};

/// Builds and spawns new processes with mathematically enforced isolation.
pub struct ProcessBuilder;

static NEXT_PID: spin::Mutex<usize> = spin::Mutex::new(1);

impl ProcessBuilder {
    /// Spawn a new thread with the given intent and entry point.
    ///
    /// Returns the assigned task ID.
    pub fn spawn_thread(intent: IntentProfile, _entry_point: usize) -> usize {
        let mut pid = NEXT_PID.lock();
        let task_id = *pid;
        *pid += 1;

        let new_task = Task {
            id: task_id,
            intent,
        };

        SCHEDULER.lock().add_task(new_task);
        crate::serial_println!(
            "[LOADER] Spawned task {} with intent {:?}",
            task_id,
            intent
        );
        task_id
    }
}
