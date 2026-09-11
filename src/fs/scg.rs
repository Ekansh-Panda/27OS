//! 27OS GENESIS PROTOCOL: The Dawn of Mathematical Certainty.
//! 
//! THE SEMANTIC CONCEPT GRAPH (SCG)
//! WHY THIS MAKES LINUX OBSOLETE:
//! Hierarchical file systems (ext4, NTFS) are a relic of the 1970s tape drives.
//! They force data into rigid, mutable folders.
//! 
//! 27OS abolishes "files" and "folders". All data is stored as a mathematically
//! pure Graph of Concepts. A Concept is an immutable node containing data.
//! Nodes are connected by Directed Semantic Edges (Relationships).
//! 
//! Searching for data is no longer a path traversal; it is a semantic graph query.


use spin::Mutex;

// Note: To use alloc types in a no_std environment, we must initialize an allocator.
// Since we have memory::allocator, we assume global_allocator is set up.
// Actually, wait, let me check if `alloc` is configured.
// For now, I'll write a heap-less implementation if alloc isn't strictly available,
// but usually `#![no_std]` kernels configure a basic bump or linked list allocator.
// We'll stick to a fixed-size array-based implementation to be absolutely safe
// and mathematically bounded, true to the 27OS philosophy!

pub type ConceptId = u64;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RelationType {
    /// E.g., This concept was created by another concept (User)
    AuthoredBy,
    /// E.g., This concept is an executable version of another concept (Source)
    CompiledFrom,
    /// General tagging (e.g., "System", "Config")
    TaggedAs,
    /// A generic link
    AssociatedWith,
}

/// A node in the Semantic Concept Graph.
/// In a real system, `payload` would be stored on the TFS (Tessellation File System).
pub struct Concept {
    pub id: ConceptId,
    pub name: [u8; 32], // Fixed size for mathematical bounding
    pub name_len: usize,
    pub payload_lba: u64, // Logical Block Address on TFS
    pub payload_size: u64,
}

pub struct Relationship {
    pub source: ConceptId,
    pub target: ConceptId,
    pub rel_type: RelationType,
}

/// The core Graph engine.
/// We use fixed-capacity arrays to guarantee memory bounds (O(1) allocation).
pub struct ConceptGraph {
    concepts: [Option<Concept>; 1024],
    relationships: [Option<Relationship>; 4096],
    next_concept_id: ConceptId,
    rel_count: usize,
}

impl ConceptGraph {
    pub const fn new() -> Self {
        Self {
            // Using a workaround to initialize an array of Options since Option<T> might not be Copy
            // Wait, Concept isn't Copy. We have to initialize it carefully.
            // Let's use a simple trick or array initialization.
            // In Rust 1.50+, `[const_expr; N]` works if `const_expr` is a const value.
            concepts: [const { None }; 1024],
            relationships: [const { None }; 4096],
            next_concept_id: 1, // 0 is reserved/null
            rel_count: 0,
        }
    }
}

impl Default for ConceptGraph {
    fn default() -> Self {
        Self::new()
    }
}

impl ConceptGraph {

    pub fn add_concept(&mut self, name_str: &str, payload_lba: u64, payload_size: u64) -> Option<ConceptId> {
        if (self.next_concept_id as usize) >= self.concepts.len() {
            return None; // Graph is full
        }

        let id = self.next_concept_id;
        self.next_concept_id += 1;

        let mut name = [0u8; 32];
        let bytes = name_str.as_bytes();
        let name_len = core::cmp::min(bytes.len(), 32);
        name[..name_len].copy_from_slice(&bytes[..name_len]);

        self.concepts[id as usize] = Some(Concept {
            id,
            name,
            name_len,
            payload_lba,
            payload_size,
        });

        Some(id)
    }

    pub fn link(&mut self, source: ConceptId, target: ConceptId, rel_type: RelationType) -> bool {
        if self.rel_count >= self.relationships.len() {
            return false;
        }

        self.relationships[self.rel_count] = Some(Relationship {
            source,
            target,
            rel_type,
        });
        self.rel_count += 1;

        true
    }

    /// Semantic Query: Find all concepts authored by a specific user concept ID.
    /// Returns the count of matches and fills the provided array with ConceptIds.
    pub fn query_authored_by(&self, author_id: ConceptId, out_buf: &mut [ConceptId]) -> usize {
        let mut count = 0;
        for rel in self.relationships.iter().take(self.rel_count).flatten() {
            if rel.rel_type == RelationType::AuthoredBy && rel.target == author_id && count < out_buf.len() {
                out_buf[count] = rel.source;
                count += 1;
            }
        }
        count
    }
}

pub static GRAPH_ENGINE: Mutex<ConceptGraph> = Mutex::new(ConceptGraph::new());

pub fn init() {
    // We create some root concepts.
    let mut graph = GRAPH_ENGINE.lock();
    
    let kernel_concept = graph.add_concept("27OS_KERNEL", 0, 89200).unwrap();
    let author_concept = graph.add_concept("EKANSH_PANDA", 0, 0).unwrap();
    let security_tag = graph.add_concept("TAG:SECURITY", 0, 0).unwrap();

    // Link them together! No folders, just pure semantic meaning.
    graph.link(kernel_concept, author_concept, RelationType::AuthoredBy);
    graph.link(kernel_concept, security_tag, RelationType::TaggedAs);

    crate::serial_println!("[SCG] Semantic Concept Graph initialized.");
    crate::serial_println!("[SCG] '27OS_KERNEL' authored by 'EKANSH_PANDA'.");
}
