use anyhow::Result;
use std::path::PathBuf;

#[derive(Debug)]
pub struct FileDialog {
    current_dir: Option<PathBuf>,
    filters: Vec<FileFilter>,
}

#[derive(Debug, Clone)]
pub struct FileFilter {
    pub name: String,
    pub extensions: Vec<String>,
}

impl FileDialog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_filter(mut self, name: &str, extensions: Vec<&str>) -> Self {
        self.filters.push(FileFilter {
            name: name.to_string(),
            extensions: extensions.into_iter().map(|s| s.to_string()).collect(),
        });
        self
    }

    pub fn open_file(&self) -> Result<Option<PathBuf>> {
        // Placeholder implementation
        Ok(None)
    }

    pub fn save_file(&self) -> Result<Option<PathBuf>> {
        // Placeholder implementation
        Ok(None)
    }

    pub fn set_current_dir(mut self, dir: PathBuf) -> Self {
        self.current_dir = Some(dir);
        self
    }
}

impl Default for FileDialog {
    fn default() -> Self {
        Self {
            current_dir: None,
            filters: vec![
                FileFilter {
                    name: "ELF Binaries".to_string(),
                    extensions: vec!["elf".to_string(), "bin".to_string()],
                },
                FileFilter {
                    name: "All Files".to_string(),
                    extensions: vec!["*".to_string()],
                },
            ],
        }
    }
}
