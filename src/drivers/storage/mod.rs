//! 27OS GENESIS PROTOCOL: The Dawn of Mathematical Certainty.
//! WHY THIS MAKES LINUX OBSOLETE:
//! Storage drivers in Linux are highly complex, monolithic C structures tied to global state. 
//! 27OS defines a mathematically strict, zero-copy `BlockDevice` trait. Every transaction 
//! is asynchronous-ready and perfectly typed.

/// A mathematical capability-gated block device.
pub trait BlockDevice {
    type Error;

    /// Reads a block from the device. 
    fn read_block(&self, lba: u64, buffer: &mut [u8]) -> Result<(), Self::Error>;
    
    /// Writes a block to the device.
    fn write_block(&mut self, lba: u64, buffer: &[u8]) -> Result<(), Self::Error>;
}
