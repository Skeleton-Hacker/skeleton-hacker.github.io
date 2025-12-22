use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{window, HtmlCanvasElement, CanvasRenderingContext2d, KeyboardEvent, MouseEvent};
use std::rc::Rc;
use std::cell::RefCell;

mod content;
mod input;
mod renderer;
mod shell;
mod tmux;

use tmux::TmuxState;
use renderer::{TerminalRenderer, RenderedLink};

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
    canvas.style().set_property("cursor", "default")?;
    
    body.append_child(&canvas)?;
    
    let context = canvas
        .get_context("2d")?
        .unwrap()
        .dyn_into::<CanvasRenderingContext2d>()?;
    
    let tmux_state = Rc::new(RefCell::new(TmuxState::new()));
    let renderer = Rc::new(TerminalRenderer::new(context, width, height));
    let rendered_links = Rc::new(RefCell::new(Vec::new()));
    
    let links = renderer.render(&tmux_state.borrow())?;
    *rendered_links.borrow_mut() = links;
    
    setup_keyboard_handler(tmux_state.clone(), renderer.clone(), rendered_links.clone())?;
    setup_mouse_handler(canvas.clone(), tmux_state.clone(), renderer.clone(), rendered_links.clone(), width, height)?;
    
    Ok(())
}

fn setup_keyboard_handler(
    tmux_state: Rc<RefCell<TmuxState>>,
    renderer: Rc<TerminalRenderer>,
    rendered_links: Rc<RefCell<Vec<RenderedLink>>>,
) -> Result<(), JsValue> {
    let window = window().expect("no global window");
    let document = window.document().expect("no document");
    
    let ctrl_pressed = Rc::new(RefCell::new(false));
    let last_key_was_ctrl_b = Rc::new(RefCell::new(false));
    
    let ctrl_pressed_down = ctrl_pressed.clone();
    let last_key_clone = last_key_was_ctrl_b.clone();
    let keydown_closure = Closure::wrap(Box::new(move |event: KeyboardEvent| {
        let key = event.key();
        
        if key == "Escape" {
            let mut state = tmux_state.borrow_mut();
            if state.show_overview {
                state.show_overview = false;
                drop(state);
                if let Ok(links) = renderer.render(&tmux_state.borrow()) {
                    *rendered_links.borrow_mut() = links;
                }
                event.prevent_default();
                return;
            }
        }
        
        if tmux_state.borrow().show_overview {
            match key.as_str() {
                "ArrowDown" | "j" => {
                    tmux_state.borrow_mut().overview_next();
                    if let Ok(links) = renderer.render(&tmux_state.borrow()) {
                        *rendered_links.borrow_mut() = links;
                    }
                    event.prevent_default();
                }
                "ArrowUp" | "k" => {
                    tmux_state.borrow_mut().overview_prev();
                    if let Ok(links) = renderer.render(&tmux_state.borrow()) {
                        *rendered_links.borrow_mut() = links;
                    }
                    event.prevent_default();
                }
                "Enter" => {
                    tmux_state.borrow_mut().select_overview_window();
                    if let Ok(links) = renderer.render(&tmux_state.borrow()) {
                        *rendered_links.borrow_mut() = links;
                    }
                    event.prevent_default();
                }
                "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" => {
                    if let Ok(index) = key.parse::<usize>() {
                        let mut state = tmux_state.borrow_mut();
                        state.goto_window(index);
                        state.show_overview = false;
                        drop(state);
                        if let Ok(links) = renderer.render(&tmux_state.borrow()) {
                            *rendered_links.borrow_mut() = links;
                        }
                        event.prevent_default();
                    }
                }
                _ => {}
            }
            return;
        }
        
        if key == "Control" {
            *ctrl_pressed_down.borrow_mut() = true;
        }
        
        if *ctrl_pressed_down.borrow() && key == "b" {
            *last_key_clone.borrow_mut() = true;
            event.prevent_default();
            return;
        }
        
        if *last_key_clone.borrow() {
            *last_key_clone.borrow_mut() = false;
            
            match key.as_str() {
                "n" => {
                    tmux_state.borrow_mut().next_window();
                    if let Ok(links) = renderer.render(&tmux_state.borrow()) {
                        *rendered_links.borrow_mut() = links;
                    }
                    event.prevent_default();
                }
                "p" => {
                    tmux_state.borrow_mut().prev_window();
                    if let Ok(links) = renderer.render(&tmux_state.borrow()) {
                        *rendered_links.borrow_mut() = links;
                    }
                    event.prevent_default();
                }
                "j" => {
                    tmux_state.borrow_mut().next_pane();
                    if let Ok(links) = renderer.render(&tmux_state.borrow()) {
                        *rendered_links.borrow_mut() = links;
                    }
                    event.prevent_default();
                }
                "k" => {
                    tmux_state.borrow_mut().prev_pane();
                    if let Ok(links) = renderer.render(&tmux_state.borrow()) {
                        *rendered_links.borrow_mut() = links;
                    }
                    event.prevent_default();
                }
                "w" => {
                    tmux_state.borrow_mut().toggle_overview();
                    if let Ok(links) = renderer.render(&tmux_state.borrow()) {
                        *rendered_links.borrow_mut() = links;
                    }
                    event.prevent_default();
                }
                "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" => {
                    if let Ok(index) = key.parse::<usize>() {
                        tmux_state.borrow_mut().goto_window(index);
                        if let Ok(links) = renderer.render(&tmux_state.borrow()) {
                            *rendered_links.borrow_mut() = links;
                        }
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

fn setup_mouse_handler(
    canvas: HtmlCanvasElement,
    tmux_state: Rc<RefCell<TmuxState>>,
    renderer: Rc<TerminalRenderer>,
    rendered_links: Rc<RefCell<Vec<RenderedLink>>>,
    width: u32,
    height: u32,
) -> Result<(), JsValue> {
    let window = window().expect("no global window");
    let document = window.document().expect("no document");
    
    // Add mousemove handler to change cursor when hovering over links
    let links_for_move = rendered_links.clone();
    let canvas_for_move = canvas.clone();
    let mousemove_closure = Closure::wrap(Box::new(move |event: MouseEvent| {
        let x = event.offset_x() as f64;
        let y = event.offset_y() as f64;
        
        let mut over_link = false;
        for link in links_for_move.borrow().iter() {
            if x >= link.x && x <= link.x + link.width &&
               y >= link.y && y <= link.y + link.height {
                over_link = true;
                break;
            }
        }
        
        if over_link {
            let _ = canvas_for_move.style().set_property("cursor", "pointer");
        } else {
            let _ = canvas_for_move.style().set_property("cursor", "default");
        }
    }) as Box<dyn FnMut(_)>);
    
    canvas.add_event_listener_with_callback("mousemove", mousemove_closure.as_ref().unchecked_ref())?;
    mousemove_closure.forget();
    
    let click_closure = Closure::wrap(Box::new(move |event: MouseEvent| {
        let x = event.offset_x() as f64;
        let y = event.offset_y() as f64;
        
        // Check if clicked on a link with Ctrl held down
        if event.ctrl_key() {
            for link in rendered_links.borrow().iter() {
                let padding = 2.0;
                if x >= link.x - padding && x <= link.x + link.width + padding &&
                   y >= link.y - padding && y <= link.y + link.height + padding {
                    
                    // Use window.open which returns a window reference
                    if let Ok(Some(new_window)) = window.open_with_url_and_target(&link.url, "_blank") {
                        // Try to focus the new window
                        let _ = new_window.focus();
                    }
                    
                    event.prevent_default();
                    event.stop_propagation();
                    return;
                }
            }
        }
        
        if tmux_state.borrow().show_overview {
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
                    if let Ok(links) = renderer.render(&tmux_state.borrow()) {
                        *rendered_links.borrow_mut() = links;
                    }
                    return;
                }
            }
            return;
        }
        
        if y >= 5.0 && y <= 25.0 {
            let mut tab_x = 10.0;
            let state = tmux_state.borrow();
            
            for (i, window) in state.windows.iter().enumerate() {
                let tab_text = format!("{}: {}", i, window.name);
                let text_width = 14.0 * tab_text.len() as f64 * 0.6;
                
                if x >= tab_x && x <= tab_x + text_width {
                    drop(state);
                    tmux_state.borrow_mut().goto_window(i);
                    if let Ok(links) = renderer.render(&tmux_state.borrow()) {
                        *rendered_links.borrow_mut() = links;
                    }
                    break;
                }
                
                tab_x += text_width + 20.0;
            }
        } else {
            let content_y_start = 35.0;
            let content_y_end = height as f64 - 30.0;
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
                    if let Ok(links) = renderer.render(&tmux_state.borrow()) {
                        *rendered_links.borrow_mut() = links;
                    }
                }
            }
        }
    }) as Box<dyn FnMut(_)>);
    
    canvas.add_event_listener_with_callback("click", click_closure.as_ref().unchecked_ref())?;
    click_closure.forget();
    
    Ok(())
}