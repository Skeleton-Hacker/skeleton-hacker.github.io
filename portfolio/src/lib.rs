use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{window, HtmlCanvasElement, CanvasRenderingContext2d};

mod content;
mod input;
mod renderer;
mod shell;
mod tmux;

use tmux::TmuxState;
use renderer::TerminalRenderer;
use input::InputHandler;

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    console_error_panic_hook::set_once();
    
    let window = window().expect("no global window");
    let document = window.document().expect("no document");
    let body = document.body().expect("no body");
    
    let canvas = document
        .create_element("canvas")?
        .dyn_into::<HtmlCanvasElement>()?;
    
    let width = window.inner_width()?.as_f64().unwrap() as u32;
    let height = window.inner_height()?.as_f64().unwrap() as u32;
    
    canvas.set_width(width);
    canvas.set_height(height);
    canvas.style().set_property("display", "block")?;
    
    body.append_child(&canvas)?;
    
    let context = canvas
        .get_context("2d")?
        .unwrap()
        .dyn_into::<CanvasRenderingContext2d>()?;
    
    let tmux_state = TmuxState::new();
    let renderer = TerminalRenderer::new(context, width, height);
    let input_handler = InputHandler::new();
    
    renderer.render(&tmux_state)?;
    
    Ok(())
}