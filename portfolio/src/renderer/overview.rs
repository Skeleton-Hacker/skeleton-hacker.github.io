use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;
use crate::tmux::TmuxState;
use super::components::Pane;
use super::RenderedLink;

pub struct Overview;

impl Overview {
    pub fn draw(
        context: &CanvasRenderingContext2d,
        tmux_state: &TmuxState,
        width: u32,
        height: u32,
        char_width: f64,
    ) -> Result<Vec<RenderedLink>, JsValue> {
        let start_x = 50.0;
        let start_y = 50.0;
        let line_height = 25.0;
        
        context.set_font("16px 'JetBrains Mono', 'Fira Code', 'Consolas', monospace");
        
        Self::draw_header(context, tmux_state, start_x, start_y)?;
        Self::draw_window_list(context, tmux_state, start_x, start_y, line_height)?;
        
        let separator_y = Self::draw_separator(context, tmux_state, start_y, line_height, width)?;
        Self::draw_preview(context, tmux_state, separator_y, width, height, char_width)?;
        
        Ok(Vec::new())
    }
    
    fn draw_header(
        context: &CanvasRenderingContext2d,
        tmux_state: &TmuxState,
        start_x: f64,
        start_y: f64,
    ) -> Result<(), JsValue> {
        let header = format!("(0) - 0: {} windows (attached)", tmux_state.windows.len());
        context.set_fill_style(&JsValue::from_str("#d8dee9"));
        context.fill_text(&header, start_x, start_y)?;
        Ok(())
    }
    
    fn draw_window_list(
        context: &CanvasRenderingContext2d,
        tmux_state: &TmuxState,
        start_x: f64,
        start_y: f64,
        line_height: f64,
    ) -> Result<(), JsValue> {
        for (i, window) in tmux_state.windows.iter().enumerate() {
            let y = start_y + ((i + 1) as f64 * line_height);
            let is_selected = i == tmux_state.overview_selection;
            let is_active = i == tmux_state.active_window;
            
            if is_selected {
                context.set_fill_style(&JsValue::from_str("#88c0d0"));
            } else {
                context.set_fill_style(&JsValue::from_str("#d8dee9"));
            }
            
            let prefix = format!("({}) ", i + 1);
            let arrow = if is_selected { "->" } else { "  " };
            let status = "+";
            let window_info = format!(" {}: {}", i, window.name);
            let suffix = if is_active { "*" } else { "" };
            
            let full_text = format!("{}{} {}{}{}", prefix, arrow, status, window_info, suffix);
            context.fill_text(&full_text, start_x, y)?;
        }
        Ok(())
    }
    
    fn draw_separator(
        context: &CanvasRenderingContext2d,
        tmux_state: &TmuxState,
        start_y: f64,
        line_height: f64,
        width: u32,
    ) -> Result<f64, JsValue> {
        let separator_y = start_y + ((tmux_state.windows.len() + 2) as f64 * line_height);
        context.set_stroke_style(&JsValue::from_str("#4c566a"));
        context.set_line_width(2.0);
        context.begin_path();
        context.move_to(20.0, separator_y);
        context.line_to(width as f64 - 20.0, separator_y);
        context.stroke();
        
        // Draw preview label
        context.set_fill_style(&JsValue::from_str("#4c566a"));
        context.set_font("12px 'JetBrains Mono', 'Fira Code', 'Consolas', monospace");
        let selected_window = &tmux_state.windows[tmux_state.overview_selection];
        let preview_label = format!("Preview: {}", selected_window.name);
        context.fill_text(&preview_label, 50.0, separator_y + 15.0)?;
        
        Ok(separator_y)
    }
    
    fn draw_preview(
        context: &CanvasRenderingContext2d,
        tmux_state: &TmuxState,
        separator_y: f64,
        width: u32,
        height: u32,
        char_width: f64,
    ) -> Result<(), JsValue> {
        let preview_start_y = separator_y + 30.0;
        let preview_end_y = height as f64 - 30.0;
        let preview_height = preview_end_y - preview_start_y;
        
        let selected_window = &tmux_state.windows[tmux_state.overview_selection];
        let num_panes = selected_window.panes.len();
        
        if num_panes == 0 {
            return Ok(());
        }
        
        let pane_height = preview_height / num_panes as f64;
        
        for (i, pane) in selected_window.panes.iter().enumerate() {
            let pane_y = preview_start_y + (i as f64 * pane_height);
            let pane_x = 20.0;
            let pane_width = width as f64 - 40.0;
            
            // Use the Pane component's draw_preview method
            Pane::draw_preview(
                context,
                pane,
                pane_x,
                pane_y,
                pane_width,
                pane_height,
                char_width,
            )?;
            
            // Draw border between panes
            if i < num_panes - 1 {
                Pane::draw_border(context, pane_x, pane_y + pane_height, pane_x + pane_width)?;
            }
        }
        
        Ok(())
    }
}