pub struct Commands;

impl Commands {
    pub fn help() -> Vec<String> {
        vec![
            "Available commands:".to_string(),
            "  help          - In case you forget".to_string(),
            "  clear         - Start clean".to_string(),
            "  whoami        - Who are you?".to_string(),
            "  ls [path]     - Shows the directories secrets".to_string(),
            "  cat <file>    - The information if yours if you choose".to_string(),
            "  pwd           - Where you stand".to_string(),
            "  neofetch      - Information + Coolness".to_string(),
            "".to_string(),
            "Navigation tips:".to_string(),
            "  • Use Ctrl+b then number keys to switch windows".to_string(),
            "  • Use Ctrl+b w to see window overview".to_string(),
            "  • Explore the filesystem to discover more!".to_string(),
            "".to_string(),
        ]
    }
    
    pub fn whoami() -> Vec<String> {
        vec![
            "A friendly (I hope) visitor".to_string(),
            "".to_string(),
        ]
    }
    
    pub fn pwd() -> Vec<String> {
        vec![
            "yajatverse".to_string(),
            "".to_string(),
        ]
    }
    
    pub fn neofetch() -> Vec<String> {
        vec![
            "".to_string(),
            "        YY      YY          guest@yajatr_portfolio".to_string(),
            "         YY    YY           ------------------------".to_string(),
            "          YY  YY            OS: HumanOS".to_string(),
            "           YYYY             Host: Hyderabad".to_string(),
            "            YY              Kernel: Rust 0.1.1".to_string(),
            "            YY              Uptime: 20 years".to_string(),
            "            YY              Packages: Student@IIITH, Undergraduate Researcher@LTRC".to_string(),
            "            YY              Shell: ysh (yajatr shell)".to_string(),
            "            YY              CPU: Brain910U".to_string(),
            "".to_string(),
        ]
    }
}