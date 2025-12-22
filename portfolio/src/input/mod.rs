mod keyboard;
mod mouse;

pub use keyboard::KeyboardHandler;
pub use mouse::MouseHandler;

use wasm_bindgen::prelude::*;
use web_sys::HtmlCanvasElement;
use std::rc::Rc;
use std::cell::RefCell;
use crate::tmux::TmuxState;
use crate::renderer::{TerminalRenderer, RenderedLink};

pub struct InputHandler {
    keyboard: KeyboardHandler,
    mouse: MouseHandler,
}

impl InputHandler {
    pub fn new(
        tmux_state: Rc<RefCell<TmuxState>>,
        renderer: Rc<TerminalRenderer>,
        rendered_links: Rc<RefCell<Vec<RenderedLink>>>,
        canvas_width: u32,
        canvas_height: u32,
    ) -> Self {
        let keyboard = KeyboardHandler::new(
            tmux_state.clone(),
            renderer.clone(),
            rendered_links.clone(),
        );
        
        let mouse = MouseHandler::new(
            tmux_state,
            renderer,
            rendered_links,
            canvas_width,
            canvas_height,
        );
        
        Self {
            keyboard,
            mouse,
        }
    }
    
    pub fn setup_listeners(&self, canvas: &HtmlCanvasElement) -> Result<(), JsValue> {
        self.keyboard.setup_listeners()?;
        self.mouse.setup_listeners(canvas)?;
        Ok(())
    }
}