use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{window, KeyboardEvent};

pub struct InputHandler {
    ctrl_pressed: bool,
    meta_pressed: bool,
}

impl InputHandler {
    pub fn new() -> Self {
        Self {
            ctrl_pressed: false,
            meta_pressed: false,
        }
    }
    
    pub fn setup_listeners(&mut self) -> Result<(), JsValue> {
        let window = window().expect("no global window");
        let document = window.document().expect("no document");
        
        let keydown_closure = Closure::wrap(Box::new(move |_event: KeyboardEvent| {
            // TODO: Handle keyboard events
        }) as Box<dyn FnMut(_)>);
        
        document.add_event_listener_with_callback("keydown", keydown_closure.as_ref().unchecked_ref())?;
        keydown_closure.forget();
        
        Ok(())
    }
}