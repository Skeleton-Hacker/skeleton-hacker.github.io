mod commands;
mod filesystem;

use commands::Commands;
use filesystem::FileSystem;

#[derive(Debug, Clone)]
pub struct Shell {
    history: Vec<HistoryLine>,
    current_input: String,
    filesystem: FileSystem,
}

#[derive(Debug, Clone)]
pub struct HistoryLine {
    pub text: String,
    pub is_command: bool,
}

impl Shell {
    pub fn new() -> Self {
        Self {
            history: vec![
                HistoryLine {
                    text: "Welcome to my T-Mux Portfolio! Type 'help' for available commands.\n".to_string(),
                    is_command: false,
                }
            ],
            current_input: String::new(),
            filesystem: FileSystem::new(),
        }
    }
    
    pub fn get_input(&self) -> &str {
        &self.current_input
    }
    
    pub fn add_char(&mut self, c: char) {
        self.current_input.push(c);
    }
    
    pub fn backspace(&mut self) {
        self.current_input.pop();
    }
    
    pub fn clear_input(&mut self) {
        self.current_input.clear();
    }
    
    pub fn get_history(&self) -> &[HistoryLine] {
        &self.history
    }
    
    pub fn clear_history(&mut self) {
        self.history.clear();
    }
    
    pub fn execute(&mut self) {
        let command = self.current_input.trim().to_string();
        self.current_input.clear();
        
        if command.is_empty() {
            return;
        }
        
        // Check if it's a clear command before adding to history
        if command.trim() == "clear" {
            self.clear_history();
            return;
        }
        
        // Add command to history (with special color)
        self.history.push(HistoryLine {
            text: format!("$ {}", command),
            is_command: true,
        });
        
        // Add output to history (normal color)
        let output = self.process_command(&command);
        for line in output {
            self.history.push(HistoryLine {
                text: line,
                is_command: false,
            });
        }
    }
    
    fn process_command(&self, command: &str) -> Vec<String> {
        let parts: Vec<&str> = command.split_whitespace().collect();
        if parts.is_empty() {
            return vec![];
        }
        
        let cmd = parts[0];
        let args = &parts[1..];
        
        match cmd {
            "help" => Commands::help(),
            "clear" => vec![], // Already handled in execute()
            "whoami" => Commands::whoami(),
            "pwd" => Commands::pwd(),
            "neofetch" => Commands::neofetch(),
            "ls" => {
                let path = args.first().unwrap_or(&"");
                self.filesystem.ls(path)
            }
            "cat" => {
                if args.is_empty() {
                    vec!["cat: missing file operand".to_string()]
                } else {
                    self.filesystem.cat(args[0])
                }
            }
            _ => vec![format!("Command not found: '{}'. Type 'help' for available commands.", cmd)],
        }
    }
}