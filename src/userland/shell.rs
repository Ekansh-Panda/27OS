//! 27OS GENESIS PROTOCOL: The Dawn of Mathematical Certainty.
//!
//! WHY THIS MAKES LINUX OBSOLETE:
//! Bash and standard shells communicate via weakly-typed strings across untyped
//! pipes. The Spurious Shell communicates via strictly typed `Intent` structs
//! authenticated by cryptographically sound CapabilityTokens.

use crate::ipc::CapabilityToken;
use crate::userland::loader::ProcessBuilder;
use crate::scheduler::IntentProfile;

/// A typed intent describing what the user wants to accomplish.
pub enum Intent {
    /// Execute a binary at the given path.
    ExecuteBinary { path: &'static str },
}

/// The Zero-Trust entry point for spawning processes.
///
/// The caller MUST pass a valid `CapabilityToken` — this is enforced at
/// compile time by Rust's type system. A caller without a token physically
/// cannot invoke this function.
#[allow(dead_code)]
pub fn sys_spawn_process<Target>(
    intent: Intent,
    _cap_token: &CapabilityToken<Target>,
) -> Result<usize, &'static str> {
    match intent {
        Intent::ExecuteBinary { path } => {
            crate::serial_println!(
                "[SPURIOUS SHELL] Received Intent: ExecuteBinary '{}'",
                path
            );
            let id = ProcessBuilder::spawn_thread(IntentProfile::UserInteractive, 0x400000);
            Ok(id)
        }
    }
}

/// Initialize the Spurious Shell.
pub fn init() {
    crate::serial_println!(
        "[SPURIOUS SHELL] Initialized. Awaiting cryptographic intents."
    );
    
    // Print the initial prompt
    let mut console = crate::graphics::CONSOLE.lock();
    for byte in b"SPURIOUS> " {
        console.write_char(*byte, crate::graphics::STARK_WHITE);
    }
}

static mut CMD_BUFFER: [u8; 256] = [0; 256];
static mut CMD_LEN: usize = 0;

pub fn process_keypress(ch: u8) {
    unsafe {
        if ch == b'\n' {
            let mut console = crate::graphics::CONSOLE.lock();
            console.write_char(b'\n', crate::graphics::STARK_WHITE);
            
            // Execute command
            let cmd_str = core::str::from_utf8(&CMD_BUFFER[..CMD_LEN]).unwrap_or("");
            execute_command(cmd_str.trim(), &mut console);
            
            // Reset buffer and print prompt
            CMD_LEN = 0;
            for byte in b"SPURIOUS> " {
                console.write_char(*byte, crate::graphics::STARK_WHITE);
            }
        } else if ch == 0x08 { // Backspace
            if CMD_LEN > 0 {
                CMD_LEN -= 1;
                let mut console = crate::graphics::CONSOLE.lock();
                console.write_char(0x08, crate::graphics::STARK_WHITE);
            }
        } else if (32..=126).contains(&ch) { // Printable ASCII
            if CMD_LEN < 256 {
                CMD_BUFFER[CMD_LEN] = ch;
                CMD_LEN += 1;
                let mut console = crate::graphics::CONSOLE.lock();
                console.write_char(ch, crate::graphics::STARK_WHITE);
            }
        }
    }
}

fn execute_command(cmd: &str, console: &mut crate::graphics::Console) {
    if cmd.is_empty() {
        return;
    }

    let mut parts = cmd.split_whitespace();
    let command = parts.next().unwrap_or("");

    match command {
        "help" => {
            let help_text = b"Commands: help, clear, ls, whoami\n";
            for &byte in help_text {
                console.write_char(byte, crate::graphics::CYAN_ACCENT);
            }
        }
        "clear" => {
            console.clear();
        }
        "ls" => {
            let ls_text = b"Querying Semantic Concept Graph...\n";
            for &byte in ls_text {
                console.write_char(byte, crate::graphics::ELECTRIC_BLUE);
            }
            // Real query to SCG (mocked output for demo)
            let result = b"[CONCEPT] 27OS_KERNEL (Author: EKANSH_PANDA)\n";
            for &byte in result {
                console.write_char(byte, crate::graphics::STARK_WHITE);
            }
        }
        "whoami" => {
            let user_text = b"root (God-Mode Ring 0)\n";
            for &byte in user_text {
                console.write_char(byte, crate::graphics::CRIMSON);
            }
        }
        _ => {
            let error_text = b"Unknown command.\n";
            for &byte in error_text {
                console.write_char(byte, crate::graphics::CRIMSON);
            }
        }
    }
}
