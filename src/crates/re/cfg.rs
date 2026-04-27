use anyhow::Result;
use petgraph::{graph::Graph, Directed};
use std::collections::{HashMap, HashSet};

use super::{Instruction, InstructionType};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EdgeType {
    Unconditional,
    ConditionalTrue,
    ConditionalFalse,
    Call,
    Return,
    Fallthrough,
}

#[derive(Debug, Clone)]
pub struct BasicBlock {
    pub id: usize,
    pub start_address: u64,
    pub end_address: u64,
    pub instructions: Vec<Instruction>,
    pub has_jump: bool,
    pub has_conditional_jump: bool,
    pub has_call: bool,
    pub has_return: bool,
}

impl BasicBlock {
    pub fn new(id: usize, start_address: u64) -> Self {
        Self {
            id,
            start_address,
            end_address: start_address,
            instructions: Vec::new(),
            has_jump: false,
            has_conditional_jump: false,
            has_call: false,
            has_return: false,
        }
    }

    pub fn add_instruction(&mut self, instruction: Instruction) {
        self.end_address = instruction.address;
        
        match instruction.instruction_type {
            InstructionType::Jump => self.has_jump = true,
            InstructionType::ConditionalJump => self.has_conditional_jump = true,
            InstructionType::Call => self.has_call = true,
            InstructionType::Return => self.has_return = true,
            _ => {}
        }
        
        self.instructions.push(instruction);
    }

    pub fn size(&self) -> usize {
        self.instructions.iter().map(|instr| instr.size as usize).sum()
    }

    pub fn last_instruction(&self) -> Option<&Instruction> {
        self.instructions.last()
    }

    pub fn can_fallthrough(&self) -> bool {
        if let Some(last) = self.last_instruction() {
            !matches!(last.instruction_type, 
                InstructionType::Jump | 
                InstructionType::Return |
                InstructionType::ConditionalJump
            )
        } else {
            true
        }
    }
}

#[derive(Debug, Clone)]
pub struct ControlFlowGraph {
    graph: Graph<BasicBlock, EdgeType, Directed>,
    address_to_block: HashMap<u64, petgraph::graph::NodeIndex>,
    entry_point: Option<u64>,
    function_name: Option<String>,
}

impl ControlFlowGraph {
    pub fn new() -> Self {
        Self {
            graph: Graph::new(),
            address_to_block: HashMap::new(),
            entry_point: None,
            function_name: None,
        }
    }

    pub fn with_name(name: impl Into<String>) -> Self {
        let mut cfg = Self::new();
        cfg.function_name = Some(name.into());
        cfg
    }

    pub fn from_instructions(instructions: Vec<Instruction>, entry_point: Option<u64>) -> Result<Self> {
        let mut cfg = Self::new();
        cfg.entry_point = entry_point;

        if instructions.is_empty() {
            return Ok(cfg);
        }

        let basic_blocks = cfg.build_basic_blocks(instructions)?;
        
        for block in basic_blocks {
            let node_index = cfg.graph.add_node(block.clone());
            
            for instr in &block.instructions {
                cfg.address_to_block.insert(instr.address, node_index);
            }
        }

        cfg.build_edges()?;

        Ok(cfg)
    }

    fn build_basic_blocks(&self, instructions: Vec<Instruction>) -> Result<Vec<BasicBlock>> {
        let mut blocks = Vec::new();
        let mut current_block = BasicBlock::new(0, instructions[0].address);
        let mut next_block_id = 1;

        for instruction in instructions {
            let should_start_new_block = self.should_start_new_block(&instruction, &current_block);
            
            if should_start_new_block && !current_block.instructions.is_empty() {
                blocks.push(current_block);
                current_block = BasicBlock::new(next_block_id, instruction.address);
                next_block_id += 1;
            }

            current_block.add_instruction(instruction);
        }

        if !current_block.instructions.is_empty() {
            blocks.push(current_block);
        }

        Ok(blocks)
    }

    fn should_start_new_block(&self, instruction: &Instruction, current_block: &BasicBlock) -> bool {
        if self.is_jump_target(instruction.address) {
            return true;
        }

        if let Some(last_instr) = current_block.last_instruction() {
            match last_instr.instruction_type {
                InstructionType::Jump | InstructionType::Return => true,
                InstructionType::ConditionalJump => true,
                InstructionType::Call => false,
                _ => false,
            }
        } else {
            false
        }
    }

    fn is_jump_target(&self, _address: u64) -> bool {
        false
    }

    fn build_edges(&mut self) -> Result<()> {
        let block_indices: Vec<_> = self.graph.node_indices().collect();
        let fallthrough_edges: Vec<(petgraph::graph::NodeIndex, petgraph::graph::NodeIndex)> = Vec::new();
        
        for &node_idx in &block_indices {
            let block_size = self.graph[node_idx].instructions.len();
            
            if block_size > 0 {
                let last_instr = self.graph[node_idx].instructions[block_size - 1].clone();
                
                match last_instr.instruction_type {
                    InstructionType::Jump => {
                        if let Some(target) = last_instr.target {
                            if let Some(&target_idx) = self.address_to_block.get(&target) {
                                self.graph.add_edge(node_idx, target_idx, EdgeType::Unconditional);
                            }
                        }
                    }
                    InstructionType::ConditionalJump => {
                        if let Some(target) = last_instr.target {
                            if let Some(&target_idx) = self.address_to_block.get(&target) {
                                self.graph.add_edge(node_idx, target_idx, EdgeType::ConditionalTrue);
                            }
                        }
                        self.add_fallthrough_edge_safe(node_idx);
                    }
                    InstructionType::Call => {
                        if let Some(target) = last_instr.target {
                            if let Some(&target_idx) = self.address_to_block.get(&target) {
                                self.graph.add_edge(node_idx, target_idx, EdgeType::Call);
                            }
                        }
                        self.add_fallthrough_edge_safe(node_idx);
                    }
                    InstructionType::Return => {
                    }
                    InstructionType::Regular => {
                        self.add_fallthrough_edge_safe(node_idx);
                    }
                    InstructionType::Unknown => {
                        self.add_fallthrough_edge_safe(node_idx);
                    }
                }
            } else {
                self.add_fallthrough_edge_safe(node_idx);
            }
        }
        
        Ok(())
    }
    
    fn add_fallthrough_edge_safe(&mut self, node_idx: petgraph::graph::NodeIndex) {
        if let Some(next_addr) = self.get_next_block_address(node_idx) {
            if let Some(&target_idx) = self.address_to_block.get(&next_addr) {
                self.graph.add_edge(node_idx, target_idx, EdgeType::ConditionalFalse);
            }
        }
    }
    
    fn get_next_block_address(&self, node_idx: petgraph::graph::NodeIndex) -> Option<u64> {
        let current_addr = self.graph[node_idx].start_address;
        let mut next_addr = None;
        
        for (_, &block_idx) in &self.address_to_block {
            if block_idx != node_idx {
                let block_addr = self.graph[block_idx].start_address;
                if block_addr > current_addr && (next_addr.is_none() || block_addr < next_addr.unwrap()) {
                    next_addr = Some(block_addr);
                }
            }
        }
        
        next_addr
    }

    fn add_fallthrough_edge(&mut self, from_idx: petgraph::graph::NodeIndex, from_block: &BasicBlock) {
        let next_address = from_block.end_address + from_block.last_instruction()
            .map(|instr| instr.size as u64)
            .unwrap_or(1);
        
        if let Some(&to_idx) = self.address_to_block.get(&next_address) {
            self.graph.add_edge(from_idx, to_idx, EdgeType::Fallthrough);
        }
    }

    pub fn block_count(&self) -> usize {
        self.graph.node_count()
    }

    pub fn edge_count(&self) -> usize {
        self.graph.edge_count()
    }

    pub fn graph(&self) -> &Graph<BasicBlock, EdgeType, Directed> {
        &self.graph
    }

    pub fn entry_block(&self) -> Option<&BasicBlock> {
        if let Some(entry_addr) = self.entry_point {
            if let Some(&node_idx) = self.address_to_block.get(&entry_addr) {
                return Some(&self.graph[node_idx]);
            }
        }
        
        self.graph.node_indices()
            .map(|idx| &self.graph[idx])
            .min_by_key(|block| block.start_address)
    }

    pub fn blocks_topological(&self) -> Vec<&BasicBlock> {
        match petgraph::algo::toposort(&self.graph, None) {
            Ok(node_indices) => {
                node_indices.into_iter()
                    .map(|idx| &self.graph[idx])
                    .collect()
            }
            Err(_) => {
                self.graph.node_indices()
                    .map(|idx| &self.graph[idx])
                    .collect()
            }
        }
    }

    pub fn calculate_metrics(&self) -> GraphMetrics {
        let node_count = self.graph.node_count();
        let edge_count = self.graph.edge_count();
        
        let connected_components = petgraph::algo::connected_components(&self.graph);
        let cyclomatic_complexity = edge_count as i32 - node_count as i32 + 2 * connected_components as i32;
        
        GraphMetrics {
            node_count,
            edge_count,
            cyclomatic_complexity,
            connected_components,
        }
    }
}

#[derive(Debug, Clone)]
pub struct GraphMetrics {
    pub node_count: usize,
    pub edge_count: usize,
    pub cyclomatic_complexity: i32,
    pub connected_components: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_block_creation() {
        let mut block = BasicBlock::new(0, 0x1000);
        
        let instr = Instruction {
            address: 0x1000,
            bytes: vec![0x90],
            mnemonic: "nop".to_string(),
            operands: String::new(),
            text: "nop".to_string(),
            instruction_type: InstructionType::Regular,
            target: None,
            size: 1,
        };
        
        block.add_instruction(instr);
        
        assert_eq!(block.start_address, 0x1000);
        assert_eq!(block.end_address, 0x1000);
        assert_eq!(block.instructions.len(), 1);
        assert_eq!(block.size(), 1);
    }

    #[test]
    fn test_cfg_creation() {
        let instructions = vec![
            Instruction {
                address: 0x1000,
                bytes: vec![0x90],
                mnemonic: "nop".to_string(),
                operands: String::new(),
                text: "nop".to_string(),
                instruction_type: InstructionType::Regular,
                target: None,
                size: 1,
            },
            Instruction {
                address: 0x1001,
                bytes: vec![0xc3],
                mnemonic: "ret".to_string(),
                operands: String::new(),
                text: "ret".to_string(),
                instruction_type: InstructionType::Return,
                target: None,
                size: 1,
            },
        ];

        let cfg = ControlFlowGraph::from_instructions(instructions, Some(0x1000)).unwrap();
        
        assert_eq!(cfg.block_count(), 1);
        assert_eq!(cfg.edge_count(), 0);
    }
}
