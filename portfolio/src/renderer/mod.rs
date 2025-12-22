mod components;
mod overview;
mod window_content;

use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;
use crate::tmux::TmuxState;

pub use components::{StatusBar, WindowTabs, Pane};
pub use overview::Overview;
pub use window_content::WindowContent;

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
        // Set font first before measuring
        context.set_font("16px 'JetBrains Mono', 'Fira Code', 'Consolas', monospace");
        context.set_text_baseline("middle");
        
        // Measure actual character width using the font
        let char_width = context
            .measure_text("M")
            .map(|m| m.width())
            .unwrap_or(9.6);
        
        let char_height = 22.0;
        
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
        WindowTabs::draw(&self.context, tmux_state)?;
        
        let links = if tmux_state.show_overview {
            Overview::draw(&self.context, tmux_state, self.width, self.height, self.char_width)?
        } else {
            WindowContent::draw(
                &self.context,
                tmux_state,
                self.width,
                self.height,
                self.char_width,
                self.char_height,
            )?
        };
        
        StatusBar::draw(&self.context, tmux_state, self.width, self.height)?;
        Ok(links)
    }
    
    fn clear(&self) -> Result<(), JsValue> {
        self.context.set_fill_style(&JsValue::from_str("#1a1a1a"));
        self.context.fill_rect(0.0, 0.0, self.width as f64, self.height as f64);
        Ok(())
    }
}