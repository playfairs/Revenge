use anyhow::{Context, Result};
use goblin::elf::{Elf, SectionHeader, Sym};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct SectionInfo {
    pub name: String,
    pub section_type: String,
    pub virtual_address: u64,
    pub file_offset: u64,
    pub size: u64,
    pub flags: u64,
    pub flags_description: String,
}

#[derive(Debug, Clone)]
pub struct SymbolInfo {
    pub name: String,
    pub value: u64,
    pub size: u64,
    pub symbol_type: String,
    pub binding: String,
    pub section_index: u16,
    pub is_defined: bool,
}

#[derive(Debug)]
pub struct ElfParser<'a> {
    elf: Elf<'a>,
    data: &'a [u8],
    section_names: HashMap<usize, String>,
}

impl<'a> ElfParser<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        let elf = match Elf::parse(data) {
            Ok(elf) => elf,
            Err(_) => {
                return Self {
                    elf: unsafe { std::mem::zeroed() },
                    data,
                    section_names: HashMap::new(),
                };
            }
        };

        let mut parser = Self {
            elf,
            data,
            section_names: HashMap::new(),
        };

        parser.cache_section_names();
        parser
    }

    pub fn parse_sections(&self) -> Result<Vec<SectionInfo>> {
        let mut sections = Vec::new();

        for (idx, section_header) in self.elf.section_headers.iter().enumerate() {
            if section_header.sh_type == goblin::elf::section_header::SHT_NULL {
                continue;
            }

            let section_info = SectionInfo {
                name: self.get_section_name(idx).unwrap_or(&format!(".section_{}", idx)).to_string(),
                section_type: self.section_type_to_string(section_header.sh_type),
                virtual_address: section_header.sh_addr,
                file_offset: section_header.sh_offset,
                size: section_header.sh_size,
                flags: section_header.sh_flags,
                flags_description: self.section_flags_to_string(section_header.sh_flags),
            };

            sections.push(section_info);
        }

        Ok(sections)
    }

    pub fn parse_symbols(&self) -> Result<Vec<SymbolInfo>> {
        let mut symbols = Vec::new();

        if !self.elf.dynsyms.is_empty() {
            for (idx, sym) in self.elf.dynsyms.iter().enumerate() {
                if let Some(symbol_info) = self.parse_symbol(&sym, idx, true) {
                    symbols.push(symbol_info);
                }
            }
        }
        if !self.elf.syms.is_empty() {
            for (idx, sym) in self.elf.syms.iter().enumerate() {
                if let Some(symbol_info) = self.parse_symbol(&sym, idx, false) {
                    symbols.push(symbol_info);
                }
            }
        }
        symbols.sort_by_key(|s| s.value);
        Ok(symbols)
    }

    pub fn entry_point(&self) -> u64 {
        self.elf.header.e_entry
    }

    pub fn elf_class(&self) -> String {
        match self.elf.header.container() {
            Ok(goblin::container::Container::Big) => "64-bit",
            Ok(goblin::container::Container::Little) => "32-bit",
            _ => "Unknown",
        }.to_string()
    }

    pub fn endianness(&self) -> String {
        match self.elf.header.endianness() {
            Ok(endian) => {
                match endian {
                    goblin::container::Endian::Little => "Little Endian",
                    goblin::container::Endian::Big => "Big Endian",
                    _ => "Unknown",
                }
            }
            _ => "Unknown",
        }.to_string()
    }

    fn parse_symbol(&self, sym: &Sym, idx: usize, is_dynamic: bool) -> Option<SymbolInfo> {
        if sym.st_type() == goblin::elf::sym::STT_NOTYPE && sym.st_value == 0 && sym.st_size == 0 {
            return None;
        }

        let name = if is_dynamic {
            self.elf.dynstrtab.get_at(sym.st_name)?.to_string()
        } else {
            self.elf.strtab.get_at(sym.st_name)?.to_string()
        };

        Some(SymbolInfo {
            name,
            value: sym.st_value,
            size: sym.st_size,
            symbol_type: self.symbol_type_to_string(sym.st_type()),
            binding: self.symbol_binding_to_string(sym.st_bind()),
            section_index: sym.st_shndx as u16,
            is_defined: sym.st_shndx != 0,
        })
    }

    fn cache_section_names(&mut self) {
        if self.elf.shdr_strtab.len() > 0 {
            for (idx, section_header) in self.elf.section_headers.iter().enumerate() {
                if let Some(name) = self.elf.shdr_strtab.get_at(section_header.sh_name) {
                    self.section_names.insert(idx, name.to_string());
                }
            }
        }
    }

    fn get_section_name(&self, idx: usize) -> Option<&str> {
        self.section_names.get(&idx).map(|s| s.as_str())
    }

    fn section_type_to_string(&self, sh_type: u32) -> String {
        match sh_type {
            goblin::elf::section_header::SHT_NULL => "NULL".to_string(),
            goblin::elf::section_header::SHT_PROGBITS => "PROGBITS".to_string(),
            goblin::elf::section_header::SHT_SYMTAB => "SYMTAB".to_string(),
            goblin::elf::section_header::SHT_STRTAB => "STRTAB".to_string(),
            goblin::elf::section_header::SHT_RELA => "RELA".to_string(),
            goblin::elf::section_header::SHT_REL => "REL".to_string(),
            goblin::elf::section_header::SHT_NOTE => "NOTE".to_string(),
            goblin::elf::section_header::SHT_NOBITS => "NOBITS".to_string(),
            goblin::elf::section_header::SHT_INIT_ARRAY => "INIT_ARRAY".to_string(),
            goblin::elf::section_header::SHT_FINI_ARRAY => "FINI_ARRAY".to_string(),
            goblin::elf::section_header::SHT_DYNSYM => "DYNSYM".to_string(),
            _ => "UNKNOWN".to_string(),
        }
    }

    fn section_flags_to_string(&self, flags: u64) -> String {
        let mut descriptions = Vec::new();

        if flags & (goblin::elf::section_header::SHF_WRITE as u64) != 0 {
            descriptions.push("WRITE");
        }
        if flags & (goblin::elf::section_header::SHF_ALLOC as u64) != 0 {
            descriptions.push("ALLOC");
        }
        if flags & (goblin::elf::section_header::SHF_EXECINSTR as u64) != 0 {
            descriptions.push("EXECINSTR");
        }

        if descriptions.is_empty() {
            "NONE".to_string()
        } else {
            descriptions.join("|")
        }
    }

    fn symbol_type_to_string(&self, st_type: u8) -> String {
        match st_type {
            goblin::elf::sym::STT_NOTYPE => "NOTYPE".to_string(),
            goblin::elf::sym::STT_OBJECT => "OBJECT".to_string(),
            goblin::elf::sym::STT_FUNC => "FUNC".to_string(),
            goblin::elf::sym::STT_SECTION => "SECTION".to_string(),
            goblin::elf::sym::STT_FILE => "FILE".to_string(),
            goblin::elf::sym::STT_COMMON => "COMMON".to_string(),
            goblin::elf::sym::STT_TLS => "TLS".to_string(),
            _ => "UNKNOWN".to_string(),
        }
    }

    fn symbol_binding_to_string(&self, st_bind: u8) -> String {
        match st_bind {
            goblin::elf::sym::STB_LOCAL => "LOCAL".to_string(),
            goblin::elf::sym::STB_GLOBAL => "GLOBAL".to_string(),
            goblin::elf::sym::STB_WEAK => "WEAK".to_string(),
            _ => format!("Unknown({})", st_bind),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_symbol_type_conversion() {
        let parser = ElfParser::new(&[]);
        assert_eq!(parser.symbol_type_to_string(goblin::elf::sym::STT_FUNC), "FUNC");
        assert_eq!(parser.symbol_binding_to_string(goblin::elf::sym::STB_GLOBAL), "GLOBAL");
    }
}
