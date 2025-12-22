use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;
use crate::tmux::TmuxState;
use crate::content::{Content, Link};

pub struct TerminalRenderer {
    context: CanvasRenderingContext2d,
    width: u32,
    height: u32,
    char_width: f64,
    char_height: f64,
}

#[derive(Debug, Clone)]
pub struct RenderedLink {
    pub url: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl TerminalRenderer {
    pub fn new(context: CanvasRenderingContext2d, width: u32, height: u32) -> Self {
        // Enable better text rendering
        context.set_font("16px 'JetBrains Mono', 'Fira Code', 'Consolas', monospace");
        context.set_text_baseline("middle");
        
        let char_width = 9.6;
        let char_height = 24.0; // Increased for better spacing
        
        Self {
            context,
            width,
            height,
            char_width,
            char_height,
        }
    }
    
    pub fn render(&self, tmux_state: &TmuxState) -> Result<Vec<RenderedLink>, JsValue> {
        self.clear()?;
        self.draw_window_tabs(tmux_state)?;
        
        let links = if tmux_state.show_overview {
            self.draw_window_overview(tmux_state)?
        } else {
            self.draw_active_window_content(tmux_state)?
        };
        
        self.draw_status_bar(tmux_state)?;
        Ok(links)
    }
    
    fn clear(&self) -> Result<(), JsValue> {
        self.context.set_fill_style(&JsValue::from_str("#1a1a1a"));
        self.context.fill_rect(0.0, 0.0, self.width as f64, self.height as f64);
        Ok(())
    }
    
    fn draw_status_bar(&self, tmux_state: &TmuxState) -> Result<(), JsValue> {
        let bar_height = 25.0;
        let y = self.height as f64 - bar_height;
        
        self.context.set_fill_style(&JsValue::from_str("#2e3440"));
        self.context.fill_rect(0.0, y, self.width as f64, bar_height);
        
        self.context.set_fill_style(&JsValue::from_str("#88c0d0"));
        self.context.set_font("14px 'JetBrains Mono', 'Fira Code', 'Consolas', monospace");
        
        let status_text = format!("[{}]", tmux_state.session_name);
        self.context.fill_text(&status_text, 10.0, y + 17.0)?;
        
        let time_text = self.get_current_time();
        let time_width = self.context.measure_text(&time_text)?.width();
        self.context.fill_text(&time_text, self.width as f64 - time_width - 10.0, y + 17.0)?;
        
        Ok(())
    }
    
    fn draw_window_tabs(&self, tmux_state: &TmuxState) -> Result<(), JsValue> {
        let tab_y = 5.0;
        let mut x = 10.0;
        
        self.context.set_font("14px 'JetBrains Mono', 'Fira Code', 'Consolas', monospace");
        
        for (i, window) in tmux_state.windows.iter().enumerate() {
            let is_active = i == tmux_state.active_window;
            
            if is_active {
                self.context.set_fill_style(&JsValue::from_str("#88c0d0"));
            } else {
                self.context.set_fill_style(&JsValue::from_str("#4c566a"));
            }
            
            let tab_text = format!("{}: {}", i, window.name);
            self.context.fill_text(&tab_text, x, tab_y + 15.0)?;
            
            let text_width = self.context.measure_text(&tab_text)?.width();
            x += text_width + 20.0;
        }
        
        Ok(())
    }
    
    fn draw_window_overview(&self, tmux_state: &TmuxState) -> Result<Vec<RenderedLink>, JsValue> {
        let start_x = 50.0;
        let start_y = 50.0;
        let line_height = 25.0;
        
        self.context.set_font("16px 'JetBrains Mono', 'Fira Code', 'Consolas', monospace");
        
        let header = format!("(0) - 0: {} windows (attached)", tmux_state.windows.len());
        self.context.set_fill_style(&JsValue::from_str("#d8dee9"));
        self.context.fill_text(&header, start_x, start_y)?;
        
        for (i, window) in tmux_state.windows.iter().enumerate() {
            let y = start_y + ((i + 1) as f64 * line_height);
            let is_selected = i == tmux_state.overview_selection;
            let is_active = i == tmux_state.active_window;
            
            if is_selected {
                self.context.set_fill_style(&JsValue::from_str("#88c0d0"));
            } else {
                self.context.set_fill_style(&JsValue::from_str("#d8dee9"));
            }
            
            let prefix = format!("({}) ", i + 1);
            let arrow = if is_selected { "->" } else { "  " };
            let status = "+";
            let window_info = format!(" {}: {}", i, window.name);
            let suffix = if is_active { "*" } else { "" };
            
            let full_text = format!("{}{} {}{}{}", prefix, arrow, status, window_info, suffix);
            self.context.fill_text(&full_text, start_x, y)?;
        }
        
        let separator_y = start_y + ((tmux_state.windows.len() + 2) as f64 * line_height);
        self.context.set_stroke_style(&JsValue::from_str("#4c566a"));
        self.context.set_line_width(2.0);
        self.context.begin_path();
        self.context.move_to(20.0, separator_y);
        self.context.line_to(self.width as f64 - 20.0, separator_y);
        self.context.stroke();
        
        let preview_start_y = separator_y + 20.0;
        let preview_end_y = self.height as f64 - 30.0;
        let preview_height = preview_end_y - preview_start_y;
        
        let selected_window = &tmux_state.windows[tmux_state.overview_selection];
        let num_panes = selected_window.panes.len();
        let pane_height = preview_height / num_panes as f64;
        
        self.context.set_fill_style(&JsValue::from_str("#4c566a"));
        self.context.set_font("12px 'JetBrains Mono', 'Fira Code', 'Consolas', monospace");
        let preview_label = format!("Preview: {}", selected_window.name);
        self.context.fill_text(&preview_label, start_x, separator_y + 15.0)?;
        
        for (i, pane) in selected_window.panes.iter().enumerate() {
            let pane_y = preview_start_y + (i as f64 * pane_height);
            self.draw_pane_preview(pane, 20.0, pane_y, self.width as f64 - 40.0, pane_height)?;
            
            if i < num_panes - 1 {
                self.draw_pane_border(20.0, pane_y + pane_height)?;
            }
        }
        
        Ok(Vec::new())
    }
    
    fn draw_pane_preview(&self, pane: &crate::tmux::Pane, x: f64, y: f64, width: f64, height: f64) -> Result<(), JsValue> {
        let padding = 12.0;
        let usable_width = width - (padding * 2.0);
        let chars_per_line = (usable_width / self.char_width) as usize;
        
        let (content_lines, _) = Content::get_with_links_and_width(&pane.content_type, chars_per_line);
        
        self.context.set_stroke_style(&JsValue::from_str("#4c566a"));
        self.context.set_line_width(1.0);
        self.context.stroke_rect(x, y, width, height);
        
        self.context.set_fill_style(&JsValue::from_str("#d8dee9"));
        self.context.set_font("14px 'JetBrains Mono', 'Fira Code', 'Consolas', monospace");
        
        let mut line_y = y + padding + 16.0;
        
        for line in content_lines.iter() {
            if line_y > y + height - padding {
                break;
            }
            
            if line.trim().is_empty() {
                line_y += 10.0; // Smaller gap for empty lines in preview
            } else {
                self.context.fill_text(line, x + padding, line_y)?;
                line_y += 20.0;
            }
        }
        
        Ok(())
    }
    
    fn draw_active_window_content(&self, tmux_state: &TmuxState) -> Result<Vec<RenderedLink>, JsValue> {
        let window = &tmux_state.windows[tmux_state.active_window];
        let content_y_start = 35.0;
        let content_y_end = self.height as f64 - 30.0;
        let content_height = content_y_end - content_y_start;
        
        let num_panes = window.panes.len();
        let pane_height = content_height / num_panes as f64;
        
        let mut all_links = Vec::new();
        
        for (i, pane) in window.panes.iter().enumerate() {
            let pane_y = content_y_start + (i as f64 * pane_height);
            let links = self.draw_pane(pane, 0.0, pane_y, self.width as f64, pane_height, i == window.active_pane)?;
            all_links.extend(links);
            
            if i < num_panes - 1 {
                self.draw_pane_border(0.0, pane_y + pane_height)?;
            }
        }
        
        Ok(all_links)
    }
    
    fn draw_pane(&self, pane: &crate::tmux::Pane, x: f64, y: f64, width: f64, height: f64, is_active: bool) -> Result<Vec<RenderedLink>, JsValue> {
        let padding = 15.0;
        let usable_width = width - (padding * 2.0);
        let chars_per_line = (usable_width / self.char_width) as usize;
        
        let (content_lines, links) = Content::get_with_links_and_width(&pane.content_type, chars_per_line);
        
        self.context.set_fill_style(&JsValue::from_str("#d8dee9"));
        self.context.set_font("16px 'JetBrains Mono', 'Fira Code', 'Consolas', monospace");
        
        let mut line_y = y + padding + self.char_height;
        let mut rendered_links = Vec::new();
        let max_y = y + height - padding;
        
        for (line_idx, line) in content_lines.iter().enumerate() {
            if line_y > max_y {
                break;
            }
            
            if line.trim().is_empty() {
                line_y += self.char_height * 0.4;
                continue;
            }
            
            let line_links: Vec<&Link> = links.iter()
                .filter(|l| l.line_index == line_idx)
                .collect();
            
            if line_links.is_empty() {
                // Reset fill style to default color for non-link text
                self.context.set_fill_style(&JsValue::from_str("#d8dee9"));
                self.context.fill_text(line, x + padding, line_y)?;
            } else {
                let mut char_pos = 0;
                let mut pixel_x = x + padding;
                
                for link in &line_links {
                    if char_pos < link.char_start {
                        let before_text = &line[char_pos..link.char_start];
                        self.context.set_fill_style(&JsValue::from_str("#d8dee9"));
                        self.context.fill_text(before_text, pixel_x, line_y)?;
                        let text_width = self.context.measure_text(before_text)?.width();
                        pixel_x += text_width;
                    }
                    
                    let link_text = &line[link.char_start..link.char_end];
                    self.context.set_fill_style(&JsValue::from_str("#88c0d0"));
                    self.context.fill_text(link_text, pixel_x, line_y)?;
                    let link_width = self.context.measure_text(link_text)?.width();
                    
                    rendered_links.push(RenderedLink {
                        url: link.url.clone(),
                        x: pixel_x,
                        y: line_y - (self.char_height / 2.0), // Center vertically
                        width: link_width,
                        height: self.char_height,
                    });
                    
                    pixel_x += link_width;
                    char_pos = link.char_end;
                }
                
                if char_pos < line.len() {
                    let after_text = &line[char_pos..];
                    self.context.set_fill_style(&JsValue::from_str("#d8dee9"));
                    self.context.fill_text(after_text, pixel_x, line_y)?;
                }
            }
            
            line_y += self.char_height;
        }
        
        if is_active {
            self.context.set_stroke_style(&JsValue::from_str("#88c0d0"));
            self.context.set_line_width(2.0);
            self.context.stroke_rect(x + 2.0, y + 2.0, width - 4.0, height - 4.0);
        }
        
        Ok(rendered_links)
    }
    
    fn draw_pane_border(&self, x: f64, y: f64) -> Result<(), JsValue> {
        self.context.set_stroke_style(&JsValue::from_str("#4c566a"));
        self.context.set_line_width(1.0);
        self.context.begin_path();
        self.context.move_to(x, y);
        self.context.line_to(self.width as f64, y);
        self.context.stroke();
        Ok(())
    }
    
    fn get_current_time(&self) -> String {
        let date = js_sys::Date::new_0();
        format!(
            "{:02}:{:02} {:02}-{}-{}",
            date.get_hours(),
            date.get_minutes(),
            date.get_date(),
            self.get_month_name(date.get_month() as usize),
            date.get_full_year() % 100
        )
    }
    
    fn get_month_name(&self, month: usize) -> &'static str {
        ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"][month]
    }
}