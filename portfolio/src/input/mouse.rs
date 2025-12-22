use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{window, MouseEvent, HtmlCanvasElement};
use std::rc::Rc;
use std::cell::RefCell;
use crate::tmux::TmuxState;
use crate::renderer::{TerminalRenderer, RenderedLink};

pub struct MouseHandler {
    tmux_state: Rc<RefCell<TmuxState>>,
    renderer: Rc<TerminalRenderer>,
    rendered_links: Rc<RefCell<Vec<RenderedLink>>>,
    canvas_width: u32,
    canvas_height: u32,
}

impl MouseHandler {
    pub fn new(
        tmux_state: Rc<RefCell<TmuxState>>,
        renderer: Rc<TerminalRenderer>,
        rendered_links: Rc<RefCell<Vec<RenderedLink>>>,
        canvas_width: u32,
        canvas_height: u32,
    ) -> Self {
        Self {
            tmux_state,
            renderer,
            rendered_links,
            canvas_width,
            canvas_height,
        }
    }
    
    pub fn setup_listeners(&self, canvas: &HtmlCanvasElement) -> Result<(), JsValue> {
        self.setup_mousemove_listener(canvas)?;
        self.setup_click_listener(canvas)?;
        Ok(())
    }
    
    fn setup_mousemove_listener(&self, canvas: &HtmlCanvasElement) -> Result<(), JsValue> {
        let rendered_links = self.rendered_links.clone();
        let canvas_clone = canvas.clone();
        
        let mousemove_closure = Closure::wrap(Box::new(move |event: MouseEvent| {
            let x = event.offset_x() as f64;
            let y = event.offset_y() as f64;
            
            let over_link = rendered_links.borrow().iter().any(|link| {
                x >= link.x && x <= link.x + link.width &&
                y >= link.y && y <= link.y + link.height
            });
            
            let cursor = if over_link { "pointer" } else { "default" };
            let _ = canvas_clone.style().set_property("cursor", cursor);
        }) as Box<dyn FnMut(_)>);
        
        canvas.add_event_listener_with_callback("mousemove", mousemove_closure.as_ref().unchecked_ref())?;
        mousemove_closure.forget();
        
        Ok(())
    }
    
    fn setup_click_listener(&self, canvas: &HtmlCanvasElement) -> Result<(), JsValue> {
        let window = window().expect("no global window");
        let tmux_state = self.tmux_state.clone();
        let renderer = self.renderer.clone();
        let rendered_links = self.rendered_links.clone();
        let canvas_height = self.canvas_height;
        
        let click_closure = Closure::wrap(Box::new(move |event: MouseEvent| {
            let x = event.offset_x() as f64;
            let y = event.offset_y() as f64;
            
            // Handle link clicks with Ctrl
            if event.ctrl_key() {
                if Self::handle_link_click(x, y, &rendered_links, &window) {
                    event.prevent_default();
                    event.stop_propagation();
                    return;
                }
            }
            
            // Handle overview mode clicks
            if tmux_state.borrow().show_overview {
                Self::handle_overview_click(y, &tmux_state, &renderer, &rendered_links);
                return;
            }
            
            // Handle tab clicks
            if Self::handle_tab_click(x, y, &tmux_state, &renderer, &rendered_links) {
                return;
            }
            
            // Handle pane clicks
            Self::handle_pane_click(x, y, canvas_height, &tmux_state, &renderer, &rendered_links);
        }) as Box<dyn FnMut(_)>);
        
        canvas.add_event_listener_with_callback("click", click_closure.as_ref().unchecked_ref())?;
        click_closure.forget();
        
        Ok(())
    }
    
    // Private helper methods
    
    fn handle_link_click(
        x: f64,
        y: f64,
        rendered_links: &Rc<RefCell<Vec<RenderedLink>>>,
        window: &web_sys::Window,
    ) -> bool {
        let padding = 2.0;
        for link in rendered_links.borrow().iter() {
            if x >= link.x - padding && x <= link.x + link.width + padding &&
               y >= link.y - padding && y <= link.y + link.height + padding {
                if let Ok(Some(new_window)) = window.open_with_url_and_target(&link.url, "_blank") {
                    let _ = new_window.focus();
                }
                return true;
            }
        }
        false
    }
    
    fn handle_overview_click(
        y: f64,
        tmux_state: &Rc<RefCell<TmuxState>>,
        renderer: &Rc<TerminalRenderer>,
        rendered_links: &Rc<RefCell<Vec<RenderedLink>>>,
    ) {
        let start_y = 50.0;
        let line_height = 25.0;
        let num_windows = tmux_state.borrow().windows.len();
        
        for i in 0..num_windows {
            let window_y = start_y + ((i + 1) as f64 * line_height);
            if y >= window_y - 20.0 && y <= window_y + 8.0 {
                let mut state = tmux_state.borrow_mut();
                state.goto_window(i);
                state.show_overview = false;
                drop(state);
                Self::re_render(tmux_state, renderer, rendered_links);
                return;
            }
        }
    }
    
    fn handle_tab_click(
        x: f64,
        y: f64,
        tmux_state: &Rc<RefCell<TmuxState>>,
        renderer: &Rc<TerminalRenderer>,
        rendered_links: &Rc<RefCell<Vec<RenderedLink>>>,
    ) -> bool {
        if y >= 5.0 && y <= 25.0 {
            let mut tab_x = 10.0;
            let state = tmux_state.borrow();
            
            for (i, window) in state.windows.iter().enumerate() {
                let tab_text = format!("{}: {}", i, window.name);
                let text_width = 14.0 * tab_text.len() as f64 * 0.6;
                
                if x >= tab_x && x <= tab_x + text_width {
                    drop(state);
                    tmux_state.borrow_mut().goto_window(i);
                    Self::re_render(tmux_state, renderer, rendered_links);
                    return true;
                }
                
                tab_x += text_width + 20.0;
            }
        }
        false
    }
    
    fn handle_pane_click(
        x: f64,
        y: f64,
        canvas_height: u32,
        tmux_state: &Rc<RefCell<TmuxState>>,
        renderer: &Rc<TerminalRenderer>,
        rendered_links: &Rc<RefCell<Vec<RenderedLink>>>,
    ) {
        let content_y_start = 35.0;
        let content_y_end = canvas_height as f64 - 30.0;
        let content_height = content_y_end - content_y_start;
        
        if y >= content_y_start && y <= content_y_end {
            let state = tmux_state.borrow();
            let active_window = state.active_window;
            let num_panes = state.windows[active_window].panes.len();
            let pane_height = content_height / num_panes as f64;
            
            let clicked_pane = ((y - content_y_start) / pane_height) as usize;
            drop(state);
            
            if clicked_pane < num_panes {
                tmux_state.borrow_mut().windows[active_window].active_pane = clicked_pane;
                Self::re_render(tmux_state, renderer, rendered_links);
            }
        }
    }
    
    fn re_render(
        tmux_state: &Rc<RefCell<TmuxState>>,
        renderer: &Rc<TerminalRenderer>,
        rendered_links: &Rc<RefCell<Vec<RenderedLink>>>,
    ) {
        if let Ok(links) = renderer.render(&tmux_state.borrow()) {
            *rendered_links.borrow_mut() = links;
        }
    }
}