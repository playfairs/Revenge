//! Revenge - Core reverse engineering functionality
//! 
//! This module contains the core logic for binary analysis, including:
//! - Binary loading and parsing
//! - Disassembly abstraction
//! - Control flow graph construction
//! - Binary format support (ELF initially)

pub mod loader;
pub mod parser;
pub mod disasm;
pub mod cfg;

// Re-export main types for convenience
pub use loader::{BinaryLoader, BinaryData, BinaryFormat};
pub use parser::{ElfParser, SectionInfo, SymbolInfo};
pub use disasm::{Disassembler, Instruction, InstructionType};
pub use cfg::{ControlFlowGraph, BasicBlock, EdgeType};
