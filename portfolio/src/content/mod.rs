use crate::tmux::ContentType;
use pulldown_cmark::{Parser, Event, Tag, TagEnd};

#[derive(Debug, Clone)]
pub struct Link {
    pub text: String,
    pub url: String,
    pub line_index: usize,
    pub char_start: usize,
    pub char_end: usize,
}

pub struct Content;

impl Content {
    pub fn get(content_type: &ContentType) -> Vec<String> {
        let markdown = Self::load_markdown(content_type);
        Self::parse_markdown(&markdown, 120).0
    }
    
    pub fn get_with_links(content_type: &ContentType) -> (Vec<String>, Vec<Link>) {
        let markdown = Self::load_markdown(content_type);
        Self::parse_markdown(&markdown, 120)
    }
    
    pub fn get_with_links_and_width(content_type: &ContentType, max_width: usize) -> (Vec<String>, Vec<Link>) {
        let markdown = Self::load_markdown(content_type);
        Self::parse_markdown(&markdown, max_width)
    }
    
    fn load_markdown(content_type: &ContentType) -> &'static str {
        match content_type {
            ContentType::About => include_str!("../../content/about.md"),
            ContentType::Skills => include_str!("../../content/skills.md"),
            ContentType::Contact => include_str!("../../content/contact.md"),
            ContentType::Projects => include_str!("../../content/projects.md"),
            ContentType::Shell => "$ ",
        }
    }
    
    fn parse_markdown(markdown: &str, max_line_width: usize) -> (Vec<String>, Vec<Link>) {
        let parser = Parser::new(markdown);
        let mut lines = Vec::new();
        let mut links = Vec::new();
        let mut current_line = String::new();
        let mut in_link = false;
        let mut link_text = String::new();
        let mut link_url = String::new();
        
        for event in parser {
            match event {
                Event::Start(Tag::Heading { level, .. }) => {
                    current_line.push_str(&"#".repeat(level as usize));
                    current_line.push(' ');
                }
                Event::End(TagEnd::Heading(_)) => {
                    lines.push(current_line.clone());
                    lines.push(String::new());
                    lines.push(String::new());
                    current_line.clear();
                }
                Event::Start(Tag::List(_)) => {}
                Event::End(TagEnd::List(_)) => {
                    lines.push(String::new());
                    lines.push(String::new());
                }
                Event::Start(Tag::Item) => {
                    current_line.push_str("  • ");
                }
                Event::End(TagEnd::Item) => {
                    lines.push(current_line.clone());
                    current_line.clear();
                }
                Event::Start(Tag::Paragraph) => {}
                Event::End(TagEnd::Paragraph) => {
                    if !current_line.is_empty() {
                        // Check if current line needs wrapping
                        if current_line.len() > max_line_width {
                            let wrapped = Self::wrap_text(&current_line, max_line_width);
                            lines.extend(wrapped);
                        } else {
                            lines.push(current_line.clone());
                        }
                        current_line.clear();
                    }
                    lines.push(String::new());
                    lines.push(String::new());
                }
                Event::Start(Tag::Link { dest_url, .. }) => {
                    in_link = true;
                    link_url = dest_url.to_string();
                    link_text.clear();
                }
                Event::End(TagEnd::Link) => {
                    if in_link {
                        let char_start = current_line.len();
                        current_line.push_str(&link_text);
                        let char_end = current_line.len();
                        
                        links.push(Link {
                            text: link_text.clone(),
                            url: link_url.clone(),
                            line_index: lines.len(),
                            char_start,
                            char_end,
                        });
                        
                        in_link = false;
                    }
                }
                Event::Text(text) => {
                    if in_link {
                        link_text.push_str(&text);
                    } else {
                        current_line.push_str(&text);
                    }
                }
                Event::SoftBreak => {
                    // Push current line and start a new one
                    if !current_line.is_empty() {
                        if current_line.len() > max_line_width {
                            let wrapped = Self::wrap_text(&current_line, max_line_width);
                            lines.extend(wrapped);
                        } else {
                            lines.push(current_line.clone());
                        }
                        current_line.clear();
                    }
                }
                Event::HardBreak => {
                    if !current_line.is_empty() {
                        lines.push(current_line.clone());
                        current_line.clear();
                    }
                    lines.push(String::new());
                }
                _ => {}
            }
        }
        
        if !current_line.is_empty() {
            if current_line.len() > max_line_width {
                let wrapped = Self::wrap_text(&current_line, max_line_width);
                lines.extend(wrapped);
            } else {
                lines.push(current_line);
            }
        }
        
        (lines, links)
    }
    
    fn wrap_text(text: &str, max_width: usize) -> Vec<String> {
        let mut wrapped_lines = Vec::new();
        let mut current_line = String::new();
        
        for word in text.split_whitespace() {
            if current_line.is_empty() {
                current_line.push_str(word);
            } else if current_line.len() + word.len() + 1 <= max_width {
                current_line.push(' ');
                current_line.push_str(word);
            } else {
                wrapped_lines.push(current_line.clone());
                current_line = word.to_string();
            }
        }
        
        if !current_line.is_empty() {
            wrapped_lines.push(current_line);
        }
        
        wrapped_lines
    }
}