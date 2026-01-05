use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;
use crate::tmux::TmuxState;
use crate::content::{Content, Link};
use super::RenderedLink;
use crate::shell::Shell;

pub struct StatusBar;

impl StatusBar {
    pub fn draw(
        context: &CanvasRenderingContext2d,
        tmux_state: &TmuxState,
        width: u32,
        height: u32,
    ) -> Result<(), JsValue> {
        let bar_height = 25.0;
        let y = height as f64 - bar_height;
        
        context.set_fill_style(&JsValue::from_str("#2e3440"));
        context.fill_rect(0.0, y, width as f64, bar_height);
        
        context.set_fill_style(&JsValue::from_str("#88c0d0"));
        context.set_font("14px 'JetBrains Mono', 'Fira Code', 'Consolas', monospace");
        
        let status_text = format!("[{}]", tmux_state.session_name);
        context.fill_text(&status_text, 10.0, y + 17.0)?;
        
        let time_text = Self::get_current_time();
        let time_width = context.measure_text(&time_text)?.width();
        context.fill_text(&time_text, width as f64 - time_width - 10.0, y + 17.0)?;
        
        Ok(())
    }
    
    fn get_current_time() -> String {
        let date = js_sys::Date::new_0();
        format!(
            "{:02}:{:02} {:02}-{}-{}",
            date.get_hours(),
            date.get_minutes(),
            date.get_date(),
            Self::get_month_name(date.get_month() as usize),
            date.get_full_year() % 100
        )
    }
    
    fn get_month_name(month: usize) -> &'static str {
        ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"][month]
    }
}

pub struct WindowTabs;

impl WindowTabs {
    pub fn draw(
        context: &CanvasRenderingContext2d,
        tmux_state: &TmuxState,
    ) -> Result<(), JsValue> {
        let tab_y = 5.0;
        let mut x = 10.0;
        
        context.set_font("14px 'JetBrains Mono', 'Fira Code', 'Consolas', monospace");
        
        for (i, window) in tmux_state.windows.iter().enumerate() {
            let is_active = i == tmux_state.active_window;
            
            if is_active {
                context.set_fill_style(&JsValue::from_str("#88c0d0"));
            } else {
                context.set_fill_style(&JsValue::from_str("#4c566a"));
            }
            
            let tab_text = format!("{}: {}", i, window.name);
            context.fill_text(&tab_text, x, tab_y + 15.0)?;
            
            let text_width = context.measure_text(&tab_text)?.width();
            x += text_width + 20.0;
        }
        
        Ok(())
    }
}

pub struct Pane;

impl Pane {
    pub fn draw(
        context: &CanvasRenderingContext2d,
        pane: &crate::tmux::Pane,
        x: f64,
        y: f64,
        width: f64,
        height: f64,
        is_active: bool,
        _char_width: f64,
        char_height: f64,
    ) -> Result<Vec<RenderedLink>, JsValue> {
        let padding = 15.0;
        let usable_width = width - (padding * 2.0);
        
        // Always measure fresh character width
        context.set_font("16px 'JetBrains Mono', 'Fira Code', 'Consolas', monospace");
        let actual_char_width = context.measure_text("M")?.width();
        
        let max_chars = (usable_width / actual_char_width).floor().max(1.0) as usize;
        
        let (content_lines, links) = Content::get_with_links_and_width(&pane.content_type, max_chars);
        
        context.set_fill_style(&JsValue::from_str("#d8dee9"));
        
        let mut line_y = y + padding + char_height;
        let mut rendered_links = Vec::new();
        let max_y = y + height - padding;
        
        for (line_idx, line) in content_lines.iter().enumerate() {
            if line_y > max_y {
                break;
            }
            
            if line.trim().is_empty() {
                line_y += char_height * 0.5;
                continue;
            }
            
            let line_links: Vec<&Link> = links.iter()
                .filter(|l| l.line_index == line_idx)
                .collect();
            
            if line_links.is_empty() {
                context.set_fill_style(&JsValue::from_str("#d8dee9"));
                context.fill_text(line, x + padding, line_y)?;
            } else {
                let links = Self::draw_line_with_links(
                    context,
                    line,
                    &line_links,
                    x + padding,
                    line_y,
                    char_height,
                )?;
                rendered_links.extend(links);
            }
            
            line_y += char_height;
        }
        
        if is_active {
            Self::draw_active_border(context, x, y, width, height)?;
        }
        
        Ok(rendered_links)
    }
    
    pub fn draw_preview(
        context: &CanvasRenderingContext2d,
        pane: &crate::tmux::Pane,
        x: f64,
        y: f64,
        width: f64,
        height: f64,
        _char_width: f64,
    ) -> Result<(), JsValue> {
        let padding = 15.0;
        let usable_width = width - (padding * 2.0);
        
        // Always measure fresh character width for preview
        context.set_font("14px 'JetBrains Mono', 'Fira Code', 'Consolas', monospace");
        let actual_char_width = context.measure_text("M")?.width();
        
        let max_chars = (usable_width / actual_char_width).floor().max(1.0) as usize;
        
        let (content_lines, _) = Content::get_with_links_and_width(&pane.content_type, max_chars);
        
        context.set_stroke_style(&JsValue::from_str("#4c566a"));
        context.set_line_width(1.0);
        context.stroke_rect(x, y, width, height);
        
        context.set_fill_style(&JsValue::from_str("#d8dee9"));
        
        let line_height = 18.0;
        let mut line_y = y + padding + line_height;
        let max_y = y + height - padding;
        
        for line in content_lines.iter() {
            if line_y > max_y {
                break;
            }
            
            if line.trim().is_empty() {
                line_y += line_height * 0.5;
            } else {
                context.fill_text(line, x + padding, line_y)?;
                line_y += line_height;
            }
        }
        
        Ok(())
    }
    
    fn draw_line_with_links(
        context: &CanvasRenderingContext2d,
        line: &str,
        line_links: &[&Link],
        start_x: f64,
        line_y: f64,
        char_height: f64,
    ) -> Result<Vec<RenderedLink>, JsValue> {
        let mut rendered_links = Vec::new();
        let mut char_pos = 0;
        let mut pixel_x = start_x;
        
        for link in line_links {
            if char_pos < link.char_start {
                let before_text = &line[char_pos..link.char_start];
                context.set_fill_style(&JsValue::from_str("#d8dee9"));
                context.fill_text(before_text, pixel_x, line_y)?;
                let text_width = context.measure_text(before_text)?.width();
                pixel_x += text_width;
            }
            
            let link_text = &line[link.char_start..link.char_end];
            context.set_fill_style(&JsValue::from_str("#88c0d0"));
            context.fill_text(link_text, pixel_x, line_y)?;
            let link_width = context.measure_text(link_text)?.width();
            
            rendered_links.push(RenderedLink {
                url: link.url.clone(),
                x: pixel_x,
                y: line_y - (char_height / 2.0),
                width: link_width,
                height: char_height,
            });
            
            pixel_x += link_width;
            char_pos = link.char_end;
        }
        
        if char_pos < line.len() {
            let after_text = &line[char_pos..];
            context.set_fill_style(&JsValue::from_str("#d8dee9"));
            context.fill_text(after_text, pixel_x, line_y)?;
        }
        
        Ok(rendered_links)
    }
    
    fn draw_active_border(
        context: &CanvasRenderingContext2d,
        x: f64,
        y: f64,
        width: f64,
        height: f64,
    ) -> Result<(), JsValue> {
        context.set_stroke_style(&JsValue::from_str("#88c0d0"));
        context.set_line_width(2.0);
        context.stroke_rect(x + 2.0, y + 2.0, width - 4.0, height - 4.0);
        Ok(())
    }
    
    pub fn draw_border(
        context: &CanvasRenderingContext2d,
        x: f64,
        y: f64,
        width: f64,
    ) -> Result<(), JsValue> {
        context.set_stroke_style(&JsValue::from_str("#4c566a"));
        context.set_line_width(1.0);
        context.begin_path();
        context.move_to(x, y);
        context.line_to(width, y);
        context.stroke();
        Ok(())
    }
}

pub struct ShellPane;

impl ShellPane {
    pub fn draw(
        context: &CanvasRenderingContext2d,
        shell: &Shell,
        x: f64,
        y: f64,
        width: f64,
        height: f64,
        char_height: f64,
    ) -> Result<(), JsValue> {
        let padding = 15.0;
        context.set_font("16px 'JetBrains Mono', 'Fira Code', 'Consolas', monospace");
        
        let history = shell.get_history();
        let max_lines = ((height - padding * 2.0) / char_height).floor() as usize;
        
        // Calculate starting index to show most recent history
        let start_idx = if history.len() > max_lines {
            history.len() - max_lines
        } else {
            0
        };
        
        let mut line_y = y + padding + char_height;
        
        // Draw history with different colors
        for history_line in &history[start_idx..] {
            if line_y > y + height - padding - char_height {
                break;
            }
            
            // Set color based on whether it's a command or output
            if history_line.is_command {
                context.set_fill_style(&JsValue::from_str("#88c0d0")); // Light blue for commands
            } else {
                context.set_fill_style(&JsValue::from_str("#d8dee9")); // White for output
            }
            
            context.fill_text(&history_line.text, x + padding, line_y)?;
            line_y += char_height;
        }
        
        // Draw current input with cursor (green color)
        let prompt = format!("$ {}_", shell.get_input());
        context.set_fill_style(&JsValue::from_str("#88c0d0")); // Green for current input
        context.fill_text(&prompt, x + padding, line_y)?;
        
        Ok(())
    }
}