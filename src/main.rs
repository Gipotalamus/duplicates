use std::{fs::File, os::unix::fs::MetadataExt, path::Path};

fn main() {
    let mut entries = scan_dir("./");
    entries.sort_by(|a, b| a.size.cmp(&b.size));
    print!("{:#?}", entries);
}

fn scan_dir(path: &str) -> Vec<FileEntry> {
    let mut entries = Vec::new();
        if let Ok(dir) = std::fs::read_dir(path) {
            for entry in dir {
                if let Ok(entry) = entry {
                    let path = entry.path();
                    if path.is_file() {
                        if let Ok(metadata) = entry.metadata() {
                            let size = metadata.size();
                            entries.push(FileEntry::new(path.into_boxed_path(), size));
                        }
                        
                    } else if path.is_dir() {
                        entries.extend(scan_dir(path.to_str().unwrap()));
                    }
                }
            }
        }
    entries
}


#[derive(Debug)]
struct FileEntry {
    path: Box<Path>,
    size: u64,
}

impl FileEntry {
    fn new(path: Box<Path>, size: u64) -> Self {
        Self { path, size }
    }

    fn get_extension(&self) -> Option<&str> {
        self.path.extension().and_then(|ext| ext.to_str())
    }
}

impl PartialEq for FileEntry {
    fn eq(&self, other: &Self) -> bool {
        self.size == other.size && self.get_extension() == other.get_extension()
    }
}
