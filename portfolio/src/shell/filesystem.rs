use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct FileSystem {
    files: HashMap<String, Vec<String>>,
    directories: HashMap<String, Vec<String>>,
}

impl FileSystem {
    pub fn new() -> Self {
        let mut fs = Self {
            files: HashMap::new(),
            directories: HashMap::new(),
        };
        
        fs.init_structure();
        fs
    }
    
    fn init_structure(&mut self) {
        // Root directory structure
        self.directories.insert(
            "/home/yajatr".to_string(),
            vec![
                "README.md".to_string(),
                "about.md".to_string(),
                "skills.md".to_string(),
                "projects.md".to_string(),
                "contact.md".to_string(),
            ],
        );
        
        // Include actual markdown files from content directory
        self.files.insert(
            "/home/yajatr/README.md".to_string(),
            Self::lines_from_str(include_str!("../../content/about.md")),
        );
        
        self.files.insert(
            "/home/yajatr/about.md".to_string(),
            Self::lines_from_str(include_str!("../../content/about.md")),
        );
        
        self.files.insert(
            "/home/yajatr/skills.md".to_string(),
            Self::lines_from_str(include_str!("../../content/skill_inter.md")),
        );
        
        self.files.insert(
            "/home/yajatr/projects.md".to_string(),
            Self::lines_from_str(include_str!("../../content/projects.md")),
        );
        
        self.files.insert(
            "/home/yajatr/contact.md".to_string(),
            Self::lines_from_str(include_str!("../../content/contact.md")),
        );
    }
    
    fn lines_from_str(content: &str) -> Vec<String> {
        content.lines().map(|s| s.to_string()).collect()
    }
    
    pub fn ls(&self, path: &str) -> Vec<String> {
        let full_path = if path.is_empty() {
            "/home/yajatr".to_string()
        } else if path.starts_with('/') {
            path.to_string()
        } else {
            format!("/home/yajatr/{}", path)
        };
        
        let normalized_path = full_path.trim_end_matches('/');
        
        if let Some(contents) = self.directories.get(normalized_path) {
            let mut result = contents.clone();
            result.push("".to_string());
            result
        } else {
            vec![
                format!("ls: cannot access '{}': No such directory", path),
                "".to_string(),
            ]
        }
    }
    
    pub fn cat(&self, path: &str) -> Vec<String> {
        let full_path = if path.starts_with('/') {
            path.to_string()
        } else {
            format!("/home/yajatr/{}", path)
        };
        
        if let Some(contents) = self.files.get(&full_path) {
            let mut result = contents.clone();
            result.push("".to_string());
            result
        } else {
            vec![
                format!("cat: {}: No such file or directory", path),
                "".to_string(),
            ]
        }
    }
}