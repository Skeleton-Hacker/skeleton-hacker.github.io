mod commands;
mod filesystem;

use commands::Commands;
use filesystem::FileSystem;

#[derive(Debug, Clone)]
pub struct Shell {
    history: Vec<HistoryLine>,
    current_input: String,
    filesystem: FileSystem,
    command_history: Vec<String>,
    history_index: Option<usize>,
    saved_input: String,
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
            command_history: Vec::new(),
            history_index: None,
            saved_input: String::new(),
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
    
    pub fn history_up(&mut self) {
        if self.command_history.is_empty() {
            return;
        }
        
        match self.history_index {
            None => {
                // First time pressing up - save current input and go to last command
                self.saved_input = self.current_input.clone();
                self.history_index = Some(self.command_history.len() - 1);
                self.current_input = self.command_history[self.command_history.len() - 1].clone();
            }
            Some(idx) if idx > 0 => {
                // Go to previous command
                self.history_index = Some(idx - 1);
                self.current_input = self.command_history[idx - 1].clone();
            }
            _ => {
                // Already at the oldest command, do nothing
            }
        }
    }
    
    pub fn history_down(&mut self) {
        match self.history_index {
            Some(idx) => {
                if idx + 1 < self.command_history.len() {
                    // Go to next command
                    self.history_index = Some(idx + 1);
                    self.current_input = self.command_history[idx + 1].clone();
                } else {
                    // Back to the saved input
                    self.history_index = None;
                    self.current_input = self.saved_input.clone();
                }
            }
            None => {
                // Not browsing history, do nothing
            }
        }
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
        
        // Reset history navigation state
        self.history_index = None;
        self.saved_input.clear();
        
        if command.is_empty() {
            return;
        }
        
        // Add to command history (for up/down navigation)
        // Don't add duplicates if same as last command
        if self.command_history.last() != Some(&command) {
            self.command_history.push(command.clone());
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