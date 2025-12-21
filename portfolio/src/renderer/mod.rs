use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;
use crate::tmux::TmuxState;
use crate::content::Content;

pub struct TerminalRenderer {
    context: CanvasRenderingContext2d,
    width: u32,
    height: u32,
    char_width: f64,
    char_height: f64,
}

impl TerminalRenderer {
    pub fn new(context: CanvasRenderingContext2d, width: u32, height: u32) -> Self {
        context.set_font("16px monospace");
        let char_width = 9.6;
        let char_height = 20.0;
        
        Self {
            context,
            width,
            height,
            char_width,
            char_height,
        }
    }
    
    pub fn render(&self, tmux_state: &TmuxState) -> Result<(), JsValue> {
        self.clear()?;
        self.draw_window_tabs(tmux_state)?;
        
        if tmux_state.show_overview {
            self.draw_window_overview(tmux_state)?;
        } else {
            self.draw_active_window_content(tmux_state)?;
        }
        
        self.draw_status_bar(tmux_state)?;
        Ok(())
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
        self.context.set_font("14px monospace");
        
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
        
        self.context.set_font("14px monospace");
        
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
    
    fn draw_window_overview(&self, tmux_state: &TmuxState) -> Result<(), JsValue> {
        let start_x = 50.0;
        let start_y = 50.0;
        let line_height = 25.0;
        
        // Draw window list in top section
        self.context.set_font("16px monospace");
        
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
        
        // Draw horizontal separator
        let separator_y = start_y + ((tmux_state.windows.len() + 2) as f64 * line_height);
        self.context.set_stroke_style(&JsValue::from_str("#4c566a"));
        self.context.set_line_width(2.0);
        self.context.begin_path();
        self.context.move_to(20.0, separator_y);
        self.context.line_to(self.width as f64 - 20.0, separator_y);
        self.context.stroke();
        
        // Draw preview of selected window in bottom section
        let preview_start_y = separator_y + 20.0;
        let preview_end_y = self.height as f64 - 30.0;
        let preview_height = preview_end_y - preview_start_y;
        
        let selected_window = &tmux_state.windows[tmux_state.overview_selection];
        let num_panes = selected_window.panes.len();
        let pane_height = preview_height / num_panes as f64;
        
        // Draw preview label
        self.context.set_fill_style(&JsValue::from_str("#4c566a"));
        self.context.set_font("12px monospace");
        let preview_label = format!("Preview: {}", selected_window.name);
        self.context.fill_text(&preview_label, start_x, separator_y + 15.0)?;
        
        // Draw panes
        for (i, pane) in selected_window.panes.iter().enumerate() {
            let pane_y = preview_start_y + (i as f64 * pane_height);
            self.draw_pane_preview(pane, 20.0, pane_y, self.width as f64 - 40.0, pane_height)?;
            
            if i < num_panes - 1 {
                self.draw_pane_border(20.0, pane_y + pane_height)?;
            }
        }
        
        Ok(())
    }
    
    fn draw_pane_preview(&self, pane: &crate::tmux::Pane, x: f64, y: f64, width: f64, height: f64) -> Result<(), JsValue> {
        let content_lines = Content::get(&pane.content_type);
        
        // Draw border for pane
        self.context.set_stroke_style(&JsValue::from_str("#4c566a"));
        self.context.set_line_width(1.0);
        self.context.stroke_rect(x, y, width, height);
        
        self.context.set_fill_style(&JsValue::from_str("#d8dee9"));
        self.context.set_font("14px monospace");
        
        let padding = 8.0;
        let mut line_y = y + padding + 14.0;
        
        for line in content_lines.iter() {
            if line_y > y + height - padding {
                break;
            }
            self.context.fill_text(line, x + padding, line_y)?;
            line_y += 18.0;
        }
        
        Ok(())
    }
    
    fn draw_active_window_content(&self, tmux_state: &TmuxState) -> Result<(), JsValue> {
        let window = &tmux_state.windows[tmux_state.active_window];
        let content_y_start = 35.0;
        let content_y_end = self.height as f64 - 30.0;
        let content_height = content_y_end - content_y_start;
        
        let num_panes = window.panes.len();
        let pane_height = content_height / num_panes as f64;
        
        for (i, pane) in window.panes.iter().enumerate() {
            let pane_y = content_y_start + (i as f64 * pane_height);
            self.draw_pane(pane, 0.0, pane_y, self.width as f64, pane_height, i == window.active_pane)?;
            
            if i < num_panes - 1 {
                self.draw_pane_border(0.0, pane_y + pane_height)?;
            }
        }
        
        Ok(())
    }
    
    fn draw_pane(&self, pane: &crate::tmux::Pane, x: f64, y: f64, width: f64, height: f64, is_active: bool) -> Result<(), JsValue> {
        let content_lines = Content::get(&pane.content_type);
        
        self.context.set_fill_style(&JsValue::from_str("#d8dee9"));
        self.context.set_font("16px monospace");
        
        let padding = 10.0;
        let mut line_y = y + padding + self.char_height;
        
        for line in content_lines.iter() {
            if line_y > y + height - padding {
                break;
            }
            self.context.fill_text(line, x + padding, line_y)?;
            line_y += self.char_height;
        }
        
        if is_active {
            self.context.set_stroke_style(&JsValue::from_str("#88c0d0"));
            self.context.set_line_width(2.0);
            self.context.stroke_rect(x + 2.0, y + 2.0, width - 4.0, height - 4.0);
        }
        
        Ok(())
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