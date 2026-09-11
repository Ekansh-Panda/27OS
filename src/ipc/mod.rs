//! 27OS GENESIS PROTOCOL: The Dawn of Mathematical Certainty.
//! WHY THIS MAKES LINUX OBSOLETE: 
//! Linux relies on heavy, globally accessible system calls where user-space can request 
//! virtually anything, leading to a massive attack surface. 27OS implements Capability-based 
//! IPC. A process CANNOT even formulate a request to another component unless it holds an 
//! unforgeable CapabilityToken for that specific Endpoint. This enforces zero-trust security 
//! at the type-system level, paving the way for mathematically proven access control.

use core::marker::PhantomData;

/// Represents an unforgeable right to send a message to a specific Endpoint.
/// The capability is cryptographically or kernel-enforced in a real implementation.
/// Here, we use Rust's type system to ensure a capability must be owned to send a message.
pub struct CapabilityToken<Target> {
    _target: PhantomData<Target>,
    // In reality, this would contain a capability slot index or unguessable ID
    pub slot_id: usize,
}

/// The content of a message. We use zero-copy by passing ownership of memory regions 
/// or passing register-sized data directly.
pub enum MessagePayload {
    /// Small, fast register-sized payload
    RegisterVal(u64),
    /// A capability being transferred to another process
    GrantCapability(usize),
    /// A zero-copy memory page token (transfers ownership of the page)
    PageTransfer(usize), 
}

pub struct Message {
    pub payload: MessagePayload,
    pub reply_cap: Option<usize>,
}

/// An Endpoint receives messages. A process can only send to an Endpoint if it 
/// possesses a `CapabilityToken` for it.
pub trait Endpoint {
    type Target;

    /// Sends a message to the endpoint.
    /// Notice how it consumes a reference to the `CapabilityToken`, ensuring
    /// the sender is authorized. We pass ownership of the `Message`, enabling
    /// zero-copy message routing.
    fn send(
        &self, 
        cap: &CapabilityToken<Self::Target>, 
        msg: Message
    ) -> Result<(), IpcError>;
}

#[derive(Debug)]
pub enum IpcError {
    InvalidCapability,
    QueueFull,
    TargetDead,
}

/// Example Receiver Process Endpoint
pub struct ProcessEndpoint {
    pub process_id: usize,
}

impl Endpoint for ProcessEndpoint {
    type Target = ProcessEndpoint;

    fn send(
        &self, 
        _cap: &CapabilityToken<Self::Target>, 
        _msg: Message
    ) -> Result<(), IpcError> {
        // Implementation: Route `msg` into the queue of `process_id`
        // Because of Rust's ownership, `msg` is moved here (zero-copy).
        Ok(())
    }
}
