use crate::tmux::ContentType;

pub struct Content;

impl Content {
    pub fn get(content_type: &ContentType) -> Vec<String> {
        match content_type {
            ContentType::About => vec![
                "# About Me".to_string(),
                "".to_string(),
                "Software Engineer & Developer".to_string(),
            ],
            ContentType::Skills => vec![
                "# Skills".to_string(),
                "".to_string(),
                "- Rust".to_string(),
                "- WebAssembly".to_string(),
            ],
            ContentType::Contact => vec![
                "# Contact".to_string(),
                "".to_string(),
                "Email: contact@example.com".to_string(),
            ],
            ContentType::Projects => vec![
                "# Projects".to_string(),
                "".to_string(),
                "Coming soon...".to_string(),
            ],
            ContentType::Shell => vec![
                "$ ".to_string(),
            ],
        }
    }
}