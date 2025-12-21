use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{window, HtmlCanvasElement, CanvasRenderingContext2d, KeyboardEvent};
use std::rc::Rc;
use std::cell::RefCell;

mod content;
mod input;
mod renderer;
mod shell;
mod tmux;

use tmux::TmuxState;
use renderer::TerminalRenderer;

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
    
    let tmux_state = Rc::new(RefCell::new(TmuxState::new()));
    let renderer = Rc::new(TerminalRenderer::new(context, width, height));
    
    renderer.render(&tmux_state.borrow())?;
    
    setup_keyboard_handler(tmux_state.clone(), renderer.clone())?;
    
    Ok(())
}

fn setup_keyboard_handler(
    tmux_state: Rc<RefCell<TmuxState>>,
    renderer: Rc<TerminalRenderer>
) -> Result<(), JsValue> {
    let window = window().expect("no global window");
    let document = window.document().expect("no document");
    
    let ctrl_pressed = Rc::new(RefCell::new(false));
    let last_key_was_ctrl_b = Rc::new(RefCell::new(false));
    
    let ctrl_pressed_down = ctrl_pressed.clone();
    let keydown_closure = Closure::wrap(Box::new(move |event: KeyboardEvent| {
        let key = event.key();
        
        if key == "Control" {
            *ctrl_pressed_down.borrow_mut() = true;
        }
        
        if *ctrl_pressed_down.borrow() && key == "b" {
            *last_key_was_ctrl_b.borrow_mut() = true;
            event.prevent_default();
            return;
        }
        
        if *last_key_was_ctrl_b.borrow() {
            *last_key_was_ctrl_b.borrow_mut() = false;
            
            match key.as_str() {
                "n" => {
                    tmux_state.borrow_mut().next_window();
                    let _ = renderer.render(&tmux_state.borrow());
                    event.prevent_default();
                }
                "p" => {
                    tmux_state.borrow_mut().prev_window();
                    let _ = renderer.render(&tmux_state.borrow());
                    event.prevent_default();
                }
                "j" => {
                    tmux_state.borrow_mut().next_pane();
                    let _ = renderer.render(&tmux_state.borrow());
                    event.prevent_default();
                }
                "k" => {
                    tmux_state.borrow_mut().prev_pane();
                    let _ = renderer.render(&tmux_state.borrow());
                    event.prevent_default();
                }
                "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" => {
                    if let Ok(index) = key.parse::<usize>() {
                        tmux_state.borrow_mut().goto_window(index);
                        let _ = renderer.render(&tmux_state.borrow());
                        event.prevent_default();
                    }
                }
                _ => {}
            }
        }
    }) as Box<dyn FnMut(_)>);
    
    let ctrl_pressed_up = ctrl_pressed.clone();
    let keyup_closure = Closure::wrap(Box::new(move |event: KeyboardEvent| {
        if event.key() == "Control" {
            *ctrl_pressed_up.borrow_mut() = false;
        }
    }) as Box<dyn FnMut(_)>);
    
    document.add_event_listener_with_callback("keydown", keydown_closure.as_ref().unchecked_ref())?;
    document.add_event_listener_with_callback("keyup", keyup_closure.as_ref().unchecked_ref())?;
    
    keydown_closure.forget();
    keyup_closure.forget();
    
    Ok(())
}