pub struct Shell {
    history: Vec<String>,
    current_input: String,
}

impl Shell {
    pub fn new() -> Self {
        Self {
            history: vec![],
            current_input: String::new(),
        }
    }
    
    pub fn execute(&mut self, command: &str) -> Vec<String> {
        self.history.push(command.to_string());
        
        match command.trim() {
            "help" => self.cmd_help(),
            "clear" => self.cmd_clear(),
            "whoami" => self.cmd_whoami(),
            _ => vec![format!("Command not found: {}", command)],
        }
    }
    
    fn cmd_help(&self) -> Vec<String> {
        vec![
            "Available commands:".to_string(),
            "  help     - Show this help".to_string(),
            "  clear    - Clear screen".to_string(),
            "  whoami   - About me".to_string(),
        ]
    }
    
    fn cmd_clear(&mut self) -> Vec<String> {
        self.history.clear();
        vec![]
    }
    
    fn cmd_whoami(&self) -> Vec<String> {
        vec!["Portfolio Owner".to_string()]
    }
}