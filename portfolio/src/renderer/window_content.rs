use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;
use crate::tmux::{TmuxState, ContentType};
use super::components::{Pane, ShellPane};
use super::RenderedLink;

pub struct WindowContent;

impl WindowContent {
    pub fn draw(
        context: &CanvasRenderingContext2d,
        tmux_state: &TmuxState,
        canvas_width: u32,
        canvas_height: u32,
        char_width: f64,
        char_height: f64,
    ) -> Result<Vec<RenderedLink>, JsValue> {
        let active_window = &tmux_state.windows[tmux_state.active_window];
        let num_panes = active_window.panes.len();
        
        let content_y_start = 35.0;
        let content_y_end = canvas_height as f64 - 30.0;
        let content_height = content_y_end - content_y_start;
        let pane_height = content_height / num_panes as f64;
        
        let mut all_links = Vec::new();
        
        for (pane_idx, pane) in active_window.panes.iter().enumerate() {
            let y = content_y_start + (pane_idx as f64 * pane_height);
            let is_active = pane_idx == active_window.active_pane;
            
            // Check if this is a shell pane
            if matches!(pane.content_type, ContentType::Shell) {
                if let Some(shell) = &tmux_state.shell {
                    ShellPane::draw(
                        context,
                        shell,
                        0.0,
                        y,
                        canvas_width as f64,
                        pane_height,
                        char_height,
                    )?;
                    
                    if is_active {
                        context.set_stroke_style(&JsValue::from_str("#88c0d0"));
                        context.set_line_width(2.0);
                        context.stroke_rect(2.0, y + 2.0, canvas_width as f64 - 4.0, pane_height - 4.0);
                    }
                }
            } else {
                // Regular pane rendering
                let links = Pane::draw(
                    context,
                    pane,
                    0.0,
                    y,
                    canvas_width as f64,
                    pane_height,
                    is_active,
                    char_width,
                    char_height,
                )?;
                
                all_links.extend(links);
            }
            
            // Draw border between panes (except after last pane)
            if pane_idx < num_panes - 1 {
                Pane::draw_border(context, 0.0, y + pane_height, canvas_width as f64)?;
            }
        }
        
        Ok(all_links)
    }
}