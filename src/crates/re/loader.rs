use anyhow::{Context, Result};
use memmap2::Mmap;
use std::fs::File;
use std::path::Path;

use super::parser::ElfParser;
use super::{SectionInfo, SymbolInfo};

#[derive(Debug, Clone)]
pub enum BinaryFormat {
    Elf,
    Pe,
    MachO,
    Unknown,
}

#[derive(Debug, Clone)]
pub struct BinaryData {
    pub path: String,
    pub format: BinaryFormat,
    pub data: Vec<u8>,
    pub size: u64,
    pub sections: Vec<SectionInfo>,
    pub symbols: Vec<SymbolInfo>,
}

#[derive(Debug, Default)]
pub struct BinaryLoader {
}

impl BinaryLoader {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn load_binary(&self, path: &Path) -> Result<BinaryData> {
        if !path.exists() {
            anyhow::bail!("File does not exist: {}", path.display());
        }

        if !path.is_file() {
            anyhow::bail!("Path is not a file: {}", path.display());
        }

        let file = File::open(path)
            .with_context(|| format!("Failed to open file: {}", path.display()))?;

        let metadata = file.metadata()
            .with_context(|| format!("Failed to read file metadata: {}", path.display()))?;
        let size = metadata.len();

        let mmap = unsafe { Mmap::map(&file) }
            .with_context(|| format!("Failed to memory map file: {}", path.display()))?;

        let data = mmap.to_vec();

        let format = Self::detect_format(&data);

        let (sections, symbols) = match format {
            BinaryFormat::Elf => {
                let parser = ElfParser::new(&data);
                let sections = parser.parse_sections()
                    .unwrap_or_else(|e| {
                        eprintln!("Warning: Failed to parse ELF sections: {}", e);
                        vec![]
                    });
                let symbols = parser.parse_symbols()
                    .unwrap_or_else(|e| {
                        eprintln!("Warning: Failed to parse ELF symbols: {}", e);
                        vec![]
                    });
                (sections, symbols)
            }
            _ => (vec![], vec![]),
        };

        Ok(BinaryData {
            path: path.to_string_lossy().to_string(),
            format,
            data,
            size,
            sections,
            symbols,
        })
    }

    fn detect_format(data: &[u8]) -> BinaryFormat {
        if data.len() < 4 {
            return BinaryFormat::Unknown;
        }

        if data.starts_with(&[0x7F, b'E', b'L', b'F']) {
            return BinaryFormat::Elf;
        }

        if data.starts_with(b"MZ") && data.len() > 0x3c {
            if let Some(pe_offset) = data.get(0x3c..0x40) {
                let offset = u32::from_le_bytes([pe_offset[0], pe_offset[1], pe_offset[2], pe_offset[3]]);
                let offset = offset as usize;
                if offset + 4 < data.len() && data[offset..offset + 4] == *b"PE\0\0" {
                    return BinaryFormat::Pe;
                }
            }
        }

        if data.len() >= 4 {
            let magic = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);
            match magic {
                0xfeedface | 0xcefaedfe | 0xfeedfacf | 0xcffaedfe => {
                    return BinaryFormat::MachO;
                }
                _ => {}
            }
        }

        BinaryFormat::Unknown
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_elf_detection() {
        let elf_magic = [0x7f, b'E', b'L', b'F', 0x01, 0x01, 0x01, 0x00];
        assert_eq!(BinaryLoader::detect_format(&elf_magic), BinaryFormat::Elf);
    }

    #[test]
    fn test_unknown_format() {
        let unknown = [0x00, 0x01, 0x02, 0x03];
        assert_eq!(BinaryLoader::detect_format(&unknown), BinaryFormat::Unknown);
    }
}
