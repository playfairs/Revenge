use anyhow::Result;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum InstructionType {
    Jump,
    ConditionalJump,
    Call,
    Return,
    Regular,
    Unknown,
}

#[derive(Debug, Clone)]
pub struct Instruction {
    pub address: u64,
    pub bytes: Vec<u8>,
    pub mnemonic: String,
    pub operands: String,
    pub text: String,
    pub instruction_type: InstructionType,
    pub target: Option<u64>,
    pub size: u8,
}

pub trait Disassembler {
    fn disassemble(&self, data: &[u8], address: u64) -> Result<Vec<Instruction>>;
    
    fn disassemble_one(&self, data: &[u8], address: u64) -> Result<Instruction>;
    
    fn architecture(&self) -> &str;
}

#[derive(Debug)]
pub struct PlaceholderDisassembler {
    architecture: String,
}

impl PlaceholderDisassembler {
    pub fn new(architecture: impl Into<String>) -> Self {
        Self {
            architecture: architecture.into(),
        }
    }
    
    pub fn x86_64() -> Self {
        Self::new("x86_64")
    }
    
    pub fn arm64() -> Self {
        Self::new("aarch64")
    }
}

impl Disassembler for PlaceholderDisassembler {
    fn disassemble(&self, data: &[u8], base_address: u64) -> Result<Vec<Instruction>> {
        let mut instructions = Vec::new();
        let mut current_address = base_address;
        let mut offset = 0;
        
        while offset < data.len() {
            let instruction_size = std::cmp::min(4, data.len() - offset);
            let instruction_bytes = data[offset..offset + instruction_size].to_vec();
            
            let instruction = self.generate_placeholder_instruction(
                instruction_bytes,
                current_address,
                offset as u64,
            );
            
            instructions.push(instruction);
            
            current_address += instruction_size as u64;
            offset += instruction_size;
            
            if instructions.len() >= 1000 {
                break;
            }
        }
        
        Ok(instructions)
    }
    
    fn disassemble_one(&self, data: &[u8], address: u64) -> Result<Instruction> {
        let instruction_size = std::cmp::min(4, data.len());
        let instruction_bytes = data[..instruction_size].to_vec();
        
        Ok(self.generate_placeholder_instruction(
            instruction_bytes,
            address,
            0,
        ))
    }
    
    fn architecture(&self) -> &str {
        &self.architecture
    }
}

impl PlaceholderDisassembler {
    fn generate_placeholder_instruction(&self, bytes: Vec<u8>, address: u64, _offset: u64) -> Instruction {
        let (mnemonic, operands, instruction_type, target) = if bytes.is_empty() {
            ("db".to_string(), format!("{:02x}", 0), InstructionType::Regular, None)
        } else {
            match bytes[0] % 8 {
                0 => ("mov".to_string(), "rax, rbx".to_string(), InstructionType::Regular, None),
                1 => ("add".to_string(), "rax, 1".to_string(), InstructionType::Regular, None),
                2 => ("jmp".to_string(), format!("0x{:x}", address + 0x10), InstructionType::Jump, Some(address + 0x10)),
                3 => ("je".to_string(), format!("0x{:x}", address + 0x8), InstructionType::ConditionalJump, Some(address + 0x8)),
                4 => ("call".to_string(), format!("0x{:x}", address + 0x20), InstructionType::Call, Some(address + 0x20)),
                5 => ("ret".to_string(), String::new(), InstructionType::Return, None),
                6 => ("push".to_string(), "rbp".to_string(), InstructionType::Regular, None),
                7 => ("pop".to_string(), "rbp".to_string(), InstructionType::Regular, None),
                _ => ("nop".to_string(), String::new(), InstructionType::Regular, None),
            }
        };
        
        let text = if operands.is_empty() {
            mnemonic.to_string()
        } else {
            format!("{} {}", mnemonic, operands)
        };
        
        Instruction {
            address,
            bytes: bytes.clone(),
            mnemonic,
            operands,
            text,
            instruction_type,
            target,
            size: bytes.len() as u8,
        }
    }
}

impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:016x}: {} ({})", self.address, self.text, self.instruction_type)
    }
}

impl fmt::Display for InstructionType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InstructionType::Jump => write!(f, "JUMP"),
            InstructionType::ConditionalJump => write!(f, "CJUMP"),
            InstructionType::Call => write!(f, "CALL"),
            InstructionType::Return => write!(f, "RET"),
            InstructionType::Regular => write!(f, "REG"),
            InstructionType::Unknown => write!(f, "UNKNOWN"),
        }
    }
}

pub fn create_disassembler(architecture: &str) -> Box<dyn Disassembler> {
    match architecture.to_lowercase().as_str() {
        "x86_64" | "x64" | "amd64" => Box::new(PlaceholderDisassembler::x86_64()),
        "aarch64" | "arm64" => Box::new(PlaceholderDisassembler::arm64()),
        _ => Box::new(PlaceholderDisassembler::new(architecture.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_placeholder_disassembler() {
        let disasm = PlaceholderDisassembler::x86_64();
        let data = vec![0x48, 0x89, 0xd8]; // mov rax, rbx (real bytes)
        
        let result = disasm.disassemble_one(&data, 0x1000).unwrap();
        assert_eq!(result.address, 0x1000);
        assert_eq!(result.bytes, data);
        assert!(!result.mnemonic.is_empty());
    }

    #[test]
    fn test_instruction_display() {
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
        
        let display = format!("{}", instr);
        assert!(display.contains("0000000000001000"));
        assert!(display.contains("nop"));
        assert!(display.contains("REG"));
    }

    #[test]
    fn test_disassembler_factory() {
        let disasm = create_disassembler("x86_64");
        assert_eq!(disasm.architecture(), "x86_64");
        
        let disasm2 = create_disassembler("aarch64");
        assert_eq!(disasm2.architecture(), "aarch64");
    }
}
