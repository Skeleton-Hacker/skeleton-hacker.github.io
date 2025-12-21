use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;
use crate::tmux::TmuxState;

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
        self.draw_status_bar(tmux_state)?;
        self.draw_window_tabs(tmux_state)?;
        self.draw_active_window(tmux_state)?;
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
        
        let status_text = format!("[{}] ", tmux_state.session_name);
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
            
            let tab_text = format!(" {}: {} ", i, window.name);
            self.context.fill_text(&tab_text, x, tab_y + 15.0)?;
            
            let text_width = self.context.measure_text(&tab_text)?.width();
            x += text_width + 5.0;
        }
        
        Ok(())
    }
    
    fn draw_active_window(&self, tmux_state: &TmuxState) -> Result<(), JsValue> {
        let window = &tmux_state.windows[tmux_state.active_window];
        let content_y = 35.0;
        let content_height = self.height as f64 - content_y - 30.0;
        
        self.context.set_fill_style(&JsValue::from_str("#d8dee9"));
        self.context.set_font("16px monospace");
        
        let placeholder = format!("Window: {} (Content coming soon)", window.name);
        self.context.fill_text(&placeholder, 20.0, content_y + 30.0)?;
        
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