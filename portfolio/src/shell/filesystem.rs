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
                "about.txt".to_string(),
                "skills.txt".to_string(),
                "projects/".to_string(),
                "contact/".to_string(),
            ],
        );
        
        // Files in root
        self.files.insert(
            "/home/yajatr/README.md".to_string(),
            vec![
                "# Welcome to Yajatr's Portfolio Terminal".to_string(),
                "".to_string(),
                "This is an interactive terminal-based portfolio.".to_string(),
                "Feel free to explore the filesystem!".to_string(),
                "".to_string(),
                "Try commands like 'ls', 'cat', and discover hidden content.".to_string(),
            ],
        );
        
        self.files.insert(
            "/home/yajatr/about.txt".to_string(),
            vec![
                "Yajatr Rangnekar".to_string(),
                "".to_string(),
                "Dual degree student at IIIT Hyderabad".to_string(),
                "B.Tech (Hons.) in Computer Science".to_string(),
                "M.S. in Computational Linguistics".to_string(),
                "".to_string(),
                "Passionate about ML, NLP, Systems Engineering, and CV".to_string(),
                "Currently working on model compression research".to_string(),
            ],
        );
        
        self.files.insert(
            "/home/yajatr/skills.txt".to_string(),
            vec![
                "Technical Skills".to_string(),
                "================".to_string(),
                "".to_string(),
                "Areas of Expertise:".to_string(),
                "  • Natural Language Processing".to_string(),
                "  • Machine Learning".to_string(),
                "  • Computer Vision".to_string(),
                "  • Systems Programming".to_string(),
                "  • Open Source Development".to_string(),
                "".to_string(),
                "Languages: Python, C, C++, Go, Rust".to_string(),
            ],
        );
        
        // Projects directory
        self.directories.insert(
            "/home/yajatr/projects".to_string(),
            vec![
                "portfolio.txt".to_string(),
                "cli-reminder.txt".to_string(),
                "parallel-copy.txt".to_string(),
                "whispr.txt".to_string(),
            ],
        );
        
        // Contact directory
        self.directories.insert(
            "/home/yajatr/contact".to_string(),
            vec![
                "email.txt".to_string(),
                "socials.txt".to_string(),
            ],
        );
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
            contents.clone()
        } else {
            vec![format!("ls: cannot access '{}': No such directory", path)]
        }
    }
    
    pub fn cat(&self, path: &str) -> Vec<String> {
        let full_path = if path.starts_with('/') {
            path.to_string()
        } else {
            format!("/home/yajatr/{}", path)
        };
        
        if let Some(contents) = self.files.get(&full_path) {
            contents.clone()
        } else {
            vec![format!("cat: {}: No such file or directory", path)]
        }
    }
}